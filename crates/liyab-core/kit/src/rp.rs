//! The kit on an RP2040: the Raspberry Pi Pico and its relatives. Each word here is a few
//! lines over embassy-rp.
//!
//! One thing is more than a few lines. This chip has no serial port to the computer but
//! its own USB, and USB wants answering all the time. So a small task runs beside the
//! sketch, on an interrupt. It hands what `println!` wrote to the computer, and keeps what
//! was typed there for `heard`. The colored light of a board that has one is driven by a
//! second small task.

use core::cell::Cell;
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, Ordering};

use embassy_executor::InterruptExecutor;
use embassy_futures::join::join3;
use embassy_futures::select::{select, Either};
use embassy_rp::adc::{self, Adc};
use embassy_rp::clocks::{clk_peri_freq, clk_sys_freq};
use embassy_rp::gpio::{AnyPin, Flex, Level, Pull};
use embassy_rp::interrupt;
use embassy_rp::interrupt::{InterruptExt, Priority};
use embassy_rp::peripherals::{ADC, BOOTSEL, DMA_CH0, PIN_26, PIN_27, PIN_28, PIN_29, PIO0, USB};
use embassy_rp::pio::{self, Pio};
use embassy_rp::pio_programs::ws2812::{PioWs2812, PioWs2812Program};
use embassy_rp::{bind_interrupts, dma, pac, usb};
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
/// Raised each time the sketch writes, for the task that hands the text over.
static WRITTEN: Signal<CriticalSectionRawMutex, ()> = Signal::new();
/// Set when the text piled up and nobody took it: no serial monitor is open.
static NOBODY_LISTENS: AtomicBool = AtomicBool::new(false);
/// What was typed at the computer and the sketch has not asked for yet.
static FROM_COMPUTER: Pipe<CriticalSectionRawMutex, 256> = Pipe::new();
/// The longest line that is dropped whole when the newest text needs its room.
const LONGEST_LINE: usize = 160;
/// The color the light should show next.
static COLOR: Signal<CriticalSectionRawMutex, (u8, u8, u8)> = Signal::new();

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
    let (mut sender, mut receiver, changes) = class.split_with_control();

    let hand_over = async {
        let mut text = [0u8; 63];
        loop {
            sender.wait_connection().await;
            // Nothing to do until the sketch has written. None of it is taken yet.
            while TO_COMPUTER.is_empty() {
                WRITTEN.wait().await;
            }
            // First a knock: two packets with nothing in them. The second is let in only
            // when the first was taken, and the computer takes one only while a program
            // there has the port open. So what follows goes to somebody. Until then the
            // text stays in the pipe, where the newest lines push out the oldest: a
            // monitor that is opened late is shown what the board said last.
            if sender.write_packet(&[]).await.is_err() || sender.write_packet(&[]).await.is_err() {
                continue;
            }
            NOBODY_LISTENS.store(false, Ordering::Relaxed);
            // One less than a full packet at a time, so that the computer never waits
            // for a packet that would only say "that was all".
            while let Ok(count) = TO_COMPUTER.try_read(&mut text) {
                if sender.write_packet(&text[..count]).await.is_err() {
                    break;
                }
            }
        }
    };

    // Two things come from the computer. A change to the port: a computer that opens it
    // at 1200 baud and lets go of it is asking for the loader, and the chip then restarts
    // as a drive that takes a new program. It is how a program is uploaded without a
    // finger on the BOOT button. And what is typed there, which is kept for the sketch.
    let listen = async {
        let mut typed = [0u8; 64];
        receiver.wait_connection().await;
        loop {
            match select(changes.control_changed(), receiver.read_packet(&mut typed)).await {
                Either::First(()) => {
                    if receiver.line_coding().data_rate() == 1200 && !receiver.dtr() {
                        embassy_rp::rom_data::reset_to_usb_boot(0, 0);
                    }
                }
                // What does not fit is left out: a sketch that never asks for what was
                // typed must not keep the computer waiting.
                Either::Second(Ok(count)) => {
                    let _ = FROM_COMPUTER.try_write(&typed[..count]);
                }
                Either::Second(Err(_)) => receiver.wait_connection().await,
            }
        }
    };

    join3(device.run(), hand_over, listen).await;
}

