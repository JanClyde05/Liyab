//! Millivolts: a reading the factory's own measurements have corrected.
//!
//! Wiring for a battery of up to 6.6 V: a 100 kilohm resistor from the battery's plus to
//! {{ANALOG}}, another 100 kilohm from {{ANALOG}} to GND, and the battery's minus on GND. The
//! two resistors halve the voltage, so that the pin never sees more than 3.3 V.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    analog::adc::{Adc, AdcCalLine, AdcConfig, Attenuation},
    delay::Delay,
    main,
    peripherals::ADC1,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

// The top and the bottom resistor of the divider, in ohms.
const TOP: u32 = 100_000;
const BOTTOM: u32 = 100_000;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    // With a calibration the converter answers in millivolts and not in steps.
    let mut config = AdcConfig::new();
    let mut pin = config
        .enable_pin_with_cal::<_, AdcCalLine<ADC1<'_>>>(peripherals.{{ANALOG}}, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, config);

    loop {
        // Sixteen readings, added up and shared out, are steadier than one.
        let mut sum: u32 = 0;
        for _ in 0..16 {
            sum += nb::block!(adc.read_oneshot(&mut pin)).unwrap() as u32;
        }
        let at_the_pin = sum / 16;
        let battery = at_the_pin * (TOP + BOTTOM) / BOTTOM;
        println!("{} mV at the pin, {} mV at the battery", at_the_pin, battery);
        delay.delay_millis(1000);
    }
}
