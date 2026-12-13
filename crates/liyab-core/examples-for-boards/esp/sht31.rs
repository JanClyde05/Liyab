//! Temperature and humidity over I2C (SHT31), with a check on every reading.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VIN on 3V3, GND on GND.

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

const SENSOR: u8 = 0x44;
const MEASURE: [u8; 2] = [0x24, 0x00];

/// The check byte the sensor adds after every two bytes.
fn crc8(bytes: &[u8]) -> u8 {
    let mut crc = 0xFFu8;
    for byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { crc << 1 ^ 0x31 } else { crc << 1 };
        }
    }
    crc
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
        delay.delay_millis(2000);
        // Ask for one measurement, give it time, then collect six bytes.
        let mut raw = [0u8; 6];
        if i2c.write(SENSOR, &MEASURE).is_err() {
            println!("the sensor does not answer: check the wires");
            continue;
        }
        delay.delay_millis(20);
        if i2c.read(SENSOR, &mut raw).is_err() {
            println!("it did not send its reading");
            continue;
        }
        if crc8(&raw[0..2]) != raw[2] || crc8(&raw[3..5]) != raw[5] {
            println!("a reading arrived damaged");
            continue;
        }
        let t = u16::from_be_bytes([raw[0], raw[1]]) as f32;
        let h = u16::from_be_bytes([raw[3], raw[4]]) as f32;
        // The sums are from the datasheet: the full range of sixteen bits is spread over
        // 175 degrees and over 100 percent.
        let celsius = -45.0 + 175.0 * t / 65535.0;
        let humidity = 100.0 * h / 65535.0;
        println!("{:.1} degrees, {:.0} %", celsius, humidity);
    }
}
