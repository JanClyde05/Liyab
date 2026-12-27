//! A GPS module (NEO-6M) with the Liyab kit: where the board is.
//!
//! Wiring: TX of the module on {{RX}}, RX of the module on {{TX}}, VCC on 3V3 or 5V as the
//! module says, GND on GND. The small square antenna has to see the sky.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut gps = Gps::new(board.serial(RX, TX, 9600));
    let mut news = Every::ms(5000);
    loop {
        // Once a second the module says where it is, if it knows.
        if let Some(place) = gps.place() {
            println!("{}  {} satellites", place, place.satellites);
            board.led.toggle();
        }
        if news.is_due() && gps.satellites() == 0 {
            println!("still looking for satellites");
        }
    }
}
