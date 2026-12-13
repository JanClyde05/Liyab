//! Blocking in an async task: the mistake, and how it shows.
//!
//! No wiring. Watch the light: it flickers, then stands still for two seconds.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{
    gpio::{Level, Output, OutputConfig},
    timer::timg::TimerGroup,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// Flickers the light ten times a second, for as long as it is given the chance.
#[embassy_executor::task]
async fn heartbeat(mut led: Output<'static>) {
    loop {
        led.toggle();
        Timer::after(Duration::from_millis(100)).await;
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    spawner.spawn(heartbeat(led).unwrap());

    loop {
        println!("resting: the light flickers");
        // The right way to wait: this hands the processor to the other tasks.
        Timer::after(Duration::from_millis(1500)).await;

        println!("thinking hard: the light stands still");
        // The mistake: this waits without giving way. For two seconds nothing else runs.
        esp_hal::delay::Delay::new().delay_millis(2000);
    }
}
