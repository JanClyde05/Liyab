//! Colours: an RGB LED, three lights in one case.
//!
//! Wiring: the red leg on {{PIN_A}}, green on {{PIN_B}}, blue on {{PIN_C}}, each through a
//! 220 ohm resistor, and the long leg (the common cathode) on GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::DriveMode,
    ledc::{
        channel::{self, ChannelIFace},
        timer::{self, TimerIFace},
        LSGlobalClkSource, Ledc, LowSpeed,
    },
    main,
    time::Rate,
};

esp_bootloader_esp_idf::esp_app_desc!();

// Colours as how much red, green and blue, each from 0 to 100.
const COLOURS: [(u8, u8, u8); 6] = [
    (100, 0, 0),   // red
    (100, 40, 0),  // orange
    (100, 100, 0), // yellow
    (0, 100, 0),   // green
    (0, 0, 100),   // blue
    (60, 0, 100),  // violet
];

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
    let mut timer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    timer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty10Bit,
            clock_source: timer::LSClockSource::APBClk,
            frequency: Rate::from_khz(5),
        })
        .unwrap();

    // One timer, three channels: each colour has its own share of the time.
    let setting = || channel::config::Config {
        timer: &timer0,
        duty_pct: 0,
        drive_mode: DriveMode::PushPull,
    };
    let mut red = ledc.channel(channel::Number::Channel0, peripherals.{{PIN_A}});
    let mut green = ledc.channel(channel::Number::Channel1, peripherals.{{PIN_B}});
    let mut blue = ledc.channel(channel::Number::Channel2, peripherals.{{PIN_C}});
    red.configure(setting()).unwrap();
    green.configure(setting()).unwrap();
    blue.configure(setting()).unwrap();

    loop {
        for (r, g, b) in COLOURS {
            red.set_duty(r).unwrap();
            green.set_duty(g).unwrap();
            blue.set_duty(b).unwrap();
            delay.delay_millis(800);
        }
    }
}
