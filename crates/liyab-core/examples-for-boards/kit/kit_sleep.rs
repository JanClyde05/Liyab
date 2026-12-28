//! Deep sleep with one word of the Liyab kit: measure, tell, and sleep.
//!
//! No wiring. The light is on while the board is awake. It measures {{ANALOG}}, says what
//! it found and sleeps for ten seconds. Then the program begins again at the top.
//!
//! An ESP32 turns nearly everything off meanwhile: a battery lasts for months. The
//! port of an ESP32-C3 is off too: the Serial tab loses it for ten seconds, and for
//! the next upload hold BOOT while you plug it in. An RP2040 and an STM32 only wait.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut input = board.analog(ANALOG);
    board.led.on();
    // What the board does each time it wakes stands here.
    wait_ms(3000);
    println!("Awake: {} millivolts on the pin.", input.milVolts());
    println!("Good night, for ten seconds.");
    board.led.off();
    deep_sleep(10);
}
