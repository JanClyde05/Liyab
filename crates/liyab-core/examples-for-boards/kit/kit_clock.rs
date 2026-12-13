//! The time from a DS3231 clock module, with the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}. Hold the button of the
//! board while it starts to set the clock to the time written below.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut clock = Ds3231::new(&bus);
    if board.button.is_pressed() {
        let set = clock.set_date(2026, 12, 13) && clock.set_time(9, 0, 0);
        println!("the clock was set: {}", set);
    }
    loop {
        match (clock.date(), clock.time()) {
            (Some(date), Some(time)) => println!("{} {}", date, time),
            _ => println!("the clock does not answer"),
        }
        wait_ms(1000);
    }
}
