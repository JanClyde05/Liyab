//! A stepper motor: it turns by exact small steps.
//!
//! Wiring for a 28BYJ-48 with its ULN2003 board: IN1 on {{PIN_A}}, IN2 on {{PIN_B}}, IN3 on
//! {{PIN_C}}, IN4 on {{PIN_D}}, the board's plus on 5V and its minus on GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};

esp_bootloader_esp_idf::esp_app_desc!();

// Which of the four coils are on at each of the eight half steps.
const PATTERN: [[bool; 4]; 8] = [
    [true, false, false, false],
    [true, true, false, false],
    [false, true, false, false],
    [false, true, true, false],
    [false, false, true, false],
    [false, false, true, true],
    [false, false, false, true],
    [true, false, false, true],
];
// This motor needs about 4096 half steps for one turn of its shaft.
const ONE_TURN: u32 = 4096;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut coils = [
        Output::new(peripherals.{{PIN_A}}, Level::Low, OutputConfig::default()),
        Output::new(peripherals.{{PIN_B}}, Level::Low, OutputConfig::default()),
        Output::new(peripherals.{{PIN_C}}, Level::Low, OutputConfig::default()),
        Output::new(peripherals.{{PIN_D}}, Level::Low, OutputConfig::default()),
    ];

    let mut at: usize = 0;
    loop {
        // A quarter turn one way, a pause, a quarter turn back.
        for forwards in [true, false] {
            for _ in 0..ONE_TURN / 4 {
                at = if forwards { (at + 1) % 8 } else { (at + 7) % 8 };
                for (coil, on) in coils.iter_mut().zip(PATTERN[at]) {
                    coil.set_level(if on { Level::High } else { Level::Low });
                }
                // Too short a wait and the motor only hums: it cannot keep up.
                delay.delay_millis(2);
            }
            delay.delay_millis(500);
        }
    }
}
