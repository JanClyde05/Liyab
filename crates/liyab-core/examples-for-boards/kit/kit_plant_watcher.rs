//! A plant that asks for water: a soil probe and a buzzer, with the Liyab kit.
//!
//! Wiring: the probe as in "Soil moisture", AOUT on {{ANALOG}}. The + leg of a passive
//! buzzer on {{PIN_A}}, the other on GND.

#![no_std]
#![no_main]

use liyab::prelude::*;

/// What the probe reads in dry air and in water, in millivolts. Yours will differ.
const DRY: i32 = 2400;
const WET: i32 = 1000;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut probe = board.analog(ANALOG);
    let mut buzzer = Buzzer::new(board.pin(PIN_A));
    loop {
        let percent = scale(probe.millivolts() as i32, (DRY, WET), (0, 100));
        println!("{} % wet", percent);
        if percent < 25 {
            // Two short beeps, and the light, until somebody waters it.
            board.led.on();
            buzzer.tone(notes::A5, 80);
            wait_ms(80);
            buzzer.tone(notes::A5, 80);
        } else {
            board.led.off();
        }
        wait_ms(5000);
    }
}
