//! A sketch of your own, with the Liyab kit.
//!
//! The frame every sketch begins as: a place for what runs once, and a place for what runs
//! again and again. No program is in it yet. No wiring.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    // The board itself: its light is board.led. Nothing uses it yet, and the line
    // under this one lets that be.
    #[allow(unused)]
    let mut board = Board::start();

    // What you write here runs once, when the {{BOARD}} starts.

    loop {
        // What you write here runs again and again.
    }
}
