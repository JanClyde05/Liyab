//! Text on an OLED screen (SSD1306, 128 by 64) with the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}. The screen holds 8 rows
//! of 21 letters.

#![no_std]
#![no_main]

use core::fmt::Write;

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
    screen.print("Liyab\n");
    screen.print("on the {{CHIP}}");
    let mut seconds = 0;
    loop {
        screen.go_to(0, 3);
        // A screen is written to with the same words as the serial monitor.
        let _ = write!(screen, "{} s since the start  ", seconds);
        seconds += 1;
        wait_ms(1000);
    }
}
