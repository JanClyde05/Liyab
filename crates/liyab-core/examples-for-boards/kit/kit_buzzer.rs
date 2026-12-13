//! A tune on a passive buzzer with the Liyab kit.
//!
//! Wiring: the + leg of a passive buzzer on {{PIN_A}}, the other leg on GND. A buzzer that
//! only clicks is an active one, which makes one tone of its own.

#![no_std]
#![no_main]

use liyab::prelude::*;

/// Each note with how long it lasts, in milliseconds.
const TUNE: [(u32, u32); 8] = [
    (notes::C4, 250),
    (notes::C4, 250),
    (notes::G4, 250),
    (notes::G4, 250),
    (notes::A4, 250),
    (notes::A4, 250),
    (notes::G4, 500),
    (notes::C5, 500),
];

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut buzzer = Buzzer::new(board.pin(PIN_A));
    loop {
        for (pitch, length) in TUNE {
            board.led.on();
            buzzer.tone(pitch, length);
            board.led.off();
            // A short rest, so that two notes of one pitch are heard as two.
            wait_ms(40);
        }
        wait_ms(2000);
    }
}
