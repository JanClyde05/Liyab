//! Timeouts: not waiting for ever.
//!
//! No wiring. Watch the serial monitor.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer, with_timeout};
use esp_backtrace as _;
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// Stands in for a sensor that does not answer every third time.
async fn slow_sensor(round: u16) -> u16 {
    let wait = if round % 3 == 2 { 2000 } else { 100 };
    Timer::after(Duration::from_millis(wait)).await;
    400 + round
}

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let mut round = 0;
    loop {
        // Give the sensor half a second. After that its job is dropped, wherever it was.
        match with_timeout(Duration::from_millis(500), slow_sensor(round)).await {
            Ok(value) => println!("round {}: {}", round, value),
            Err(_) => println!("round {}: no answer in half a second", round),
        }

        round += 1;
        Timer::after(Duration::from_secs(1)).await;
    }
}
