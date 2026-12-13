//! A weather station: a BME280 and an LCD, with the Liyab kit.
//!
//! Wiring: both on the bus, SDA on {{SDA}} and SCL on {{SCL}}. The BME280 on 3V3. For the
//! LCD and its 5 V, read the note in its own example first.

#![no_std]
#![no_main]

use core::fmt::Write;

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    // Each part is handed `&bus`: the two wires are shared, and each part has an address.
    let mut sensor = Bme280::new(&bus);
    let mut screen = Lcd::new(&bus);
    loop {
        let weather = sensor.as_mut().and_then(|sensor| sensor.read());
        match weather {
            Some(weather) => println!(
                "{} C, {} %, {} hPa",
                weather.temperature,
                weather.humidity,
                weather.pressure / 100
            ),
            None => println!("the BME280 does not answer"),
        }
        if let (Some(screen), Some(weather)) = (screen.as_mut(), weather) {
            screen.go_to(0, 0);
            let _ = write!(screen, "{} C  {} %  ", weather.temperature, weather.humidity);
            screen.go_to(0, 1);
            let _ = write!(screen, "{} hPa   ", weather.pressure / 100);
        }
        wait_ms(2000);
    }
}
