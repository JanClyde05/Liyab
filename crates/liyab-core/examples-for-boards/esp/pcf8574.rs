//! More pins over I2C (PCF8574): eight pins for two wires.
//!
//! Wiring: SDA on {{SDA}}, SCL on {{SCL}}, VCC on 3V3, GND on GND. Four LEDs, each from
//! 3V3 through a 330 ohm resistor to P0 to P3. Four buttons, each between P4 to P7 and GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    i2c::master::{Config, I2c},
    main,
    time::Rate,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

const EXPANDER: u8 = 0x20; // 0x38 for a PCF8574A

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut i2c = I2c::new(
        peripherals.I2C0,
        Config::default().with_frequency(Rate::from_khz(100)),
    )
    .unwrap()
    .with_sda(peripherals.{{SDA}})
    .with_scl(peripherals.{{SCL}});

    let mut before = 0xFFu8;
    loop {
        // One byte is all eight pins. A pin written as 1 is held high only weakly, which
        // makes it an input as well: a button can pull it low.
        let mut pins = [0u8];
        if i2c.read(EXPANDER, &mut pins).is_err() {
            println!("the expander does not answer: check the wires");
            delay.delay_millis(1000);
            continue;
        }
        let buttons = pins[0] >> 4; // 0 where a button is pressed
        // An LED here lights when its pin is low, so the buttons go straight to the LEDs.
        // The upper four pins are written as 1, to stay inputs.
        let _ = i2c.write(EXPANDER, &[0xF0 | buttons]);
        if buttons != before {
            println!("buttons {:04b}", !buttons & 0x0F);
            before = buttons;
        }
        delay.delay_millis(20);
    }
}
