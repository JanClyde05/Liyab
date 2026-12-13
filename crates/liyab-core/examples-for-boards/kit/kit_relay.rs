//! A relay module with the Liyab kit.
//!
//! Wiring: VCC on 5V, GND on GND, IN on {{PIN_A}}. Many modules switch on when IN is low:
//! if yours clicks the wrong way round, swap `high` and `low` below. Begin with something
//! harmless on the contacts, such as a battery and a lamp. Mains voltage is not for a
//! first circuit.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut relay = board.output(PIN_A);
    loop {
        relay.high();
        board.led.on();
        println!("on");
        wait_ms(2000);
        relay.low();
        board.led.off();
        println!("off");
        wait_ms(2000);
    }
}
