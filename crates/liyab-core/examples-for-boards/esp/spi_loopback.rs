//! SPI loopback: the board talks to itself.
//!
//! Wiring: one wire from {{MOSI}} to {{MISO}}. Nothing else. Take the wire away, and see
//! what the board then reads.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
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

    let mut first: u8 = 0;
    loop {
        // SPI always sends and receives at the same time: for every bit that goes out on
        // MOSI, one comes in on MISO. transfer puts what came in where the data was.
        let sent = [first, first.wrapping_add(1), first.wrapping_add(2), first.wrapping_add(3)];
        let mut data = sent;
        spi.transfer(&mut data).unwrap();
        println!(
            "sent {:02x?}, got {:02x?}: {}",
            sent,
            data,
            if data == sent { "the same" } else { "not the same" }
        );
        first = first.wrapping_add(4);
        delay.delay_millis(1000);
    }
}
