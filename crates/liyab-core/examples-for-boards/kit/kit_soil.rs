//! Soil moisture with the Liyab kit, and any other sensor that answers with a voltage.
//!
//! Wiring: VCC of the probe on 3V3, GND on GND, AOUT on {{ANALOG}}. A capacitive probe gives
//! a high voltage in dry soil and a low one in water. Read your own two numbers off the
//! serial monitor, in air and in a glass of water, and write them below.

#![no_std]
#![no_main]

use liyab::prelude::*;

/// What the probe reads in dry air and in water, in millivolts.
const DRY: i32 = 2400;
const WET: i32 = 1000;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut probe = board.analog(ANALOG);
    loop {
        let millivolts = probe.millivolts() as i32;
        let percent = scale(millivolts, (DRY, WET), (0, 100));
        println!("{} mV, {} % wet", millivolts, percent);
        board.led.set(percent < 30);
        wait_ms(1000);
    }
}
