//! An LED matrix (MAX7219): sixty-four lights, eight registers.
//!
//! Wiring for an 8 by 8 module: CLK on {{SCK}}, DIN on {{MOSI}}, CS on {{CS}}, VCC on 5V,
//! GND on GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
    spi::{
        master::{Config, Spi},
        Mode,
    },
    time::Rate,
    Blocking,
};

esp_bootloader_esp_idf::esp_app_desc!();

// Registers of the chip, from its datasheet. Rows 1 to 8 are registers 1 to 8.
const DECODE: u8 = 0x09;
const BRIGHTNESS: u8 = 0x0A;
const ROWS_IN_USE: u8 = 0x0B;
const AWAKE: u8 = 0x0C;
const TEST: u8 = 0x0F;

// Pictures: a byte for each row, a bit for each light.
const FACE: [u8; 8] = [
    0b00111100,
    0b01000010,
    0b10100101,
    0b10000001,
    0b10100101,
    0b10011001,
    0b01000010,
    0b00111100,
];
const WINK: [u8; 8] = [
    0b00111100,
    0b01000010,
    0b10100001,
    0b10000111,
    0b10100101,
    0b10011001,
    0b01000010,
    0b00111100,
];

struct Matrix<'d> {
    spi: Spi<'d, Blocking>,
    cs: Output<'d>,
}

impl Matrix<'_> {
    /// Every message is two bytes: which register, and what goes in it.
    fn set(&mut self, register: u8, value: u8) {
        self.cs.set_low();
        let _ = self.spi.write(&[register, value]);
        self.cs.set_high();
    }

    fn show(&mut self, picture: &[u8; 8]) {
        for (row, lights) in picture.iter().enumerate() {
            self.set(row as u8 + 1, *lights);
        }
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let spi = Spi::new(
        peripherals.SPI2,
        Config::default()
            .with_frequency(Rate::from_khz(1000))
            .with_mode(Mode::_0),
    )
    .unwrap()
    .with_sck(peripherals.{{SCK}})
    .with_mosi(peripherals.{{MOSI}});
    let cs = Output::new(peripherals.{{CS}}, Level::High, OutputConfig::default());
    let mut matrix = Matrix { spi, cs };

    matrix.set(TEST, 0);
    matrix.set(DECODE, 0); // bits are lights, not figures
    matrix.set(ROWS_IN_USE, 7); // all eight
    matrix.set(BRIGHTNESS, 2); // of 15
    matrix.set(AWAKE, 1);

    loop {
        matrix.show(&FACE);
        delay.delay_millis(2000);
        matrix.show(&WINK);
        delay.delay_millis(300);
    }
}
