//! Temperature, humidity and pressure (BME280), read with a crate.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VIN on 3V3, GND on GND. The crate `bme280` holds
//! the long sums of the datasheet, so the sketch does not have to.

#![no_std]
#![no_main]

use bme280::i2c::BME280;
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
    let mut delay = Delay::new();
    let i2c = I2c::new(
        peripherals.I2C0,
        Config::default().with_frequency(Rate::from_khz(100)),
    )
    .unwrap()
    .with_sda(peripherals.{{SDA}})
    .with_scl(peripherals.{{SCL}});

    // new_primary is the address 0x76, which most small boards have. new_secondary is 0x77.
    let mut sensor = BME280::new_primary(i2c);
    if sensor.init(&mut delay).is_err() {
        println!("no BME280 at 0x76: check the wires, or try new_secondary");
    }

    loop {
        match sensor.measure(&mut delay) {
            Ok(air) => println!(
                "{:.1} degrees, {:.0} %, {:.1} hPa",
                air.temperature,
                air.humidity,
                air.pressure / 100.0
            ),
            Err(_) => println!("no reading"),
        }
        delay.delay_millis(2000);
    }
}
