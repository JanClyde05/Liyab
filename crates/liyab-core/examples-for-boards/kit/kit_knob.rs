//! A knob with the Liyab kit: a potentiometer read as a voltage.
//!
//! Wiring: the middle leg of the potentiometer on {{ANALOG}}, the outer legs on 3V3 and GND.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut knob = board.analog(ANALOG);
    loop {
        let millivolts = knob.millivolts();
        // The same reading as a share of full scale, from 0 to 1000.
        let share = knob.per_thousand();
        println!("{} mV, {} of 1000", millivolts, share);
        board.led.toggle();
        wait_ms(50 + share);
    }
}
