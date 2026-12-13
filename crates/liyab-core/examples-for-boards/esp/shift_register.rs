//! More outputs with a shift register (74HC595): three pins become eight.
//!
//! Wiring: SER (pin 14) on {{PIN_A}}, SRCLK (pin 11) on {{PIN_B}}, RCLK (pin 12) on {{PIN_C}},
//! VCC (16) and SRCLR (10) on 3V3, GND (8) and OE (13) on GND. Eight LEDs, each with a
//! 220 ohm resistor, on QA to QH (pins 15 and 1 to 7).

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};

esp_bootloader_esp_idf::esp_app_desc!();

struct ShiftRegister<'d> {
    data: Output<'d>,
    clock: Output<'d>,
    latch: Output<'d>,
}

impl ShiftRegister<'_> {
    /// Eight bits go in one after another. Only at the latch do the outputs change, all
    /// at once.
    fn show(&mut self, bits: u8) {
        for n in (0..8).rev() {
            self.data.set_level((bits >> n & 1 == 1).into());
            self.clock.set_high();
            self.clock.set_low();
        }
        self.latch.set_high();
        self.latch.set_low();
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let low = OutputConfig::default();
    let mut outputs = ShiftRegister {
        data: Output::new(peripherals.{{PIN_A}}, Level::Low, low),
        clock: Output::new(peripherals.{{PIN_B}}, Level::Low, low),
        latch: Output::new(peripherals.{{PIN_C}}, Level::Low, low),
    };

    loop {
        // One light runs up the row and back down.
        for n in (0..8).chain((1..7).rev()) {
            outputs.show(1 << n);
            delay.delay_millis(80);
        }
    }
}
