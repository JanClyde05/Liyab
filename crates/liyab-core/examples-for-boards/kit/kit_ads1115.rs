//! Four more analog pins with an ADS1115 and the Liyab kit.
//!
//! Wiring: VDD on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}, ADDR on GND. What is to
//! be measured goes on A0 to A3, and must stay between GND and 3.3 V.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut converter = Ads1115::new(&bus);
    loop {
        for input in 0..4 {
            match converter.millivolts(input) {
                Some(millivolts) => print!("A{}: {} mV   ", input, millivolts),
                None => print!("A{}: no answer   ", input),
            }
        }
        println!();
        wait_ms(1000);
    }
}
