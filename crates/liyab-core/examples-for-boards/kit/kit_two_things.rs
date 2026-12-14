//! Two things at once, with the Liyab kit: a light that blinks, and a button that is heard.
//!
//! No wiring. A wait stops everything: while a program waits it cannot look at a button.
//! Here nothing waits. The light has a rhythm of its own, and the loop goes round freely,
//! so a press on the button of the {{BOARD}} is seen at once.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    // Each thing with a rhythm has an Every of its own.
    let mut blink = Every::ms(500);
    let mut report = Every::ms(5000);
    let mut presses = 0;
    loop {
        if blink.is_due() {
            board.led.toggle();
        }
        if board.button.was_pressed() {
            presses += 1;
            println!("pressed {} times", presses);
            // Each press changes the rhythm of the light: fast, and slow again.
            blink.set_ms(if presses % 2 == 1 { 120 } else { 500 });
        }
        if report.is_due() {
            println!("up for {} s", millis() / 1000);
        }
    }
}
