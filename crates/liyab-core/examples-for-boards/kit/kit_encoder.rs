//! A rotary encoder (KY-040) with the Liyab kit.
//!
//! Wiring: + on 3V3, GND on GND, CLK on {{PIN_A}}, DT on {{PIN_B}}, SW on {{PIN_C}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut knob = RotaryEncoder::new(board.pin(PIN_A), board.pin(PIN_B));
    let mut push = Button::at(board.pin(PIN_C));
    loop {
        // The knob is looked at a thousand times a second, so that no click is missed.
        if knob.poll() != 0 {
            println!("at {}", knob.position());
        }
        if push.is_pressed() {
            board.led.on();
        } else {
            board.led.off();
        }
        wait_ms(1);
    }
}
