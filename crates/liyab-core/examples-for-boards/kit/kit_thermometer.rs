//! A thermometer with a screen: a DHT22 and an OLED, with the Liyab kit.
//!
//! Wiring: the DHT22 as in its own example, data on {{PIN_A}}. The OLED on the bus: SDA on
//! {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND.

#![no_std]
#![no_main]

use core::fmt::Write;

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut sensor = Dht::dht22(board.pin(PIN_A));
    let mut screen = Oled::new(&bus);
    loop {
        wait_ms(2000);
        let reading = sensor.read();
        match reading {
            Some(climate) => println!("{}", climate),
            None => println!("no reading this time"),
        }
        // The program goes on without a screen, and says so only on the serial monitor.
        let Some(screen) = screen.as_mut() else { continue };
        screen.go_to(0, 0);
        screen.print("Room");
        screen.go_to(0, 2);
        match reading {
            Some(climate) => {
                let _ = write!(screen, "{} C    ", climate.temperature);
                screen.go_to(0, 4);
                let _ = write!(screen, "{} %    ", climate.humidity);
            }
            None => screen.print("no reading   "),
        }
    }
}
