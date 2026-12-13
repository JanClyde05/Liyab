//! Two tasks at once, without the kit.
//!
//! Wiring: an LED from {{PIN_A}} and one from {{PIN_B}}, each through a resistor of 220
//! to 1000 ohm to GND.
//!
//! Each light has a task: a function that waits with `.await` and so lets the other run.
//! Neither knows of the other, and neither is held up by it.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::gpio::{Level, Output};
use embassy_time::Timer;
use panic_halt as _;

/// Blinks one light for ever, at its own pace.
#[embassy_executor::task(pool_size = 2)]
async fn blink(mut light: Output<'static>, milliseconds: u64) {
    loop {
        light.toggle();
        Timer::after_millis(milliseconds).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    spawner.spawn(blink(Output::new(p.{{PIN_A_HAL}}, Level::Low), 300).unwrap());
    spawner.spawn(blink(Output::new(p.{{PIN_B_HAL}}, Level::Low), 470).unwrap());
}
