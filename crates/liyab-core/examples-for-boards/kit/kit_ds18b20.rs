//! Temperature with a DS18B20 and the Liyab kit.
//!
//! Wiring: GND on GND, VDD on 3V3, DQ (the middle leg) on {{PIN_A}}, and 4.7 kilohm from DQ
//! to 3V3.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut sensor = Ds18b20::new(board.pin(PIN_A));
    loop {
        // A reading takes three quarters of a second: the sensor measures slowly and well.
        match sensor.read() {
            Some(temperature) => println!("{} C", temperature),
            None => println!("no sensor answers on the wire"),
        }
        wait_ms(1000);
    }
}
