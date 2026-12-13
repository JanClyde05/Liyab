//! A real-time clock (DS3231): the date and the time, kept by a coin cell.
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

const CLOCK: u8 = 0x68;

// To set the clock: put the time here, make SET true, upload once, then make it false and
// upload again. Year without the century, month, day, weekday (1 to 7), hour, minute, second.
const SET: bool = false;
const NOW: [u8; 7] = [26, 12, 13, 7, 14, 30, 0];

// The clock keeps each number as two decimal figures, four bits each.
fn from_bcd(byte: u8) -> u8 {
    (byte >> 4) * 10 + (byte & 0x0F)
}

fn to_bcd(number: u8) -> u8 {
    number / 10 << 4 | number % 10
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

    if SET {
        let [year, month, day, weekday, hour, minute, second] = NOW.map(to_bcd);
        // From register 0 upwards: second, minute, hour, weekday, day, month, year.
        let _ = i2c.write(CLOCK, &[0x00, second, minute, hour, weekday, day, month, year]);
        println!("The clock is set.");
    }

    loop {
        let mut raw = [0u8; 7];
        match i2c.write_read(CLOCK, &[0x00], &mut raw) {
            Ok(()) => {
                let [second, minute, hour, _weekday, day, month, year] = raw.map(from_bcd);
                println!("20{:02}-{:02}-{:02} {:02}:{:02}:{:02}", year, month, day, hour, minute, second);
            }
            Err(_) => println!("the clock does not answer: check the wires"),
        }
        delay.delay_millis(1000);
    }
}
