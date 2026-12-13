//! A sixteen-bit converter (ADS1115): four voltages, measured finely.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VDD on 3V3, GND on GND, ADDR on GND. What you
//! measure goes on A0 to A3, and must stay between 0 V and 3.3 V.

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

const SENSOR: u8 = 0x48;
const RESULT: u8 = 0x00;
const SETTINGS: u8 = 0x01;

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
        for input in 0..4u8 {
            // Sixteen bits of settings: measure once, this input against ground, a range
            // of 4.096 V, 128 readings a second.
            let high = 0b1100_0011 | input << 4;
            let low = 0b1000_0011;
            if i2c.write(SENSOR, &[SETTINGS, high, low]).is_err() {
                println!("the converter does not answer: check the wires");
                break;
            }
            delay.delay_millis(10);

            let mut raw = [0u8; 2];
            let _ = i2c.write_read(SENSOR, &[RESULT], &mut raw);
            // 32768 steps for 4096 millivolts: each step is an eighth of a millivolt.
            let millivolts = i16::from_be_bytes(raw) as i32 / 8;
            println!("A{}: {} mV", input, millivolts);
        }
        println!();
        delay.delay_millis(1000);
    }
}
