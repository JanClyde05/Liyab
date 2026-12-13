//! Memory that survives power off (AT24C32): counting the starts.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND. The EEPROM on the back of
//! a DS3231 clock module answers at 0x57, a chip on its own at 0x50.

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

const MEMORY: u8 = 0x57;
// Where in the memory the count is kept: two bytes of address, high first.
const PLACE: [u8; 2] = [0x00, 0x00];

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

    // Read four bytes from the place.
    let mut kept = [0u8; 4];
    match i2c.write_read(MEMORY, &PLACE, &mut kept) {
        Ok(()) => {
            let mut starts = u32::from_le_bytes(kept);
            // A memory never written holds all ones: begin from nought.
            if starts == u32::MAX {
                starts = 0;
            }
            starts += 1;
            println!("This board has started {} times.", starts);

            // Write: the place, then the bytes. The chip then needs a moment to burn them
            // in, and does not answer while it does.
            let [a, b, c, d] = starts.to_le_bytes();
            let _ = i2c.write(MEMORY, &[PLACE[0], PLACE[1], a, b, c, d]);
            delay.delay_millis(10);
        }
        Err(_) => println!("the memory does not answer: check the wires and the address"),
    }

    loop {
        delay.delay_millis(1000);
    }
}
