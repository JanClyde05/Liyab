//! The kit on an RP2040: the Raspberry Pi Pico and its relatives. Each word here is a few
//! lines over embassy-rp.
//!
//! One thing is more than a few lines. This chip has no serial port to the computer but
//! its own USB, and USB wants answering all the time. So a small task runs beside the
//! sketch, on an interrupt, and hands what `println!` wrote to the computer. The coloured
//! light of a board that has one is driven by a second small task.

use core::fmt::Write;
use core::sync::atomic::{AtomicBool, Ordering};

use embassy_executor::InterruptExecutor;
use embassy_futures::join::join3;
use embassy_rp::adc::{self, Adc};
use embassy_rp::gpio::{AnyPin, Flex, Level, Pull};
use embassy_rp::interrupt;
use embassy_rp::interrupt::{InterruptExt, Priority};
use embassy_rp::peripherals::{ADC, BOOTSEL, DMA_CH0, PIN_26, PIN_27, PIN_28, PIN_29, PIO0, USB};
use embassy_rp::pio::{self, Pio};
use embassy_rp::pio_programs::ws2812::{PioWs2812, PioWs2812Program};
use embassy_rp::{bind_interrupts, dma, usb};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::pipe::Pipe;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Instant};
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use smart_leds::RGB8;

use crate::board;

pub use cortex_m_rt::entry;

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => usb::InterruptHandler<USB>;
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>;
});

/// Runs the two small tasks whenever one of them has something to do, above the sketch.
static BESIDE: InterruptExecutor = InterruptExecutor::new();

#[interrupt]
unsafe fn SWI_IRQ_1() {
    unsafe { BESIDE.on_interrupt() }
}

/// What `println!` wrote and the computer has not taken yet.
static TO_COMPUTER: Pipe<CriticalSectionRawMutex, 1024> = Pipe::new();
/// Set when the text piled up and nobody took it: no serial monitor is open.
static NOBODY_LISTENS: AtomicBool = AtomicBool::new(false);
/// The colour the light should show next.
static COLOUR: Signal<CriticalSectionRawMutex, (u8, u8, u8)> = Signal::new();

pub fn start() -> Option<Pixel> {
    let _ = embassy_rp::init(Default::default());
    // The lowest urgency an interrupt can have: still above the sketch, below the USB itself.
    interrupt::SWI_IRQ_1.set_priority(Priority::P3);
    let spawner = BESIDE.start(interrupt::SWI_IRQ_1);
    spawner.spawn(usb_task().unwrap());
    if board::LED_IS_PIXEL {
        spawner.spawn(pixel_task().unwrap());
        Some(Pixel(()))
    } else {
        None
    }
}

/// The serial port over USB, as the computer sees it.
#[embassy_executor::task]
async fn usb_task() {
    // Nothing else in the kit touches the USB of the chip.
    let driver = usb::Driver::new(unsafe { USB::steal() }, Irqs);

    // The numbers a Raspberry Pi Pico gives for a serial port, so that the computer needs
    // no driver of its own.
    let mut config = embassy_usb::Config::new(0x2E8A, 0x000A);
    config.manufacturer = Some("Liyab");
    config.product = Some(board::NAME);
    config.serial_number = Some("LIYAB");
    config.max_power = 250;
    config.max_packet_size_0 = 64;

    let mut config_descriptor = [0u8; 256];
    let mut bos_descriptor = [0u8; 256];
    let mut control = [0u8; 64];
    let mut state = State::new();
    let mut builder = embassy_usb::Builder::new(
        driver,
        config,
        &mut config_descriptor,
        &mut bos_descriptor,
        &mut [],
        &mut control,
    );
    let class = CdcAcmClass::new(&mut builder, &mut state, 64);
    let mut device = builder.build();
    let (mut sender, receiver, changes) = class.split_with_control();

    let hand_over = async {
        loop {
            sender.wait_connection().await;
            let mut text = [0u8; 63];
            loop {
                // One less than a full packet at a time, so that the computer never waits
                // for a packet that would only say "that was all".
                let count = TO_COMPUTER.read(&mut text).await;
                if sender.write_packet(&text[..count]).await.is_err() {
                    break;
                }
            }
        }
    };

    // A computer that opens the port at 1200 baud and lets go of it is asking for the
    // loader: the chip then restarts as a drive that takes a new program. It is how a
    // program is uploaded without a finger on the BOOT button.
    let listen_for_the_loader = async {
        loop {
            changes.control_changed().await;
            if receiver.line_coding().data_rate() == 1200 && !receiver.dtr() {
                embassy_rp::rom_data::reset_to_usb_boot(0, 0);
            }
        }
    };

    join3(device.run(), hand_over, listen_for_the_loader).await;
}

/// The coloured light: a WS2812, which wants its colour as a train of exact pulses. One of
/// the small machines of this chip (PIO) makes them.
#[embassy_executor::task]
async fn pixel_task() {
    let Pio { mut common, sm0, .. } = Pio::new(unsafe { PIO0::steal() }, Irqs);
    let program = PioWs2812Program::new(&mut common);
    let mut light: PioWs2812<'_, PIO0, 0, 1, _> = PioWs2812::new(
        &mut common,
        sm0,
        unsafe { DMA_CH0::steal() },
        Irqs,
        unsafe { board::PixelPin::steal() },
        &program,
    );
    loop {
        let (red, green, blue) = COLOUR.wait().await;
        // Some of these lights take red first and some green first. The board file says.
        let colour = if board::PIXEL_RED_FIRST {
            RGB8::new(green, red, blue)
        } else {
            RGB8::new(red, green, blue)
        };
        light.write(&[colour]).await;
    }
}

