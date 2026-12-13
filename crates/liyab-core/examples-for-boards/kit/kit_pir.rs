//! A motion sensor (HC-SR501) with the Liyab kit.
//!
//! Wiring: VCC on 5V, GND on GND, OUT on {{PIN_A}}. The output of this sensor is 3.3 V, so
//! it goes straight to the pin. It needs a minute after power-up before it is steady.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let sensor = board.input(PIN_A);
    let mut was_moving = false;
    loop {
        let moving = sensor.is_high();
        if moving != was_moving {
            println!("{}", if moving { "something moves" } else { "all is still" });
            was_moving = moving;
        }
        board.led.set(moving);
        wait_ms(50);
    }
}
