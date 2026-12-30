//! The Liyab kit on an STM32: the Blue Pill (STM32F103) and the Black Pill (STM32F411).
//!
//! The crate underneath is `embassy-stm32`. The chip is clocked from the oscillator inside
//! it, so a board whose crystal is missing or of another value still starts. Text goes out
//! of the first serial port, pin A9, at 115200 baud: a USB-to-serial adapter carries it to
//! the computer. What is typed there comes in on pin A10.

use core::cell::RefCell;
use core::fmt::Write;
use core::sync::atomic::{AtomicU8, Ordering};

use critical_section::Mutex;
use embassy_stm32::gpio::{AfType, AnyPin, Flex, OutputType, Pull, Speed};
use embassy_stm32::interrupt;
use embassy_stm32::interrupt::InterruptExt;
use embassy_stm32::mode::Blocking;
use embassy_stm32::peripherals::{self, TIM3};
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

/// Starts the program again.
pub fn restart() -> ! {
    cortex_m::peripheral::SCB::sys_reset()
}

/// The kit has no sleep for this chip yet: it waits for that long, and starts the program again.
pub fn deep_sleep(seconds: u32) -> ! {
    for _ in 0..seconds {
        crate::wait_ms(1000);
    }
    restart()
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

/// How many times a microsecond the chip counts, as `clocks` sets it.
#[cfg(feature = "stm-f1")]
const TICKS: u32 = 64;
#[cfg(feature = "stm-f4")]
const TICKS: u32 = 96;

/// The wire of a strip of lights. This chip has nothing that makes such pulses on any pin, so the kit makes them
/// itself, by the counter that counts every tick of the chip.
pub struct RawStrip {
    number: u8,
}

impl RawStrip {
    pub fn take(number: u8) -> Result<RawStrip, &'static str> {
        let mut core = unsafe { cortex_m::Peripherals::steal() };
        core.DCB.enable_trace();
        core.DWT.enable_cycle_counter();
        let mut pin = RawPin::take(number);
        pin.output(false);
        // Nobody else holds it: the board hands each pin out once.
        core::mem::forget(pin);
        Ok(RawStrip { number })
    }

    pub fn send(&mut self, lights: impl Iterator<Item = [u8; 3]>) {
        // High for 0.23 of a microsecond at least is a 0 and for 0.73 a 1, and every bit takes 1.25. A look at the
        // counter takes eight ticks, so each comes a little later, and the lights allow for that.
        const SHORT: u32 = TICKS * 23 / 100;
        const LONG: u32 = TICKS * 73 / 100;
        const WHOLE: u32 = TICKS * 125 / 100;
        for light in lights {
            // Within one light nothing may come between. Between two of them the chip can do what else is due.
            critical_section::with(|_| {
                for byte in light {
                    for bit in (0..8).rev() {
                        let is_one = byte >> bit & 1 == 1;
                        let began = cortex_m::peripheral::DWT::cycle_count();
                        let past = |ticks: u32| cortex_m::peripheral::DWT::cycle_count().wrapping_sub(began) >= ticks;
                        drive(self.number, true);
                        while !past(SHORT) {}
                        drive(self.number, is_one);
                        while !past(LONG) {}
                        drive(self.number, false);
                        while !past(WHOLE) {}
                    }
                }
            });
        }
        // A wire that is quiet for this long says that it was all: now the lights show it.
        wait_us(300);
    }
}

/// How slow and how fast a pin can beat. The chip has clocks that switch a pin by themselves,
/// but only certain pins, and the four spare ones of these boards are not among them. So the
/// kit switches the pins itself, whenever the clock says so, and any pin will do.
pub const PWM_SLOWEST: u32 = 10;
pub const PWM_FASTEST: u32 = 4000;

/// The clock that says when: the third timer. It has a mark for each of four pins.
const BEAT: pac::timer::TimGp16 = pac::TIM3;
/// The pins that beat, by their numbers. This number is no pin.
const NO_PIN: u8 = 255;
static BEATING: [AtomicU8; 4] = [const { AtomicU8::new(NO_PIN) }; 4];