pub struct Pixel(());

impl Pixel {
    pub fn show(&mut self, red: u8, green: u8, blue: u8) {
        COLOUR.signal((red, green, blue));
    }
}

pub fn micros() -> u64 {
    Instant::now().as_micros()
}

pub fn wait_us(microseconds: u32) {
    embassy_time::block_for(Duration::from_micros(u64::from(microseconds)));
}

struct ToComputer;

impl Write for ToComputer {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        let mut bytes = text.as_bytes();
        while !bytes.is_empty() {
            match TO_COMPUTER.try_write(bytes) {
                Ok(count) => {
                    bytes = &bytes[count..];
                    NOBODY_LISTENS.store(false, Ordering::Relaxed);
                }
                Err(_) => {
                    // The pipe is full. If nobody has been taking the text, drop it: a
                    // sketch must not stop because no monitor is open.
                    if NOBODY_LISTENS.load(Ordering::Relaxed) {
                        break;
                    }
                    let from = micros();
                    while TO_COMPUTER.is_full() {
                        if micros() - from > 50_000 {
                            NOBODY_LISTENS.store(true, Ordering::Relaxed);
                            return Ok(());
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn print(what: core::fmt::Arguments) {
    let _ = ToComputer.write_fmt(what);
}

/// The button of these boards is BOOTSEL, which is not on a pin: it is on a wire of the
/// flash memory, and reading it takes a moment in which nothing else runs.
pub fn board_button() -> bool {
    embassy_rp::bootsel::is_bootsel_pressed(unsafe { BOOTSEL::steal() })
}

pub struct RawPin {
    flex: Flex<'static>,
    open_drain: bool,
}

impl RawPin {
    pub fn take(number: u8) -> RawPin {
        // The board hands each pin out once (`Board::pin`), so nothing else holds this one.
        let pin = unsafe { AnyPin::steal(number) };
        RawPin { flex: Flex::new(pin), open_drain: false }
    }

    pub fn output(&mut self, high: bool) {
        self.open_drain = false;
        self.flex.set_level(if high { Level::High } else { Level::Low });
        self.flex.set_as_output();
    }

    pub fn input(&mut self, pull: i8) {
        self.open_drain = false;
        self.flex.set_pull(match pull {
            1 => Pull::Up,
            -1 => Pull::Down,
            _ => Pull::None,
        });
        self.flex.set_as_input();
    }

    /// This chip has no open-drain pins. The same is done by driving low, or not driving.
    pub fn open_drain(&mut self) {
        self.open_drain = true;
        self.flex.set_pull(Pull::Up);
        self.flex.set_as_input();
        self.flex.set_low();
    }

    pub fn set(&mut self, high: bool) {
        if !self.open_drain {
            self.flex.set_level(if high { Level::High } else { Level::Low });
        } else if high {
            self.flex.set_as_input();
        } else {
            self.flex.set_as_output();
        }
    }

    pub fn get(&self) -> bool {
        self.flex.is_high()
    }
}

pub struct RawAnalog {
    adc: Adc<'static, adc::Blocking>,
    channel: adc::Channel<'static>,
}

impl RawAnalog {
    /// Four pins of this chip can measure a voltage: 26 to 29.
    pub fn take(number: u8) -> Option<RawAnalog> {
        let channel = unsafe {
            match number {
                26 => adc::Channel::new_pin(PIN_26::steal(), Pull::None),
                27 => adc::Channel::new_pin(PIN_27::steal(), Pull::None),
                28 => adc::Channel::new_pin(PIN_28::steal(), Pull::None),
                29 => adc::Channel::new_pin(PIN_29::steal(), Pull::None),
                _ => return None,
            }
        };
        let adc = Adc::new_blocking(unsafe { ADC::steal() }, adc::Config::default());
        Some(RawAnalog { adc, channel })
    }

    /// Twelve bits over the 3.3 V the chip runs on.
    pub fn millivolts(&mut self) -> u32 {
        match self.adc.blocking_read(&mut self.channel) {
            Ok(raw) => u32::from(raw) * 3300 / 4095,
            Err(_) => 0,
        }
    }
}

pub const ANALOG_FULL_MV: u32 = 3300;

/// A program that cannot go on says why to the serial monitor, and stops.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    // The task that talks to the computer must run, even if interrupts were off.
    unsafe { cortex_m::interrupt::enable() };
    NOBODY_LISTENS.store(false, Ordering::Relaxed);
    let mut out = ToComputer;
    let _ = writeln!(out, "\n\nThe program stopped.");
    if let Some(place) = info.location() {
        let _ = writeln!(out, "Where: {}, line {}", place.file(), place.line());
    }
    let _ = writeln!(out, "Why: {}", info.message());
    loop {
        cortex_m::asm::wfi();
    }
}
