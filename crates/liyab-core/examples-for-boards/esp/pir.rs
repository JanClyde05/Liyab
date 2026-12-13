//! A PIR motion sensor: it notices a warm body that moves.
//!
//! Wiring for an HC-SR501: VCC on 5V, GND on GND, OUT on {{PIN_A}}. Its OUT is 3.3 V, so it
//! may go straight to the pin. Give it a minute to settle after power on.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    let sensor = Input::new(peripherals.{{PIN_A}}, InputConfig::default().with_pull(Pull::Down));

    let mut moving = false;
    let mut times: u32 = 0;
    loop {
        let now = sensor.is_high();
        // Only the change is news: say it once, not a hundred times a second.
        if now != moving {
            moving = now;
            if moving {
                times += 1;
                led.set_level({{LED_ON}});
                println!("movement number {}", times);
            } else {
                led.set_level({{LED_OFF}});
                println!("all quiet");
            }
        }
        delay.delay_millis(50);
    }
}
