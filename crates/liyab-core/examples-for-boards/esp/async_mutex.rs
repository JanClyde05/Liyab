//! A mutex that waits: one light, shared by two tasks.
//!
//! No wiring. The light is the one on the board.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{
    gpio::{Level, Output, OutputConfig},
    timer::timg::TimerGroup,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// The light. Whoever holds the lock may use it, and nobody else.
static LIGHT: Mutex<CriticalSectionRawMutex, Option<Output<'static>>> = Mutex::new(None);

/// Flashes the light, and lets nobody else at it until the whole pattern is done.
async fn flash(times: u32, millis: u64) {
    // If another task holds the lock, this one sleeps here until it is given back.
    let mut light = LIGHT.lock().await;
    if let Some(led) = light.as_mut() {
        for _ in 0..times {
            led.toggle();
            Timer::after(Duration::from_millis(millis)).await;
            led.toggle();
            Timer::after(Duration::from_millis(millis)).await;
        }
    }
    // The lock is given back here, where `light` ends.
}

#[embassy_executor::task]
async fn quick() {
    loop {
        flash(5, 60).await;
        println!("five quick ones");
        Timer::after(Duration::from_secs(2)).await;
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    *LIGHT.lock().await = Some(led);

    spawner.spawn(quick().unwrap());

    loop {
        flash(2, 400).await;
        println!("two slow ones");
        Timer::after(Duration::from_secs(3)).await;
    }
}