/// The colored light: a WS2812, which wants its color as a train of exact pulses. One of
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
        let (red, green, blue) = COLOR.wait().await;
        // Some of these lights take red first and some green first. The board file says.
        let color = if board::PIXEL_RED_FIRST {
            RGB8::new(green, red, blue)
        } else {
            RGB8::new(red, green, blue)
        };
        light.write(&[color]).await;
    }
}

pub struct Pixel(());

impl Pixel {
    pub fn show(&mut self, red: u8, green: u8, blue: u8) {
        COLOR.signal((red, green, blue));
    }
}

pub fn microsec() -> u64 {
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
                    WRITTEN.signal(());
                }
                Err(_) => {
                    // The pipe is full. A monitor that is open takes the text within a
                    // moment, so it is waited for, once.
                    if !NOBODY_LISTENS.load(Ordering::Relaxed) {
                        let from = microsec();
                        while TO_COMPUTER.is_full() && microsec() - from < 50_000 {}
                        if TO_COMPUTER.is_full() {
                            NOBODY_LISTENS.store(true, Ordering::Relaxed);
                        }
                    }
                    // Nobody is taking it: no monitor is open. A sketch must not stop
                    // for that, so the oldest line makes room for the newest.
                    if NOBODY_LISTENS.load(Ordering::Relaxed) {
                        drop_the_oldest_line();
                    }
                }
            }
        }
        Ok(())
    }
}

/// Takes the oldest line out of the pipe, so that it begins with a whole line again.
fn drop_the_oldest_line() {
    let mut one = [0u8; 1];
    for _ in 0..LONGEST_LINE {
        if TO_COMPUTER.try_read(&mut one).is_err() || one[0] == b'\n' {
            break;
        }
    }
}

pub fn print(what: core::fmt::Arguments) {
    let _ = ToComputer.write_fmt(what);
}

/// One letter of what was typed at the computer, if there is one.
pub fn typed() -> Option<u8> {
    let mut one = [0u8; 1];
    match FROM_COMPUTER.try_read(&mut one) {
        Ok(1) => Some(one[0]),
        _ => None,
    }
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

/// How many strips of lights are driven already.
static STRIPS: critical_section::Mutex<Cell<usize>> = critical_section::Mutex::new(Cell::new(0));

/// What the small machines of this chip do for each bit of a color, ten ticks of it: low for three, high for two,
/// and then high for five more when it is a 1 and low when it is a 0. The four lines are those of Raspberry Pi's
/// own example, put into numbers: `out x, 1`, `jmp !x, 3`, `jmp 0` and `nop`.
const A_BIT: [u16; 4] = [0x6221, 0x1123, 0x1400, 0xA442];

/// The wire of a strip of lights. The second block of small machines (PIO1) makes its pulses. The first drives the
/// colored light of the board, where it has one.
pub struct RawStrip {
    machine: usize,
}

impl RawStrip {
    pub fn take(number: u8) -> Result<RawStrip, &'static str> {
        let machine = critical_section::with(|cs| {
            let strips = STRIPS.borrow(cs);
            strips.replace((strips.get() + 1).min(4))
        });
        if machine >= 4 {
            return Err("four strips are driven already, and more lights can hang on one of them");
        }
        let block = pac::PIO1;
        for (place, line) in A_BIT.iter().enumerate() {
            block.instr_mem(place).write(|bits| bits.set_instr_mem(*line));
        }
        let own = block.sm(machine);
        // Ten ticks to a bit and 800,000 bits a second. The clock is divided in 256ths.
        let pace = (u64::from(clk_sys_freq()) * 256 / 8_000_000) as u32;
        own.clkdiv().write(|bits| {
            bits.set_int((pace >> 8) as u16);
            bits.set_frac((pace & 0xFF) as u8);
        });
        own.execctrl().write(|bits| {
            bits.set_wrap_bottom(0);
            bits.set_wrap_top(3);
        });
        // Three bytes to a light, the largest bit first, and room for eight lights that wait.
        own.shiftctrl().write(|bits| {
            bits.set_fjoin_tx(true);
            bits.set_autopull(true);
            bits.set_pull_thresh(24);
        });
        own.pinctrl().write(|bits| {
            bits.set_sideset_count(1);
            bits.set_sideset_base(number);
            bits.set_set_count(1);
            bits.set_set_base(number);
        });
        // `set pindirs, 1`: from here on the machine drives the pin. And `jmp 0`: it begins with the first line.
        own.instr().write(|bits| bits.set_instr(0xE081));
        own.instr().write(|bits| bits.set_instr(0x0000));
        pac::PADS_BANK0.gpio(usize::from(number)).write(|pad| pad.set_ie(true));
        pac::IO_BANK0.gpio(usize::from(number)).ctrl().write(|pin| pin.set_funcsel(7));
        block.ctrl().modify(|bits| bits.set_sm_enable(bits.sm_enable() | 1 << machine));
        Ok(RawStrip { machine })
    }

    pub fn send(&mut self, lights: impl Iterator<Item = [u8; 3]>) {
        let block = pac::PIO1;
        for [first, second, third] in lights {
            while block.fstat().read().txfull() & 1 << self.machine != 0 {}
            block.txf(self.machine).write_value(u32::from_be_bytes([first, second, third, 0]));
        }
        while block.fstat().read().txempty() & 1 << self.machine == 0 {}
        // The last light takes 30 microseconds still. A wire that is quiet for 300 more says that it was all: now the
        // lights show it.
        wait_us(330);
    }
}

