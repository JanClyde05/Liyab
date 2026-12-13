//! An OLED display (SSD1306): text.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND. The crate `ssd1306`
//! talks to the screen and `embedded-graphics` draws the letters.

#![no_std]
#![no_main]

use core::fmt::Write;

use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
};
use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    i2c::master::{Config, I2c},
    main,
    time::Rate,
};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let i2c = I2c::new(
        peripherals.I2C0,
        Config::default().with_frequency(Rate::from_khz(100)),
    )
    .unwrap()
    .with_sda(peripherals.{{SDA}})
    .with_scl(peripherals.{{SCL}});

    // The screen is 128 dots wide and 64 high. A picture of it is kept in memory, drawn
    // on there, and sent to the glass all at once.
    let mut display = Ssd1306::new(
        I2CDisplayInterface::new(i2c),
        DisplaySize128x64,
        DisplayRotation::Rotate0,
    )
    .into_buffered_graphics_mode();
    if display.init().is_err() {
        esp_println::println!("no screen answers at 0x3C: check the wires");
    }
    let letters = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    let mut count: u32 = 0;
    loop {
        let _ = display.clear(BinaryColor::Off);
        let _ = Text::with_baseline("Hello from Liyab", Point::new(0, 0), letters, Baseline::Top)
            .draw(&mut display);

        // A number is first written into a small string of fixed size, then drawn.
        let mut line: heapless::String<24> = heapless::String::new();
        let _ = write!(line, "count {}", count);
        let _ = Text::with_baseline(&line, Point::new(0, 20), letters, Baseline::Top).draw(&mut display);

        // Nothing shows until the picture in memory is sent.
        let _ = display.flush();
        count += 1;
        delay.delay_millis(500);
    }
}
