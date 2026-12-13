//! Async pins: sleep until the button is pressed.
//!
//! The button is the one marked BOOT, on {{BUTTON}}.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    timer::timg::TimerGroup,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let mut button = Input::new(peripherals.{{BUTTON}}, InputConfig::default().with_pull(Pull::Up));
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    let mut presses: u32 = 0;
    loop {
        // The task sleeps here and uses no processor. The chip wakes it when the pin falls.
        button.wait_for_falling_edge().await;
        presses += 1;
        led.toggle();
        println!("pressed {} times", presses);

        // Debounce: let the contacts settle, wait for the button to be let go, and settle.
        Timer::after(Duration::from_millis(30)).await;
        button.wait_for_high().await;
        Timer::after(Duration::from_millis(30)).await;
    }
}
