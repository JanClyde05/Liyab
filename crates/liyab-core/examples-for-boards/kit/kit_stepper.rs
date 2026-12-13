//! A stepper motor (28BYJ-48 on its ULN2003 board) with the Liyab kit.
//!
//! Wiring: IN1 on {{PIN_A}}, IN2 on {{PIN_B}}, IN3 on {{PIN_C}}, IN4 on {{PIN_D}}. The
//! driver board gets 5V and GND of its own: the motor is not powered from a pin.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut motor = Stepper::new([board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C), board.pin(PIN_D)]);
    println!("{} steps turn the shaft once round", Stepper::STEPS_PER_TURN);
    loop {
        motor.turn(90);
        wait_ms(500);
        motor.turn(-90);
        // With the coils off the motor stays cool while it waits.
        motor.release();
        wait_ms(1500);
    }
}
