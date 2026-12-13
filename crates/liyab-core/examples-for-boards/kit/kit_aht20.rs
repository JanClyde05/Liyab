//! Temperature and humidity with an AHT20 and the Liyab kit.
//!
//! Wiring: VIN on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut sensor = Aht20::new(&bus);
    loop {
        match sensor.read() {
            Some(climate) => println!("{} C, {} %", climate.temperature, climate.humidity),
            None => println!("the sensor does not answer"),
        }
        wait_ms(1000);
    }
}
