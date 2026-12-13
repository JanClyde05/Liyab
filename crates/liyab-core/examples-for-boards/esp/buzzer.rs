//! A buzzer: notes, and a tune.
//!
//! Wiring: a passive piezo buzzer between {{PIN_A}} and GND. A passive one is silent on a
//! steady voltage and sounds only when the pin is switched on and off.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};

esp_bootloader_esp_idf::esp_app_desc!();

// Notes, as how many times a second the air moves back and forth.
const C4: u32 = 262;
const G4: u32 = 392;
const A4: u32 = 440;
const F4: u32 = 349;
const E4: u32 = 330;
const D4: u32 = 294;
const REST: u32 = 0;

// Each note with how long it lasts, in milliseconds.
const TUNE: [(u32, u32); 15] = [
    (C4, 300), (C4, 300), (G4, 300), (G4, 300), (A4, 300), (A4, 300), (G4, 600), (REST, 100),
    (F4, 300), (F4, 300), (E4, 300), (E4, 300), (D4, 300), (D4, 300), (C4, 600),
];

/// One note: the pin goes high and low once for every wave.
fn play(buzzer: &mut Output<'_>, delay: &Delay, hertz: u32, millis: u32) {
    if hertz == 0 {
        delay.delay_millis(millis);
        return;
    }
    let half_a_wave = 500_000 / hertz; // in microseconds
    let waves = hertz * millis / 1000;
    for _ in 0..waves {
        buzzer.set_high();
        delay.delay_micros(half_a_wave);
        buzzer.set_low();
        delay.delay_micros(half_a_wave);
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut buzzer = Output::new(peripherals.{{PIN_A}}, Level::Low, OutputConfig::default());

    loop {
        for (note, millis) in TUNE {
            play(&mut buzzer, &delay, note, millis);
            delay.delay_millis(40); // a breath between notes
        }
        delay.delay_millis(2000);
    }
}
