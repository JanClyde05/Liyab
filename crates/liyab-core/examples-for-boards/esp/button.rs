//! Button: the light is on while the button is held.
//!
//! The button is the one marked BOOT, on {{BUTTON}}. It joins the pin to ground when it
//! is pressed, so pressed reads as low.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    let button = Input::new(peripherals.{{BUTTON}}, InputConfig::default().with_pull(Pull::Up));
    let delay = Delay::new();

    loop {
        if button.is_low() {
            led.set_level({{LED_ON}});
        } else {
            led.set_level({{LED_OFF}});
        }
        delay.delay_millis(10);
    }
}
