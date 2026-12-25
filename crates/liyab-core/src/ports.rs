//! The ports boards are on, and what a board says over one.
//!
//! "Which COM is my board?" is the first wall of the Arduino IDE. A port here is named by
//! what is on it: the USB numbers of the device say whether it is an ESP32's own USB, a
//! CH340, an Arduino, a programmer. Nothing is opened to find that out, so a board that is
//! busy is not disturbed.

use crate::boards;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    /// `COM6`, `/dev/ttyUSB0`.
    pub name: String,
    pub usb: Option<(u16, u16)>,
    /// The number its maker gave this one device, when it has one.
    pub serial: Option<String>,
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

    /// What a lock on this port is kept under: the device, and not the name of the port,
    /// which the computer may give to another device tomorrow. A device with a number of
    /// its own is known by it wherever it is plugged in. One without is known by its kind
    /// and the port it is on.
    pub fn identity(&self) -> String {
        match (self.usb, self.serial.as_deref()) {
            (Some((vid, pid)), Some(serial)) if !serial.is_empty() => {
                format!("{vid:04X}:{pid:04X} {serial}")
            }
            (Some((vid, pid)), _) => format!("{vid:04X}:{pid:04X} on {}", self.name),
            (None, _) => self.name.clone(),
        }
    }

    /// Whether this port is among the locked ones. Liyab never opens a locked port, never
    /// sends a program to it, and never chooses it by itself: it is for a board that is
    /// busy with something else.
    pub fn locked_by(&self, locked: &[String]) -> bool {
        locked.contains(&self.identity())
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
                serial: None,
                what: String::new(),
                boards: Vec::new(),
            };
            match info.port_type {
                serialport::SerialPortType::UsbPort(usb) => {
                    port.usb = Some((usb.vid, usb.pid));
                    port.serial = usb.serial_number.clone();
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

/// The port to take for a board without asking: the one free port that can be that board.
///
/// With an RP2040-Zero and an ESP32-C3 both plugged in, the port then follows the board
/// that is chosen. Three things are never done here, because each has sent a program, or
/// the monitor, to the wrong board:
///
/// - A port that is known to be another kind of board is not taken. Before 14 December
///   2026 it was: while an RP2040-Zero restarted after an upload its port was gone for a
///   moment, and the port of the ESP32-C3 beside it was taken in its place.
/// - When two ports could be the board, neither is taken. Which one is for the person to
///   say.
/// - A locked port is never the answer.
///
/// A port nobody knows the kind of, such as an adapter with numbers Liyab has not seen,
/// may be the board, and is taken when it is the only one of its sort.
pub fn likely_for<'a>(ports: &'a [Port], locked: &[String], board: &str) -> Option<&'a Port> {
    let free = || ports.iter().filter(|port| !port.locked_by(locked));
    let mut could_be = free().filter(|port| port.boards.iter().any(|id| *id == board));
    match (could_be.next(), could_be.next()) {
        (Some(port), None) => return Some(port),
        (Some(_), Some(_)) => return None,
        _ => {}
    }
    let mut unknown = free().filter(|port| port.boards.is_empty() && port.usb.is_some());
    match (unknown.next(), unknown.next()) {
        (Some(port), None) => Some(port),
        _ => None,
    }
}

/// Whether a port is known to be boards of another kind than this one, and so is not a
/// place to send this board's program.
pub fn is_another_board(port: &Port, board: &str) -> bool {
    !port.boards.is_empty() && !port.boards.iter().any(|id| *id == board)
}

/// A port that is open and being listened to.
///
/// When it is dropped the port is let go of, and it is waited for: the line after the
/// drop can count on the port being free. See `Drop` below for why.
pub struct Monitor {
    pub port: String,
    pub baud: u32,
    lines: Receiver<String>,
    out: Sender<Vec<u8>>,
    stop: Arc<AtomicBool>,
    /// Why it ended, if it did: the board was unplugged.
    ended: Arc<AtomicBool>,
    /// Hears once, when the port has been let go of.
    let_go: Receiver<()>,
    /// How much has been read from the port and not yet taken by `poll`, as `weight`
    /// counts it.
    waiting: Arc<AtomicUsize>,
}

/// How many letters the USB of an ESP32 chip keeps when nobody is listening.
const ESP_USB_HOLDS: usize = 64;

/// The longest piece with no line end that is held back for its end, in bytes. A program
/// that never ends a line is given in pieces of about this length.
const LONGEST_HELD: usize = 4096;

/// How long a piece with no line end is held back while more of it keeps coming.
const HELD_AT_MOST: Duration = Duration::from_secs(1);

/// How much may wait to be taken before the port is left unread: a megabyte, which is
/// a minute of a board that writes a line every few milliseconds.
const WAITING_AT_MOST: usize = 1024 * 1024;

/// What a line that waits to be taken counts for: its letters, and what a line costs
/// to keep when it has none.
fn weight(line: &str) -> usize {
    line.len() + 32
}

/// A line without the signs that color it in a terminal.
///
/// A program made with the tools of the chip's maker, as the one many an ESP32 board
/// comes with, writes `ESC [ 0 ; 3 2 m` before a line and `ESC [ 0 m` after it. A
/// terminal turns the line green and shows neither. Here they stood in the line as a
/// box and letters: `[0;32mI (294) cpu_start: Starting scheduler.[0m`.
pub fn without_colors(line: &str) -> std::borrow::Cow<'_, str> {
    const ESCAPE: char = '\u{1b}';
    if !line.contains(ESCAPE) {
        return std::borrow::Cow::Borrowed(line);
    }
    let mut plain = String::with_capacity(line.len());
    let mut letters = line.chars().peekable();
    while let Some(letter) = letters.next() {
        if letter != ESCAPE {
            plain.push(letter);
            continue;
        }
        // The sign itself is never shown. After `[` come figures and semicolons, and one
        // letter that ends it.
        if letters.peek() == Some(&'[') {
            letters.next();
            for part in letters.by_ref() {
                if ('@'..='~').contains(&part) {
                    break;
                }
            }
        }
    }
    std::borrow::Cow::Owned(plain)
}

