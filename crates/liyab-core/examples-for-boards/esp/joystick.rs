//! A joystick: two knobs under one stick, and a button.
//!
//! Wiring: VRx on {{ANALOG}}, VRy on {{ANALOG_B}}, SW on {{PIN_A}}, +5V of the module on 3V3
//! (not on 5 V: its outputs go as high as its supply), GND on GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    analog::adc::{Adc, AdcConfig, Attenuation},
    delay::Delay,
    gpio::{Input, InputConfig, Pull},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// A reading as a place from -100 to 100, with the middle at nought.
fn place(raw: u16) -> i32 {
    let middle = {{ADC_MAX}} / 2;
    (raw as i32 - middle) * 100 / middle
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let button = Input::new(peripherals.{{PIN_A}}, InputConfig::default().with_pull(Pull::Up));

    let mut config = AdcConfig::new();
    let mut across = config.enable_pin(peripherals.{{ANALOG}}, Attenuation::_11dB);
    let mut along = config.enable_pin(peripherals.{{ANALOG_B}}, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, config);

    loop {
        let x = place(nb::block!(adc.read_oneshot(&mut across)).unwrap());
        let y = place(nb::block!(adc.read_oneshot(&mut along)).unwrap());
        let pressed = button.is_low();
        println!("x {:4}  y {:4}  pressed {}", x, y, pressed);
        delay.delay_millis(200);
    }
}
