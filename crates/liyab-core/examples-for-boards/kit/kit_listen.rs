//! The board listens, with the Liyab kit: what you type switches its light.
//!
//! No wiring. Upload it to the {{BOARD}}.
//! Open the serial monitor, type a word in the box at the bottom and send
//! it. The board knows on, off, blink with a number of milliseconds after
//! it (blink 200), and a number alone, which it flashes.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut blink = Every::ms(500);
    let mut blinking = false;
    // Until the first line comes, it says now and then what it knows.
    let mut hint = Every::ms(3000);
    let mut spoken_to = false;
    loop {
        if !spoken_to && hint.is_due() {
            println!("Type on, off, blink 200 or a number, and send it.");
        }
        // A whole line that was typed and sent. Most times round: nothing.
        if let Some(line) = heard() {
            spoken_to = true;
            blinking = false;
            if line.is("on") {
                board.led.on();
                println!("the light is on");
            } else if line.is("off") {
                board.led.off();
                println!("the light is off");
            } else if let Some(pause) = line.number_after("blink") {
                let pause = pause.clamp(20, 5000) as u32;
                blink.set_ms(pause);
                blinking = true;
                println!("blinking every {} ms", pause);
            } else if let Some(times) = line.number() {
                for _ in 0..times.clamp(0, 20) {
                    board.led.on();
                    wait_ms(150);
                    board.led.off();
                    wait_ms(150);
                }
                println!("flashed {} times", times.clamp(0, 20));
            } else {
                println!("I do not know '{}'. Try on or blink 200.", line);
            }
        }
        if blinking && blink.is_due() {
            board.led.toggle();
        }
    }
}
