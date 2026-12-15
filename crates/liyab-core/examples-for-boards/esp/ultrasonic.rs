//! An ultrasonic distance sensor (HC-SR04): the time of an echo is a distance.
//!
//! Wiring: VCC on 5V, GND on GND, TRIG on {{PIN_A}}. ECHO answers with 5 V, which a pin must
//! not see: a 1 kilohm resistor from ECHO to {{PIN_B}} and a 2 kilohm from {{PIN_B}} to GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
    time::Instant,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// Sends one click and says how long the echo pin stayed high, in microseconds.
/// None when no echo came: nothing in range, or a wire is loose.
fn echo_time(trig: &mut Output<'_>, echo: &Input<'_>, delay: &Delay) -> Option<u64> {
    trig.set_high();
    delay.delay_micros(10);
    trig.set_low();

    let asked = Instant::now();
    while echo.is_low() {
        if asked.elapsed().as_millis() > 30 {
            return None;
        }
    }
    let rose = Instant::now();
    while echo.is_high() {
        if rose.elapsed().as_millis() > 30 {
            return None;
        }
    }
    Some(rose.elapsed().as_micros())
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut trig = Output::new(peripherals.{{PIN_A}}, Level::Low, OutputConfig::default());
    let echo = Input::new(peripherals.{{PIN_B}}, InputConfig::default().with_pull(Pull::Down));

    loop {
        match echo_time(&mut trig, &echo, &delay) {
            // Sound goes 343 meters a second, and it went there and back.
            Some(micros) => println!("{} mm", micros * 343 / 2000),
            None => println!("no echo"),
        }
        delay.delay_millis(200);
    }
}
