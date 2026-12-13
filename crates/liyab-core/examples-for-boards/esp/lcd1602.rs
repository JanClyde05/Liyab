//! A character LCD (1602) through an I2C backpack.
//!
//! Wiring: VCC of the backpack on 5V and GND on GND. Its two bus lines are pulled up to
//! 5 V, which the pins of your board must not see: put a level shifter between them, with
//! SDA on {{SDA}} and SCL on {{SCL}} on its 3.3 V side. Turn the blue screw for contrast.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    i2c::master::{Config, I2c},
    main,
    time::Rate,
    Blocking,
};

esp_bootloader_esp_idf::esp_app_desc!();

// The backpack is a PCF8574: eight pins on I2C. Four carry half a byte to the LCD, the
// others are its control lines and the backlight.
const LCD: u8 = 0x27; // some backpacks are at 0x3F
const TEXT: u8 = 0b0001; // RS: what follows is a letter and not an order
const ENABLE: u8 = 0b0100; // EN: the LCD reads its pins when this falls
const LIGHT: u8 = 0b1000;

struct Lcd<'d> {
    i2c: I2c<'d, Blocking>,
    delay: Delay,
}

impl Lcd<'_> {
    /// Half a byte: put it on the pins, and pulse ENABLE.
    fn half(&mut self, half: u8, kind: u8) {
        let pins = half << 4 | LIGHT | kind;
        let _ = self.i2c.write(LCD, &[pins | ENABLE]);
        let _ = self.i2c.write(LCD, &[pins]);
        self.delay.delay_micros(50);
    }

    fn byte(&mut self, byte: u8, kind: u8) {
        self.half(byte >> 4, kind);
        self.half(byte & 0x0F, kind);
    }

    fn order(&mut self, order: u8) {
        self.byte(order, 0);
        self.delay.delay_millis(2);
    }

    /// The opening the datasheet asks for, which puts the LCD into four-wire mode.
    fn start(&mut self) {
        self.delay.delay_millis(50);
        for _ in 0..3 {
            self.half(0x3, 0);
            self.delay.delay_millis(5);
        }
        self.half(0x2, 0);
        self.order(0x28); // two lines
        self.order(0x0C); // on, no cursor
        self.order(0x06); // write from left to right
        self.order(0x01); // clear
    }

    fn go_to(&mut self, column: u8, row: u8) {
        self.order(0x80 | (column + 0x40 * row));
    }

    fn print(&mut self, text: &str) {
        for letter in text.bytes() {
            self.byte(letter, TEXT);
        }
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let i2c = I2c::new(
        peripherals.I2C0,
        Config::default().with_frequency(Rate::from_khz(100)),
    )
    .unwrap()
    .with_sda(peripherals.{{SDA}})
    .with_scl(peripherals.{{SCL}});
    let mut lcd = Lcd { i2c, delay: Delay::new() };
    lcd.start();
    lcd.print("Hello from Liyab");

    let mut seconds: u32 = 0;
    loop {
        // A number is written figure by figure, from the right.
        let mut figures = *b"      0 s";
        let mut left = seconds;
        let mut at = 6;
        loop {
            figures[at] = b'0' + (left % 10) as u8;
            left /= 10;
            if left == 0 || at == 0 {
                break;
            }
            at -= 1;
        }
        lcd.go_to(0, 1);
        lcd.print(core::str::from_utf8(&figures).unwrap_or(""));
        lcd.delay.delay_millis(1000);
        seconds += 1;
    }
}
