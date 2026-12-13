//! An LED of your own: a light on the breadboard, and its resistor.
//!
//! Wiring: {{PIN_A}} to a 220 ohm resistor, the resistor to the long leg of the LED, the
//! short leg to GND. Never an LED without a resistor.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    // This LED is between the pin and ground, so it lights when the pin is high.
    let mut led = Output::new(peripherals.{{PIN_A}}, Level::Low, OutputConfig::default());

    loop {
        // Three short flashes and a pause.
        for _ in 0..3 {
            led.set_high();
            delay.delay_millis(120);
            led.set_low();
            delay.delay_millis(120);
        }
        delay.delay_millis(800);
    }
}
