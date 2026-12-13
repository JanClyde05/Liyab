//! An infrared remote: receiving the code of a key.
//!
//! Wiring for a VS1838B or a KY-022 module: OUT on {{PIN_A}}, VCC on 3V3, GND on GND. Most
//! small remotes send the NEC code, which this reads.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    gpio::{Input, InputConfig, Pull},
    main,
    time::Instant,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// Waits while the pin stays at a level and says for how long, in microseconds.
fn time_at(pin: &Input<'_>, low: bool, limit: u64) -> Option<u64> {
    let from = Instant::now();
    while pin.is_low() == low {
        if from.elapsed().as_micros() > limit {
            return None;
        }
    }
    Some(from.elapsed().as_micros())
}

/// One key: the address of the remote and the number of the key.
fn receive(pin: &Input<'_>) -> Option<(u8, u8)> {
    // The receiver is low while it sees light. A code opens with 9 ms of light and
    // 4.5 ms of dark.
    let lead = time_at(pin, true, 12_000)?;
    let gap = time_at(pin, false, 6_000)?;
    if lead < 7_000 || gap < 3_500 {
        return None; // a key held down repeats with a shorter gap: not a new code
    }
    // Thirty-two bits follow. Each is a flash, and the dark after it is short for a 0
    // and long for a 1.
    let mut code: u32 = 0;
    for bit in 0..32 {
        time_at(pin, true, 1_000)?;
        let dark = time_at(pin, false, 2_500)?;
        if dark > 1_100 {
            code |= 1 << bit;
        }
    }
    let [address, not_address, key, not_key] = code.to_le_bytes();
    // Each byte is sent twice, the second time with every bit turned over.
    if key != !not_key {
        return None;
    }
    let _ = not_address; // newer remotes use this byte for a longer address
    Some((address, key))
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let pin = Input::new(peripherals.{{PIN_A}}, InputConfig::default().with_pull(Pull::Up));

    println!("Point a remote at the receiver and press a key.");
    loop {
        // Wait for the start of light, then read.
        if pin.is_low() {
            if let Some((address, key)) = receive(&pin) {
                println!("remote {:#04x}, key {:#04x}", address, key);
            }
        }
    }
}