/// How many of these bytes are whole letters: all of them, unless they end in the first
/// bytes of a letter of two, three or four bytes whose rest has not come yet.
fn whole_letters(bytes: &[u8]) -> usize {
    let length = bytes.len();
    for back in 1..=length.min(3) {
        let needs = match bytes[length - back] {
            0b1100_0000..=0b1101_1111 => 2,
            0b1110_0000..=0b1110_1111 => 3,
            0b1111_0000..=0b1111_0111 => 4,
            // A byte from the middle of a letter: its first byte is further back.
            0b1000_0000..=0b1011_1111 => continue,
            _ => return length,
        };
        return if needs > back { length - back } else { length };
    }
    length
}

/// The USB that an ESP32-C3, C6 or S3 has of its own, without an adapter chip.
const ESP_OWN_USB: (u16, u16) = (0x303A, 0x1001);

/// What the monitor puts before a piece of the chip's start-up notes, when it gives that
/// piece as a line of its own. The line then says what it is, in the window and in
/// `liyab-check listen`, and its numbers are not taken for readings of the program.
pub const START_UP_NOTE: &str = "(the chip, while starting) ";

/// Whether a line is what an ESP32 says of itself while it starts, and not a line of the
/// program on it.
///
/// A monitor that is open while the chip restarts, as it is after every upload from the
/// window, hears some thirty of these before the first line of the program: seen on a real
/// ESP32-C3 on 14 December 2026. The window shows them, in a quieter color, and none of
/// their numbers is taken for a reading.
pub fn is_start_up_note(line: &str) -> bool {
    if line.starts_with(START_UP_NOTE) {
        return true;
    }
    // The part of the chip that cannot be changed says these before anything else runs.
    let of_the_chip = ["ESP-ROM:", "rst:0x", "Saved PC:0x", "SPIWP:0x", "load:0x", "entry 0x"]
        .iter()
        .any(|start| line.starts_with(start))
        || line.starts_with("mode:") && line.contains(", clock div:")
        || line.starts_with("Build:") && !line.starts_with("Build: ");
    if of_the_chip {
        return true;
    }
    // Its loader writes `I (132) boot: Loaded app from partition at offset 0x10000`: a
    // letter for how grave it is, the milliseconds since the start, and who is speaking.
    let mut parts = line.splitn(3, ' ');
    let (Some(level), Some(time), Some(rest)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let counted = time
        .strip_prefix('(')
        .and_then(|time| time.strip_suffix(')'))
        .is_some_and(|time| !time.is_empty() && time.bytes().all(|byte| byte.is_ascii_digit()));
    let named = rest.split_once(':').is_some_and(|(who, _)| {
        !who.is_empty()
            && who
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'.')
    });
    matches!(level, "I" | "W" | "E" | "D" | "V") && counted && named
}

/// Takes a piece of the chip's start-up notes off the front of a line of the program.
///
/// The first line after the port of an ESP32's own USB is opened often reads
/// `I (100) esp_image: segment 3: paddr=000148c0 vaddr=00000000 sizeHello`. The chip wrote
/// notes while it started and nobody listened. It keeps the first 64 letters it could not
/// send, and hands them over when somebody listens at last, with what the program says
/// now straight after them. Seen on a real ESP32-C3 on 14 December 2026, at every opening
/// of the monitor. This gives the two apart: the piece of the notes, and the line.
pub fn split_boot_note(line: &str) -> Option<(&str, &str)> {
    if line.len() <= ESP_USB_HOLDS || !line.is_char_boundary(ESP_USB_HOLDS) {
        return None;
    }
    let (note, rest) = line.split_at(ESP_USB_HOLDS);
    // A note of the chip's loader begins with a letter for how grave it is, and the
    // milliseconds since the chip started in brackets: `I (100) `.
    let mut parts = note.splitn(3, ' ');
    let (Some(level), Some(time), Some(_)) = (parts.next(), parts.next(), parts.next()) else {
        return None;
    };
    let counted = time
        .strip_prefix('(')
        .and_then(|time| time.strip_suffix(')'))
        .is_some_and(|time| !time.is_empty() && time.chars().all(|c| c.is_ascii_digit()));
    (matches!(level, "I" | "W" | "E" | "D" | "V") && counted).then_some((note, rest))
}

impl Monitor {
    pub fn open(port: &str, baud: u32) -> Result<Monitor, String> {
        // Whether this is the own USB of an ESP32, which hands over a piece of old notes
        // first. Asking what is plugged in opens nothing.
        let first_of_an_esp = list()
            .iter()
            .any(|listed| listed.name == port && listed.usb == Some(ESP_OWN_USB));
        let mut serial = serialport::new(port, baud)
            .timeout(Duration::from_millis(40))
            .open()
            .map_err(|error| format!("{port} could not be opened: {error}"))?;
        // Both lines let go, which on most boards means: run the program, do not hold reset.
        let _ = serial.write_data_terminal_ready(false);
        let _ = serial.write_request_to_send(false);
        Ok(Monitor::listening_to(port, baud, serial, first_of_an_esp))
    }

    /// Listens to something that is read as a port is: a port, or what stands for one in
    /// a test. A read of it that has nothing to give must come back after a moment, as a
    /// port's does when it was opened with a time to wait.
    fn listening_to<P>(port: &str, baud: u32, serial: P, first_of_an_esp: bool) -> Monitor
    where
        P: std::io::Read + std::io::Write + Send + 'static,
    {
        let (send_line, lines) = channel::<String>();
        let (out, to_port) = channel::<Vec<u8>>();
        let (tell, let_go) = channel::<()>();
        let stop = Arc::new(AtomicBool::new(false));
        let ended = Arc::new(AtomicBool::new(false));
        let waiting = Arc::new(AtomicUsize::new(0));
        let stopping = Arc::clone(&stop);
        let ending = Arc::clone(&ended);
        let piling = Arc::clone(&waiting);
        std::thread::spawn(move || {
            // The port is given to this, which lets go of it when it comes back. Only
            // then is it said that the port is free.
            listen(serial, first_of_an_esp, &to_port, &send_line, &stopping, &ending, &piling);
            let _ = tell.send(());
        });
        Monitor {
            port: port.to_string(),
            baud,
            lines,
            out,
            stop,
            ended,
            let_go,
            waiting,
        }
    }

