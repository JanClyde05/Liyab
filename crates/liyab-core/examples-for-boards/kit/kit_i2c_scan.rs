//! Which parts are on the I2C bus, with the Liyab kit.
//!
//! Wiring: SDA of each part on {{SDA}}, SCL on {{SCL}}, power on 3V3, GND on GND. A part
//! that does not show up is not wired or not powered: this is the first thing to run when a
//! sensor says nothing.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    loop {
        let mut found = 0;
        for address in bus.scan() {
            println!("a part answers at 0x{:02X}", address);
            found += 1;
        }
        println!("{} parts on the bus", found);
        wait_ms(3000);
    }
}