/// How slow and how fast a pin can beat.
pub const PWM_SLOWEST: u32 = 10;
pub const PWM_FASTEST: u32 = 40_000;

/// The pins that beat, one bit for each of the sixteen places the chip has for them.
static BEATING: critical_section::Mutex<Cell<u16>> = critical_section::Mutex::new(Cell::new(0));

/// A pin that beats. The chip has eight clocks for it (it calls them slices), each for two
/// pins: 0 and 1 follow the first, 2 and 3 the second, and after pin 15 it begins again.
pub struct RawPwm {
    clock: usize,
    second: bool,
}

impl RawPwm {
    pub fn take(number: u8, hertz: u32) -> Result<RawPwm, &'static str> {
        let place = number % 16;
        let before = critical_section::with(|cs| {
            let beating = BEATING.borrow(cs);
            beating.replace(beating.get() | 1 << place)
        });
        if before & 1 << place != 0 {
            return Err("the pin sixteen away from it does it already, and the chip has one place for the two");
        }
        let mut pwm = RawPwm { clock: usize::from(place / 2), second: place % 2 == 1 };
        // Its neighbor may be beating at a pace of its own: then this pin joins in.
        if before & 1 << (place ^ 1) == 0 {
            pwm.beats(hertz);
        }
        pac::PADS_BANK0.gpio(usize::from(number)).write(|pad| pad.set_ie(true));
        pac::IO_BANK0.gpio(usize::from(number)).ctrl().write(|pin| pin.set_funcsel(4));
        Ok(pwm)
    }

    /// How many of the ticks of its clock make one beat.
    fn whole(&self) -> u32 {
        u32::from(pac::PWM.ch(self.clock).top().read().top()) + 1
    }

    /// How many times a second it beats, by what the clock was set to.
    pub fn hertz(&self) -> u32 {
        let divide = pac::PWM.ch(self.clock).div().read().0 >> 4;
        clk_sys_freq() / (divide * self.whole())
    }

    /// Sets the clock. What the two pins were told is kept: each stays on for the same part
    /// of a beat.
    pub fn beats(&mut self, hertz: u32) {
        let ticks = clk_sys_freq() / hertz;
        // The clock counts to 65,536 at most, so for a slow beat it is slowed down first.
        let divide = ticks / 65_000 + 1;
        let (before, whole) = (self.whole(), ticks / divide);
        let clock = pac::PWM.ch(self.clock);
        clock.div().write_value(pac::pwm::regs::ChDiv(divide << 4));
        clock.top().write(|bits| bits.set_top((whole - 1) as u16));
        clock.cc().modify(|on| {
            let as_before = |ticks: u16| (u64::from(ticks) * u64::from(whole) / u64::from(before)) as u16;
            on.set_a(as_before(on.a()));
            on.set_b(as_before(on.b()));
        });
        clock.csr().modify(|bits| bits.set_en(true));
    }

    pub fn on_for(&mut self, part: u32, of: u32) {
        let ticks = (u64::from(self.whole()) * u64::from(part) / u64::from(of)) as u16;
        pac::PWM.ch(self.clock).cc().modify(|on| {
            if self.second {
                on.set_b(ticks);
            } else {
                on.set_a(ticks);
            }
        });
    }
}

