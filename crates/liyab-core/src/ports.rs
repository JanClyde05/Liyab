//! The ports boards are on, and what a board says over one.
//!
//! "Which COM is my board?" is the first wall of the Arduino IDE. A port here is named by
//! what is on it: the USB numbers of the device say whether it is an ESP32's own USB, a
//! CH340, an Arduino, a programmer. Nothing is opened to find that out, so a board that is
//! busy is not disturbed.

use crate::boards;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    /// `COM6`, `/dev/ttyUSB0`.
    pub name: String,
    pub usb: Option<(u16, u16)>,
    /// What it is, in words: "the USB of an ESP32 chip".
    pub what: String,
    /// The boards it may be, by id, the ones Liyab can build for first.
    pub boards: Vec<&'static str>,
}

impl Port {
    /// "COM6: the USB of an ESP32 chip".
    pub fn label(&self) -> String {
        if self.what.is_empty() {
            self.name.clone()
        } else {
            format!("{}: {}", self.name, self.what)
        }
    }
}

/// Every serial port there is now.
pub fn list() -> Vec<Port> {
    let mut ports: Vec<Port> = serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .map(|info| {
            let mut port = Port {
                name: info.port_name,
                usb: None,
                what: String::new(),
                boards: Vec::new(),
            };
            match info.port_type {
                serialport::SerialPortType::UsbPort(usb) => {
                    port.usb = Some((usb.vid, usb.pid));
                    port.boards = boards::with_usb(usb.vid, usb.pid)
                        .iter()
                        .map(|board| board.id)
                        .collect();
                    port.what = match boards::usb_name(usb.vid, usb.pid) {
                        Some(name) => name.to_string(),
                        None => usb.product.unwrap_or_else(|| {
                            format!("a USB device ({:04X}:{:04X})", usb.vid, usb.pid)
                        }),
                    };
                }
                serialport::SerialPortType::BluetoothPort => {
                    port.what = "a Bluetooth port, not a board".to_string()
                }
                _ => {}
            }
            port
        })
        .collect();
    ports.sort_by(|a, b| a.name.cmp(&b.name));
    ports
}

/// The port most likely to be a board: one with a known USB device on it.
pub fn likely(ports: &[Port]) -> Option<&Port> {
    ports
        .iter()
        .find(|port| !port.boards.is_empty())
        .or_else(|| ports.iter().find(|port| port.usb.is_some()))
}

/// A port that is open and being listened to.
pub struct Monitor {
    pub port: String,
    pub baud: u32,
    lines: Receiver<String>,
    out: Sender<Vec<u8>>,
    stop: Arc<AtomicBool>,
    /// Why it ended, if it did: the board was unplugged.
    ended: Arc<AtomicBool>,
}

