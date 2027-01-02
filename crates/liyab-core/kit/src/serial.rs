//! A serial port for a part that talks over two wires: a GPS, a Bluetooth module, a modem.
//!
//! A part talks when it wants to, not when it is asked. So what arrives is taken in by an
//! interrupt of the chip and kept here, until the sketch asks for it.

use core::cell::RefCell;
use core::fmt;

use critical_section::Mutex;

use crate::{microsec, sys, Line, Pin};

/// How many bytes are kept until the sketch asks: half a second of talk at 9600 baud.
const ROOM: usize = 512;

/// What has arrived and was not asked for yet, the oldest first.
struct Arrived {
    bytes: [u8; ROOM],
    first: usize,
    count: usize,
}

impl Arrived {
    const fn nothing() -> Arrived {
        Arrived { bytes: [0; ROOM], first: 0, count: 0 }
    }

    /// Keeps one more. Where there is no room, the oldest is let go: the newest is what a
    /// sketch wants to know.
    fn put(&mut self, byte: u8) {
        if self.count == ROOM {
            self.first = (self.first + 1) % ROOM;
            self.count -= 1;
        }
        self.bytes[(self.first + self.count) % ROOM] = byte;
        self.count += 1;
    }

    fn take(&mut self) -> Option<u8> {
        if self.count == 0 {
            return None;
        }
        let byte = self.bytes[self.first];
        self.first = (self.first + 1) % ROOM;
        self.count -= 1;
        Some(byte)
    }
}

static ARRIVED: [Mutex<RefCell<Arrived>>; sys::SERIAL_PORTS] =
    [const { Mutex::new(RefCell::new(Arrived::nothing())) }; sys::SERIAL_PORTS];

/// One byte came in at a port of the chip. The interrupts call this.
pub(crate) fn came(port: usize, byte: u8) {
    critical_section::with(|cs| ARRIVED[port].borrow(cs).borrow_mut().put(byte));
}

/// A serial port on two pins, for a part that talks that way: a GPS, a Bluetooth module, a
/// modem, a sensor of dust. It is not the serial monitor, which `println!` writes to.
///
/// The wires cross: TX of the part goes to the RX pin here, and RX of the part to the TX
/// pin here. A part that runs on 5 V needs two resistors on the wire it sends on.
pub struct Serial {
    raw: sys::RawSerial,
    port: usize,
    so_far: Line,
}

impl Serial {
    /// The port, on the pin that listens and the pin that sends. Both sides must use the
    /// same baud rate: 9600 for most modules.
    #[track_caller]
    pub(crate) fn on(rx: Pin, tx: Pin, baud: u32) -> Serial {
        let (listens, sends) = (rx.number(), tx.number());
        // The two pins are handed on to the part of the chip that is the port.
        core::mem::forget(rx);
        core::mem::forget(tx);
        match sys::RawSerial::take(listens, sends, baud) {
            Ok((raw, port)) => Serial { raw, port, so_far: Line::empty() },
            Err(why) => panic!("Pins {} and {} cannot be a serial port: {}.", listens, sends, why),
        }
    }

    /// A port of the tests: nothing is on its wires but what a test says came in.
    #[cfg(test)]
    pub(crate) fn of_the_tests(port: usize) -> Serial {
        Serial { raw: sys::RawSerial::of_the_tests(port), port, so_far: Line::empty() }
    }

    /// One byte the part sent, if one is waiting.
    pub fn read(&mut self) -> Option<u8> {
        critical_section::with(|cs| ARRIVED[self.port].borrow(cs).borrow_mut().take())
    }

    /// How many bytes are waiting to be read.
    pub fn waiting(&self) -> usize {
        critical_section::with(|cs| ARRIVED[self.port].borrow(cs).borrow().count)
    }

    /// A line the part sent, once it is whole. Ask every time round the loop: it gives each
    /// line once, and nothing while no whole line has come.
    pub fn heard(&mut self) -> Option<Line> {
        while let Some(letter) = self.read() {
            if let Some(line) = self.so_far.typed(letter) {
                return Some(line);
            }
        }
        None
    }

    /// Fills a row of bytes with what the part sends, for a part that talks in numbers and
    /// not in words. False if so many milliseconds went by and it is not full.
    pub fn fill(&mut self, bytes: &mut [u8], at_most_ms: u32) -> bool {
        let until = microsec() + u64::from(at_most_ms) * 1000;
        for place in bytes {
            *place = loop {
                if let Some(byte) = self.read() {
                    break byte;
                }
                if microsec() >= until {
                    return false;
                }
            };
        }
        true
    }

