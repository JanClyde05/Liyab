//! Soil moisture: how wet the soil is, from 0 to 100.
//!
//! Wiring: a capacitive soil moisture sensor with VCC on 3V3, GND on GND and AOUT on
//! {{ANALOG}}. It reads high in dry air and lower the wetter it is.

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

// What your own sensor reads in dry air and in a glass of water. Measure, then put them here.
const DRY: i32 = {{ADC_MAX}} * 70 / 100;
const WET: i32 = {{ADC_MAX}} * 30 / 100;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    let mut config = AdcConfig::new();
    let mut sensor = config.enable_pin(peripherals.{{ANALOG}}, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, config);

    loop {
        let raw = nb::block!(adc.read_oneshot(&mut sensor)).unwrap() as i32;
        // Where the reading lies between dry and wet, kept within 0 and 100.
        let percent = ((DRY - raw) * 100 / (DRY - WET)).clamp(0, 100);
        println!("raw {}  moisture {} %", raw, percent);
        delay.delay_millis(2000);
    }
}
