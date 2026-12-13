//! Current and power (INA219): how much a circuit draws.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND. The supply of the thing
//! you measure goes into VIN+ and comes out of VIN- to that thing: the current passes
//! through the small resistor on the board.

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

const SENSOR: u8 = 0x40;
const ACROSS_THE_RESISTOR: u8 = 0x01;
const SUPPLY: u8 = 0x02;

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
        let mut raw = [0u8; 2];
        if i2c.write_read(SENSOR, &[SUPPLY], &mut raw).is_err() {
            println!("the sensor does not answer: check the wires");
            delay.delay_millis(1000);
            continue;
        }
        // The top thirteen bits count in steps of 4 millivolts.
        let millivolts = (u16::from_be_bytes(raw) >> 3) as i32 * 4;

        let _ = i2c.write_read(SENSOR, &[ACROSS_THE_RESISTOR], &mut raw);
        // Steps of 10 microvolts across a resistor of 0.1 ohm: each step is 0.1 milliamp.
        let tenths_of_a_milliamp = i16::from_be_bytes(raw) as i32;
        let milliamps = tenths_of_a_milliamp / 10;

        // Power is voltage times current.
        let milliwatts = millivolts * milliamps / 1000;
        println!("{} mV, {} mA, {} mW", millivolts, milliamps, milliwatts);
        delay.delay_millis(1000);
    }
}
