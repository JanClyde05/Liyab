//! A four-digit display (TM1637): minutes and seconds.
//!
//! Wiring: CLK on {{PIN_A}}, DIO on {{PIN_B}}, VCC on 3V3, GND on GND.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{DriveMode, Flex, OutputConfig, Pull},
    main,
};

esp_bootloader_esp_idf::esp_app_desc!();

// Which of the seven strokes are lit for each figure: bit 0 is the top one, going round.
const FIGURES: [u8; 10] = [0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F];
const COLON: u8 = 0x80;

struct Display<'d> {
    clk: Flex<'d>,
    dio: Flex<'d>,
    delay: Delay,
}

impl Display<'_> {
    fn pause(&self) {
        self.delay.delay_micros(50);
    }

    /// Data falls while the clock is high: something is about to be said.
    fn start(&mut self) {
        self.dio.set_high();
        self.clk.set_high();
        self.pause();
        self.dio.set_low();
        self.pause();
    }

    /// Data rises while the clock is high: that was all.
    fn stop(&mut self) {
        self.clk.set_low();
        self.dio.set_low();
        self.pause();
        self.clk.set_high();
        self.pause();
        self.dio.set_high();
        self.pause();
    }

    /// Eight bits, lowest first, then one clock in which the display says it heard.
    fn byte(&mut self, mut byte: u8) {
        for _ in 0..8 {
            self.clk.set_low();
            self.dio.set_level((byte & 1 == 1).into());
            self.pause();
            self.clk.set_high();
            self.pause();
            byte >>= 1;
        }
        self.clk.set_low();
        self.dio.set_high();
        self.pause();
        self.clk.set_high();
        self.pause();
    }

    fn show(&mut self, strokes: [u8; 4], brightness: u8) {
        self.start();
        self.byte(0x40); // what follows is to be shown, one digit after another
        self.stop();
        self.start();
        self.byte(0xC0); // from the first digit
        for digit in strokes {
            self.byte(digit);
        }
        self.stop();
        self.start();
        self.byte(0x88 | brightness.min(7)); // on, and how bright
        self.stop();
    }
}

fn open_drain(pin: &mut Flex<'_>) {
    pin.apply_output_config(
        &OutputConfig::default()
            .with_drive_mode(DriveMode::OpenDrain)
            .with_pull(Pull::Up),
    );
    pin.set_high();
    pin.set_output_enable(true);
    pin.set_input_enable(true);
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let mut clk = Flex::new(peripherals.{{PIN_A}});
    let mut dio = Flex::new(peripherals.{{PIN_B}});
    open_drain(&mut clk);
    open_drain(&mut dio);
    let mut display = Display { clk, dio, delay: Delay::new() };

    let mut seconds: u32 = 0;
    loop {
        let (m, s) = (seconds / 60 % 100, seconds % 60);
        let colon = if seconds % 2 == 0 { COLON } else { 0 };
        display.show(
            [
                FIGURES[(m / 10) as usize],
                FIGURES[(m % 10) as usize] | colon,
                FIGURES[(s / 10) as usize],
                FIGURES[(s % 10) as usize],
            ],
            3,
        );
        display.delay.delay_millis(1000);
        seconds += 1;
    }
}
