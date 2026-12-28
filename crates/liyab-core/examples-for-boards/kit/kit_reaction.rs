//! A reaction game with the Liyab kit.
//!
//! No wiring. The light of the {{BOARD}} goes off, and on again after a
//! wait nobody can guess. Press the button at once: the serial monitor shows the time.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut best = u64::MAX;
    loop {
        println!("ready...");
        board.led.off();
        wait_ms(1500 + random(3000));
        if board.button.is_pressed() {
            println!("too early. Let go and wait for the light.");
            board.button.wait_for_press();
            continue;
        }
        board.led.on();
        let from = milsec();
        while !board.button.is_pressed() {}
        let took = milsec() - from;
        best = best.min(took);
        println!("{} ms. The best so far is {} ms.", took, best);
        board.button.wait_for_press();
    }
}