/// The two serial ports of the chip. Both are free: the computer is spoken to over USB.
pub const SERIAL_PORTS: usize = 2;

fn port_at(place: usize) -> pac::uart::Uart {
    if place == 0 { pac::UART0 } else { pac::UART1 }
}

/// Hands on what came in at a port, for the sketch to ask for.
fn take_in(place: usize) {
    let port = port_at(place);
    while !port.uartfr().read().rxfe() {
        let letter = port.uartdr().read();
        // A letter that was spoiled on the way is left out.
        if !letter.fe() && !letter.be() {
            crate::serial::came(place, letter.data());
        }
    }
    port.uarticr().write(|heard| {
        heard.set_rxic(true);
        heard.set_rtic(true);
    });
}

#[interrupt]
fn UART0_IRQ() {
    take_in(0);
}

#[interrupt]
fn UART1_IRQ() {
    take_in(1);
}

/// A serial port of the chip. Each pin has its own job in its own port: 0, 4, 8 and so on
/// send, and the pin after each of them listens.
pub struct RawSerial {
    port: pac::uart::Uart,
}

impl RawSerial {
    /// The port, and its place among those of the kit.
    pub fn take(rx: u8, tx: u8, baud: u32) -> Result<(RawSerial, usize), &'static str> {
        let port_of = |pin: u8| usize::from((pin + 4) / 8 % 2);
        if rx % 4 == 0 && tx % 4 == 1 {
            return Err("they are the wrong way round, and the one that listens (RX) comes first");
        }
        if rx % 4 != 1 || tx % 4 != 0 || port_of(rx) != port_of(tx) {
            return Err("on this chip RX and TX can be 1 and 0, 5 and 4, 9 and 8, 13 and 12, 17 and 16 or 21 and 20");
        }
        let place = port_of(tx);
        let port = port_at(place);
        if port.uartcr().read().uarten() {
            return Err("the chip has two ports, and these are pins of one that is in use");
        }
        // The clock of the port over sixteen times the baud rate, counted in 64ths.
        let baud = baud.max(1);
        let pace = ((4 * clk_peri_freq() + baud / 2) / baud).clamp(64, 65_535 * 64);
        port.uartibrd().write_value(pac::uart::regs::Uartibrd(pace / 64));
        port.uartfbrd().write_value(pac::uart::regs::Uartfbrd(pace % 64));
        // Eight bits to a letter, and room for 32 of them in the port itself.
        port.uartlcr_h().write(|line| {
            line.set_wlen(0b11);
            line.set_fen(true);
        });
        port.uartimsc().write(|tells| {
            tells.set_rxim(true);
            tells.set_rtim(true);
        });
        port.uartcr().write(|bits| {
            bits.set_uarten(true);
            bits.set_txe(true);
            bits.set_rxe(true);
        });
        for pin in [rx, tx] {
            // The wire that listens is held high, so that a pin with nothing on it hears
            // nothing.
            pac::PADS_BANK0.gpio(usize::from(pin)).write(|pad| {
                pad.set_ie(true);
                pad.set_pue(pin == rx);
            });
            pac::IO_BANK0.gpio(usize::from(pin)).ctrl().write(|bits| bits.set_funcsel(2));
        }
        if place == 0 {
            interrupt::UART0_IRQ.unpend();
            unsafe { interrupt::UART0_IRQ.enable() };
        } else {
            interrupt::UART1_IRQ.unpend();
            unsafe { interrupt::UART1_IRQ.enable() };
        }
        Ok((RawSerial { port }, place))
    }

    pub fn send(&mut self, bytes: &[u8]) {
        for byte in bytes {
            while self.port.uartfr().read().txff() {}
            self.port.uartdr().write(|letter| letter.set_data(*byte));
        }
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
