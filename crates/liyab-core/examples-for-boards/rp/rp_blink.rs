//! Blink without the kit: the crates of the chip themselves.
//!
//! Wiring: an LED from {{PIN_A}}, through a resistor of 220 to 1000 ohm, to GND.
//!
//! The kit is a few lines over what is here. `embassy_rp::init` starts the chip and hands
//! over every part of it once. A pin is then an `Output`, and waiting is done with
//! `.await`: while this program waits, the processor sleeps.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::gpio::{Level, Output};
use embassy_time::Timer;
use panic_halt as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    let mut led = Output::new(p.{{PIN_A_HAL}}, Level::Low);
    loop {
        led.toggle();
        Timer::after_millis(500).await;
    }
}
