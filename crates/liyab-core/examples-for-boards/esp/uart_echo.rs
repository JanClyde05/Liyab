//! UART: two wires, one byte at a time.
//!
//! Wiring: one wire from {{TX}} to {{RX}}, so that the board hears itself. This is a second
//! serial port: the one to your computer stays free for println.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    main,
    uart::{Config, Uart},
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    // Both ends must agree on the speed: 115200 bits a second here.
    let mut uart = Uart::new(peripherals.UART1, Config::default().with_baudrate(115200))
        .unwrap()
        .with_rx(peripherals.{{RX}})
        .with_tx(peripherals.{{TX}});

    let mut number: u8 = 0;
    loop {
        let sent = [b'A' + number % 26];
        let _ = uart.write(&sent);
        let _ = uart.flush();
        delay.delay_millis(10);

        // What has arrived waits in a small buffer of the chip until it is read.
        let mut got = [0u8; 8];
        if uart.read_ready() {
            match uart.read(&mut got) {
                Ok(count) => println!("sent {:?}, heard {:?}", sent[0] as char, &got[..count]),
                Err(error) => println!("could not read: {:?}", error),
            }
        } else {
            println!("sent {:?}, heard nothing: is the wire in?", sent[0] as char);
        }
        number = number.wrapping_add(1);
        delay.delay_millis(1000);
    }
}
