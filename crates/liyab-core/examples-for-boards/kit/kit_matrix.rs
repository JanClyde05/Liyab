//! A square of 8 by 8 lights (MAX7219) with the Liyab kit.
//!
//! Wiring: VCC on 5V, GND on GND, DIN on {{PIN_A}}, CLK on {{PIN_B}}, CS on {{PIN_C}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

const SMILE: [u8; 8] = [0x3C, 0x42, 0xA5, 0x81, 0xA5, 0x99, 0x42, 0x3C];
const HEART: [u8; 8] = [0x00, 0x66, 0xFF, 0xFF, 0xFF, 0x7E, 0x3C, 0x18];

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut lights = Max7219::new(board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C));
    lights.brightness(2);
    loop {
        lights.show(SMILE);
        wait_ms(1000);
        lights.show(HEART);
        wait_ms(1000);
        // One row at a time, from the top to the bottom.
        lights.clear();
        for row in 0..8 {
            lights.row(row, 0xFF);
            wait_ms(80);
        }
    }
}
