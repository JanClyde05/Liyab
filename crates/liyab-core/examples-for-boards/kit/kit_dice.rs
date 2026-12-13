//! A dice with the Liyab kit.
//!
//! No wiring. Press the button of the {{BOARD}}: the light blinks a number from one to six,
//! and the number is written to the serial monitor.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    loop {
        board.button.wait_for_press();
        let thrown = random(6) + 1;
        println!("you threw a {}", thrown);
        for _ in 0..thrown {
            board.led.on();
            wait_ms(200);
            board.led.off();
            wait_ms(250);
        }
    }
}
