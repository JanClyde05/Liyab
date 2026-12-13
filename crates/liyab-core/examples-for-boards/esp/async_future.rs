//! What a future is: a job that has been described, and not yet done.
//!
//! No wiring. The light is the one on the board.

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

/// An async function. Calling it does none of this. It only hands back a future.
async fn light_for(led: &mut Output<'static>, millis: u64) -> u64 {
    led.toggle();
    Timer::after(Duration::from_millis(millis)).await;
    led.toggle();
    millis
}

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    loop {
        // Nothing happens on this line. The job is only described.
        let job = light_for(&mut led, 800);
        println!("the job is made, and the light has not moved");
        Timer::after(Duration::from_secs(1)).await;

        // Here it is done. At the wait inside it this task is put aside, and woken later.
        let lit = job.await;
        println!("done: the light was changed for {} ms", lit);
        Timer::after(Duration::from_secs(2)).await;
    }
}
