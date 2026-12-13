//! An RFID reader (RC522): the number of a card.
//!
//! Wiring: SCK on {{SCK}}, MOSI on {{MOSI}}, MISO on {{MISO}}, SDA (its chip select) on
//! {{CS}}, RST on 3V3, 3.3V on 3V3, GND on GND. Never 5 V: this board is a 3.3 V part.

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
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

// Registers of the MFRC522, from its datasheet.
const COMMAND: u8 = 0x01;
const INTERRUPTS: u8 = 0x04;
const ERRORS: u8 = 0x06;
const FIFO: u8 = 0x09;
const FIFO_LEVEL: u8 = 0x0A;
const BIT_FRAMING: u8 = 0x0D;
const MODE: u8 = 0x11;
const TX_CONTROL: u8 = 0x14;
const TX_ASK: u8 = 0x15;
const TIMER_MODE: u8 = 0x2A;
const TIMER_PRESCALER: u8 = 0x2B;
const TIMER_RELOAD_HIGH: u8 = 0x2C;
const TIMER_RELOAD_LOW: u8 = 0x2D;
const VERSION: u8 = 0x37;

struct Reader<'d> {
    spi: Spi<'d, Blocking>,
    cs: Output<'d>,
    delay: Delay,
}

impl Reader<'_> {
    /// The first byte of a message is the register, moved up one bit. Its top bit says
    /// read or write.
    fn write(&mut self, register: u8, value: u8) {
        self.cs.set_low();
        let _ = self.spi.write(&[register << 1 & 0x7E, value]);
        self.cs.set_high();
    }

    fn read(&mut self, register: u8) -> u8 {
        let mut bytes = [register << 1 & 0x7E | 0x80, 0];
        self.cs.set_low();
        let _ = self.spi.transfer(&mut bytes);
        self.cs.set_high();
        bytes[1]
    }

    fn start(&mut self) {
        self.write(COMMAND, 0x0F); // start afresh
        self.delay.delay_millis(50);
        // A timer inside the chip, so that waiting for a card ends after 25 ms.
        self.write(TIMER_MODE, 0x80);
        self.write(TIMER_PRESCALER, 0xA9);
        self.write(TIMER_RELOAD_HIGH, 0x03);
        self.write(TIMER_RELOAD_LOW, 0xE8);
        self.write(TX_ASK, 0x40);
        self.write(MODE, 0x3D);
        let antenna = self.read(TX_CONTROL);
        self.write(TX_CONTROL, antenna | 0x03); // the antenna on
    }

    /// Sends bytes to a card and collects its answer. `last_bits` is how many bits of the
    /// last byte to send: 0 for all eight.
    fn exchange(&mut self, send: &[u8], last_bits: u8, answer: &mut [u8]) -> Option<usize> {
        self.write(COMMAND, 0x00); // stop whatever was going on
        self.write(INTERRUPTS, 0x7F); // forget old events
        self.write(FIFO_LEVEL, 0x80); // empty the buffer
        for byte in send {
            self.write(FIFO, *byte);
        }
        self.write(BIT_FRAMING, last_bits);
        self.write(COMMAND, 0x0C); // send, then listen
        self.write(BIT_FRAMING, last_bits | 0x80);

        // Wait until something arrived, or the timer of the chip ran out.
        let mut tries = 0;
        loop {
            let events = self.read(INTERRUPTS);
            if events & 0x30 != 0 {
                break;
            }
            tries += 1;
            if events & 0x01 != 0 || tries > 200 {
                return None;
            }
            self.delay.delay_micros(200);
        }
        if self.read(ERRORS) & 0x13 != 0 {
            return None;
        }
        let count = (self.read(FIFO_LEVEL) as usize).min(answer.len());
        for byte in answer.iter_mut().take(count) {
            *byte = self.read(FIFO);
        }
        Some(count)
    }

    /// Whether a card is there, and if so the four bytes of its number.
    fn card(&mut self) -> Option<[u8; 4]> {
        // "Is anybody there?" is seven bits long, and a card answers with two bytes.
        let mut answer = [0u8; 2];
        // A card that has just given its number lets the first call pass, so ask twice.
        if self.exchange(&[0x26], 7, &mut answer).is_none() {
            self.exchange(&[0x26], 7, &mut answer)?;
        }
        // "Say your number": five bytes come back, the number and a check.
        let mut number = [0u8; 5];
        if self.exchange(&[0x93, 0x20], 0, &mut number)? != 5 {
            return None;
        }
        let check = number[0] ^ number[1] ^ number[2] ^ number[3];
        if check != number[4] {
            return None;
        }
        Some([number[0], number[1], number[2], number[3]])
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let spi = Spi::new(
        peripherals.SPI2,
        Config::default()
            .with_frequency(Rate::from_khz(1000))
            .with_mode(Mode::_0),
    )
    .unwrap()
    .with_sck(peripherals.{{SCK}})
    .with_mosi(peripherals.{{MOSI}})
    .with_miso(peripherals.{{MISO}});
    let cs = Output::new(peripherals.{{CS}}, Level::High, OutputConfig::default());
    let mut reader = Reader { spi, cs, delay: Delay::new() };

    reader.start();
    // A wiring test that needs no card: the chip says which version it is.
    match reader.read(VERSION) {
        0x00 | 0xFF => println!("no reader answers: check the wires"),
        version => println!("reader version {:#04x}. Hold a card against it.", version),
    }

    let mut last: Option<[u8; 4]> = None;
    loop {
        let now = reader.card();
        if now != last {
            if let Some(number) = now {
                println!("card {:02X?}", number);
            }
            last = now;
        }
        reader.delay.delay_millis(100);
    }
}
