//! Two things at once: a light that blinks while a counter counts.
//!
//! Each job is a task that waits without stopping the other.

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

#[embassy_executor::task]
async fn count() {
    let mut seconds: u32 = 0;
    loop {
        println!("{} s", seconds);
        seconds += 1;
        Timer::after(Duration::from_secs(1)).await;
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    spawner.spawn(count().unwrap());

    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    loop {
        led.toggle();
        Timer::after(Duration::from_millis(300)).await;
    }
}
