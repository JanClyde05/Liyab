//! Temperature with an LM75 and the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}. With the three address
//! pins A0, A1 and A2 on GND the sensor answers at 0x48. Tied otherwise it is somewhere
//! from 0x49 to 0x4F: `Lm75::at(&bus, 0x49)`.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut sensor = Lm75::new(&bus);
    loop {
        match sensor.read() {
            // The sensor counts in halves of a degree: 24.0, 24.5, 25.0.
            Some(temperature) => {
                println!("{} C", temperature);
                // The light of the board is on from 30 degrees up.
                board.led.set(temperature.whole() >= 30);
            }
            None => println!("the sensor does not answer"),
        }
        wait_ms(1000);
    }
}
