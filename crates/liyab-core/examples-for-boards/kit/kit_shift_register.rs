//! Eight outputs from three pins (74HC595) with the Liyab kit.
//!
//! Wiring: pin 16 (VCC) and pin 10 (MR) on 3V3, pin 8 (GND) and pin 13 (OE) on GND, pin 14
//! (DS) on {{PIN_A}}, pin 11 (SHCP) on {{PIN_B}}, pin 12 (STCP) on {{PIN_C}}. An LED with
//! its resistor from each of the outputs QA to QH to GND.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut outputs = ShiftRegister::new(board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C));
    loop {
        // One light runs from QA to QH and back.
        for place in (0..8).chain((1..7).rev()) {
            outputs.write(1 << place);
            wait_ms(80);
        }
    }
}
