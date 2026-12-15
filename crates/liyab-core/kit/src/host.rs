//! The kit on a computer, for its own tests: pins that go nowhere, and a clock that runs.

extern crate std;

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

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
