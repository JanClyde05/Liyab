//! The kit on a computer, for its own tests: pins that go nowhere, and a clock that runs.

extern crate std;

use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

pub fn start() -> Option<Pixel> {
    None
}

pub fn micros() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_micros() as u64
}

pub fn wait_us(microseconds: u32) {
    let until = micros() + u64::from(microseconds);
    while micros() < until {
        std::hint::spin_loop();
    }
}

pub fn print(what: core::fmt::Arguments) {
    std::print!("{what}");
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
