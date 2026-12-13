//! A relay: a small pin switches a large load.
//!
//! Wiring for a relay module: IN on {{PIN_A}}, VCC on 5V, GND on GND. The button is the one
//! marked BOOT. Many modules switch on when IN is low: if yours clicks the wrong way round,
//! swap ON and OFF below.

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

const ON: Level = Level::High;
const OFF: Level = Level::Low;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut relay = Output::new(peripherals.{{PIN_A}}, OFF, OutputConfig::default());
    let button = Input::new(peripherals.{{BUTTON}}, InputConfig::default().with_pull(Pull::Up));

    let mut closed = false;
    loop {
        if button.is_low() {
            closed = !closed;
            relay.set_level(if closed { ON } else { OFF });
            println!("the relay is {}", if closed { "closed" } else { "open" });
            // Wait until the button is let go, so that one press switches once.
            while button.is_low() {
                delay.delay_millis(10);
            }
        }
        delay.delay_millis(10);
    }
}
