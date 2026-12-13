//! A light sensor: the light of the board comes on when the room goes dark.
//!
//! Wiring: a light-dependent resistor from 3V3 to {{ANALOG}}, and a 10 kilohm resistor from
//! {{ANALOG}} to GND. More light gives a higher voltage on the pin.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    analog::adc::{Adc, AdcConfig, Attenuation},
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

// Below this share of the full reading the room counts as dark, above the other as light.
const DARK: u32 = 30;
const LIGHT: u32 = 40;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    let mut config = AdcConfig::new();
    let mut sensor = config.enable_pin(peripherals.{{ANALOG}}, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, config);

    loop {
        let raw: u16 = nb::block!(adc.read_oneshot(&mut sensor)).unwrap();
        let percent = raw as u32 * 100 / {{ADC_MAX}};
        // Two limits and not one: between them nothing changes, so the light cannot flicker.
        if percent < DARK {
            led.set_level({{LED_ON}});
        } else if percent > LIGHT {
            led.set_level({{LED_OFF}});
        }
        println!("light {} %", percent);
        delay.delay_millis(200);
    }
}
