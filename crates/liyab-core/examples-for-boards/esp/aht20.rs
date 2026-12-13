//! Temperature and humidity over I2C (AHT20): two readings of twenty bits.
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

const SENSOR: u8 = 0x38;
const SET_UP: [u8; 3] = [0xBE, 0x08, 0x00];
const MEASURE: [u8; 3] = [0xAC, 0x33, 0x00];
const BUSY: u8 = 0x80;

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

    delay.delay_millis(40);
    let _ = i2c.write(SENSOR, &SET_UP);
    delay.delay_millis(10);

    loop {
        delay.delay_millis(2000);
        let mut raw = [0u8; 6];
        if i2c.write(SENSOR, &MEASURE).is_err() {
            println!("the sensor does not answer: check the wires");
            continue;
        }
        delay.delay_millis(80);
        if i2c.read(SENSOR, &mut raw).is_err() || raw[0] & BUSY != 0 {
            println!("it was not ready");
            continue;
        }
        // Byte 3 is shared: its upper half ends the humidity, its lower half begins the
        // temperature.
        let h = (raw[1] as u32) << 12 | (raw[2] as u32) << 4 | (raw[3] as u32) >> 4;
        let t = (raw[3] as u32 & 0x0F) << 16 | (raw[4] as u32) << 8 | raw[5] as u32;
        let full = (1u32 << 20) as f32;
        let humidity = h as f32 * 100.0 / full;
        let celsius = t as f32 * 200.0 / full - 50.0;
        println!("{:.1} degrees, {:.0} %", celsius, humidity);
    }
}
