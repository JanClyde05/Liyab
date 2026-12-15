//! The Liyab kit on an STM32: the Blue Pill (STM32F103) and the Black Pill (STM32F411).
//!
//! The crate underneath is `embassy-stm32`. The chip is clocked from the oscillator inside
//! it, so a board whose crystal is missing or of another value still starts. Text goes out
//! of the first serial port, pin A9, at 115200 baud: a USB-to-serial adapter carries it to
//! the computer. What is typed there comes in on pin A10.

use core::cell::RefCell;
use core::fmt::Write;

use critical_section::Mutex;
use embassy_stm32::gpio::{AnyPin, Flex, Pull, Speed};
use embassy_stm32::mode::Blocking;
use embassy_stm32::pac;
use embassy_stm32::usart::{Config as SerialConfig, Uart, UartTx};
use embassy_time::{Duration, Instant};

pub use cortex_m_rt::entry;

/// The serial port text is written to. It is taken out while a line is sent and put back
/// after, so that interrupts stay on while the line goes out.
static SERIAL: Mutex<RefCell<Option<UartTx<'static, Blocking>>>> = Mutex::new(RefCell::new(None));

/// The Blue Pill: 8 MHz from inside the chip, halved and multiplied by 16, is 64 MHz.
#[cfg(feature = "stm-f1")]
fn clocks(config: &mut embassy_stm32::Config) {
    use embassy_stm32::rcc::{ADCPrescaler, AHBPrescaler, APBPrescaler, Pll, PllMul, PllPreDiv, PllSource, Sysclk};
    config.rcc.hsi = true;
    config.rcc.pll = Some(Pll {
        src: PllSource::HSI,
        prediv: PllPreDiv::DIV2,
        mul: PllMul::MUL16,
    });
    config.rcc.sys = Sysclk::PLL1_P;
    config.rcc.ahb_pre = AHBPrescaler::DIV1;
    // The slower bus may run at 36 MHz at most.
    config.rcc.apb1_pre = APBPrescaler::DIV2;
    config.rcc.apb2_pre = APBPrescaler::DIV1;
    // The converter may be clocked at 14 MHz at most: 64 over 6 is 10.7.
    config.rcc.adc_pre = ADCPrescaler::DIV6;
}

/// The Black Pill: 16 MHz from inside the chip, over 16, times 192, over 2, is 96 MHz.
#[cfg(feature = "stm-f4")]
fn clocks(config: &mut embassy_stm32::Config) {
    use embassy_stm32::rcc::{AHBPrescaler, APBPrescaler, Pll, PllMul, PllPDiv, PllPreDiv, PllSource, Sysclk};
    config.rcc.hsi = true;
    config.rcc.pll_src = PllSource::HSI;
    config.rcc.pll = Some(Pll {
        prediv: PllPreDiv::DIV16,
        mul: PllMul::MUL192,
        divp: Some(PllPDiv::DIV2),
        divq: None,
        divr: None,
    });
    config.rcc.sys = Sysclk::PLL1_P;
    config.rcc.ahb_pre = AHBPrescaler::DIV1;
    // Both buses at 48 MHz. The converter takes half of the second: 24 MHz, of 36 at most.
    config.rcc.apb1_pre = APBPrescaler::DIV2;
    config.rcc.apb2_pre = APBPrescaler::DIV2;
}

pub fn start() -> Option<Pixel> {
    let mut config = embassy_stm32::Config::default();
    clocks(&mut config);
    let chip = embassy_stm32::init(config);

    let mut serial = SerialConfig::default();
    serial.baudrate = 115_200;
    // The wire that listens is held high from inside the chip, so that a pin with nothing
    // on it hears nothing.
    serial.rx_pull = Pull::Up;
    if let Ok(port) = Uart::new_blocking(chip.USART1, chip.PA10, chip.PA9, serial) {
        let (sends, listens) = port.split();
        critical_section::with(|held| SERIAL.borrow(held).replace(Some(sends)));
        // The half that listens is read through its registers, in `typed`. It is never
        // let go of, so that the port goes on listening.
        core::mem::forget(listens);
    }
    converter_on();
    None
}

