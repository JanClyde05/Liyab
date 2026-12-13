//! Colours with the Liyab kit.
//!
//! A board whose light is a coloured one, such as the RP2040-Zero, shows red, green, blue
//! and the colours between. On a board with a plain light, the light is on for every colour
//! but black. Each colour is three numbers from 0 to 255: red, green, blue.

#![no_std]
#![no_main]

use liyab::prelude::*;

const COLOURS: [(u8, u8, u8); 7] = [
    (60, 0, 0),
    (60, 25, 0),
    (40, 40, 0),
    (0, 60, 0),
    (0, 40, 40),
    (0, 0, 60),
    (40, 0, 40),
];

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    println!("this light can show colours: {}", board.led.has_colour());
    loop {
        for (red, green, blue) in COLOURS {
            board.led.colour(red, green, blue);
            wait_ms(400);
        }
        board.led.off();
        wait_ms(800);
    }
}
