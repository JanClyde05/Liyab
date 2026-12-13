//! A parking sensor: an HC-SR04 and a buzzer, with the Liyab kit.
//!
//! Wiring: the HC-SR04 as in its own example, Trig on {{PIN_A}} and Echo through its two
//! resistors on {{PIN_B}}. The + leg of a passive buzzer on {{PIN_C}}, the other on GND.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut sonar = Ultrasonic::new(board.pin(PIN_A), board.pin(PIN_B));
    let mut buzzer = Buzzer::new(board.pin(PIN_C));
    loop {
        let Some(distance) = sonar.distance_mm() else {
            wait_ms(200);
            continue;
        };
        println!("{} mm", distance);
        if distance < 60 {
            // Too near: one long tone.
            buzzer.tone(notes::C6, 300);
        } else if distance < 800 {
            board.led.on();
            buzzer.tone(notes::C6, 40);
            board.led.off();
            // From 60 to 800 mm, the wait between beeps grows from 40 to 600 ms.
            wait_ms(scale(distance as i32, (60, 800), (40, 600)) as u32);
        } else {
            wait_ms(200);
        }
    }
}
