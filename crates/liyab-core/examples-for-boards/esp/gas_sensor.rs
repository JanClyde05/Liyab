//! A gas sensor (MQ-2): an alarm when the air changes.
//!
//! Wiring: VCC of the module on 5V, GND on GND. Its AO can reach 5 V, which a pin must never
//! see: put a 10 kilohm resistor from AO to {{ANALOG}} and a 20 kilohm from {{ANALOG}} to GND.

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

// How far above the clean air a reading must be to count, as a share of the full range.
const MARGIN: u32 = {{ADC_MAX}} * 15 / 100;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut alarm = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    let mut config = AdcConfig::new();
    let mut sensor = config.enable_pin(peripherals.{{ANALOG}}, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, config);

    // The heater inside needs time before the readings mean anything.
    for left in (1..=20).rev() {
        println!("warming up, {} s", left);
        delay.delay_millis(1000);
    }
    let clean = nb::block!(adc.read_oneshot(&mut sensor)).unwrap() as u32;
    println!("clean air reads {}", clean);

    loop {
        let now = nb::block!(adc.read_oneshot(&mut sensor)).unwrap() as u32;
        if now > clean + MARGIN {
            alarm.set_level({{LED_ON}});
            println!("{}: gas or smoke!", now);
        } else {
            alarm.set_level({{LED_OFF}});
            println!("{}", now);
        }
        delay.delay_millis(500);
    }
}
