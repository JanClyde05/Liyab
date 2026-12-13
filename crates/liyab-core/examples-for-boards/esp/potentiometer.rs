//! A knob: a potentiometer sets how fast the light blinks.
//!
//! Wiring: the middle leg of the potentiometer on {{ANALOG}}, the outer legs on 3V3 and GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    analog::adc::{Adc, AdcConfig, Attenuation},
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    let mut config = AdcConfig::new();
    let mut knob = config.enable_pin(peripherals.{{ANALOG}}, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, config);

    loop {
        let raw: u16 = nb::block!(adc.read_oneshot(&mut knob)).unwrap();
        // From a reading of 0 to {{ADC_MAX}}, to a wait of 50 to 1000 milliseconds.
        let wait = 50 + raw as u32 * 950 / {{ADC_MAX}};
        led.toggle();
        delay.delay_millis(wait);
    }
}
