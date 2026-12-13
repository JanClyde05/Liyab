//! Measuring a voltage: the chip reads how high the voltage on a pin is.
//!
//! Wiring: the middle leg of a potentiometer on {{ANALOG}}, its outer legs on 3V3 and GND.
//! Never put more than 3.3 V on the pin.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    analog::adc::{Adc, AdcConfig, Attenuation},
    delay::Delay,
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    // The converter is told which pin to measure, and how large a voltage to expect.
    let mut config = AdcConfig::new();
    let mut pin = config.enable_pin(peripherals.{{ANALOG}}, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, config);

    loop {
        // A number from 0, for no voltage, to {{ADC_MAX}}, for as much as it can measure.
        let raw: u16 = nb::block!(adc.read_oneshot(&mut pin)).unwrap();
        let percent = raw as u32 * 100 / {{ADC_MAX}};
        println!("raw {} is {} % of full", raw, percent);
        delay.delay_millis(500);
    }
}
