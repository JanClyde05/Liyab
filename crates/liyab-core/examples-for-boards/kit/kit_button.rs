//! The button of the board with the Liyab kit.
//!
//! No wiring: the {{BOARD}} has a button a program can read. The light is on while it is
//! held, and each press is counted on the serial monitor.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut presses = 0;
    loop {
        // True once for each press, however long the button is held.
        if board.button.was_pressed() {
            presses += 1;
            println!("pressed {} times", presses);
        }
        board.led.set(board.button.is_pressed());
        wait_ms(5);
    }
}
