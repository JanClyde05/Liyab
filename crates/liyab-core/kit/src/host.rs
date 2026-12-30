//! The kit on a computer, for its own tests: pins that go nowhere, and a clock that runs.

extern crate std;

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;
use std::vec::Vec;

static START: OnceLock<Instant> = OnceLock::new();
/// What was typed and has not been asked for yet.
static TYPED: Mutex<VecDeque<u8>> = Mutex::new(VecDeque::new());

pub fn start() -> Option<Pixel> {
    None
}

pub fn microsec() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_micros() as u64
}

pub fn wait_us(microseconds: u32) {
    let until = microsec() + u64::from(microseconds);
    while microsec() < until {
        std::hint::spin_loop();
    }
}

pub fn print(what: core::fmt::Arguments) {
    std::print!("{what}");
}

/// One letter of what was typed, if there is one.
pub fn typed() -> Option<u8> {
    TYPED.lock().unwrap().pop_front()
}

/// For the tests: as if this had been typed in the serial monitor and sent.
#[cfg(test)]
pub fn type_in(text: &str) {
    TYPED.lock().unwrap().extend(text.bytes());
}

/// On a computer there is no board that could start again.
pub fn restart() -> ! {
    panic!("the board starts again")
}

/// Nor one that could sleep.
pub fn deep_sleep(seconds: u32) -> ! {
    panic!("the board sleeps for {seconds} seconds and starts again")
}

pub fn board_button() -> bool {
    false
}

pub struct Pixel(());

impl Pixel {
    pub fn show(&mut self, _red: u8, _green: u8, _blue: u8) {}
}

/// A pin with nothing on it: it reads what it was last set to.
pub struct RawPin {
    level: bool,
}

impl RawPin {
    pub fn take(_number: u8) -> RawPin {
        RawPin { level: true }
    }

    pub fn output(&mut self, high: bool) {
        self.level = high;
    }

    pub fn input(&mut self, _pull: i8) {}

    pub fn open_drain(&mut self) {}

    pub fn set(&mut self, high: bool) {
        self.level = high;
    }

    pub fn get(&self) -> bool {
        self.level
    }
}

pub struct RawAnalog(());

impl RawAnalog {
    pub fn take(_number: u8) -> Option<RawAnalog> {
        Some(RawAnalog(()))
    }

    pub fn millivolts(&mut self) -> u32 {
        1650
    }
}

pub const ANALOG_FULL_MV: u32 = 3300;

/// How slow and how fast a pin can beat here: as on an ESP32.
pub const PWM_SLOWEST: u32 = 10;
pub const PWM_FASTEST: u32 = 40_000;

/// A pin that beats, for the tests: it keeps what it was told.
pub struct RawPwm {
    /// Which pin it is. Only a test asks.
    #[cfg_attr(not(test), allow(dead_code))]
    pub number: u8,
    pub hertz: u32,
    /// How long it is on, in parts of a million of each beat.
    pub on: u32,
}

impl RawPwm {
    pub fn take(number: u8, hertz: u32) -> Result<RawPwm, &'static str> {
        Ok(RawPwm { number, hertz, on: 0 })
    }

    pub fn hertz(&self) -> u32 {
        self.hertz
    }

    pub fn beats(&mut self, hertz: u32) {
        self.hertz = hertz;
    }

    pub fn on_for(&mut self, part: u32, of: u32) {
        self.on = (u64::from(part) * 1_000_000 / u64::from(of)) as u32;
    }
}

/// For the tests: what each strip was sent last, by the number of its pin.
static WIRES: Mutex<Vec<(u8, Vec<[u8; 3]>)>> = Mutex::new(Vec::new());

/// A strip of lights that nobody sees.
pub struct RawStrip {
    number: u8,
}

impl RawStrip {
    pub fn take(number: u8) -> Result<RawStrip, &'static str> {
        Ok(RawStrip { number })
    }

    pub fn send(&mut self, lights: impl Iterator<Item = [u8; 3]>) {
        let sent: Vec<[u8; 3]> = lights.collect();
        let mut wires = WIRES.lock().unwrap();
        wires.retain(|(number, _)| *number != self.number);
        wires.push((self.number, sent));
    }
}

/// For the tests: what the strip on a pin was sent last.
#[cfg(test)]
pub fn on_the_wire(number: u8) -> Vec<[u8; 3]> {
    let wires = WIRES.lock().unwrap();
    wires.iter().find(|(pin, _)| *pin == number).map(|(_, sent)| sent.clone()).unwrap_or_default()
}

/// One for each test that wants one.
pub const SERIAL_PORTS: usize = 4;

/// What was sent at each port and has not been looked at yet.
static SENT: [Mutex<Vec<u8>>; SERIAL_PORTS] = [const { Mutex::new(Vec::new()) }; SERIAL_PORTS];
/// What the part at each port says to the next line it is sent.
static ANSWERS: [Mutex<Vec<u8>>; SERIAL_PORTS] = [const { Mutex::new(Vec::new()) }; SERIAL_PORTS];

/// A serial port with nothing on its wires but what a test puts there.
pub struct RawSerial {
    port: usize,
}

impl RawSerial {
    pub fn take(_rx: u8, _tx: u8, _baud: u32) -> Result<(RawSerial, usize), &'static str> {
        Ok((RawSerial { port: 3 }, 3))
    }

    #[cfg(test)]
    pub fn of_the_tests(port: usize) -> RawSerial {
        RawSerial { port }
    }

    pub fn send(&mut self, bytes: &[u8]) {
        SENT[self.port].lock().unwrap().extend_from_slice(bytes);
        if bytes.ends_with(b"\n") {
            for byte in ANSWERS[self.port].lock().unwrap().drain(..) {
                crate::serial::came(self.port, byte);
            }
        }
    }
}

/// For the tests: what was sent at a port since this was last asked.
#[cfg(test)]
pub fn sent(port: usize) -> Vec<u8> {
    std::mem::take(&mut *SENT[port].lock().unwrap())
}

/// For the tests: what the part at a port will say to the next line it is sent.
#[cfg(test)]
pub fn answers(port: usize, text: &str) {
    ANSWERS[port].lock().unwrap().extend(text.bytes());
}