/// The clock went past a mark, or began again: every pin that beats is high before its mark
/// and low after it. It is worked out from the clock itself, so a call that comes late does
/// no harm.
#[interrupt]
fn TIM3() {
    BEAT.sr().write(|_| {});
    let now = BEAT.cnt().read().cnt();
    for (mark, pin) in BEATING.iter().enumerate() {
        let number = pin.load(Ordering::Relaxed);
        if number != NO_PIN {
            drive(number, now < BEAT.ccr(mark).read().ccr());
        }
    }
}

/// Drives a pin that is an output already, by its number.
fn drive(number: u8, high: bool) {
    let letter = match number / 16 {
        0 => pac::GPIOA,
        1 => pac::GPIOB,
        _ => pac::GPIOC,
    };
    let at = usize::from(number % 16);
    letter.bsrr().write(|bits| if high { bits.set_bs(at, true) } else { bits.set_br(at, true) });
}

/// A pin that beats.
pub struct RawPwm {
    mark: usize,
    // Held so that the pin stays an output.
    _pin: RawPin,
}

impl RawPwm {
    pub fn take(number: u8, hertz: u32) -> Result<RawPwm, &'static str> {
        let mark = BEATING
            .iter()
            .position(|pin| pin.load(Ordering::Relaxed) == NO_PIN)
            .ok_or("four pins are beating already, and there is no more room")?;
        let mut pin = RawPin::take(number);
        pin.output(false);
        let mut pwm = RawPwm { mark, _pin: pin };
        if mark == 0 {
            embassy_stm32::rcc::enable_and_reset::<TIM3>();
            pwm.beats(hertz);
            BEAT.cr1().modify(|bits| bits.set_cen(true));
            interrupt::TIM3.unpend();
            unsafe { interrupt::TIM3.enable() };
        }
        BEAT.ccr(mark).write(|bits| bits.set_ccr(0));
        BEATING[mark].store(number, Ordering::Relaxed);
        BEAT.dier().modify(|tells| {
            tells.set_uie(true);
            tells.set_ccie(mark, true);
        });
        Ok(pwm)
    }

    /// How many of the ticks of the clock make one beat.
    fn whole(&self) -> u32 {
        u32::from(BEAT.arr().read().arr()) + 1
    }

    /// How many times a second the pins beat, by what the clock was set to.
    pub fn hertz(&self) -> u32 {
        let divide = u32::from(BEAT.psc().read()) + 1;
        embassy_stm32::rcc::frequency::<TIM3>().0 / (divide * self.whole())
    }

    /// Sets the clock, for all the pins that beat. What each was told is kept.
    pub fn beats(&mut self, hertz: u32) {
        let ticks = embassy_stm32::rcc::frequency::<TIM3>().0 / hertz;
        // The clock counts to 65,536 at most, so for a slow beat it is slowed down first.
        let divide = ticks / 65_000 + 1;
        let (before, whole) = (self.whole(), ticks / divide);
        for mark in 0..BEATING.len() {
            BEAT.ccr(mark).modify(|bits| {
                bits.set_ccr((u64::from(bits.ccr()) * u64::from(whole) / u64::from(before)) as u16);
            });
        }
        BEAT.psc().write_value((divide - 1) as u16);
        BEAT.arr().write(|bits| bits.set_arr((whole - 1) as u16));
        // It begins again with what it was just told.
        BEAT.egr().write(|bits| bits.set_ug(true));
    }

    pub fn on_for(&mut self, part: u32, of: u32) {
        let ticks = (u64::from(self.whole()) * u64::from(part) / u64::from(of)) as u16;
        BEAT.ccr(self.mark).write(|bits| bits.set_ccr(ticks));
    }
}