    /// The lines that have come since the last time it was asked.
    pub fn poll(&self) -> Vec<String> {
        let lines: Vec<String> = self.lines.try_iter().collect();
        // Each was counted before it was handed over, so this never takes more than is there.
        let taken: usize = lines.iter().map(|line| weight(line)).sum();
        self.waiting.fetch_sub(taken, Ordering::Relaxed);
        lines
    }

    pub fn send(&self, text: &str) {
        let _ = self.out.send(text.as_bytes().to_vec());
    }

    pub fn has_ended(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }

    /// Lets go of the port and waits for that as long as it is given, where plain closing
    /// waits 600 ms. It says whether the port is free.
    ///
    /// This is for what needs the port next. An upload that begins while the port is
    /// still held is told "Access is denied" and fails, and the student is told that
    /// another program holds the port, when it was this one. On a computer whose cores
    /// are all busy the thread that reads does not always get its turn within 600 ms:
    /// the test of plain closing failed for that on the computer Liyab is made on, in
    /// Rounds 14 and 19, while other work kept its cores (`docs/TESTS.md`).
    pub fn close(self, wait: Duration) -> bool {
        self.stop.store(true, Ordering::Relaxed);
        // The word comes once. A sender that is gone says the same: the thread has
        // ended, and the port went with it.
        !matches!(
            self.let_go.recv_timeout(wait),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        )
    }
}

impl Drop for Monitor {
    /// Lets go of the port, and waits until that is done.
    ///
    /// It used to only say "stop" and return, and the port stayed open until the read
    /// that was going on came back, up to 40 ms later. An upload that began straight
    /// after found the port taken: on a real RP2040-Zero on 14 December 2026 the window
    /// closed its monitor, started the upload, and was told "COM8 could not be opened:
    /// Access is denied". The two runs before it had been lucky. So this waits for the
    /// word that the port is free. It is not waited for longer than 600 ms: a window
    /// must not hang on a port that never comes back.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.let_go.recv_timeout(Duration::from_millis(600));
    }
}

/// Reads a port until it is told to stop, the port fails, or nobody takes its lines any
/// more. The port is its own, and is let go of when this comes back.
///
/// A line is given when its end has come. What has no end yet is given after a quarter
/// of a second of quiet, so that a prompt is not lost. And a program that writes on and
/// on without ending a line is given by the second, or by `LONGEST_HELD` when it writes
/// faster than that: `print!(".")` every tenth of a second used to show nothing at all,
/// because the quiet never came, and what it wrote was kept for as long as it wrote.
///
/// While the lines are not taken, because the window is not being drawn, the port is
/// left unread once `WAITING_AT_MOST` waits. The computer then holds the board back, as
/// it does for any program that reads slowly, where this used to keep everything a
/// board wrote for as long as the window was away.
fn listen<P>(
    mut serial: P,
    mut first_of_an_esp: bool,
    to_port: &Receiver<Vec<u8>>,
    send_line: &Sender<String>,
    stopping: &AtomicBool,
    ending: &AtomicBool,
    waiting: &AtomicUsize,
) where
    P: std::io::Read + std::io::Write,
{
    let mut buffer = [0u8; 1024];
    let mut pending: Vec<u8> = Vec::new();
    let mut last_byte = Instant::now();
    // When the oldest byte that is still held back came.
    let mut held_since = Instant::now();
    // Hands a line over, counted as waiting until it is taken. It says whether anybody
    // is there to take it.
    let give = |text: String| {
        let text = without_colors(&text).into_owned();
        waiting.fetch_add(weight(&text), Ordering::Relaxed);
        send_line.send(text).is_ok()
    };
    while !stopping.load(Ordering::Relaxed) {
        for bytes in to_port.try_iter() {
            let _ = serial.write_all(&bytes);
        }
        if waiting.load(Ordering::Relaxed) >= WAITING_AT_MOST {
            std::thread::sleep(Duration::from_millis(40));
            continue;
        }
        // Whether the port had nothing to give. Quiet is the port being quiet, and not
        // this thread waiting a quarter of a second for its turn.
        let came_up_empty = match serial.read(&mut buffer) {
            Ok(0) => true,
            Ok(count) => {
                if pending.is_empty() {
                    held_since = Instant::now();
                }
                pending.extend_from_slice(&buffer[..count]);
                last_byte = Instant::now();
                while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
                    let line: Vec<u8> = pending.drain(..=end).collect();
                    held_since = Instant::now();
                    let mut text = String::from_utf8_lossy(&line)
                        .trim_end_matches(['\r', '\n'])
                        .to_string();
                    // The first line of an ESP32's own USB may begin with a piece of its
                    // start-up notes: that piece gets a line of its own.
                    if std::mem::take(&mut first_of_an_esp) {
                        if let Some((note, rest)) = split_boot_note(&text) {
                            let (note, rest) = (format!("{START_UP_NOTE}{note}"), rest.to_string());
                            if !give(note) {
                                return;
                            }
                            text = rest;
                        }
                    }
                    if !give(text) {
                        return;
                    }
                }
                false
            }
            Err(error) if error.kind() == std::io::ErrorKind::TimedOut => true,
            Err(_) => {
                ending.store(true, Ordering::Relaxed);
                return;
            }
        };
        let quiet = came_up_empty && last_byte.elapsed() > Duration::from_millis(250);
        let held_long = pending.len() >= LONGEST_HELD || held_since.elapsed() > HELD_AT_MOST;
        if !pending.is_empty() && (quiet || held_long) {
            // While more is coming, a letter of several bytes that is half here waits
            // for its other half. After the quiet there is no more to wait for.
            let whole = if quiet { pending.len() } else { whole_letters(&pending) };
            if whole > 0 {
                let text = String::from_utf8_lossy(&pending[..whole]).to_string();
                pending.drain(..whole);
                held_since = Instant::now();
                if !give(text) {
                    return;
                }
            }
        }
    }
}

