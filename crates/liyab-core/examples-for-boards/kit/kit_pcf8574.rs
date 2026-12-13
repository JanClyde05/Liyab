//! Eight more pins over the bus (PCF8574), with the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}. With A0, A1 and A2 on GND
//! the chip answers at 0x20 (a PCF8574A at 0x38: `Pcf8574::at(&bus, 0x38)`). An LED goes
//! from 3V3 through 1 kilohm to P0. The chip pulls a pin low strongly and high only weakly,
//! so the LED is lit while its bit is 0. A button goes from P7 to GND.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut pins = Pcf8574::new(&bus);
    let mut lit = false;
    loop {
        lit = !lit;
        // One bit for each pin. Bit 0 is the LED: 0 lights it. The others are written
        // high, and a pin written high can be read: bit 7 is the button.
        let bits = if lit { 0b1111_1110 } else { 0b1111_1111 };
        if !pins.write(bits) {
            println!("no PCF8574 answers at 0x20");
        }
        if let Some(read) = pins.read() {
            let pressed = read & 0b1000_0000 == 0;
            board.led.set(pressed);
            println!("pins {:08b}, the button is {}", read, if pressed { "down" } else { "up" });
        }
        wait_ms(500);
    }
}
