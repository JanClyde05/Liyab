//! The kit on a chip of the ESP32 family. Each word here is a few lines over esp-hal.

use core::fmt::Write;

use esp_backtrace as _;
use esp_hal::Blocking;
use esp_hal::analog::adc::{Adc, AdcCalLine, AdcConfig, AdcPin, Attenuation};
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::gpio::{AnyPin, DriveMode, Flex, InputConfig, Level, OutputConfig, Pull};
use esp_hal::peripherals::ADC1;
use esp_hal::time::Instant;

pub use esp_hal::main as entry;

// What the loader of the chip reads before it starts a program: its name and its version.
// The name is the same for every sketch: this library is compiled once for a board and
// every sketch for that board is linked to it, so it cannot know which sketch it is in.
esp_bootloader_esp_idf::esp_app_desc!(
    "0.1.0",
    "liyab-sketch",
    esp_bootloader_esp_idf::BUILD_TIME,
    esp_bootloader_esp_idf::BUILD_DATE,
    esp_bootloader_esp_idf::ESP_IDF_COMPATIBLE_VERSION,
    esp_bootloader_esp_idf::MMU_PAGE_SIZE,
    0,
    u16::MAX,
    esp_bootloader_esp_idf::SECURE_VERSION
);

/// Starts the chip at its full speed, so that pulses are timed as finely as it can.
pub fn start() -> Option<Pixel> {
    let _ = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    // What came from the computer before this program started was not meant for it: the
    // tool that uploads talks to the chip over the same cable.
    #[cfg(any(feature = "esp32c3", feature = "esp32c6", feature = "esp32s3"))]
    for _ in 0..256 {
        if typed().is_none() {
            break;
        }
    }
    None
}

pub fn microsec() -> u64 {
    Instant::now().duration_since_epoch().as_micros()
}

pub fn wait_us(microseconds: u32) {
    Delay::new().delay_micros(microseconds);
}

pub fn print(what: core::fmt::Arguments) {
    let _ = esp_println::Printer.write_fmt(what);
}

/// One letter of what was typed at the computer, if there is one.
///
/// These chips have a USB port of their own, the one `println!` goes out by, and what is
/// typed arrives there: the chip keeps it until it is read. A board whose socket is a
/// serial adapter instead does not hear yet.
#[cfg(any(feature = "esp32c3", feature = "esp32c6", feature = "esp32s3"))]
pub fn typed() -> Option<u8> {
    let usb = esp_hal::peripherals::USB_DEVICE::regs();
    if usb.ep1_conf().read().serial_out_ep_data_avail().bit_is_set() {
        Some(usb.ep1().read().rdwr_byte().bits())
    } else {
        None
    }
}

/// The half of the first serial port that listens, once it has been asked for.
#[cfg(feature = "esp32")]
static HEARS: critical_section::Mutex<
    core::cell::RefCell<Option<esp_hal::uart::UartRx<'static, Blocking>>>,
> = critical_section::Mutex::new(core::cell::RefCell::new(None));

/// One letter of what was typed at the computer, if there is one.
///
/// This chip talks to the computer through its first serial port and the adapter on the
/// board. The port is made to listen the first time this is asked, so that a sketch that
/// never asks is left exactly as it was.
#[cfg(feature = "esp32")]
pub fn typed() -> Option<u8> {
    use esp_hal::uart::{Config, UartRx};

    critical_section::with(|held| {
        let mut port = HEARS.borrow(held).borrow_mut();
        if port.is_none() {
            // What was printed a moment ago is still leaving the port. Setting the port
            // up would cut it off, so it is let out first: a letter takes 87 millionths
            // of a second.
            let uart = esp_hal::peripherals::UART0::regs();
            for _ in 0..2000 {
                if uart.status().read().txfifo_cnt().bits() == 0 {
                    break;
                }
                wait_us(100);
            }
            wait_us(200);
            // Nothing else in the kit holds this port, and pin 3 is where it listens.
            let (serial, pin) = unsafe {
                (esp_hal::peripherals::UART0::steal(), esp_hal::peripherals::GPIO3::steal())
            };
            *port = UartRx::new(serial, Config::default()).ok().map(|listening| listening.with_rx(pin));
        }
        let mut one = [0u8; 1];
        match port.as_mut()?.read_buffered(&mut one) {
            Ok(1) => Some(one[0]),
            _ => None,
        }
    })
}

/// The socket of this board is the USB of the chip, of a kind the kit does not speak
/// yet: nothing that is typed reaches a sketch.
#[cfg(feature = "esp32s2")]
pub fn typed() -> Option<u8> {
    None
}

/// No board of this family has its button anywhere but on a pin.
pub fn board_button() -> bool {
    false
}

