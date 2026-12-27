//! A DC motor with the Liyab kit: how fast it turns, and which way.
//!
//! Wiring: a motor driver such as the L298N, with the jumper left on ENA. Its IN1 on
//! {{PIN_A}}, its IN2 on {{PIN_B}}, the motor on OUT1 and OUT2. The supply of the motor goes
//! to the driver, and the GND of the driver is joined to the GND of the board.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut motor = Motor::new(board.pin(PIN_A), board.pin(PIN_B));
    loop {
        println!("ahead, faster and faster");
        motor.ramp_to(100, 2000);
        wait_ms(1000);
        println!("slower, and then the other way");
        motor.ramp_to(-60, 3000);
        wait_ms(1000);
        println!("off");
        motor.stop();
        wait_ms(2000);
    }
}
