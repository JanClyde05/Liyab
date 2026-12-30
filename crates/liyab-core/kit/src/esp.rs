//! The kit on a chip of the ESP32 family. Each word here is a few lines over esp-hal.

use core::fmt::Write;

use esp_backtrace as _;
use esp_hal::Blocking;
use esp_hal::analog::adc::{Adc, AdcCalLine, AdcConfig, AdcPin, Attenuation};
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::gpio::{AnyPin, DriveMode, Flex, InputConfig, Level, OutputConfig, Pull};
use esp_hal::ledc::channel::{self, ChannelHW, ChannelIFace};
use esp_hal::ledc::timer::{self, TimerIFace};
use esp_hal::ledc::{LSGlobalClkSource, Ledc, LowSpeed};
#[cfg(any(feature = "esp32", feature = "esp32s3"))]
use esp_hal::peripherals::UART2;
use esp_hal::peripherals::{ADC1, LEDC, LPWR, RMT, UART1};
use esp_hal::rmt::{self, PulseCode, TxChannelConfig, TxChannelCreator};
use esp_hal::rtc_cntl::sleep::{LowPower, RtcSleepConfig};
use esp_hal::time::{Duration, Instant, Rate};
use esp_hal::uart::{Config as SerialConfig, RxConfig, Uart, UartInterrupt, UartRx, UartTx};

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

/// Starts the program again.
pub fn restart() -> ! {
    esp_hal::system::software_reset()
}

/// Nearly everything off, and a timer in the part that stays on starts the chip anew.
pub fn deep_sleep(seconds: u32) -> ! {
    // What was printed last still has to leave the chip.
    wait_us(100_000);
    // Nothing else in the kit holds the part of the chip that looks after its power.
    let mut power = LowPower::new(unsafe { LPWR::steal() });
    power.set_wakeup_deadline(Instant::now() + Duration::from_secs(u64::from(seconds)));
    power.sleep_deep(RtcSleepConfig::deep())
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

/// How many strips of lights are driven already.
static STRIPS: critical_section::Mutex<core::cell::Cell<u8>> = critical_section::Mutex::new(core::cell::Cell::new(0));

/// The wire of a strip of lights. The part of the chip that is made for remote controls (RMT) sends its pulses,
/// each as long as it was told, whatever the program does meanwhile.
pub struct RawStrip {
    channel: rmt::Channel<'static, Blocking, rmt::Tx>,
}

impl RawStrip {
    pub fn take(number: u8) -> Result<RawStrip, &'static str> {
        // The pins of the classic ESP32 from 34 on have nothing in them that drives a wire.
        #[cfg(feature = "esp32")]
        if number >= 34 {
            return Err("it can only listen");
        }
        let before = critical_section::with(|cs| {
            let strips = STRIPS.borrow(cs);
            strips.replace(strips.get().saturating_add(1))
        });
        // One tick is an 80th of a microsecond.
        let chip = rmt::Rmt::new(unsafe { RMT::steal() }, Rate::from_mhz(80)).map_err(|_| "the chip has no clock for its pulses")?;
        let how = TxChannelConfig::default().with_clk_divider(1).with_idle_output_level(Level::Low).with_idle_output(true);
        let channel = match before {
            0 => chip.channel0.configure_tx(&how).map_err(|_| ()),
            1 => chip.channel1.configure_tx(&how).map_err(|_| ()),
            _ => return Err("two strips are driven already, and more lights can hang on one of the two"),
        };
        // The board hands each pin out once, so nothing else holds this one.
        match channel {
            Ok(channel) => Ok(RawStrip { channel: channel.with_pin(unsafe { AnyPin::steal(number) }) }),
            Err(()) => Err("what makes the pulses is in use by another part of the program"),
        }
    }

    /// Every bit takes four bytes while it is sent. So a few lights do not take the room that a whole roll of them needs.
    pub fn send(&mut self, lights: impl ExactSizeIterator<Item = [u8; 3]>) {
        const FEW: usize = 32;
        if lights.len() <= FEW {
            self.send_with::<{ FEW * 24 + 1 }>(lights);
        } else {
            self.send_with::<{ crate::parts::MOST_LIGHTS * 24 + 1 }>(lights);
        }
    }

    /// A short pulse is a 0 and a long one a 1, eight to a byte, the largest first.
    #[inline(never)]
    fn send_with<const PULSES: usize>(&mut self, lights: impl Iterator<Item = [u8; 3]>) {
        const ZERO: PulseCode = PulseCode::new(Level::High, 28, Level::Low, 72);
        const ONE: PulseCode = PulseCode::new(Level::High, 68, Level::Low, 32);
        let mut pulses = [PulseCode::end_marker(); PULSES];
        let mut count = 0;
        for byte in lights.flatten() {
            for bit in (0..8).rev() {
                pulses[count] = if byte >> bit & 1 == 1 { ONE } else { ZERO };
                count += 1;
            }
        }
        if let Ok(sending) = self.channel.reborrow().transmit(&pulses[..=count]) {
            let _ = sending.wait();
        }
        // A wire that is quiet for this long says that it was all: now the lights show it.
        wait_us(300);
    }
}

