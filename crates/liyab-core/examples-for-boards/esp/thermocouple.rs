//! A thermocouple (MAX6675): temperatures up to 1000 degrees.
//!
//! Wiring: SCK on {{SCK}}, SO on {{MISO}}, CS on {{CS}}, VCC on 3V3, GND on GND. The
//! thermocouple's red wire goes to the screw marked +.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
    spi::{
        master::{Config, Spi},
        Mode,
    },
    time::Rate,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut spi = Spi::new(
        peripherals.SPI2,
        Config::default()
            .with_frequency(Rate::from_khz(1000))
            .with_mode(Mode::_0),
    )
    .unwrap()
    .with_sck(peripherals.{{SCK}})
    .with_mosi(peripherals.{{MOSI}})
    .with_miso(peripherals.{{MISO}});
    // Chip select: low while this chip is being spoken to, high otherwise.
    let mut cs = Output::new(peripherals.{{CS}}, Level::High, OutputConfig::default());

    loop {
        // The chip needs a quarter of a second for each measurement.
        delay.delay_millis(300);
        let mut raw = [0u8; 2];
        cs.set_low();
        let read = spi.read(&mut raw);
        cs.set_high();
        if read.is_err() {
            println!("could not read");
            continue;
        }
        let bits = u16::from_be_bytes(raw);
        if bits & 0b100 != 0 {
            println!("no thermocouple on the screws");
            continue;
        }
        // Twelve bits from bit 3 up, in quarters of a degree.
        let quarters = bits >> 3;
        println!("{}.{:02} degrees", quarters / 4, quarters % 4 * 25);
    }
}
