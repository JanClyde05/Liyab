//! A compass (QMC5883L): where north is.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND. Keep it flat, and away
//! from motors, speakers and steel. Boards sold as HMC5883L (GY-271) mostly carry this chip.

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
use micromath::F32Ext;

esp_bootloader_esp_idf::esp_app_desc!();

const SENSOR: u8 = 0x0D;
const READINGS: u8 = 0x00;
const SETTINGS: u8 = 0x09;
const RESET_PERIOD: u8 = 0x0B;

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

    let _ = i2c.write(SENSOR, &[RESET_PERIOD, 0x01]);
    // Keep measuring, 200 times a second, up to 8 gauss.
    let _ = i2c.write(SENSOR, &[SETTINGS, 0b0001_1101]);

    loop {
        delay.delay_millis(250);
        let mut raw = [0u8; 6];
        if i2c.write_read(SENSOR, &[READINGS], &mut raw).is_err() {
            println!("the compass does not answer: check the wires");
            continue;
        }
        let x = i16::from_le_bytes([raw[0], raw[1]]) as f32;
        let y = i16::from_le_bytes([raw[2], raw[3]]) as f32;
        // The field lies along the ground towards north. The angle between it and the
        // board's own x direction is the heading.
        let mut heading = y.atan2(x).to_degrees();
        if heading < 0.0 {
            heading += 360.0;
        }
        println!("heading {:.0} degrees", heading);
    }
}
