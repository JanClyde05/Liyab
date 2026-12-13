//! A light meter (BH1750): light in lux.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND, ADDR left open.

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

const SENSOR: u8 = 0x23;
const POWER_ON: u8 = 0x01;
const KEEP_MEASURING: u8 = 0x10; // one reading every 120 ms, to one lux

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

    // This part has no registers: a single byte is an order.
    let _ = i2c.write(SENSOR, &[POWER_ON]);
    let _ = i2c.write(SENSOR, &[KEEP_MEASURING]);
    delay.delay_millis(180);

    loop {
        let mut raw = [0u8; 2];
        match i2c.read(SENSOR, &mut raw) {
            // Two bytes, the high one first. The datasheet says: divide by 1.2 for lux.
            Ok(()) => println!("{} lux", u16::from_be_bytes(raw) as u32 * 10 / 12),
            Err(_) => println!("the sensor does not answer: check the wires"),
        }
        delay.delay_millis(500);
    }
}
