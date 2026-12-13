//! A rotary encoder: a knob that turns for ever, and says which way.
//!
//! Wiring for a KY-040: CLK on {{PIN_A}}, DT on {{PIN_B}}, SW on {{PIN_C}}, + on 3V3, GND on GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Pull},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let pulled_up = InputConfig::default().with_pull(Pull::Up);
    let clk = Input::new(peripherals.{{PIN_A}}, pulled_up);
    let dt = Input::new(peripherals.{{PIN_B}}, pulled_up);
    let switch = Input::new(peripherals.{{PIN_C}}, pulled_up);

    let mut place: i32 = 0;
    let mut clk_was_high = clk.is_high();
    let mut was_pressed = false;

    loop {
        let clk_is_high = clk.is_high();
        // One click is a fall of CLK. Where DT stands at that moment tells the direction.
        if clk_was_high && !clk_is_high {
            if dt.is_high() {
                place += 1;
            } else {
                place -= 1;
            }
            println!("at {}", place);
        }
        clk_was_high = clk_is_high;

        let pressed = switch.is_low();
        if pressed && !was_pressed {
            place = 0;
            println!("pressed: back to 0");
        }
        was_pressed = pressed;

        delay.delay_millis(1);
    }
}
