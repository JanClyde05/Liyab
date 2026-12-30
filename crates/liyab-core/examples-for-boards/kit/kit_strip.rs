//! A strip of colored lights (WS2812, also sold as NeoPixel) with the Liyab kit.
//!
//! Wiring: 5V on 5V, GND on GND, DIN on {{PIN_A}}, best through 330 ohms. DIN is the end
//! where the arrows begin. More than ten lights want a supply of 5 volts of their own.

#![no_std]
#![no_main]

use liyab::prelude::*;

/// How many lights your strip has.
const LIGHTS: usize = 8;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut strip = Strip::new(board.pin(PIN_A), LIGHTS);
    // They are strong lights: 20 of 100 is plenty on a table.
    strip.brightness(20);

    // One after the other in green, so that you see where the first one is.
    for light in 0..LIGHTS {
        strip.color(light, 0, 255, 0);
        strip.show();
        wait_ms(150);
    }

    // Then each gets its own place on the circle of colors.
    for light in 0..LIGHTS {
        let (red, green, blue) = rainbow((light * 360 / LIGHTS) as u32);
        strip.color(light, red, green, blue);
    }
    loop {
        strip.show();
        strip.turn();
        wait_ms(80);
    }
}
