//! A load cell with an HX711: weighing.
//!
//! Wiring: the load cell's four wires on the HX711 board (red E+, black E-, white A-,
//! green A+), then VCC on 3V3, GND on GND, DT on {{PIN_A}} and SCK on {{PIN_B}}.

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

// How many steps one gram is worth. Put a known weight on, and work it out for your cell.
const STEPS_A_GRAM: i32 = 420;

/// One reading: twenty-four bits, clocked out one at a time, highest first.
fn read(data: &Input<'_>, clock: &mut Output<'_>, delay: &Delay) -> i32 {
    // The chip holds DT high until a reading is ready.
    while data.is_high() {}
    let mut value: u32 = 0;
    for _ in 0..24 {
        clock.set_high();
        delay.delay_micros(1);
        value = value << 1 | data.is_high() as u32;
        clock.set_low();
        delay.delay_micros(1);
    }
    // A twenty-fifth pulse asks for the same input and gain next time.
    clock.set_high();
    delay.delay_micros(1);
    clock.set_low();
    // Twenty-four bits with a sign, made into thirty-two.
    ((value << 8) as i32) >> 8
}

fn average(data: &Input<'_>, clock: &mut Output<'_>, delay: &Delay) -> i32 {
    let mut sum = 0;
    for _ in 0..8 {
        sum += read(data, clock, delay);
    }
    sum / 8
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let data = Input::new(peripherals.{{PIN_A}}, InputConfig::default().with_pull(Pull::None));
    let mut clock = Output::new(peripherals.{{PIN_B}}, Level::Low, OutputConfig::default());

    // What the scale reads with nothing on it is taken away from every reading.
    println!("Leave the scale empty...");
    let empty = average(&data, &mut clock, &delay);

    loop {
        let grams = (average(&data, &mut clock, &delay) - empty) / STEPS_A_GRAM;
        println!("{} g", grams);
        delay.delay_millis(500);
    }
}
