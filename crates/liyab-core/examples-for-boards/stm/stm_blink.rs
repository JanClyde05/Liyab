//! Blink without the kit: the crates of the STM32, named one by one.
//!
//! The Liyab kit does this in four lines. This is what is under it on this chip: the crate
//! embassy-stm32, which knows every STM32, and cortex-m-rt, which starts the program.
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::{Duration, block_for};
// A program that cannot go on stops here, and says nothing.
use panic_halt as _;

#[entry]
fn main() -> ! {
    // Every part of the chip, each of them once. The clock is the one the chip starts with.
    let chip = embassy_stm32::init(Default::default());

    // The light of the board is lit when its pin is low, so high is dark.
    let mut led = Output::new(chip.{{LED}}, Level::High, Speed::Low);

    loop {
        led.toggle();
        block_for(Duration::from_millis(500));
    }
}
