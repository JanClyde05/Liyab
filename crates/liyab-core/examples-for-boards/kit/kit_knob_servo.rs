//! A knob that turns a servo, with the Liyab kit.
//!
//! Wiring: the middle leg of a potentiometer on {{ANALOG}}, the outer legs on 3V3 and GND.
//! The servo with brown on GND, red on 5V, orange on {{PIN_A}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut knob = board.analog(ANALOG);
    let mut servo = Servo::new(board.pin(PIN_A));
    loop {
        // A share of full scale, from 0 to 1000, becomes an angle from 0 to 180.
        let angle = scale(knob.per_thousand() as i32, (0, 1000), (0, 180));
        servo.turn_to(angle as u32, 40);
    }
}