impl Monitor {
    pub fn open(port: &str, baud: u32) -> Result<Monitor, String> {
        let mut serial = serialport::new(port, baud)
            .timeout(Duration::from_millis(40))
            .open()
            .map_err(|error| format!("{port} could not be opened: {error}"))?;
        // Both lines let go, which on most boards means: run the program, do not hold reset.
        let _ = serial.write_data_terminal_ready(false);
        let _ = serial.write_request_to_send(false);

        let (send_line, lines) = channel::<String>();
        let (out, to_port) = channel::<Vec<u8>>();
        let stop = Arc::new(AtomicBool::new(false));
        let ended = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let ending = Arc::clone(&ended);
        std::thread::spawn(move || {
            let mut buffer = [0u8; 1024];
            let mut pending: Vec<u8> = Vec::new();
            let mut last_byte = Instant::now();
            while !stopping.load(Ordering::Relaxed) {
                for bytes in to_port.try_iter() {
                    let _ = serial.write_all(&bytes);
                }
                match serial.read(&mut buffer) {
                    Ok(0) => {}
                    Ok(count) => {
                        pending.extend_from_slice(&buffer[..count]);
                        last_byte = Instant::now();
                        while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
                            let line: Vec<u8> = pending.drain(..=end).collect();
                            let text = String::from_utf8_lossy(&line)
                                .trim_end_matches(['\r', '\n'])
                                .to_string();
                            if send_line.send(text).is_err() {
                                return;
                            }
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {}
                    Err(_) => {
                        ending.store(true, Ordering::Relaxed);
                        return;
                    }
                }
                // What has no line end yet is shown after a moment, so a prompt is not lost.
                if !pending.is_empty() && last_byte.elapsed() > Duration::from_millis(250) {
                    let text = String::from_utf8_lossy(&pending).to_string();
                    pending.clear();
                    if send_line.send(text).is_err() {
                        return;
                    }
                }
            }
        });
        Ok(Monitor {
            port: port.to_string(),
            baud,
            lines,
            out,
            stop,
            ended,
        })
    }

    /// The lines that have come since the last time it was asked.
    pub fn poll(&self) -> Vec<String> {
        self.lines.try_iter().collect()
    }

    pub fn send(&self, text: &str) {
        let _ = self.out.send(text.as_bytes().to_vec());
    }

    pub fn has_ended(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// The USB device a Pico-family board shows while it runs a program that talks over USB:
/// the one the Liyab kit makes, and the one of the Pico's own C kit.
pub const PICO_RUNNING: (u16, u16) = (0x2E8A, 0x000A);

/// Asks a running Pico-family board to restart as a drive, so that a new program can be
/// copied onto it without a finger on its button. The sign is the one the Arduino IDE
/// gives: the port is opened at 1200 baud and let go of.
///
/// Nothing is opened unless the port is such a board now. `Ok(false)` says it is something
/// else, and that it was left alone.
pub fn ask_for_the_loader(name: &str) -> Result<bool, String> {
    let is_a_pico = list()
        .iter()
        .any(|port| port.name == name && port.usb == Some(PICO_RUNNING));
    if !is_a_pico {
        return Ok(false);
    }
    let mut serial = serialport::new(name, 1200)
        .timeout(Duration::from_millis(200))
        .open()
        .map_err(|error| format!("{name} could not be opened: {error}"))?;
    // The board may restart at the first of these and take the port away. That is the
    // answer that was asked for, so what the two calls say does not matter.
    let _ = serial.write_data_terminal_ready(true);
    std::thread::sleep(Duration::from_millis(80));
    let _ = serial.write_data_terminal_ready(false);
    std::thread::sleep(Duration::from_millis(80));
    drop(serial);
    Ok(true)
}

/// A number a board sent, and the name it came with, if it had one.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    /// The "t" of "t=24.5". Empty when the number came bare.
    pub name: String,
    pub value: f64,
}

/// One piece of a line a board sent.
enum Piece {
    /// A name, or what a number is counted in: which of the two, its neighbours say.
    Word(String),
    /// The "=" or ":" between a name and its number.
    Is,
    Number(f64),
    Other,
}

/// Whether a few letters or signs say what a number is counted in: "C", "%", "ms", "km/h".
fn is_unit(text: &str) -> bool {
    let count = text.chars().count();
    (1..=4).contains(&count)
        && text
            .chars()
            .all(|letter| letter.is_alphabetic() || "%°µ/".contains(letter))
}

fn is_name(text: &str) -> bool {
    let mut letters = text.chars();
    letters
        .next()
        .is_some_and(|first| first.is_alphabetic() || first == '_')
        && letters.all(|letter| letter.is_alphanumeric() || "_-.".contains(letter))
}

/// The number a piece is, with or without what it is counted in: "24.5", "-3", "24.5C",
/// "61%", and "12." at the end of a sentence. "0x15" and "3V3" are not numbers to plot.
fn number_of(chunk: &str) -> Option<f64> {
    let body = chunk.strip_prefix(['-', '+']).unwrap_or(chunk);
    let whole = body.chars().take_while(char::is_ascii_digit).count();
    if whole == 0 {
        return None;
    }
    let mut length = whole;
    let after: Vec<char> = body.chars().skip(whole).collect();
    if after.first() == Some(&'.') {
        let fraction = after[1..]
            .iter()
            .take_while(|letter| letter.is_ascii_digit())
            .count();
        if fraction > 0 {
            length += 1 + fraction;
        }
    }
    // Everything counted so far is a figure or a point, one byte each.
    let rest = &body[length..];
    if !(rest.is_empty() || rest == "." || is_unit(rest)) {
        return None;
    }
    let sign = chunk.len() - body.len();
    chunk[..sign + length].parse().ok()
}

fn piece_of(chunk: &str) -> Piece {
    match number_of(chunk) {
        Some(number) => Piece::Number(number),
        None if is_name(chunk) || is_unit(chunk) => Piece::Word(chunk.to_string()),
        None => Piece::Other,
    }
}

/// The readings in a line a board sent, when the line is nothing but readings.
///
/// "t=24.5 h=61", "temp: 24.5C", "Distance: 12 cm" and "3, 4.25, 7" are readings. A
/// sentence with a number in it, as "I have said this 0 times", is not: its 0 would draw
/// a line that means nothing. Neither is what a chip says while it starts.
pub fn readings(line: &str) -> Vec<Reading> {
    let mut pieces: Vec<Piece> = Vec::new();
    let mut chunk = String::new();
    for letter in line.chars() {
        let ends_a_chunk = letter.is_whitespace() || ",;|=:".contains(letter);
        if !ends_a_chunk {
            chunk.push(letter);
            continue;
        }
        if !chunk.is_empty() {
            pieces.push(piece_of(&chunk));
            chunk.clear();
        }
        if letter == '=' || letter == ':' {
            pieces.push(Piece::Is);
        }
    }
    if !chunk.is_empty() {
        pieces.push(piece_of(&chunk));
    }

    let mut found = Vec::new();
    let mut name: Option<String> = None;
    // Whether the "=" of the name has been seen: a second one is not a reading.
    let mut joined = false;
    for (index, piece) in pieces.iter().enumerate() {
        match piece {
            Piece::Other => return Vec::new(),
            Piece::Number(value) => {
                found.push(Reading {
                    name: name.take().unwrap_or_default(),
                    value: *value,
                });
                joined = false;
            }
            Piece::Is => {
                if name.is_none() || joined {
                    return Vec::new();
                }
                joined = true;
            }
            Piece::Word(word) => {
                // Two words in a row are a sentence.
                if name.is_some() {
                    return Vec::new();
                }
                let names_the_next =
                    matches!(pieces.get(index + 1), Some(Piece::Is | Piece::Number(_)));
                let follows_a_number = index > 0 && matches!(pieces[index - 1], Piece::Number(_));
                if names_the_next {
                    name = Some(word.clone());
                } else if !(follows_a_number && is_unit(word)) {
                    return Vec::new();
                }
            }
        }
    }
    // A name with no number after it.
    if name.is_some() {
        return Vec::new();
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_is_named_by_what_is_on_it() {
        let port = Port {
            name: "COM6".to_string(),
            usb: Some((0x303A, 0x1001)),
            what: "the USB of an ESP32 chip".to_string(),
            boards: vec!["esp32-c3-supermini"],
        };
        assert_eq!(port.label(), "COM6: the USB of an ESP32 chip");
        let bare = Port {
            name: "COM1".to_string(),
            usb: None,
            what: String::new(),
            boards: Vec::new(),
        };
        assert_eq!(bare.label(), "COM1");
        let ports = [bare.clone(), port.clone()];
        assert_eq!(likely(&ports), Some(&port));
        assert_eq!(likely(&[bare]), None);
    }

    #[test]
    fn a_line_of_readings_is_plotted_and_a_sentence_is_not() {
        let values = |line: &str| -> Vec<(String, f64)> {
            readings(line)
                .into_iter()
                .map(|reading| (reading.name, reading.value))
                .collect()
        };
        let named = |pairs: &[(&str, f64)]| -> Vec<(String, f64)> {
            pairs
                .iter()
                .map(|(name, value)| (name.to_string(), *value))
                .collect()
        };
        assert_eq!(values("t=24.5 h=61"), named(&[("t", 24.5), ("h", 61.0)]));
        assert_eq!(
            values("-3 4.25, 7"),
            named(&[("", -3.0), ("", 4.25), ("", 7.0)])
        );
        assert_eq!(values("temp: 24.5C"), named(&[("temp", 24.5)]));
        assert_eq!(values("Distance: 12 cm"), named(&[("Distance", 12.0)]));
        assert_eq!(values("x 1 y 2"), named(&[("x", 1.0), ("y", 2.0)]));
        assert_eq!(values("count: 12."), named(&[("count", 12.0)]));
        assert_eq!(values("h = 61 %"), named(&[("h", 61.0)]));
        // A sentence with a number in it is not a reading.
        assert!(readings("Hello from the ESP32-C3. I have said this 0 times.").is_empty());
        assert!(readings("GPIO8 is high").is_empty());
        assert!(readings("blink").is_empty());
        assert!(readings("12:30:05").is_empty());
        assert!(readings("t=").is_empty());
        assert!(readings("").is_empty());
        // What an ESP32 says while it starts is not a reading either.
        assert!(
            readings("rst:0x15 (USB_UART_CHIP_RESET),boot:0xd (SPI_FAST_FLASH_BOOT)").is_empty()
        );
        assert!(readings("ESP-ROM:esp32c3-api1-20210207").is_empty());
    }

    #[test]
    fn a_port_that_is_not_a_running_pico_is_left_alone() {
        // Neither name is a port, so nothing is opened: the answer is that it was left alone.
        assert_eq!(ask_for_the_loader("NO-SUCH-PORT"), Ok(false));
        assert_eq!(ask_for_the_loader(""), Ok(false));
    }

    #[test]
    fn listing_ports_does_not_fail_on_any_computer() {
        for port in list() {
            assert!(!port.name.is_empty());
        }
    }
}