/// A colored light on the board. None of the ESP32 boards has one that the kit drives yet.
pub struct Pixel(());

impl Pixel {
    pub fn show(&mut self, _red: u8, _green: u8, _blue: u8) {}
}

pub struct RawPin {
    flex: Flex<'static>,
}

impl RawPin {
    pub fn take(number: u8) -> RawPin {
        // The board hands each pin out once (`Board::pin`), so nothing else holds this one.
        let pin = unsafe { AnyPin::steal(number) };
        RawPin { flex: Flex::new(pin) }
    }

    pub fn output(&mut self, high: bool) {
        self.flex.set_level(if high { Level::High } else { Level::Low });
        self.flex.apply_output_config(&OutputConfig::default());
        self.flex.set_output_enable(true);
        // The pin also listens, so that reading it gives what the wire really is.
        self.flex.set_input_enable(true);
    }

    pub fn input(&mut self, pull: i8) {
        let pull = match pull {
            1 => Pull::Up,
            -1 => Pull::Down,
            _ => Pull::None,
        };
        self.flex.set_output_enable(false);
        self.flex.apply_input_config(&InputConfig::default().with_pull(pull));
        self.flex.set_input_enable(true);
    }

    pub fn open_drain(&mut self) {
        self.flex.apply_output_config(
            &OutputConfig::default().with_drive_mode(DriveMode::OpenDrain).with_pull(Pull::Up),
        );
        self.flex.set_high();
        self.flex.set_output_enable(true);
        self.flex.set_input_enable(true);
    }

    pub fn set(&mut self, high: bool) {
        self.flex.set_level(if high { Level::High } else { Level::Low });
    }

    pub fn get(&self) -> bool {
        self.flex.is_high()
    }
}

// The pins that can measure a voltage are different on every chip, and each is a type of
// its own in esp-hal. This writes out, for a list of them, a converter for each pin.
macro_rules! analog_pins {
    ($($number:literal => $pin:ident),* $(,)?) => {
        #[allow(clippy::large_enum_variant)]
        pub enum RawAnalog {
            $($pin(
                Adc<'static, ADC1<'static>, Blocking>,
                AdcPin<esp_hal::peripherals::$pin<'static>, ADC1<'static>, AdcCalLine<ADC1<'static>>>,
            ),)*
        }

        impl RawAnalog {
            pub fn take(number: u8) -> Option<RawAnalog> {
                match number {
                    $($number => {
                        let mut config = AdcConfig::new();
                        // The strongest attenuation: the pin then measures the widest range.
                        let pin = config.enable_pin_with_cal::<_, AdcCalLine<ADC1<'static>>>(
                            unsafe { esp_hal::peripherals::$pin::steal() },
                            Attenuation::_11dB,
                        );
                        let adc = Adc::new(unsafe { ADC1::steal() }, config);
                        Some(RawAnalog::$pin(adc, pin))
                    })*
                    _ => None,
                }
            }

            /// One reading, corrected by what the factory measured for this very chip.
            pub fn millivolts(&mut self) -> u32 {
                match self {
                    $(RawAnalog::$pin(adc, pin) => {
                        for _ in 0..100_000 {
                            if let Ok(value) = adc.read_oneshot(pin) {
                                return u32::from(value);
                            }
                        }
                        0
                    })*
                }
            }
        }
    };
}

#[cfg(feature = "esp32c3")]
analog_pins!(0 => GPIO0, 1 => GPIO1, 2 => GPIO2, 3 => GPIO3, 4 => GPIO4);
#[cfg(feature = "esp32c6")]
analog_pins!(0 => GPIO0, 1 => GPIO1, 2 => GPIO2, 3 => GPIO3, 4 => GPIO4, 5 => GPIO5, 6 => GPIO6);
#[cfg(feature = "esp32")]
analog_pins!(32 => GPIO32, 33 => GPIO33, 34 => GPIO34, 35 => GPIO35, 36 => GPIO36, 39 => GPIO39);
#[cfg(any(feature = "esp32s2", feature = "esp32s3"))]
analog_pins!(
    1 => GPIO1, 2 => GPIO2, 3 => GPIO3, 4 => GPIO4, 5 => GPIO5,
    6 => GPIO6, 7 => GPIO7, 8 => GPIO8, 9 => GPIO9, 10 => GPIO10,
);

/// The most a pin measures at the strongest attenuation, as Espressif states it per chip.
#[cfg(any(feature = "esp32c3", feature = "esp32s2"))]
pub const ANALOG_FULL_MV: u32 = 2500;
#[cfg(any(feature = "esp32", feature = "esp32s3"))]
pub const ANALOG_FULL_MV: u32 = 3100;
#[cfg(feature = "esp32c6")]
pub const ANALOG_FULL_MV: u32 = 3300;
