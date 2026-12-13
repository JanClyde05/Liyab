//! Modules with a threshold: flame, obstacle, line, sound and rain.
//!
//! These boards carry a small blue screw and two lights. The screw sets a limit, and the
//! pin marked DO says whether the sensor is past it. Wiring: VCC on 3V3, GND on GND, DO on
//! {{PIN_A}}. Most of them pull DO low when they see what they look for.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
    time::Instant,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    let module = Input::new(peripherals.{{PIN_A}}, InputConfig::default().with_pull(Pull::Up));

    let mut seen_since: Option<Instant> = None;
    loop {
        let seen = module.is_low();
        match (seen, seen_since) {
            (true, None) => {
                seen_since = Some(Instant::now());
                led.set_level({{LED_ON}});
                println!("it sees something");
            }
            (false, Some(since)) => {
                // A clap lasts a few milliseconds, a flame for as long as it burns.
                println!("gone after {} ms", since.elapsed().as_millis());
                seen_since = None;
                led.set_level({{LED_OFF}});
            }
            _ => {}
        }
        delay.delay_millis(1);
    }
}
