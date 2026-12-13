//! An LED and a button of your own, with the Liyab kit.
//!
//! Wiring: an LED from {{PIN_A}}, through a resistor of 220 to 1000 ohm, to GND (the long
//! leg towards the pin). A push button between {{PIN_B}} and GND. The button needs no
//! resistor: the pin is held high from inside the chip.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut lamp = Light::at(board.pin(PIN_A));
    let mut button = Button::at(board.pin(PIN_B));
    loop {
        if button.was_pressed() {
            lamp.toggle();
            println!("the lamp is {}", if lamp.is_on() { "on" } else { "off" });
        }
        wait_ms(5);
    }
}
