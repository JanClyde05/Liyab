//! Distance with an HC-SR04 and the Liyab kit.
//!
//! Wiring: VCC on 5V, GND on GND, Trig on {{PIN_A}}. Echo gives 5 V and a pin takes 3.3 V:
//! put 1 kilohm from Echo to {{PIN_B}}, and 2 kilohm from {{PIN_B}} to GND.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut sonar = Ultrasonic::new(board.pin(PIN_A), board.pin(PIN_B));
    loop {
        match sonar.distance_mm() {
            Some(distance) => println!("{} mm", distance),
            None => println!("nothing in range"),
        }
        wait_ms(200);
    }
}
