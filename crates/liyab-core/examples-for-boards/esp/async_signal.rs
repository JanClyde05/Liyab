//! Signals: the newest value, and only the newest.
//!
//! No wiring. Watch the serial monitor.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// The newest reading. One that nobody took is replaced by the next.
static NEWEST: Signal<CriticalSectionRawMutex, u32> = Signal::new();

/// Measures ten times a second.
#[embassy_executor::task]
async fn measure() {
    let mut reading = 0;
    loop {
        reading += 1;
        NEWEST.signal(reading);
        Timer::after(Duration::from_millis(100)).await;
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    spawner.spawn(measure().unwrap());

    loop {
        // Waits until there is a reading, and takes it.
        let reading = NEWEST.wait().await;
        println!("the newest reading is number {}", reading);

        // This task is slow. Ten readings come while it sleeps, and nine are never seen.
        Timer::after(Duration::from_secs(1)).await;
    }
}