/// How slow and how fast a pin can beat.
pub const PWM_SLOWEST: u32 = 10;
pub const PWM_FASTEST: u32 = 40_000;

/// The part of the chip that beats (LEDC) has four clocks, and this many pins can follow
/// them.
#[cfg(any(feature = "esp32c3", feature = "esp32c6"))]
const BEATING_PINS: usize = 6;
#[cfg(any(feature = "esp32", feature = "esp32s2", feature = "esp32s3"))]
const BEATING_PINS: usize = 8;
/// What drives its clocks, in hertz.
const LEDC_HERTZ: u32 = 80_000_000;

/// Which clock each pin that beats follows, and how fast each clock goes. A clock that goes
/// at the right pace is shared, so that many pins can beat alike.
#[derive(Clone, Copy)]
struct Beats {
    follows: [Option<usize>; BEATING_PINS],
    pace: [u32; 4],
}

static BEATS: critical_section::Mutex<core::cell::Cell<Beats>> = critical_section::Mutex::new(
    core::cell::Cell::new(Beats { follows: [None; BEATING_PINS], pace: [0; 4] }),
);

impl Beats {
    /// A clock for this pace: one that has it already, or else one that nobody follows.
    fn clock_for(&self, hertz: u32) -> Option<usize> {
        let followed = |clock: &usize| self.follows.contains(&Some(*clock));
        (0..4)
            .find(|clock| followed(clock) && self.pace[*clock] == hertz)
            .or_else(|| (0..4).find(|clock| !followed(clock)))
    }
}

/// How finely a beat is cut: up to 8192 parts, and fewer where the beat is too short.
fn beat_bits(hertz: u32) -> u32 {
    (LEDC_HERTZ / hertz).ilog2().min(13)
}

/// One of the four clocks, for a pin that is to follow it. Its pace is set beforehand.
struct Clock(timer::Number);

static CLOCKS: [Clock; 4] = [
    Clock(timer::Number::Timer0),
    Clock(timer::Number::Timer1),
    Clock(timer::Number::Timer2),
    Clock(timer::Number::Timer3),
];

impl TimerIFace<LowSpeed> for Clock {
    fn freq(&self) -> Option<Rate> {
        None
    }

    fn configure(&mut self, _: timer::config::Config<timer::LSClockSource>) -> Result<(), timer::Error> {
        Ok(())
    }

    fn is_configured(&self) -> bool {
        true
    }

    fn duty(&self) -> Option<timer::config::Duty> {
        Some(timer::config::Duty::Duty13Bit)
    }

    fn number(&self) -> timer::Number {
        self.0
    }

    fn frequency(&self) -> u32 {
        0
    }
}

/// A pin that beats: one of the channels of LEDC.
pub struct RawPwm {
    place: usize,
    bits: u32,
    channel: channel::Channel<'static, LowSpeed>,
}

impl RawPwm {
    pub fn take(number: u8, hertz: u32) -> Result<RawPwm, &'static str> {
        // The pins of the classic ESP32 from 34 on have nothing in them that drives a wire.
        #[cfg(feature = "esp32")]
        if number >= 34 {
            return Err("it can only listen");
        }
        let place = critical_section::with(|cs| BEATS.borrow(cs).get().follows.iter().position(Option::is_none))
            .ok_or("as many pins as this chip can beat are beating already")?;
        let which = [
            channel::Number::Channel0,
            channel::Number::Channel1,
            channel::Number::Channel2,
            channel::Number::Channel3,
            channel::Number::Channel4,
            channel::Number::Channel5,
            #[cfg(any(feature = "esp32", feature = "esp32s2", feature = "esp32s3"))]
            channel::Number::Channel6,
            #[cfg(any(feature = "esp32", feature = "esp32s2", feature = "esp32s3"))]
            channel::Number::Channel7,
        ][place];
        // The board hands each pin out once, so nothing else holds this one.
        let mut ledc = Ledc::new(unsafe { LEDC::steal() });
        ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
        let channel = ledc.channel::<LowSpeed>(which, unsafe { AnyPin::steal(number) });
        let mut pwm = RawPwm { place, bits: 0, channel };
        if !pwm.follow(hertz) {
            return Err("pins of this chip can beat at four paces, and four others are in use");
        }
        Ok(pwm)
    }

    /// Follows a clock that goes at this pace. False if there is none left for it.
    fn follow(&mut self, hertz: u32) -> bool {
        let clock = critical_section::with(|cs| {
            let mut beats = BEATS.borrow(cs).get();
            beats.follows[self.place] = None;
            let clock = beats.clock_for(hertz)?;
            beats.follows[self.place] = Some(clock);
            beats.pace[clock] = hertz;
            BEATS.borrow(cs).set(beats);
            Some(clock)
        });
        let Some(clock) = clock else {
            return false;
        };
        self.bits = beat_bits(hertz);
        let mut pace = timer::Timer::<LowSpeed>::new(LEDC::regs(), CLOCKS[clock].0);
        let set = pace.configure(timer::config::Config {
            duty: timer::config::Duty::try_from(self.bits).unwrap_or(timer::config::Duty::Duty10Bit),
            clock_source: timer::LSClockSource::APBClk,
            frequency: Rate::from_hz(hertz),
        });
        let joined = self.channel.configure(channel::config::Config {
            timer: &CLOCKS[clock],
            duty_pct: 0,
            drive_mode: DriveMode::PushPull,
        });
        set.is_ok() && joined.is_ok()
    }

    pub fn beats(&mut self, hertz: u32) {
        if !self.follow(hertz) {
            panic!("Pins of this chip can beat at four paces, and four others are in use.");
        }
    }

    /// How many times a second it beats.
    pub fn hertz(&self) -> u32 {
        let beats = critical_section::with(|cs| BEATS.borrow(cs).get());
        beats.follows[self.place].map_or(PWM_SLOWEST, |clock| beats.pace[clock])
    }

    pub fn on_for(&mut self, part: u32, of: u32) {
        let whole = 1_u64 << self.bits;
        self.channel.set_duty_hw((whole * u64::from(part) / u64::from(of)) as u32);
    }
}

