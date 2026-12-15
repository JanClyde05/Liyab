//! Voltage and current with an INA219 and the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}. The supply of the circuit
//! to be measured goes into VIN+ and comes out of VIN- to the circuit. This example assumes a 0.1 ohm shunt.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut meter = Ina219::new(&bus);
    loop {
        match (meter.milVolts(), meter.microAmps()) {
            (Some(millivolts), Some(microamps)) => {
                // Use meter.milAmps() instead if whole milliamps are enough.
                // Use a wider number for the product before dividing.
                let power = i64::from(millivolts) * i64::from(microamps) / 1000;
                println!("{} mV, {} uA, {} uW", millivolts, microamps, power);
            }
            _ => println!("the INA219 does not answer"),
        }
        wait_ms(1000);
    }
}