/// The USB maker number of Raspberry Pi. Every board of the Pico family carries it.
pub const RASPBERRY_PI: u16 = 0x2E8A;

/// The USB device a Pico-family board shows while it runs a program that talks over USB:
/// the one the Liyab kit makes, and the one of the Pico's own C kit.
pub const PICO_RUNNING: (u16, u16) = (RASPBERRY_PI, 0x000A);

/// The USB device a Pico-family board shows while it runs MicroPython, which many boards
/// do when they come out of their bag.
pub const PICO_MICROPYTHON: (u16, u16) = (RASPBERRY_PI, 0x0005);

/// How a running board was asked to restart as a drive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// The port is not a running board of the Pico family. Nothing was opened.
    NotSuchABoard,
    /// The sign the Arduino IDE gives: the port is opened at 1200 baud and let go of.
    At1200Baud,
    /// A board that runs MicroPython does not answer that sign (seen on MicroPython 1.19.1
    /// on an RP2040-Zero). It is asked at its own prompt, in its own words.
    MicroPython,
}

/// How a USB device is asked for its loader, by its numbers alone. Only a board of
/// Raspberry Pi's is ever asked: an ESP32, an Arduino or an adapter is left alone.
pub fn how_to_ask(usb: Option<(u16, u16)>) -> Asked {
    match usb {
        Some(PICO_MICROPYTHON) => Asked::MicroPython,
        // The loader itself, the loader of the second Pico and the two debug probes are
        // not boards that run somebody's program.
        Some((RASPBERRY_PI, 0x0003 | 0x000F | 0x0004 | 0x000C)) => Asked::NotSuchABoard,
        Some((RASPBERRY_PI, _)) => Asked::At1200Baud,
        _ => Asked::NotSuchABoard,
    }
}

