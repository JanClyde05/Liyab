//! A night light: a light sensor and an LED, with the Liyab kit.
//!
//! Wiring: a light-dependent resistor from 3V3 to {{ANALOG}}, and 10 kilohm from {{ANALOG}}
//! to GND. An LED from {{PIN_A}}, through a resistor, to GND. Cover the sensor with a hand
//! and read the two numbers off the serial monitor to choose your own limits.

#![no_std]
#![no_main]

use liyab::prelude::*;

/// Darker than this, and the lamp comes on. Brighter than the second, and it goes off.
/// Two limits and not one, so that the lamp does not flicker at dusk.
const DARK: u32 = 300;
const BRIGHT: u32 = 450;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut sensor = board.analog(ANALOG);
    let mut lamp = Light::at(board.pin(PIN_A));
    loop {
        let brightness = sensor.per_thousand();
        if brightness < DARK {
            lamp.on();
        } else if brightness > BRIGHT {
            lamp.off();
        }
        println!("{} of 1000, the lamp is {}", brightness, if lamp.is_on() { "on" } else { "off" });
        wait_ms(500);
    }
}
