//! Switches of other kinds: a magnet, a tilt, a touch, each read like a button.
//!
//! Wiring: a reed switch or a tilt switch between {{PIN_A}} and GND. A hall module such as
//! the KY-003 also pulls its output low: its signal goes on {{PIN_A}}, + on 3V3, - on GND. A
//! touch pad such as the TTP223 is high when touched: for it, set CLOSED_IS_LOW to false.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

const CLOSED_IS_LOW: bool = true;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    // The pull inside the chip holds the pin where an open switch leaves it.
    let pull = if CLOSED_IS_LOW { Pull::Up } else { Pull::Down };
    let sensor = Input::new(peripherals.{{PIN_A}}, InputConfig::default().with_pull(pull));

    let mut was_closed = false;
    let mut times: u32 = 0;
    loop {
        let closed = sensor.is_low() == CLOSED_IS_LOW;
        if closed && !was_closed {
            times += 1;
            println!("closed {} times", times);
        }
        was_closed = closed;
        led.set_level(if closed { {{LED_ON}} } else { {{LED_OFF}} });
        // Thirty milliseconds between looks is also the debounce.
        delay.delay_millis(30);
    }
}
