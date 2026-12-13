//! Hello: the chip writes to the computer.
//!
//! Open the serial monitor at the bottom to read what it says.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{delay::Delay, main};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    let mut count: u32 = 0;
    loop {
        println!("Hello from the {{CHIP}}. I have said this {} times.", count);
        count += 1;
        delay.delay_millis(1000);
    }
}
