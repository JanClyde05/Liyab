//! A thermistor: from a resistance to a temperature.
//!
//! Wiring: a 10 kilohm resistor from 3V3 to {{ANALOG}}, and a 10 kilohm NTC thermistor
//! (B 3950) from {{ANALOG}} to GND.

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
use micromath::F32Ext;

esp_bootloader_esp_idf::esp_app_desc!();

const SUPPLY: f32 = 3300.0; // millivolts on the 3V3 pin
const FIXED: f32 = 10_000.0; // the resistor to 3V3, in ohms
const AT_25: f32 = 10_000.0; // the thermistor at 25 degrees, in ohms
const B: f32 = 3950.0; // how steeply it changes, from its datasheet

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    let mut config = AdcConfig::new();
    let mut pin = config
        .enable_pin_with_cal::<_, AdcCalLine<ADC1<'_>>>(peripherals.{{ANALOG}}, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, config);

    loop {
        let millivolts = nb::block!(adc.read_oneshot(&mut pin)).unwrap() as f32;
        // The two resistors share the supply: from the voltage, the resistance.
        let ohms = FIXED * millivolts / (SUPPLY - millivolts);
        // From the resistance, the temperature in kelvin, then in degrees Celsius.
        let kelvin = 1.0 / (1.0 / 298.15 + (ohms / AT_25).ln() / B);
        let celsius = kelvin - 273.15;
        println!("{:.0} ohms, {:.1} degrees", ohms, celsius);
        delay.delay_millis(1000);
    }
}
