//! Temperature and humidity with a DHT22 and the Liyab kit.
//!
//! Wiring: pin 1 of the sensor on 3V3, pin 2 (data) on {{PIN_A}}, pin 4 on GND, and 10
//! kilohm from data to 3V3. A sensor on a small board has that resistor already. For a
//! DHT11, write `Dht::dht11` in place of `Dht::dht22`.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut sensor = Dht::dht22(board.pin(PIN_A));
    loop {
        // The sensor wants two seconds between readings.
        wait_ms(2000);
        match sensor.read() {
            Some(climate) => println!("{} C, {} %", climate.temperature, climate.humidity),
            None => println!("no reading this time"),
        }
    }
}
