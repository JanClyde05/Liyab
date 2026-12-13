//! A traffic light with the Liyab kit.
//!
//! Wiring: three LEDs, each through a resistor of 220 to 1000 ohm to GND. Red on {{PIN_A}},
//! yellow on {{PIN_B}}, green on {{PIN_C}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut red = Light::at(board.pin(PIN_A));
    let mut yellow = Light::at(board.pin(PIN_B));
    let mut green = Light::at(board.pin(PIN_C));
    loop {
        red.on();
        wait_ms(3000);
        yellow.on();
        wait_ms(1000);
        red.off();
        yellow.off();
        green.on();
        wait_ms(3000);
        green.off();
        yellow.on();
        wait_ms(1000);
        yellow.off();
    }
}
