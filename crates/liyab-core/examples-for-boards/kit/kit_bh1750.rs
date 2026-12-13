//! Light with a BH1750 and the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut sensor = Bh1750::new(&bus);
    loop {
        match sensor.lux() {
            Some(lux) => println!("{} lux", lux),
            None => println!("the sensor does not answer"),
        }
        wait_ms(500);
    }
}
