//! Debouncing: one press is many touches, counted as one.
//!
//! The button is the one marked BOOT, on {{BUTTON}}. Each press switches the light over.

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

// How long the pin must stay the same before it is believed, in milliseconds.
const STEADY: u32 = 20;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    let button = Input::new(peripherals.{{BUTTON}}, InputConfig::default().with_pull(Pull::Up));

    let mut believed = false; // what the program takes the button to be
    let mut same_for: u32 = 0; // for how long the pin has disagreed with that
    let mut presses: u32 = 0;

    loop {
        let pressed = button.is_low();
        if pressed == believed {
            same_for = 0;
        } else {
            same_for += 1;
            if same_for >= STEADY {
                believed = pressed;
                same_for = 0;
                if believed {
                    presses += 1;
                    led.toggle();
                    println!("press number {}", presses);
                }
            }
        }
        delay.delay_millis(1);
    }
}
