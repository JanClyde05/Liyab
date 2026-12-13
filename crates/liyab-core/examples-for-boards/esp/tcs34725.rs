//! A colour sensor (TCS34725): how much red, green and blue.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VIN on 3V3, GND on GND. Hold something coloured
//! a centimetre in front of it.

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

const SENSOR: u8 = 0x29;
// Every register number is sent with this bit set: it marks the byte as a command.
const COMMAND: u8 = 0x80;
const ENABLE: u8 = 0x00;
const TIME: u8 = 0x01;
const GAIN: u8 = 0x0F;
// With this bit as well, the sensor moves on by itself to the registers that follow.
const READINGS: u8 = 0x20 | 0x14;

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

    let _ = i2c.write(SENSOR, &[COMMAND | ENABLE, 0x01]); // power on
    delay.delay_millis(3);
    let _ = i2c.write(SENSOR, &[COMMAND | ENABLE, 0x03]); // and measure
    let _ = i2c.write(SENSOR, &[COMMAND | TIME, 0xD5]); // gather light for 100 ms
    let _ = i2c.write(SENSOR, &[COMMAND | GAIN, 0x01]); // four times as sensitive

    loop {
        delay.delay_millis(500);
        let mut raw = [0u8; 8];
        if i2c.write_read(SENSOR, &[COMMAND | READINGS], &mut raw).is_err() {
            println!("the sensor does not answer: check the wires");
            continue;
        }
        // Four numbers of sixteen bits, the low byte first: all light, red, green, blue.
        let word = |at: usize| u16::from_le_bytes([raw[at], raw[at + 1]]) as u32;
        let (all, red, green, blue) = (word(0), word(2), word(4), word(6));
        if all == 0 {
            println!("too dark to tell");
            continue;
        }
        // Each colour as its share of all the light.
        println!("red {} %  green {} %  blue {} %", red * 100 / all, green * 100 / all, blue * 100 / all);
    }
}
