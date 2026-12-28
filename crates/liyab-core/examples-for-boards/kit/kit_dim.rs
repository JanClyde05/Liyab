//! A light that breathes, with the Liyab kit: PWM.
//!
//! Wiring: the long leg of an LED on {{PIN_A}}, the short leg through a resistor
//! of 220 ohm to GND. The chip switches the pin on and off a thousand times a
//! second by itself. The longer it is on each time, the brighter the LED
//! looks.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut lamp = board.pwm(PIN_A);
    loop {
        println!("brighter");
        for percent in 0..=100 {
            lamp.percent(percent);
            wait_ms(15);
        }
        println!("darker");
        for percent in (0..=100).rev() {
            lamp.percent(percent);
            wait_ms(15);
        }
    }
}
