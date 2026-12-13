//! Blink with the Liyab kit: the light of the board, on and off.
//!
//! The kit is a small library that Liyab writes beside the sketch. It knows the light, the
//! button and the pins of the {{BOARD}}, so the sketch does not have to. The same sketch
//! builds for every board Liyab builds for.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    loop {
        board.led.toggle();
        wait_ms(500);
    }
}
