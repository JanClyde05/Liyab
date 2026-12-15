//! Four digits of seven segments (TM1637) with the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, CLK on {{PIN_A}}, DIO on {{PIN_B}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut display = Tm1637::new(board.pin(PIN_A), board.pin(PIN_B));
    display.brightness(3);
    for number in (0..=20).rev() {
        display.show_number(number);
        wait_ms(150);
    }
    loop {
        let seconds = (milsec() / 1000) as u32;
        // Minutes and seconds, with the colon lit every other half second.
        let colon = milsec() % 1000 < 500;
        display.show_time((seconds / 60 % 100) as u8, (seconds % 60) as u8, colon);
        wait_ms(100);
    }
}
