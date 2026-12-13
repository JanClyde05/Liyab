//! Dust in the air (PMS5003): fine particles, in micrograms a cubic metre.
//!
//! Wiring: VCC on 5V (its fan needs it), GND on GND, TX of the sensor on {{RX}}. Its TX is a
//! 3.3 V signal, so it may go straight to the pin.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    main,
    uart::{Config, Uart},
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let mut uart = Uart::new(peripherals.UART1, Config::default().with_baudrate(9600))
        .unwrap()
        .with_rx(peripherals.{{RX}})
        .with_tx(peripherals.{{TX}});

    // The sensor sends a frame about once a second: two bytes that mark the start, a
    // length, thirteen numbers of two bytes, and a sum of everything before.
    let mut frame = [0u8; 32];
    let mut have = 0;
    loop {
        let mut byte = [0u8];
        if uart.read(&mut byte).is_err() {
            continue;
        }
        // Wait for the two marks, 0x42 then 0x4D, before collecting.
        let expected = match have {
            0 => Some(0x42),
            1 => Some(0x4D),
            _ => None,
        };
        if expected.is_some_and(|mark| mark != byte[0]) {
            have = 0;
            continue;
        }
        frame[have] = byte[0];
        have += 1;
        if have < frame.len() {
            continue;
        }
        have = 0;

        let sum: u16 = frame[..30].iter().map(|byte| *byte as u16).sum();
        if sum != u16::from_be_bytes([frame[30], frame[31]]) {
            println!("a frame arrived damaged");
            continue;
        }
        let number = |at: usize| u16::from_be_bytes([frame[at], frame[at + 1]]);
        // PM2.5 is the dust fine enough to reach the lungs. Below 12 is clean air.
        println!("PM1.0 {}  PM2.5 {}  PM10 {}", number(10), number(12), number(14));
    }
}
