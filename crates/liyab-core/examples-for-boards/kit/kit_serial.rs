//! A module on a serial port, with the Liyab kit: what you type goes to it, and what it says
//! is shown.
//!
//! Wiring: the two wires cross. TX of the module on {{RX}}, RX of the module on {{TX}}, GND
//! on GND. With no module at hand, one wire from {{TX}} to {{RX}} will do: the board then
//! hears itself.
//! Open the serial monitor, type a line such as AT, and send it.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    // 9600 is what most modules begin with. Its data sheet says.
    let mut module = board.serial(RX, TX, 9600);
    loop {
        // A line that was typed at the computer goes to the module.
        if let Some(line) = heard() {
            println!("you: {}", line);
            module.println(line.text());
        }
        // A line from the module goes to the computer.
        if let Some(line) = module.heard() {
            println!("module: {}", line);
        }
    }
}