/// This board has no colored light. The kind is here so that the kit is one for all boards.
pub struct Pixel(());

impl Pixel {
    pub fn show(&mut self, _red: u8, _green: u8, _blue: u8) {}
}

pub fn microsec() -> u64 {
    Instant::now().as_micros()
}

pub fn wait_us(microseconds: u32) {
    let until = Instant::now() + Duration::from_micros(u64::from(microseconds));
    while Instant::now() < until {}
}

struct ToComputer<'a>(&'a mut UartTx<'static, Blocking>);

impl Write for ToComputer<'_> {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for line in text.split_inclusive('\n') {
            match line.strip_suffix('\n') {
                // A terminal wants a return before a new line.
                Some(words) => {
                    let _ = self.0.blocking_write(words.as_bytes());
                    let _ = self.0.blocking_write(b"\r\n");
                }
                None => {
                    let _ = self.0.blocking_write(line.as_bytes());
                }
            }
        }
        Ok(())
    }
}

pub fn print(what: core::fmt::Arguments) {
    let port = critical_section::with(|held| SERIAL.borrow(held).borrow_mut().take());
    if let Some(mut port) = port {
        let _ = ToComputer(&mut port).write_fmt(what);
        critical_section::with(|held| SERIAL.borrow(held).replace(Some(port)));
    }
}

/// One letter of what was typed at the computer, if there is one. It comes in on pin
/// A10, from the TX of the USB-to-serial adapter.
pub fn typed() -> Option<u8> {
    let port = pac::USART1;
    let status = port.sr().read();
    if status.rxne() || status.ore() {
        // Reading the letter also clears what the port noted about it.
        let letter = port.dr().read().dr() as u8;
        if status.rxne() {
            return Some(letter);
        }
    }
    None
}

/// These boards have no button that is not on a pin: the kit reads the pin itself.
pub fn board_button() -> bool {
    false
}

pub struct RawPin {
    flex: Flex<'static>,
    open_drain: bool,
}

impl RawPin {
    /// A pin by its number: sixteen for each letter, so A5 is 5, B5 is 21 and C13 is 45.
    pub fn take(number: u8) -> RawPin {
        // The board hands each pin out once (`Board::pin`), so nothing else holds this one.
        let pin = unsafe { AnyPin::steal(number) };
        RawPin { flex: Flex::new(pin), open_drain: false }
    }

    pub fn output(&mut self, high: bool) {
        self.open_drain = false;
        self.level(high);
        self.flex.set_as_output(Speed::VeryHigh);
    }

    pub fn input(&mut self, pull: i8) {
        self.open_drain = false;
        self.flex.set_as_input(match pull {
            1 => Pull::Up,
            -1 => Pull::Down,
            _ => Pull::None,
        });
    }

    /// Driven low, or let go with the pull-up of the chip: what an open-drain pin does, and
    /// the same on both chips.
    pub fn open_drain(&mut self) {
        self.open_drain = true;
        self.flex.set_as_input(Pull::Up);
    }

    pub fn set(&mut self, high: bool) {
        if !self.open_drain {
            self.level(high);
        } else if high {
            self.flex.set_as_input(Pull::Up);
        } else {
            // Low first: on the F103 the same bit chooses the pull of an input.
            self.flex.set_low();
            self.flex.set_as_output(Speed::VeryHigh);
        }
    }

    pub fn get(&self) -> bool {
        self.flex.is_high()
    }

    fn level(&mut self, high: bool) {
        if high {
            self.flex.set_high();
        } else {
            self.flex.set_low();
        }
    }
}

/// The converter is switched on once, and on the F103 it measures itself first.
fn converter_on() {
    let converter = pac::ADC1;
    pac::RCC.apb2enr().modify(|bits| bits.set_adc1en(true));
    converter.cr2().modify(|bits| bits.set_adon(true));
    // It needs a moment before it is steady: a microsecond or three, by the data sheets.
    wait_us(20);
    #[cfg(feature = "stm-f1")]
    {
        converter.cr2().modify(|bits| bits.set_rstcal(true));
        while converter.cr2().read().rstcal() {}
        converter.cr2().modify(|bits| bits.set_cal(true));
        while converter.cr2().read().cal() {}
        // A conversion is started by the program, not by a timer.
        converter.cr2().modify(|bits| {
            bits.set_exttrig(true);
            bits.set_extsel(7);
        });
    }
}

