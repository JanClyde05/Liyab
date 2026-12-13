//! Timers and tickers: waiting for a while, and keeping a steady beat.
//!
//! No wiring. Watch the serial monitor.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Instant, Ticker, Timer};
use esp_backtrace as _;
use esp_hal::{
    gpio::{Level, Output, OutputConfig},
    timer::timg::TimerGroup,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// Stands in for reading a sensor: it takes 40 ms.
async fn pretend_to_work() {
    Timer::after(Duration::from_millis(40)).await;
}

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    // A Timer waits for a length of time from now. The work between two waits comes on
    // top, so a loop built on it slowly falls behind.
    let started = Instant::now();
    for _ in 0..5 {
        led.toggle();
        pretend_to_work().await;
        Timer::after(Duration::from_millis(500)).await;
    }
    println!("five rounds with a Timer took {} ms", started.elapsed().as_millis());

    // A Ticker keeps a beat. It waits for the next tick, however long the work took.
    let started = Instant::now();
    let mut ticker = Ticker::every(Duration::from_millis(500));
    let mut beats: u32 = 0;
    loop {
        led.toggle();
        pretend_to_work().await;
        ticker.next().await;

        beats += 1;
        if beats % 10 == 0 {
            println!("{} beats in {} ms", beats, started.elapsed().as_millis());
        }
    }
}
