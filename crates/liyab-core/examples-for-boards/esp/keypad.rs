//! A keypad: buttons in rows and columns.
//!
//! Wiring for four buttons in a square: the two rows on {{PIN_A}} and {{PIN_B}}, the two
//! columns on {{PIN_C}} and {{PIN_D}}. Each button joins its row to its column. A 4 by 4
//! keypad is the same with four pins each way.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{DriveMode, Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

const KEYS: [[char; 2]; 2] = [['1', '2'], ['3', '4']];

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    // A row is pulled low when it is its turn, and let go otherwise. Open drain, so that two
    // keys held at once cannot join a high row to a low one.
    let row = OutputConfig::default().with_drive_mode(DriveMode::OpenDrain);
    let mut rows = [
        Output::new(peripherals.{{PIN_A}}, Level::High, row),
        Output::new(peripherals.{{PIN_B}}, Level::High, row),
    ];
    let column = InputConfig::default().with_pull(Pull::Up);
    let columns = [
        Input::new(peripherals.{{PIN_C}}, column),
        Input::new(peripherals.{{PIN_D}}, column),
    ];

    let mut held: Option<char> = None;
    loop {
        // Ask one row at a time: a column that reads low has its key in this row pressed.
        let mut pressed = None;
        for (r, row) in rows.iter_mut().enumerate() {
            row.set_low();
            delay.delay_micros(50);
            for (c, column) in columns.iter().enumerate() {
                if column.is_low() {
                    pressed = Some(KEYS[r][c]);
                }
            }
            row.set_high();
        }
        if pressed != held {
            if let Some(key) = pressed {
                println!("key {}", key);
            }
            held = pressed;
        }
        delay.delay_millis(20);
    }
}
