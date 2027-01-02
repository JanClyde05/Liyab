//! Drawing on an OLED screen (SSD1306, 128 by 64) with the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}. A picture is 128 dots
//! wide and 64 high, and the dot 0, 0 is the upper left one.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let Some(mut screen) = Oled::new(&bus) else {
        println!("no screen answers at 0x3C");
        loop {
            wait_ms(1000);
        }
    };
    let mut picture = Picture::new();
    let (mut x, mut y) = (64, 32); // the middle of the ball
    let (mut right, mut down) = (3, 2); // how far it goes each time
    loop {
        picture.clear();
        picture.rectangle(0, 0, 128, 64);
        picture.text(37, 4, "Liyab");
        picture.disc(x, y, 5);
        // All of it goes to the screen at once, so nothing flickers.
        screen.show(&picture);
        x += right;
        y += down;
        if !(8..120).contains(&x) {
            right = -right; // it has met a wall: back the other way
        }
        if !(8..56).contains(&y) {
            down = -down;
        }
        wait_ms(20);
    }
}