/// How many serial ports there are for parts. The first of the chip, UART0, is left to the
/// computer.
#[cfg(any(feature = "esp32", feature = "esp32s3"))]
pub const SERIAL_PORTS: usize = 2;
#[cfg(any(feature = "esp32c3", feature = "esp32c6", feature = "esp32s2"))]
pub const SERIAL_PORTS: usize = 1;

/// The halves that listen, for the interrupts. A port that nobody asked for is not here.
static LISTENING: [critical_section::Mutex<core::cell::RefCell<Option<UartRx<'static, Blocking>>>>;
    SERIAL_PORTS] = [const { critical_section::Mutex::new(core::cell::RefCell::new(None)) }; SERIAL_PORTS];

/// Hands on what came in at a port, for the sketch to ask for.
fn take_in(place: usize) {
    critical_section::with(|held| {
        if let Some(port) = LISTENING[place].borrow(held).borrow_mut().as_mut() {
            let mut some = [0u8; 32];
            // A letter that was spoiled on the way is an error once, and what follows it is
            // read all the same.
            for _ in 0..16 {
                match port.read_buffered(&mut some) {
                    Ok(0) => break,
                    Ok(count) => some[..count].iter().for_each(|byte| crate::serial::came(place, *byte)),
                    Err(_) => {}
                }
            }
        }
    });
}

#[esp_hal::handler]
fn first_port_heard() {
    take_in(0);
    UART1::regs().int_clr().write(|bits| {
        bits.rxfifo_full().clear_bit_by_one();
        bits.rxfifo_tout().clear_bit_by_one()
    });
}

#[cfg(any(feature = "esp32", feature = "esp32s3"))]
#[esp_hal::handler]
fn second_port_heard() {
    take_in(1);
    UART2::regs().int_clr().write(|bits| {
        bits.rxfifo_full().clear_bit_by_one();
        bits.rxfifo_tout().clear_bit_by_one()
    });
}

/// A serial port of the chip, on any two pins.
pub struct RawSerial {
    sends: UartTx<'static, Blocking>,
}

impl RawSerial {
    /// The port, and its place among those of the kit.
    pub fn take(rx: u8, tx: u8, baud: u32) -> Result<(RawSerial, usize), &'static str> {
        #[cfg(feature = "esp32")]
        if tx >= 34 {
            return Err("the second one can only listen");
        }
        let place = critical_section::with(|cs| {
            LISTENING.iter().position(|port| port.borrow(cs).borrow().is_none())
        })
        .ok_or("every serial port this chip has for parts is in use")?;
        // It says that something came after 32 bytes, or when the part pauses.
        let config = SerialConfig::default()
            .with_baudrate(baud)
            .with_rx(RxConfig::default().with_fifo_full_threshold(32));
        // The board hands each pin out once, and a port is taken here only.
        let port = match place {
            0 => Uart::new(unsafe { UART1::steal() }, config),
            #[cfg(any(feature = "esp32", feature = "esp32s3"))]
            _ => Uart::new(unsafe { UART2::steal() }, config),
            #[cfg(any(feature = "esp32c3", feature = "esp32c6", feature = "esp32s2"))]
            _ => return Err("every serial port this chip has for parts is in use"),
        };
        let mut port = port
            .map_err(|_| "the chip cannot send at that baud rate")?
            .with_rx(unsafe { AnyPin::steal(rx) })
            .with_tx(unsafe { AnyPin::steal(tx) });
        port.set_interrupt_handler(match place {
            #[cfg(any(feature = "esp32", feature = "esp32s3"))]
            1 => second_port_heard,
            _ => first_port_heard,
        });
        port.listen(UartInterrupt::RxFifoFull | UartInterrupt::RxTimeout);
        let (listens, sends) = port.split();
        critical_section::with(|cs| LISTENING[place].borrow(cs).replace(Some(listens)));
        Ok((RawSerial { sends }, place))
    }

    pub fn send(&mut self, bytes: &[u8]) {
        let mut left = bytes;
        while !left.is_empty() {
            match self.sends.write(left) {
                Ok(count) => left = &left[count..],
                Err(_) => break,
            }
        }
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
