//! A servo: its arm goes where the width of a pulse says.
//!
//! Wiring: the signal wire (orange or yellow) on {{PIN_A}}, the red wire on 5V and the
//! brown or black wire on GND. A small servo such as the SG90 can run from the board; a
//! larger one needs a supply of its own, with the grounds joined.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::DriveMode,
    ledc::{
        channel::{self, ChannelHW, ChannelIFace},
        timer::{self, TimerIFace},
        LSGlobalClkSource, Ledc, LowSpeed,
    },
    main,
    time::Rate,
};

esp_bootloader_esp_idf::esp_app_desc!();

// A pulse comes every 20 000 microseconds. Its width is the angle: about 500 for 0 degrees
// and 2400 for 180. Servos differ a little; these suit an SG90.
const PERIOD: u32 = 20_000;
const AT_0: u32 = 500;
const AT_180: u32 = 2400;
// The timer counts a period in 2 to the power 14 steps.
const STEPS: u32 = 1 << 14;

fn width_for(degrees: u32) -> u32 {
    AT_0 + (AT_180 - AT_0) * degrees / 180
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
    let mut timer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    timer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty14Bit,
            clock_source: timer::LSClockSource::APBClk,
            frequency: Rate::from_hz(50),
        })
        .unwrap();
    let mut servo = ledc.channel(channel::Number::Channel0, peripherals.{{PIN_A}});
    servo
        .configure(channel::config::Config {
            timer: &timer0,
            duty_pct: 0,
            drive_mode: DriveMode::PushPull,
        })
        .unwrap();

    loop {
        for degrees in [0, 45, 90, 135, 180, 90] {
            // From microseconds to steps of the timer.
            servo.set_duty_hw(width_for(degrees) * STEPS / PERIOD);
            delay.delay_millis(700);
        }
    }
}
