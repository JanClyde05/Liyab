//! An OLED display (SSD1306): drawing with embedded-graphics.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND.

#![no_std]
#![no_main]

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Circle, Line, PrimitiveStyle, Rectangle},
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

const WIDE: i32 = 128;
const HIGH: i32 = 64;
const BALL: i32 = 8;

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

    let mut display = Ssd1306::new(
        I2CDisplayInterface::new(i2c),
        DisplaySize128x64,
        DisplayRotation::Rotate0,
    )
    .into_buffered_graphics_mode();
    let _ = display.init();

    // A shape is described first, and given a style: an outline, or filled.
    let outline = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let filled = PrimitiveStyle::with_fill(BinaryColor::On);

    // Where the ball is, and how far it moves each time.
    let (mut x, mut y) = (20, 20);
    let (mut dx, mut dy) = (2, 1);

    loop {
        let _ = display.clear(BinaryColor::Off);
        let _ = Rectangle::new(Point::new(0, 0), Size::new(WIDE as u32, HIGH as u32))
            .into_styled(outline)
            .draw(&mut display);
        let _ = Line::new(Point::new(0, HIGH - 12), Point::new(WIDE - 1, HIGH - 12))
            .into_styled(outline)
            .draw(&mut display);
        let _ = Circle::new(Point::new(x, y), BALL as u32)
            .into_styled(filled)
            .draw(&mut display);
        let _ = display.flush();

        // Move, and turn round at the walls and at the line.
        x += dx;
        y += dy;
        if x <= 1 || x >= WIDE - BALL - 1 {
            dx = -dx;
        }
        if y <= 1 || y >= HIGH - 12 - BALL {
            dy = -dy;
        }
        delay.delay_millis(20);
    }
}
