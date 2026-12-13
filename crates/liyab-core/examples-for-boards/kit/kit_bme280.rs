//! Weather with a BME280 (or a BMP280) and the Liyab kit.
//!
//! Wiring: VIN on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}. If no sensor is found,
//! yours may be at the other address: write `Bme280::at(&bus, 0x77)`.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let Some(mut sensor) = Bme280::new(&bus) else {
        println!("no BME280 answers at 0x76");
        loop {
            wait_ms(1000);
        }
    };
    loop {
        if let Some(weather) = sensor.read() {
            println!(
                "{} C, {} %, {} hPa",
                weather.temperature,
                weather.humidity,
                weather.pressure / 100
            );
        }
        wait_ms(2000);
    }
}
