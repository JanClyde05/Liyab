//! PWM by hand: a light made dim by being on only part of the time.
//!
//! The light is the one of the board, on {{LED}}. Nothing here is special to the chip: the
//! pin is switched by the program itself, a hundred times a second.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};

esp_bootloader_esp_idf::esp_app_desc!();

// One round of on and off lasts this long, in microseconds: a hundredth of a second.
const ROUND: u32 = 10_000;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    loop {
        // Three brightnesses, each for two seconds: on for 5, 30 and 100 percent of the time.
        for percent in [5, 30, 100] {
            let on_for = ROUND * percent / 100;
            for _ in 0..200 {
                led.set_level({{LED_ON}});
                delay.delay_micros(on_for);
                led.set_level({{LED_OFF}});
                delay.delay_micros(ROUND - on_for);
            }
        }
    }
}
