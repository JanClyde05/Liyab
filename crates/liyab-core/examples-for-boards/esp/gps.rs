//! A GPS module (NEO-6M): where am I?
//!
//! Wiring: TX of the module on {{RX}}, VCC on 3V3, GND on GND. Its RX may stay open. Near a
//! window or outside, the first fix takes up to a few minutes: the light on the module
//! starts to blink once it has one.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    main,
    uart::{Config, Uart},
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// From 1435.9712 and N, as the module writes it (degrees, then minutes), to degrees.
fn degrees(text: &str, side: &str, whole: usize) -> Option<f64> {
    let degrees: f64 = text.get(..whole)?.parse().ok()?;
    let minutes: f64 = text.get(whole..)?.parse().ok()?;
    let value = degrees + minutes / 60.0;
    Some(if side == "S" || side == "W" { -value } else { value })
}

/// The line that starts with $GPGGA or $GNGGA holds the fix. Its parts are parted by commas.
fn fix(line: &str) -> Option<(f64, f64, u32)> {
    let mut parts = line.split(',');
    let kind = parts.next()?;
    if !kind.ends_with("GGA") {
        return None;
    }
    let _time = parts.next()?;
    let latitude = degrees(parts.next()?, parts.next()?, 2)?;
    let longitude = degrees(parts.next()?, parts.next()?, 3)?;
    let _quality = parts.next()?;
    let satellites = parts.next()?.parse().ok()?;
    Some((latitude, longitude, satellites))
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let mut uart = Uart::new(peripherals.UART1, Config::default().with_baudrate(9600))
        .unwrap()
        .with_rx(peripherals.{{RX}})
        .with_tx(peripherals.{{TX}});

    let mut line: heapless::Vec<u8, 100> = heapless::Vec::new();
    println!("Waiting for the module...");
    loop {
        let mut byte = [0u8];
        if uart.read(&mut byte).is_err() {
            continue;
        }
        if byte[0] != b'\n' {
            let _ = line.push(byte[0]);
            continue;
        }
        if let Ok(text) = core::str::from_utf8(&line) {
            if text.contains("GGA") {
                match fix(text.trim()) {
                    Some((latitude, longitude, satellites)) => {
                        println!("{:.5}, {:.5} from {} satellites", latitude, longitude, satellites)
                    }
                    None => println!("no fix yet"),
                }
            }
        }
        line.clear();
    }
}
