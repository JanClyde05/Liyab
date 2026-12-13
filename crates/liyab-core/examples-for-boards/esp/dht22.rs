//! A DHT22: temperature and humidity over one wire, by timing pulses.
//!
//! Wiring: pin 1 of the sensor on 3V3, pin 2 (data) on {{PIN_A}}, pin 4 on GND, and a
//! 10 kilohm resistor from data to 3V3. A module on a small board has that resistor already.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{DriveMode, Flex, OutputConfig, Pull},
    main,
    time::Instant,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// Waits while the wire stays at a level and says for how long it did, in microseconds.
/// None when it stayed longer than the limit: the sensor is not answering.
fn time_at(wire: &Flex<'_>, high: bool, limit: u64) -> Option<u64> {
    let from = Instant::now();
    while wire.is_high() == high {
        if from.elapsed().as_micros() > limit {
            return None;
        }
    }
    Some(from.elapsed().as_micros())
}

/// One reading: tenths of a degree and tenths of a percent.
fn read(wire: &mut Flex<'_>, delay: &Delay) -> Option<(i16, u16)> {
    // Ask: hold the wire low for a moment, then let it go.
    wire.set_low();
    delay.delay_millis(2);
    wire.set_high();

    // The sensor answers low, then high, then sends forty bits.
    time_at(wire, true, 200)?;
    time_at(wire, false, 200)?;
    time_at(wire, true, 200)?;
    let mut bytes = [0u8; 5];
    for bit in 0..40 {
        time_at(wire, false, 200)?;
        // The length of the high part is the bit: about 27 for a 0 and 70 for a 1.
        let high_for = time_at(wire, true, 200)?;
        bytes[bit / 8] <<= 1;
        if high_for > 48 {
            bytes[bit / 8] |= 1;
        }
    }

    // The fifth byte is the sum of the other four. If it is not, a pulse was misread.
    let sum = bytes[0]
        .wrapping_add(bytes[1])
        .wrapping_add(bytes[2])
        .wrapping_add(bytes[3]);
    if sum != bytes[4] {
        return None;
    }
    let humidity = u16::from_be_bytes([bytes[0], bytes[1]]);
    let mut temperature = i16::from_be_bytes([bytes[2] & 0x7F, bytes[3]]);
    if bytes[2] & 0x80 != 0 {
        temperature = -temperature;
    }
    Some((temperature, humidity))
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    // An open-drain pin only ever pulls low. Left alone, the resistor takes the wire high,
    // so the chip and the sensor can both speak on it and never fight.
    let mut wire = Flex::new(peripherals.{{PIN_A}});
    wire.apply_output_config(
        &OutputConfig::default()
            .with_drive_mode(DriveMode::OpenDrain)
            .with_pull(Pull::Up),
    );
    wire.set_high();
    wire.set_output_enable(true);
    wire.set_input_enable(true);

    loop {
        // The sensor wants two seconds between readings.
        delay.delay_millis(2000);
        match read(&mut wire, &delay) {
            Some((t, h)) => println!("{}.{} degrees, {}.{} %", t / 10, (t % 10).abs(), h / 10, h % 10),
            None => println!("no reading this time"),
        }
    }
}
