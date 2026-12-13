//! A keypad of four rows and four columns, with the Liyab kit.
//!
//! Wiring, from the left of the keypad's cable: the four rows on {{PIN_A}}, {{PIN_B}},
//! {{PIN_C}} and {{PIN_D}}, the four columns on {{SCK}}, {{MOSI}}, {{MISO}} and {{CS}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut keys = Keypad::new(
        [board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C), board.pin(PIN_D)],
        [board.pin(SCK), board.pin(MOSI), board.pin(MISO), board.pin(CS)],
    );
    loop {
        let key = keys.wait_for_key();
        println!("key {}", key);
        board.led.toggle();
    }
}
