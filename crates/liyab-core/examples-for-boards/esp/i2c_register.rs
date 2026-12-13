//! Reading a register of a sensor, and writing one.
//!
//! Wiring: an MPU-6050 with SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND. Any I2C
//! part works the same way: only the address and the numbers of the registers change.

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

// From the datasheet of the part: its address, and where its registers are.
const SENSOR: u8 = 0x68;
const WHO_AM_I: u8 = 0x75;
const POWER: u8 = 0x6B;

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
        // Reading: say which register, then read. write_read does both without letting go
        // of the bus in between.
        let mut answer = [0u8];
        match i2c.write_read(SENSOR, &[WHO_AM_I], &mut answer) {
            Ok(()) => println!("it says it is {:#04x}", answer[0]),
            Err(error) => println!("no answer: {:?}", error),
        }

        // Writing: the number of the register, then what goes in it. Nought here wakes the
        // sensor, which sleeps after power on.
        if i2c.write(SENSOR, &[POWER, 0x00]).is_ok() {
            let _ = i2c.write_read(SENSOR, &[POWER], &mut answer);
            println!("its power register now holds {:#04x}", answer[0]);
        }
        delay.delay_millis(2000);
    }
}
