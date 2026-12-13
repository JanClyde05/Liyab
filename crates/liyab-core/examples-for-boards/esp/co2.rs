//! Carbon dioxide (SCD40): how stale the air of a room is.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VDD on 3V3, GND on GND. The first reading comes
//! five seconds after power on.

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

const SENSOR: u8 = 0x62;
const KEEP_MEASURING: [u8; 2] = [0x21, 0xB1];
const SEND_THE_READING: [u8; 2] = [0xEC, 0x05];

/// The check byte after every two bytes.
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

    delay.delay_millis(1000);
    if i2c.write(SENSOR, &KEEP_MEASURING).is_err() {
        println!("the sensor does not answer: check the wires");
    }

    loop {
        // It has a new reading every five seconds.
        delay.delay_millis(5000);
        let mut raw = [0u8; 9];
        if i2c.write(SENSOR, &SEND_THE_READING).is_err() {
            continue;
        }
        delay.delay_millis(1);
        if i2c.read(SENSOR, &mut raw).is_err() {
            continue;
        }
        // Three numbers, each of two bytes and a check.
        if (0..3).any(|n| crc8(&raw[n * 3..n * 3 + 2]) != raw[n * 3 + 2]) {
            println!("a reading arrived damaged");
            continue;
        }
        let word = |n: usize| u16::from_be_bytes([raw[n * 3], raw[n * 3 + 1]]);
        let co2 = word(0);
        let celsius = -45.0 + 175.0 * word(1) as f32 / 65535.0;
        let humidity = 100.0 * word(2) as f32 / 65535.0;
        let air = match co2 {
            0..=800 => "fresh",
            801..=1200 => "used",
            _ => "stale: open a window",
        };
        println!("{} ppm ({}), {:.1} degrees, {:.0} %", co2, air, celsius, humidity);
    }
}
