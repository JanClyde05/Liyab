//! Text on an LCD of 16 by 2 letters with an I2C adapter, with the Liyab kit.
//!
//! Wiring: GND on GND, SDA on {{SDA}}, SCL on {{SCL}}, VCC on 5V. The adapter pulls the two
//! bus wires up to 5 V. For a chip of 3.3 V that is more than its pins are made for: take
//! the two small resistors off the adapter, or put a level shifter between. If the screen
//! lights but shows nothing, turn the blue trimmer on the back.

#![no_std]
#![no_main]

use core::fmt::Write;

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let Some(mut screen) = Lcd::new(&bus) else {
        println!("no screen answers at 0x27. Some are at 0x3F: Lcd::at(&bus, 0x3F)");
        loop {
            wait_ms(1000);
        }
    };
    screen.print("Liyab");
    let mut count = 0;
    loop {
        screen.go_to(0, 1);
        let _ = write!(screen, "count {}   ", count);
        count += 1;
        wait_ms(500);
    }
}
