//! Hello with the Liyab kit: a line to the serial monitor every second.
//!
//! Open the Serial tab after the upload to read what the {{BOARD}} says.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let _board = Board::start();
    let mut count = 0;
    loop {
        count += 1;
        println!("Hello number {} from the {}, {} ms after the start", count, liyab::BOARD, milsec());
        wait_ms(1000);
    }
}
