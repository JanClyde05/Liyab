//! First light: is the board alive? It names each colour as it shows it.
//!
//! Red, green, blue, then dark, a second and a half each, and a line to the serial
//! monitor for every one. On a board with a plain light, the light is simply on for the
//! three colours and off for the dark. If the colour you see is not the one the line
//! names, the light of your board takes its colours in another order: tell Liyab.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut round = 0;
    loop {
        round += 1;
        println!("round {} on the {}: red", round, liyab::BOARD);
        board.led.colour(40, 0, 0);
        wait_ms(1500);
        println!("round {}: green", round);
        board.led.colour(0, 40, 0);
        wait_ms(1500);
        println!("round {}: blue", round);
        board.led.colour(0, 0, 40);
        wait_ms(1500);
        println!(
            "round {}: dark. Button held: {}. {} ms since the start.",
            round,
            board.button.is_pressed(),
            millis()
        );
        board.led.off();
        wait_ms(1500);
    }
}