/// Asks a running Pico-family board to restart as a drive, so that a new program can be
/// copied onto it without a finger on its button.
///
/// Nothing is opened unless the port is such a board now. `Asked::NotSuchABoard` says it
/// is something else, and that it was left alone.
pub fn ask_for_the_loader(name: &str) -> Result<Asked, String> {
    let usb = list()
        .into_iter()
        .find(|port| port.name == name)
        .and_then(|port| port.usb);
    let how = how_to_ask(usb);
    match how {
        Asked::NotSuchABoard => {}
        Asked::At1200Baud => {
            // A port that something let go of a moment ago is not always free at once,
            // so a port that is there and does not open is tried four times, a third of
            // a second apart, before it is given up.
            let mut tries = 0;
            loop {
                let opened = serialport::new(name, 1200)
                    .timeout(Duration::from_millis(200))
                    .open();
                match opened {
                    Ok(mut serial) => {
                        // The board may restart at the first of these and take the port
                        // away. That is the answer that was asked for, so what the two
                        // calls say does not matter.
                        let _ = serial.write_data_terminal_ready(true);
                        std::thread::sleep(Duration::from_millis(80));
                        let _ = serial.write_data_terminal_ready(false);
                        std::thread::sleep(Duration::from_millis(80));
                        break;
                    }
                    Err(error) => {
                        // A board with a program of the kit restarts the moment its port
                        // is set to 1200 baud, before the opening is done, and the
                        // computer then says the port does not exist. Seen on an
                        // RP2040-Zero on 13 December 2026. If the port is gone, the
                        // board heard.
                        std::thread::sleep(Duration::from_millis(300));
                        if !list().iter().any(|port| port.name == name) {
                            break;
                        }
                        tries += 1;
                        if tries == 4 {
                            return Err(format!("{name} could not be opened: {error}"));
                        }
                    }
                }
            }
        }
        Asked::MicroPython => {
            let mut serial = serialport::new(name, 115_200)
                .timeout(Duration::from_millis(200))
                .open()
                .map_err(|error| format!("{name} could not be opened: {error}"))?;
            let _ = serial.write_data_terminal_ready(true);
            // Stop what it runs, take its mode for whole programs, and say the word. The
            // board restarts in the middle of this, so what the calls say does not matter.
            let _ = serial.write_all(b"\r\x03\x03");
            std::thread::sleep(Duration::from_millis(300));
            let _ = serial.write_all(b"\x01");
            std::thread::sleep(Duration::from_millis(200));
            let _ = serial.write_all(b"import machine\nmachine.bootloader()\n\x04");
            let _ = serial.flush();
            std::thread::sleep(Duration::from_millis(200));
        }
    }
    Ok(how)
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
    /// A name, or what a number is counted in: which of the two, its neighbors say.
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
    // A row of four hundred figures reads as a number without end. Drawn, it left the
    // plot empty until 240 more readings had come: it is no reading.
    chunk[..sign + length].parse().ok().filter(|number: &f64| number.is_finite())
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
    if is_start_up_note(line) {
        return Vec::new();
    }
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
            serial: Some("AA:BB:CC:00:00:01".to_string()),
            what: "the USB of an ESP32 chip".to_string(),
            boards: vec!["esp32-c3-supermini"],
        };
        assert_eq!(port.label(), "COM6: the USB of an ESP32 chip");
        let bare = Port {
            name: "COM1".to_string(),
            usb: None,
            serial: None,
            what: String::new(),
            boards: Vec::new(),
        };
        assert_eq!(bare.label(), "COM1");
        let ports = [bare.clone(), port.clone()];
        // A port with no USB device on it is a port of the computer itself: never taken.
        assert_eq!(likely_for(&ports, &[], "esp32-c3-supermini"), Some(&port));
        assert_eq!(likely_for(&[bare], &[], "esp32-c3-supermini"), None);
    }

    #[test]
    fn a_locked_port_is_known_by_its_device_and_is_never_chosen() {
        let thesis = Port {
            name: "COM6".to_string(),
            usb: Some((0x303A, 0x1001)),
            serial: Some("AA:BB:CC:00:00:01".to_string()),
            what: "the USB of an ESP32 chip".to_string(),
            boards: vec!["esp32-s3-devkitc-1"],
        };
        let zero = Port {
            name: "COM8".to_string(),
            usb: Some(PICO_RUNNING),
            serial: Some("LIYAB".to_string()),
            what: "a Pico-family board".to_string(),
            boards: vec!["rp2040-zero"],
        };
        // The lock is on the device: its maker's numbers and its own number.
        assert_eq!(thesis.identity(), "303A:1001 AA:BB:CC:00:00:01");
        let locked = vec![thesis.identity()];
        assert!(thesis.locked_by(&locked) && !zero.locked_by(&locked));
        // Plugged into another socket tomorrow, it has another port and is locked still.
        let moved = Port {
            name: "COM11".to_string(),
            ..thesis.clone()
        };
        assert!(moved.locked_by(&locked));
        // Another chip of the same kind, with a number of its own, is not locked by it.
        let another = Port {
            serial: Some("AA:BB:CC:DD:EE:FF".to_string()),
            ..thesis.clone()
        };
        assert!(!another.locked_by(&locked));
        // A device with no number of its own is known by its kind and its port.
        let plain = Port {
            name: "COM4".to_string(),
            usb: Some((0x1A86, 0x7523)),
            serial: None,
            what: "a CH340 adapter".to_string(),
            boards: Vec::new(),
        };
        assert_eq!(plain.identity(), "1A86:7523 on COM4");
        // Alone, the locked board is not chosen: no port is. With another board beside
        // it, the other is chosen when it is the board that is wanted.
        assert_eq!(likely_for(&[thesis.clone()], &locked, "esp32-s3-devkitc-1"), None);
        let two = [thesis.clone(), zero.clone()];
        assert_eq!(likely_for(&two, &locked, "rp2040-zero"), Some(&zero));
        assert_eq!(likely_for(&two, &locked, "esp32-s3-devkitc-1"), None);
        // Without its lock it is taken for the board it can be. That is what the lock is
        // for.
        assert_eq!(likely_for(&two, &[], "esp32-s3-devkitc-1"), Some(&thesis));
        // And it is never asked for its loader, locked or not: it is no Pico.
        assert_eq!(how_to_ask(thesis.usb), Asked::NotSuchABoard);
    }

    #[test]
    fn a_piece_of_the_start_up_notes_is_taken_off_the_first_line() {
        // What a real ESP32-C3 handed over first, each time its port was opened.
        let note = "I (100) esp_image: segment 3: paddr=000148c0 vaddr=00000000 size";
        assert_eq!(note.len(), ESP_USB_HOLDS);
        let glued = format!("{note}Hello from the ESP32-C3. I have said this 1 times.");
        assert_eq!(
            split_boot_note(&glued),
            Some((note, "Hello from the ESP32-C3. I have said this 1 times."))
        );
        let glued = format!("{note}round 174: dark. Button held: false.");
        assert_eq!(split_boot_note(&glued).unwrap().1, "round 174: dark. Button held: false.");
        // The piece alone, with nothing after it, is a line as it is.
        assert_eq!(split_boot_note(note), None);
        // A line of the program is never cut, however long, unless it begins as a note of
        // the loader does.
        let long = "Hello from the ESP32-C3. I have said this 1 times. And once more for good measure.";
        assert!(long.len() > ESP_USB_HOLDS);
        assert_eq!(split_boot_note(long), None);
        assert_eq!(split_boot_note("I am a long line that begins with a capital I and says nothing of a chip at all"), None);
        assert_eq!(split_boot_note("t=24.4 h=60.2"), None);
    }

    #[test]
    fn the_port_follows_the_board_that_is_chosen() {
        // What was plugged in on 14 December 2026: an RP2040-Zero and an ESP32-C3.
        let zero = Port {
            name: "COM8".to_string(),
            usb: Some(PICO_RUNNING),
            serial: Some("LIYAB".to_string()),
            what: "a Pico-family board".to_string(),
            boards: vec!["rp2040-zero", "pico"],
        };
        let c3 = Port {
            name: "COM9".to_string(),
            usb: Some((0x303A, 0x1001)),
            serial: Some("AA:BB:CC:00:00:02".to_string()),
            what: "the USB of an ESP32 chip".to_string(),
            boards: vec!["esp32-c3-supermini", "esp32-s3-devkitc-1"],
        };
        let both = [zero.clone(), c3.clone()];
        assert_eq!(likely_for(&both, &[], "esp32-c3-supermini"), Some(&c3));
        assert_eq!(likely_for(&both, &[], "rp2040-zero"), Some(&zero));
        // While the Zero restarts after an upload its port is gone. The port of the other
        // board is not taken in its place: that sent the monitor to the wrong board.
        assert_eq!(likely_for(&[c3.clone()], &[], "rp2040-zero"), None);
        assert!(is_another_board(&c3, "rp2040-zero") && !is_another_board(&c3, "esp32-c3-supermini"));
        // Nor is a port taken for a board that nothing plugged in can be.
        assert_eq!(likely_for(&both, &[], "bluepill"), None);
        // A locked port is not taken, not even for the board it is.
        let locked = vec![c3.identity()];
        assert_eq!(likely_for(&both, &locked, "esp32-c3-supermini"), None);
        assert_eq!(likely_for(&[c3.clone()], &locked, "esp32-c3-supermini"), None);
        // Two boards that could both be the one that is chosen: neither is taken. One of
        // them may be a board that is busy with other work and was not locked.
        let thesis = Port {
            name: "COM6".to_string(),
            serial: Some("AA:BB:CC:00:00:01".to_string()),
            ..c3.clone()
        };
        assert_eq!(likely_for(&[thesis.clone(), c3.clone()], &[], "esp32-c3-supermini"), None);
        // With the busy one locked, the other is the only one, and is taken.
        assert_eq!(
            likely_for(&[thesis.clone(), c3.clone()], &[thesis.identity()], "esp32-c3-supermini"),
            Some(&c3)
        );
        // An adapter nobody knows the kind of may be any board: alone, it is taken.
        let adapter = Port {
            name: "COM4".to_string(),
            usb: Some((0x1234, 0x5678)),
            serial: None,
            what: String::new(),
            boards: Vec::new(),
        };
        assert!(!is_another_board(&adapter, "bluepill"));
        assert_eq!(likely_for(&[adapter.clone()], &[], "esp32-devkit-v1"), Some(&adapter));
        assert_eq!(likely_for(&[adapter.clone(), c3.clone()], &[], "esp32-c3-supermini"), Some(&c3));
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
        // The largest number a program can print is one to plot. A row of figures longer
        // than any number is not.
        assert_eq!(values(&format!("big={}", f64::MAX)), named(&[("big", f64::MAX)]));
        assert!(readings(&"9".repeat(400)).is_empty());
        assert!(readings(&format!("t=-{}", "9".repeat(400))).is_empty());
        // What an ESP32 says while it starts is not a reading either.
        assert!(
            readings("rst:0x15 (USB_UART_CHIP_RESET),boot:0xd (SPI_FAST_FLASH_BOOT)").is_empty()
        );
        assert!(readings("ESP-ROM:esp32c3-api1-20210207").is_empty());
    }

    #[test]
    fn a_port_that_is_not_a_running_pico_is_left_alone() {
        // Neither name is a port, so nothing is opened: the answer is that it was left alone.
        assert_eq!(ask_for_the_loader("NO-SUCH-PORT"), Ok(Asked::NotSuchABoard));
        assert_eq!(ask_for_the_loader(""), Ok(Asked::NotSuchABoard));
    }

    #[test]
    fn only_a_board_of_raspberry_pis_is_asked_for_its_loader() {
        assert_eq!(how_to_ask(Some((0x2E8A, 0x000A))), Asked::At1200Baud);
        assert_eq!(how_to_ask(Some((0x2E8A, 0x0005))), Asked::MicroPython);
        // The USB of an ESP32 chip, a CH340 and an Arduino are never opened by this.
        assert_eq!(how_to_ask(Some((0x303A, 0x1001))), Asked::NotSuchABoard);
        assert_eq!(how_to_ask(Some((0x1A86, 0x7523))), Asked::NotSuchABoard);
        assert_eq!(how_to_ask(Some((0x2341, 0x0043))), Asked::NotSuchABoard);
        // A board that is a drive already and a debug probe are not asked either.
        assert_eq!(how_to_ask(Some((0x2E8A, 0x0003))), Asked::NotSuchABoard);
        assert_eq!(how_to_ask(Some((0x2E8A, 0x000C))), Asked::NotSuchABoard);
        assert_eq!(how_to_ask(None), Asked::NotSuchABoard);
    }

    /// What stands for a port in a test. It gives what it was told to say, then has
    /// nothing more, and it tells when it is let go of.
    struct PretendPort {
        says: std::collections::VecDeque<Vec<u8>>,
        let_go: Arc<AtomicBool>,
        /// How long a read that has nothing to give takes to come back.
        comes_back_after: Duration,
        /// How long each piece takes to come: a board that writes a little at a time.
        each_after: Duration,
        /// How many pieces have been read so far.
        given: Arc<AtomicUsize>,
        /// How many times it has been asked for something, the time that is going on
        /// counted in.
        asked: Arc<AtomicUsize>,
    }

    impl std::io::Read for PretendPort {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            self.asked.fetch_add(1, Ordering::SeqCst);
            match self.says.pop_front() {
                Some(bytes) => {
                    if !self.each_after.is_zero() {
                        std::thread::sleep(self.each_after);
                    }
                    buffer[..bytes.len()].copy_from_slice(&bytes);
                    self.given.fetch_add(1, Ordering::SeqCst);
                    Ok(bytes.len())
                }
                None => {
                    // As a port that was opened with 40 ms to wait, unless the test
                    // wants one that is slow to come back.
                    std::thread::sleep(self.comes_back_after);
                    Err(std::io::ErrorKind::TimedOut.into())
                }
            }
        }
    }

    impl std::io::Write for PretendPort {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Drop for PretendPort {
        fn drop(&mut self) {
            self.let_go.store(true, Ordering::SeqCst);
        }
    }

    fn pretend(says: &[&[u8]]) -> (PretendPort, Arc<AtomicBool>) {
        let let_go = Arc::new(AtomicBool::new(false));
        let port = PretendPort {
            says: says.iter().map(|bytes| bytes.to_vec()).collect(),
            let_go: Arc::clone(&let_go),
            comes_back_after: Duration::from_millis(40),
            each_after: Duration::ZERO,
            given: Arc::new(AtomicUsize::new(0)),
            asked: Arc::new(AtomicUsize::new(0)),
        };
        (port, let_go)
    }

    /// Waits until a monitor is in the middle of reading its port. A thread that was
    /// started is not a thread that runs: on a computer with every core busy, 60 ms
    /// were not always enough for it to get there (21 December 2026).
    fn until_it_reads(asked: &AtomicUsize) {
        let started = Instant::now();
        while asked.load(Ordering::SeqCst) == 0 && started.elapsed() < Duration::from_secs(120) {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(asked.load(Ordering::SeqCst) > 0, "the monitor never read its port");
    }

    /// A port whose read takes this long to come back: a reader that does not get its
    /// turn, as on a computer with every core busy.
    fn pretend_slow(comes_back_after: Duration) -> (PretendPort, Arc<AtomicBool>) {
        let (mut port, let_go) = pretend(&[]);
        port.comes_back_after = comes_back_after;
        (port, let_go)
    }

    #[test]
    fn before_an_upload_a_monitor_is_waited_for_until_the_port_is_free() {
        // The read comes back after 900 ms: later than plain closing waits.
        let (port, let_go) = pretend_slow(Duration::from_millis(900));
        let asked = Arc::clone(&port.asked);
        let monitor = Monitor::listening_to("COM0", 115_200, port, false);
        until_it_reads(&asked);
        assert!(monitor.close(Duration::from_secs(20)), "the port was not free when closing said so");
        assert!(let_go.load(Ordering::SeqCst), "closing said the port is free, and it is held");
        // And it does not say free of a port that is still held.
        let (port, let_go) = pretend_slow(Duration::from_secs(4));
        let asked = Arc::clone(&port.asked);
        let monitor = Monitor::listening_to("COM0", 115_200, port, false);
        until_it_reads(&asked);
        let free = monitor.close(Duration::from_millis(20));
        assert!(!free || let_go.load(Ordering::SeqCst), "closing said free of a port that is held");
        assert!(!free, "a read that takes four seconds was over in a fiftieth of one");
    }

    #[test]
    fn a_monitor_that_is_closed_has_let_go_of_its_port() {
        // An upload starts on the line after the monitor is closed. The port has to be
        // free by then, every time, and not only when the read that was going on
        // happens to be over.
        let mut given_up = 0;
        for round in 0..12 {
            let (port, let_go) = pretend(&[]);
            let monitor = Monitor::listening_to("COM0", 115_200, port, false);
            // It is in the middle of a read now, at a different place each round.
            std::thread::sleep(Duration::from_millis(3 * round));
            assert!(!let_go.load(Ordering::SeqCst));
            let began = Instant::now();
            drop(monitor);
            if !let_go.load(Ordering::SeqCst) {
                // On a computer whose cores are all busy the thread that reads may not get
                // its turn within the 600 ms that plain closing waits. Then it has to have
                // waited all of them, and an upload uses `close`, which waits longer.
                assert!(
                    began.elapsed() >= Duration::from_millis(600),
                    "the port was still held when the monitor was gone, in round {round}"
                );
                given_up += 1;
            }
        }
        assert!(given_up <= 3, "{given_up} of 12 times the port was still held after 600 ms");
    }

    #[test]
    fn the_monitor_gives_whole_lines_and_what_has_no_end_after_a_moment() {
        let (port, _) = pretend(&[b"round 1: red\r\nround 2", b": green\r\nready> "]);
        let monitor = Monitor::listening_to("COM0", 115_200, port, false);
        let mut lines = Vec::new();
        let started = Instant::now();
        while lines.len() < 3 && started.elapsed() < Duration::from_secs(3) {
            lines.extend(monitor.poll());
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(lines, ["round 1: red", "round 2: green", "ready> "]);
        assert!(!monitor.has_ended());
    }

    /// What a monitor gives until it is enough, or the time is up.
    fn all_until(monitor: &Monitor, at_most: Duration, enough: impl Fn(&[String]) -> bool) -> Vec<String> {
        let mut lines = Vec::new();
        let started = Instant::now();
        while !enough(&lines) && started.elapsed() < at_most {
            lines.extend(monitor.poll());
            std::thread::sleep(Duration::from_millis(5));
        }
        lines
    }

    #[test]
    fn what_never_ends_its_line_is_shown_while_it_comes() {
        // `print!(".")` every 25 ms, sixty times: a second and a half with no line end
        // and never a quarter of a second of quiet. It was held back until the quiet
        // came, and for a program that goes on, that is never.
        let dots: Vec<&[u8]> = vec![b"."; 60];
        let (mut port, _) = pretend(&dots);
        port.each_after = Duration::from_millis(25);
        let monitor = Monitor::listening_to("COM0", 115_200, port, false);
        let lines = all_until(&monitor, Duration::from_secs(30), |lines| {
            lines.iter().map(String::len).sum::<usize>() >= 60
        });
        assert_eq!(lines.concat(), ".".repeat(60));
        assert!(lines[0].len() < 60, "nothing was shown before the last dot had come");
    }

    #[test]
    fn a_flood_with_no_line_end_comes_in_pieces_and_no_letter_is_cut() {
        // A program that writes as fast as it can and never ends a line. Every 1,024
        // bytes of it end in an `ñ`, which is two bytes, and it is read 1,023 bytes at a
        // time: some reads end between the two.
        let whole = format!("{}ñ", "x".repeat(1022)).repeat(64);
        let reads: Vec<&[u8]> = whole.as_bytes().chunks(1023).collect();
        let (port, _) = pretend(&reads);
        let monitor = Monitor::listening_to("COM0", 115_200, port, false);
        let lines = all_until(&monitor, Duration::from_secs(30), |lines| {
            lines.iter().map(String::len).sum::<usize>() >= whole.len()
        });
        assert!(lines.concat() == whole, "what came is not what was written");
        // No piece is longer than what is held back at most, and one read more.
        let longest = lines.iter().map(String::len).max().unwrap_or(0);
        assert!(
            longest <= 4096 + 1024,
            "a piece of {longest} bytes was held back for an end that never came"
        );
    }

    #[test]
    fn a_port_is_left_unread_while_nobody_takes_its_lines() {
        // A board that writes without a pause, and a window that is not being drawn:
        // everything it wrote used to be kept for as long as that lasted.
        // Three megabytes of lines, a kilobyte each. One may wait.
        let line = format!("{}\n", "y".repeat(1023));
        let count = 3 * 1024;
        let reads: Vec<&[u8]> = vec![line.as_bytes(); count];
        let (port, _) = pretend(&reads);
        let given = Arc::clone(&port.given);
        let monitor = Monitor::listening_to("COM0", 115_200, port, false);
        std::thread::sleep(Duration::from_millis(600));
        let read = given.load(Ordering::SeqCst) * 1024;
        assert!(
            read <= 1024 * 1024 + 2 * 1024,
            "{read} bytes were read while nobody took a line"
        );
        // Once the lines are taken the rest is read, and nothing of it is lost.
        let lines = all_until(&monitor, Duration::from_secs(60), |lines| lines.len() >= count);
        assert_eq!(lines.len(), count);
        assert!(lines.iter().all(|line| line.len() == 1023));
    }

    #[test]
    fn the_signs_that_color_a_line_in_a_terminal_are_not_shown() {
        // What a program made with the tools of the chip's maker writes, as it comes.
        let colored = "\u{1b}[0;32mI (294) cpu_start: Starting scheduler on PRO CPU.\u{1b}[0m";
        assert_eq!(without_colors(colored), "I (294) cpu_start: Starting scheduler on PRO CPU.");
        // Without them it is known for what the chip says of itself.
        assert!(is_start_up_note(&without_colors(colored)));
        assert_eq!(without_colors("\u{1b}[1;31mE (12) x: no\u{1b}[0m and on"), "E (12) x: no and on");
        // A line with none of them is handed back as it is, and so is a bracket.
        assert!(matches!(without_colors("t=24.5 [C]"), std::borrow::Cow::Borrowed("t=24.5 [C]")));
        // One that is cut off, or stands alone, takes nothing with it but itself.
        assert_eq!(without_colors("ready\u{1b}"), "ready");
        assert_eq!(without_colors("a\u{1b}b"), "ab");
        assert_eq!(without_colors("half \u{1b}[0;3"), "half ");
        // And the monitor hands the line over without them.
        let (port, _) = pretend(&[b"\x1b[0;32mI (1) boot: up\x1b[0m\r\nplain\r\n"]);
        let monitor = Monitor::listening_to("COM0", 115_200, port, false);
        let lines = all_until(&monitor, Duration::from_secs(20), |lines| lines.len() >= 2);
        assert_eq!(lines, ["I (1) boot: up", "plain"]);
    }

    #[test]
    fn a_letter_that_is_half_here_is_known() {
        assert_eq!(whole_letters(b""), 0);
        assert_eq!(whole_letters(b"abc"), 3);
        assert_eq!(whole_letters("añ".as_bytes()), 3);
        assert_eq!(whole_letters(&"añ".as_bytes()[..2]), 1, "the first byte of two");
        assert_eq!(whole_letters(&"a€".as_bytes()[..3]), 1, "two bytes of three");
        assert_eq!(whole_letters(&"a🙂".as_bytes()[..4]), 1, "three bytes of four");
        assert_eq!(whole_letters("a🙂".as_bytes()), 5);
        // Bytes that are no text at all are not waited with: they are given as they are.
        assert_eq!(whole_letters(&[0x80, 0x80, 0x80, 0x80]), 4);
        assert_eq!(whole_letters(&[0xff, 0xfe]), 2);
    }

    #[test]
    fn the_first_line_of_an_esp_comes_without_the_start_up_note() {
        let note = "I (100) esp_image: segment 3: paddr=000148c0 vaddr=00000000 size";
        assert_eq!(note.len(), ESP_USB_HOLDS);
        let first = format!("{note}Hello from the ESP32-C3. I have said this 7 times.\r\n");
        let again = format!("{note}and this is a line of the program\r\n");
        // On the own USB of an ESP32 the note is taken off the first line, and only there.
        let (port, _) = pretend(&[first.as_bytes(), again.as_bytes()]);
        let monitor = Monitor::listening_to("COM0", 115_200, port, true);
        let mut lines = Vec::new();
        let started = Instant::now();
        while lines.len() < 3 && started.elapsed() < Duration::from_secs(3) {
            lines.extend(monitor.poll());
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            lines,
            [
                format!("(the chip, while starting) {note}"),
                "Hello from the ESP32-C3. I have said this 7 times.".to_string(),
                format!("{note}and this is a line of the program"),
            ]
        );
        // The note has numbers in it, and none of them is a reading of the program.
        assert!(readings(&lines[0]).is_empty());
        // On any other port a line is left as the board sent it.
        let (port, _) = pretend(&[first.as_bytes()]);
        let monitor = Monitor::listening_to("COM0", 115_200, port, false);
        let mut lines = Vec::new();
        let started = Instant::now();
        while lines.is_empty() && started.elapsed() < Duration::from_secs(3) {
            lines.extend(monitor.poll());
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(lines, [first.trim_end().to_string()]);
    }

    #[test]
    fn what_a_chip_says_while_it_starts_is_told_from_what_the_program_says() {
        // What a real ESP32-C3 writes when it is restarted, in the order it writes it.
        let of_the_chip = [
            "ESP-ROM:esp32c3-api1-20210207",
            "Build:Feb  7 2021",
            "rst:0x15 (USB_UART_CHIP_RESET),boot:0xd (SPI_FAST_FLASH_BOOT)",
            "Saved PC:0x40380834",
            "SPIWP:0xee",
            "mode:DIO, clock div:1",
            "load:0x3fcd5820,len:0x1738",
            "entry 0x403cc71a",
            "I (24) boot: ESP-IDF v5.1-beta1-378-gea5e0ff298-dirt 2nd stage bootloader",
            "I (28) boot.esp32c3: SPI Speed      : 40MHz",
            "I (100) esp_image: segment 3: paddr=000148c0 vaddr=00000000 size=0ffffh ( 65535) map",
            "I (132) boot: Loaded app from partition at offset 0x10000",
            "I (132) boot: Disabling RNG early entropy source...",
            "W (140) boot: something to be careful about",
            "(the chip, while starting) I (100) esp_image: segment 3: paddr=000148c0 vaddr=00000000 size",
        ];
        for line in of_the_chip {
            assert!(is_start_up_note(line), "{line}");
            assert!(readings(line).is_empty(), "{line}");
        }
        // What a program says stays the program's, also where it looks a little alike.
        let of_the_program = [
            "round 1 on the ESP32-C3 Super Mini: red",
            "Hello from the ESP32-C3. I have said this 7 times.",
            "mode: 3",
            "Build: done",
            "load: 42",
            "I (think) so: yes",
            "I am here",
            "t=24.5 h=61",
            "E: 12",
            "",
        ];
        for line in of_the_program {
            assert!(!is_start_up_note(line), "{line}");
        }
        assert_eq!(readings("t=24.5 h=61").len(), 2);
        assert_eq!(readings("mode: 3").len(), 1);
    }

    #[test]
    fn listing_ports_does_not_fail_on_any_computer() {
        for port in list() {
            assert!(!port.name.is_empty());
        }
    }
}
