//! Scanning the I2C bus: who is there?
//!
//! Wiring: SDA of every device on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND.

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
        println!("Looking for devices...");
        let mut found = 0;
        // The addresses a device may have run from 0x08 to 0x77.
        for address in 0x08..=0x77u8 {
            // A device that is there answers to its address. Nobody answers to an empty one.
            if i2c.read(address, &mut [0u8]).is_ok() {
                println!("  one at {:#04x}", address);
                found += 1;
            }
        }
        println!("{} found", found);
        delay.delay_millis(3000);
    }
}