/// The serial ports for parts: the second of the chip on pins A2 and A3, and on the Blue Pill
/// the third as well, on B10 and B11. The first one goes to the computer.
#[cfg(feature = "stm-f1")]
pub const SERIAL_PORTS: usize = 2;
#[cfg(feature = "stm-f4")]
pub const SERIAL_PORTS: usize = 1;

/// Hands on what came in at a port, for the sketch to ask for.
fn take_in(place: usize, port: pac::usart::Usart) {
    let status = port.sr().read();
    if status.rxne() || status.ore() {
        // Reading the letter also clears what the port noted about it.
        let letter = port.dr().read().dr() as u8;
        // A letter that was spoiled on the way is left out.
        if status.rxne() && !status.fe() && !status.ne() {
            crate::serial::came(place, letter);
        }
    }
}

#[interrupt]
fn USART2() {
    take_in(0, pac::USART2);
}

#[cfg(feature = "stm-f1")]
#[interrupt]
fn USART3() {
    take_in(1, pac::USART3);
}

/// A serial port of the chip, on the two pins it has for that.
pub struct RawSerial {
    port: pac::usart::Usart,
    // Held so that the two pins keep their job.
    _pins: [Flex<'static>; 2],
}

impl RawSerial {
    /// The port, and its place among those of the kit.
    pub fn take(rx: u8, tx: u8, baud: u32) -> Result<(RawSerial, usize), &'static str> {
        use names::{PA2, PA3, PB10, PB11};
        let (place, port, clock) = match (rx, tx) {
            (PA3, PA2) => {
                embassy_stm32::rcc::enable_and_reset::<peripherals::USART2>();
                (0, pac::USART2, embassy_stm32::rcc::frequency::<peripherals::USART2>().0)
            }
            #[cfg(feature = "stm-f1")]
            (PB11, PB10) => {
                embassy_stm32::rcc::enable_and_reset::<peripherals::USART3>();
                (1, pac::USART3, embassy_stm32::rcc::frequency::<peripherals::USART3>().0)
            }
            (PA2, PA3) | (PB10, PB11) => {
                return Err("they are the wrong way round, and the one that listens (RX) comes first");
            }
            #[cfg(feature = "stm-f1")]
            _ => return Err("on this chip RX and TX can be PA3 and PA2, or PB11 and PB10"),
            #[cfg(feature = "stm-f4")]
            _ => return Err("on this chip RX and TX can be PA3 and PA2"),
        };
        // The board hands each pin out once, so nothing else holds these.
        let mut listens = Flex::new(unsafe { AnyPin::steal(rx) });
        let mut sends = Flex::new(unsafe { AnyPin::steal(tx) });
        // The wire that listens is held high from inside the chip, so that a pin with
        // nothing on it hears nothing.
        #[cfg(feature = "stm-f1")]
        {
            listens.set_as_input(Pull::Up);
            sends.set_as_af_unchecked(AfType::output(OutputType::PushPull, Speed::Medium));
        }
        #[cfg(feature = "stm-f4")]
        {
            listens.set_as_af_unchecked(7, AfType::input(Pull::Up));
            sends.set_as_af_unchecked(7, AfType::output(OutputType::PushPull, Speed::Medium));
        }
        let baud = baud.max(1);
        port.brr().write_value(pac::usart::regs::Brr((clock + baud / 2) / baud));
        port.cr1().write(|bits| {
            bits.set_ue(true);
            bits.set_te(true);
            bits.set_re(true);
            bits.set_rxneie(true);
        });
        match place {
            #[cfg(feature = "stm-f1")]
            1 => {
                interrupt::USART3.unpend();
                unsafe { interrupt::USART3.enable() };
            }
            _ => {
                interrupt::USART2.unpend();
                unsafe { interrupt::USART2.enable() };
            }
        }
        Ok((RawSerial { port, _pins: [listens, sends] }, place))
    }

    pub fn send(&mut self, bytes: &[u8]) {
        for byte in bytes {
            while !self.port.sr().read().txe() {}
            self.port.dr().write(|letter| letter.set_dr(u16::from(*byte)));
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
