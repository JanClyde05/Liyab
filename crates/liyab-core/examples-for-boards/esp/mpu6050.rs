//! An accelerometer and gyroscope (MPU-6050): which way is down, and how fast it turns.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND.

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

const SENSOR: u8 = 0x68;
const POWER: u8 = 0x6B;
const FIRST_READING: u8 = 0x3B;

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

    // It sleeps after power on. Nought in its power register wakes it.
    let _ = i2c.write(SENSOR, &[POWER, 0x00]);
    delay.delay_millis(100);

    loop {
        // Fourteen bytes in a row: three of acceleration, the temperature, three of turning.
        let mut raw = [0u8; 14];
        if i2c.write_read(SENSOR, &[FIRST_READING], &mut raw).is_err() {
            println!("the sensor does not answer: check the wires");
            delay.delay_millis(1000);
            continue;
        }
        let word = |at: usize| i16::from_be_bytes([raw[at], raw[at + 1]]) as f32;
        // 16384 steps are the pull of the earth. 131 steps are one degree a second.
        let (ax, ay, az) = (word(0) / 16384.0, word(2) / 16384.0, word(4) / 16384.0);
        let (gx, gy, gz) = (word(8) / 131.0, word(10) / 131.0, word(12) / 131.0);
        println!("pull {:5.2} {:5.2} {:5.2} g   turning {:6.1} {:6.1} {:6.1} degrees a second", ax, ay, az, gx, gy, gz);
        delay.delay_millis(200);
    }
}
