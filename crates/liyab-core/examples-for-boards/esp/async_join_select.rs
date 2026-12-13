//! join and select: waiting for several things.
//!
//! The button is the one marked BOOT, on {{BUTTON}}.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::{
    join::join,
    select::{Either, select},
};
use embassy_time::{Duration, Instant, Timer};
use esp_backtrace as _;
use esp_hal::{
    gpio::{Input, InputConfig, Pull},
    timer::timg::TimerGroup,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// Stands in for a light sensor that takes 300 ms to answer.
async fn measure_light() -> u16 {
    Timer::after(Duration::from_millis(300)).await;
    512
}

/// Stands in for a thermometer that takes 500 ms to answer.
async fn measure_heat() -> i16 {
    Timer::after(Duration::from_millis(500)).await;
    23
}

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let mut button = Input::new(peripherals.{{BUTTON}}, InputConfig::default().with_pull(Pull::Up));

    loop {
        // join: both run at the same time, and it goes on when both are done.
        let started = Instant::now();
        let (light, heat) = join(measure_light(), measure_heat()).await;
        println!("light {} and heat {} after {} ms", light, heat, started.elapsed().as_millis());

        // select: both run, and it goes on with whichever is done first. The other is dropped.
        println!("press BOOT within three seconds...");
        let press = button.wait_for_falling_edge();
        let too_late = Timer::after(Duration::from_secs(3));
        match select(press, too_late).await {
            Either::First(_) => println!("the button was first"),
            Either::Second(_) => println!("three seconds went by first"),
        }
    }
}
