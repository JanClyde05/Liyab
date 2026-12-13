//! A desk clock: a DS3231 and a TM1637 display, with the Liyab kit.
//!
//! Wiring: the DS3231 on the bus, SDA on {{SDA}} and SCL on {{SCL}}. The display with CLK
//! on {{PIN_A}} and DIO on {{PIN_B}}. Both get 3V3 and GND. Set the clock once with the
//! example "The time from a DS3231".

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut clock = Ds3231::new(&bus);
    let mut display = Tm1637::new(board.pin(PIN_A), board.pin(PIN_B));
    display.brightness(2);
    loop {
        match clock.time() {
            // The colon is lit on even seconds, as on a clock.
            Some(time) => display.show_time(time.hour, time.minute, time.second % 2 == 0),
            None => display.show_segments([0x40; 4]),
        }
        wait_ms(200);
    }
}
