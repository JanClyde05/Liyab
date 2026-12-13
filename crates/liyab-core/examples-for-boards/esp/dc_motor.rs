//! A DC motor through an H-bridge: both ways, and at any speed.
//!
//! Wiring for an L298N or a TB6612 board: IN1 on {{PIN_A}}, IN2 on {{PIN_B}}, the enable or
//! PWM input on {{PIN_C}} (take the jumper off ENA first), the motor on OUT1 and OUT2, the
//! motor's supply on the board's power input, and its GND joined to the GND of your board.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{DriveMode, Level, Output, OutputConfig},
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

    // Two pins choose the way: one high and one low. Both low lets the motor coast.
    let mut in1 = Output::new(peripherals.{{PIN_A}}, Level::Low, OutputConfig::default());
    let mut in2 = Output::new(peripherals.{{PIN_B}}, Level::Low, OutputConfig::default());

    // The third pin is pulsed: the share of the time it is high is the speed.
    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
    let mut timer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    timer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty10Bit,
            clock_source: timer::LSClockSource::APBClk,
            frequency: Rate::from_khz(1),
        })
        .unwrap();
    let mut speed = ledc.channel(channel::Number::Channel0, peripherals.{{PIN_C}});
    speed
        .configure(channel::config::Config {
            timer: &timer0,
            duty_pct: 0,
            drive_mode: DriveMode::PushPull,
        })
        .unwrap();

    loop {
        // Forwards, faster and faster.
        in1.set_high();
        in2.set_low();
        for percent in (30..=100u8).step_by(10) {
            speed.set_duty(percent).unwrap();
            delay.delay_millis(400);
        }
        // Stop before turning round: a motor reversed at full speed draws a great deal.
        speed.set_duty(0).unwrap();
        delay.delay_millis(1000);

        // Backwards at a steady speed.
        in1.set_low();
        in2.set_high();
        speed.set_duty(60).unwrap();
        delay.delay_millis(2000);
        speed.set_duty(0).unwrap();
        delay.delay_millis(1000);
    }
}
