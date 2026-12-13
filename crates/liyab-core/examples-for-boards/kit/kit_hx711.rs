//! Weight with a load cell, an HX711 and the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, DT on {{PIN_A}}, SCK on {{PIN_B}}. Start with nothing
//! on the scale. To find the number for your scale, put a weight you know on it and divide
//! what is printed by its grams.

#![no_std]
#![no_main]

use liyab::prelude::*;

/// How much the reading changes for one gram. Each scale has its own number.
const COUNTS_PER_GRAM: i32 = 420;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut scale = Hx711::new(board.pin(PIN_A), board.pin(PIN_B));
    if !scale.tare() {
        println!("the HX711 does not answer");
    }
    loop {
        match scale.value() {
            Some(value) => println!("{} counts, about {} g", value, value / COUNTS_PER_GRAM),
            None => println!("no reading"),
        }
        wait_ms(500);
    }
}
