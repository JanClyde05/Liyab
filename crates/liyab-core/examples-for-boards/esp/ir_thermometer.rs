//! A thermometer that does not touch (MLX90614).
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VIN on 3V3, GND on GND. Point its window at
//! what you want to measure, from a few centimetres.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    i2c::master::{Config, I2c},
    main,
    time::Rate,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

const SENSOR: u8 = 0x5A;
const ITSELF: u8 = 0x06;
const WHAT_IT_SEES: u8 = 0x07;

/// A temperature register: two bytes, low first, in steps of a fiftieth of a kelvin.
fn celsius(i2c: &mut I2c<'_, esp_hal::Blocking>, register: u8) -> Option<f32> {
    let mut raw = [0u8; 3]; // the third byte is a check, not used here
    i2c.write_read(SENSOR, &[register], &mut raw).ok()?;
    let kelvin = u16::from_le_bytes([raw[0], raw[1]]) as f32 * 0.02;
    Some(kelvin - 273.15)
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut i2c = I2c::new(
        peripherals.I2C0,
        Config::default().with_frequency(Rate::from_khz(100)),
    )
    .unwrap()
    .with_sda(peripherals.{{SDA}})
    .with_scl(peripherals.{{SCL}});

    loop {
        match (celsius(&mut i2c, WHAT_IT_SEES), celsius(&mut i2c, ITSELF)) {
            (Some(seen), Some(own)) => println!("it sees {:.1} degrees, and is itself at {:.1}", seen, own),
            _ => println!("the sensor does not answer: check the wires"),
        }
        delay.delay_millis(500);
    }
}