pub struct RawAnalog {
    channel: u8,
    // Held so that the pin stays an analog one.
    _pin: Flex<'static>,
}

impl RawAnalog {
    /// Ten pins can measure a voltage on these boards: A0 to A7, B0 and B1.
    pub fn take(number: u8) -> Option<RawAnalog> {
        let channel = match number {
            0..=7 => number,
            16 => 8,
            17 => 9,
            _ => return None,
        };
        let mut pin = Flex::new(unsafe { AnyPin::steal(number) });
        pin.set_as_analog();
        Some(RawAnalog { channel, _pin: pin })
    }

    /// Twelve bits over the 3.3 V the chip runs on.
    pub fn millivolts(&mut self) -> u32 {
        let converter = pac::ADC1;
        // The longest look at the pin there is, so that a knob or a divider of large
        // resistors is read right: about twenty microseconds.
        #[cfg(feature = "stm-f1")]
        let long = pac::adc::vals::SampleTime::CYCLES239_5;
        #[cfg(feature = "stm-f4")]
        let long = pac::adc::vals::SampleTime::CYCLES480;
        converter.smpr2().modify(|bits| bits.set_smp(usize::from(self.channel), long));
        converter.sqr1().modify(|bits| bits.set_l(0));
        converter.sqr3().write(|bits| bits.set_sq(0, self.channel));
        converter.cr2().modify(|bits| bits.set_swstart(true));
        while !converter.sr().read().eoc() {}
        let raw = converter.dr().read().0 & 0x0FFF;
        raw * 3300 / 4095
    }
}

pub const ANALOG_FULL_MV: u32 = 3300;

/// The pins by the names printed on the board. Each letter has sixteen pins, so the number
/// of a pin is sixteen for its letter (A is 0, B is 16, C is 32) plus its own number.
pub mod names {
    pub const PA0: u8 = 0;
    pub const PA1: u8 = 1;
    pub const PA2: u8 = 2;
    pub const PA3: u8 = 3;
    pub const PA4: u8 = 4;
    pub const PA5: u8 = 5;
    pub const PA6: u8 = 6;
    pub const PA7: u8 = 7;
    pub const PA8: u8 = 8;
    pub const PA9: u8 = 9;
    pub const PA10: u8 = 10;
    pub const PA11: u8 = 11;
    pub const PA12: u8 = 12;
    pub const PA13: u8 = 13;
    pub const PA14: u8 = 14;
    pub const PA15: u8 = 15;
    pub const PB0: u8 = 16;
    pub const PB1: u8 = 17;
    pub const PB2: u8 = 18;
    pub const PB3: u8 = 19;
    pub const PB4: u8 = 20;
    pub const PB5: u8 = 21;
    pub const PB6: u8 = 22;
    pub const PB7: u8 = 23;
    pub const PB8: u8 = 24;
    pub const PB9: u8 = 25;
    pub const PB10: u8 = 26;
    pub const PB11: u8 = 27;
    pub const PB12: u8 = 28;
    pub const PB13: u8 = 29;
    pub const PB14: u8 = 30;
    pub const PB15: u8 = 31;
    pub const PC13: u8 = 45;
    pub const PC14: u8 = 46;
    pub const PC15: u8 = 47;
}

/// A program that cannot go on says why to the serial monitor, and stops.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let port = critical_section::with(|held| SERIAL.borrow(held).borrow_mut().take());
    if let Some(mut port) = port {
        let mut out = ToComputer(&mut port);
        let _ = writeln!(out, "\n\nThe program stopped.");
        if let Some(place) = info.location() {
            let _ = writeln!(out, "Where: {}, line {}", place.file(), place.line());
        }
        let _ = writeln!(out, "Why: {}", info.message());
    }
    loop {
        cortex_m::asm::wfi();
    }
}
