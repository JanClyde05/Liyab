//! Carbon dioxide by infrared (MH-Z19): a question of nine bytes, an answer of nine.
//!
//! Wiring: Vin on 5V, GND on GND, TX of the sensor on {{RX}}, RX of the sensor on {{TX}}. Its
//! signals are 3.3 V. It needs three minutes after power on before its readings are true.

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

const READ_CO2: [u8; 9] = [0xFF, 0x01, 0x86, 0, 0, 0, 0, 0, 0x79];

/// The last byte of a message: the seven before it added up, turned over, plus one.
fn check(message: &[u8; 9]) -> u8 {
    let sum = message[1..8].iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte));
    (!sum).wrapping_add(1)
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut uart = Uart::new(peripherals.UART1, Config::default().with_baudrate(9600))
        .unwrap()
        .with_rx(peripherals.{{RX}})
        .with_tx(peripherals.{{TX}});

    loop {
        delay.delay_millis(5000);
        // Throw away anything left over from before, then ask.
        let mut old = [0u8; 16];
        while uart.read_ready() {
            let _ = uart.read(&mut old);
        }
        let _ = uart.write(&READ_CO2);
        let _ = uart.flush();
        delay.delay_millis(100);

        let mut answer = [0u8; 9];
        let mut have = 0;
        while have < answer.len() && uart.read_ready() {
            if let Ok(count) = uart.read(&mut answer[have..]) {
                have += count;
            }
        }
        if have < answer.len() {
            println!("the sensor did not answer: check the wires");
            continue;
        }
        if answer[0] != 0xFF || answer[1] != 0x86 || check(&answer) != answer[8] {
            println!("an answer arrived damaged");
            continue;
        }
        println!("{} ppm", u16::from_be_bytes([answer[2], answer[3]]));
    }
}
