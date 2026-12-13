//! A hobby servo (SG90) with the Liyab kit.
//!
//! Wiring: the brown wire on GND, the red wire on 5V, the orange wire on {{PIN_A}}. A servo
//! takes more current than a pin gives: it is powered from 5V, never from a pin.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut servo = Servo::new(board.pin(PIN_A));
    loop {
        for angle in [0, 45, 90, 135, 180, 90] {
            println!("to {} degrees", angle);
            // The servo is told its angle fifty times a second for as long as this lasts.
            servo.turn_to(angle, 700);
        }
    }
}
