//! A remote control with an infrared receiver and the Liyab kit.
//!
//! Wiring: a VS1838B receiver, seen from the front with the legs down: OUT on {{PIN_A}},
//! GND on GND, VCC on 3V3. Point a small remote of the kind sold in kits at it.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut remote = IrRemote::new(board.pin(PIN_A));
    loop {
        if let Some(code) = remote.code(1000) {
            println!("button {} of remote {}", code.command, code.address);
            board.led.toggle();
        }
    }
}
