//! Fading a light: a pin that is on for part of the time.
//!
//! The light is the one of the board, on {{LED}}. LEDC is the part of the chip that
//! switches a pin on and off thousands of times a second.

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

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);

    // The timer sets how often the pin is switched: 5000 times a second.
    let mut timer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    timer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty10Bit,
            clock_source: timer::LSClockSource::APBClk,
            frequency: Rate::from_khz(5),
        })
        .unwrap();

    // The channel joins the timer to a pin, and holds how much of the time it is high.
    let mut channel0 = ledc.channel(channel::Number::Channel0, peripherals.{{LED}});
    channel0
        .configure(channel::config::Config {
            timer: &timer0,
            duty_pct: 0,
            drive_mode: DriveMode::PushPull,
        })
        .unwrap();

    loop {
        // Up from 0 % to 100 % of the time, then down again.
        for percent in 0..=100u8 {
            channel0.set_duty(percent).unwrap();
            delay.delay_millis(10);
        }
        for percent in (0..=100u8).rev() {
            channel0.set_duty(percent).unwrap();
            delay.delay_millis(10);
        }
    }
}