    /// Forgets what the part sent so far.
    pub fn clear(&mut self) {
        while self.read().is_some() {}
        self.so_far = Line::empty();
    }

    /// Sends bytes as they are.
    pub fn write(&mut self, bytes: &[u8]) {
        self.raw.send(bytes);
    }

    /// Sends a text, a number or a reading as text, with no line end after it.
    pub fn print(&mut self, what: impl fmt::Display) {
        let _ = fmt::write(self, format_args!("{}", what));
    }

    /// Sends a line: what it is given as text, and the two letters that end a line.
    pub fn println(&mut self, what: impl fmt::Display) {
        let _ = fmt::write(self, format_args!("{}\r\n", what));
    }

    /// What `write!(module, "count {}", count)` comes to. It is here as well as with the
    /// trait, so that a sketch needs no line at the top for it.
    #[doc(hidden)]
    pub fn write_fmt(&mut self, text: fmt::Arguments) {
        let _ = fmt::write(self, text);
    }

    /// Sends a line and gives the line that answers it, or nothing if none came within so
    /// many milliseconds. A module that says every command back first is not taken at that.
    pub fn ask(&mut self, line: &str, at_most_ms: u32) -> Option<Line> {
        self.clear();
        self.println(line);
        let until = microsec() + u64::from(at_most_ms) * 1000;
        while microsec() < until {
            if let Some(answer) = self.heard() {
                if answer.text() != line.trim() {
                    return Some(answer);
                }
            }
        }
        None
    }
}

impl fmt::Write for Serial {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.raw.send(text.as_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::string::String;

    use super::*;

    fn comes_in(port: usize, text: &str) {
        for byte in text.bytes() {
            came(port, byte);
        }
    }

    #[test]
    fn what_a_part_says_is_kept_until_it_is_asked_for() {
        let mut gps = Serial::of_the_tests(0);
        gps.clear();
        assert_eq!((gps.read(), gps.waiting()), (None, 0));
        // Two lines and the beginning of a third came while the sketch did something else.
        comes_in(0, "$GPRMC,A\r\n$GPGGA,B\r\n$GP");
        assert_eq!(gps.waiting(), 23);
        assert!(gps.heard().is_some_and(|line| line.text() == "$GPRMC,A"));
        assert!(gps.heard().is_some_and(|line| line.text() == "$GPGGA,B"));
        assert!(gps.heard().is_none(), "half a line was given as a line");
        comes_in(0, "GSV,C\r\n");
        assert!(gps.heard().is_some_and(|line| line.text() == "$GPGSV,C"));

        // The longest sentence of a GPS has 82 letters, and it is whole.
        let long = std::format!("$GPGGA,{}*4B", "1".repeat(72));
        comes_in(0, &long);
        comes_in(0, "\r\n");
        assert!(gps.heard().is_some_and(|line| line.text() == long));

        // More than there is room for: the newest is kept.
        for number in 0..700_usize {
            came(0, (number % 251) as u8);
        }
        assert_eq!(gps.waiting(), 512);
        assert_eq!(gps.read(), Some((188 % 251) as u8));
        gps.clear();
        assert_eq!(gps.waiting(), 0);
    }

    #[test]
    fn a_part_is_told_things_and_answers() {
        let mut modem = Serial::of_the_tests(1);
        modem.clear();
        modem.print("AT");
        modem.write(&[13, 10]);
        write!(modem, "AT+CMGF={}", 1);
        modem.println(7);
        assert_eq!(sys::sent(1), b"AT\r\nAT+CMGF=17\r\n");

        // Numbers, so many at once, and what comes too late is not waited for.
        comes_in(1, "\u{1}\u{2}\u{3}");
        let mut frame = [0u8; 3];
        // It goes on as soon as they are there. The long time is for a computer that is busy with something else.
        assert!(modem.fill(&mut frame, 5000));
        assert_eq!(frame, [1, 2, 3]);
        assert!(!modem.fill(&mut frame, 5));

        // The first line that is not the command itself is the answer.
        sys::answers(1, "AT\r\r\nOK\r\n");
        let answer = modem.ask("AT", 5000).map(|line| String::from(line.text()));
        assert_eq!(answer.as_deref(), Some("OK"));
        assert!(modem.ask("AT", 5).is_none(), "nobody answered, and an answer was given");
    }
}
