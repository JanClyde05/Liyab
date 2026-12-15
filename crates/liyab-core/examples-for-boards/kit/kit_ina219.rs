//! Voltage and current with an INA219 and the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}. The supply of the circuit
//! to be measured goes into VIN+ and comes out of VIN- to the circuit.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut meter = Ina219::new(&bus);
    loop {
        match (meter.millivolts(), meter.milliamps()) {
            (Some(millivolts), Some(milliamps)) => {
                println!("{} mV, {} mA, {} mW", millivolts, milliamps, millivolts * milliamps / 1000);
            }
            _ => println!("the INA219 does not answer"),
        }
        wait_ms(1000);
    }
}
