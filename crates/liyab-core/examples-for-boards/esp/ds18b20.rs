//! 1-Wire: a DS18B20 thermometer.
//!
//! Wiring: the red wire on 3V3, black on GND, yellow (data) on {{PIN_A}}, and a 4.7 kilohm
//! resistor from data to 3V3.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{DriveMode, Flex, OutputConfig, Pull},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// The 1-Wire bus: every bit is a short pull low, and its length is the meaning.
struct OneWire<'d> {
    wire: Flex<'d>,
    delay: Delay,
}

impl OneWire<'_> {
    /// A long low wakes every device. One that is there answers by pulling low itself.
    fn reset(&mut self) -> bool {
        self.wire.set_low();
        self.delay.delay_micros(480);
        self.wire.set_high();
        self.delay.delay_micros(70);
        let present = self.wire.is_low();
        self.delay.delay_micros(410);
        present
    }

    fn write_bit(&mut self, bit: bool) {
        self.wire.set_low();
        self.delay.delay_micros(if bit { 6 } else { 60 });
        self.wire.set_high();
        self.delay.delay_micros(if bit { 64 } else { 10 });
    }

    fn read_bit(&mut self) -> bool {
        self.wire.set_low();
        self.delay.delay_micros(6);
        self.wire.set_high();
        self.delay.delay_micros(9);
        let bit = self.wire.is_high();
        self.delay.delay_micros(55);
        bit
    }

    /// Bytes go lowest bit first.
    fn write(&mut self, byte: u8) {
        for n in 0..8 {
            self.write_bit(byte >> n & 1 == 1);
        }
    }

    fn read(&mut self) -> u8 {
        let mut byte = 0;
        for n in 0..8 {
            if self.read_bit() {
                byte |= 1 << n;
            }
        }
        byte
    }
}

/// The check the sensor adds to what it sends: eight bits worked out from all the others.
fn crc8(bytes: &[u8]) -> u8 {
    let mut crc = 0u8;
    for byte in bytes {
        let mut byte = *byte;
        for _ in 0..8 {
            let mix = (crc ^ byte) & 1;
            crc >>= 1;
            if mix == 1 {
                crc ^= 0x8C;
            }
            byte >>= 1;
        }
    }
    crc
}

/// The temperature in sixteenths of a degree.
fn temperature(bus: &mut OneWire<'_>) -> Option<i16> {
    if !bus.reset() {
        return None;
    }
    bus.write(0xCC); // to every device on the wire
    bus.write(0x44); // measure
    bus.delay.delay_millis(750);

    bus.reset();
    bus.write(0xCC);
    bus.write(0xBE); // send what you measured
    let mut memory = [0u8; 9];
    for byte in memory.iter_mut() {
        *byte = bus.read();
    }
    if crc8(&memory[..8]) != memory[8] {
        return None;
    }
    Some(i16::from_le_bytes([memory[0], memory[1]]))
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let mut wire = Flex::new(peripherals.{{PIN_A}});
    wire.apply_output_config(
        &OutputConfig::default()
            .with_drive_mode(DriveMode::OpenDrain)
            .with_pull(Pull::Up),
    );
    wire.set_high();
    wire.set_output_enable(true);
    wire.set_input_enable(true);
    let mut bus = OneWire { wire, delay: Delay::new() };

    loop {
        match temperature(&mut bus) {
            Some(sixteenths) => println!("{:.2} degrees", sixteenths as f32 / 16.0),
            None => println!("no thermometer answered"),
        }
        bus.delay.delay_millis(1000);
    }
}
