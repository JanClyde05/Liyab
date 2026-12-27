//! The Liyab kit: short words for what a first program does.
//!
//! A sketch that begins with `use liyab::prelude::*;` can blink a light, read a pin, wait,
//! print and talk to the common parts without naming one register or one type of the chip.
//! The same sketch then builds for every board Liyab knows, because what differs between
//! chips is in here and not in the sketch.
//!
//! Nothing in here is hidden magic. Each word is a few lines over the chip's own library
//! (esp-hal on an ESP32, embassy-rp on a Raspberry Pi Pico), and the lessons take them apart.
//! When a program outgrows the kit, the libraries underneath are still there to use.

#![cfg_attr(not(feature = "host"), no_std)]

mod board;
pub mod parts;
mod serial;
mod soft_i2c;
#[cfg(feature = "esp")]
#[path = "esp.rs"]
mod sys;
#[cfg(feature = "rp")]
#[path = "rp.rs"]
mod sys;
#[cfg(feature = "stm")]
#[path = "stm.rs"]
mod sys;
#[cfg(feature = "host")]
#[path = "host.rs"]
mod sys;

use core::cell::Cell;
use core::fmt::{self, Binary, Display, Octal, UpperHex};

use critical_section::Mutex;

pub use serial::Serial;
pub use soft_i2c::{I2c, I2cError};
/// Marks the function a program starts in. It must never return: `fn main() -> !`.
#[cfg(not(feature = "host"))]
pub use sys::entry;

/// Where the parts of the examples go on this board, as numbers of pins.
pub mod pins {
    pub use crate::board::{
        ANALOG, ANALOG_B, BUTTON, CS, LED, MISO, MOSI, PIN_A, PIN_B, PIN_C, PIN_D, RX, SCK, SCL,
        SDA, TX,
    };
    /// On an STM32 a pin has a letter and a number: `PA5`, `PB12`, `PC13`.
    #[cfg(feature = "stm")]
    pub use crate::sys::names::*;
}

/// Everything a sketch usually wants, in one line: `use liyab::prelude::*;`.
pub mod prelude {
    pub use crate::parts::*;
    pub use crate::pins::*;
    #[cfg(not(feature = "host"))]
    pub use crate::entry;
    pub use crate::{
        bin, dec, deep_sleep, heard, hex, microsec, milsec, oct, print, println, random, restart,
        scale, wait_ms, wait_us, Analog, Board, Button, Every, I2c, I2cError, Light, Line, Pin, Pwm, Serial,
        Tenths,
    };
    #[doc(hidden)]
    pub use crate::{micros, micsec, millis};
}

/// The name of the board this program was built for.
pub const BOARD: &str = board::NAME;

static STARTED: Mutex<Cell<bool>> = Mutex::new(Cell::new(false));
/// The pins that are in use, one bit for each number.
static TAKEN: Mutex<Cell<u64>> = Mutex::new(Cell::new(0));
static SEED: Mutex<Cell<u32>> = Mutex::new(Cell::new(0));

/// A number with one digit after the point, kept as a whole number of tenths: 23.4 is
/// `Tenths(234)`. A chip counts in whole numbers quickly and in fractions slowly, and a
/// sensor is rarely better than a tenth anyway. It prints as `23.4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tenths(pub i32);

impl Tenths {
    /// The part before the point.
    pub fn whole(self) -> i32 {
        self.0 / 10
    }

    /// The reading as a decimal number for math. For example, 234 tenths gives 23.4.
    pub fn dec(self) -> f32 {
        self.0 as f32 / 10.0
    }

    /// As `dec`. The word was `as_decimal` in build 14.
    #[doc(hidden)]
    pub fn as_decimal(self) -> f32 {
        self.dec()
    }

    /// As `dec`. The word was `as_f32` before 15 December 2026.
    #[doc(hidden)]
    pub fn as_f32(self) -> f32 {
        self.dec()
    }
}

impl core::fmt::Display for Tenths {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let size = self.0.unsigned_abs();
        write!(f, "{}{}.{}", sign, size / 10, size % 10)
    }
}

// Adapt Rust's base formatters to the same {} students use for any other reading.
// The number stays in its own type, with no heap or temporary string on the chip.
struct Digits<T>(T, fn(&T, &mut fmt::Formatter<'_>) -> fmt::Result);

impl<T> Display for Digits<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (self.1)(&self.0, f)
    }
}

/// Show a number in decimal, base ten. For example, the answer for 42 is 42.
pub fn dec(number: impl Display) -> impl Display {
    number
}

/// Show an integer in hexadecimal, base sixteen. For example, 42 prints as 2A.
pub fn hex(number: impl UpperHex) -> impl Display {
    Digits(number, UpperHex::fmt)
}

/// Show an integer in binary, base two. For example, 42 prints as 101010.
pub fn bin(number: impl Binary) -> impl Display {
    Digits(number, Binary::fmt)
}

/// Show an integer in octal, base eight. For example, 42 prints as 52.
pub fn oct(number: impl Octal) -> impl Display {
    Digits(number, Octal::fmt)
}

/// A number from 0 up to, but not reaching, `below`. Good for a game, not for a secret.
pub fn random(below: u32) -> u32 {
    if below == 0 {
        return 0;
    }
    critical_section::with(|cs| {
        let seed = SEED.borrow(cs);
        let mut x = seed.get();
        if x == 0 {
            // The first time, the moment it is asked is what nobody could predict.
            x = (microsec() as u32) | 1;
        }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        seed.set(x);
        x % below
    })
}

/// Starts the program again from its first line, as the reset button of the board does. What
/// was in its variables is lost.
pub fn restart() -> ! {
    sys::restart()
}

/// Switches nearly everything off for so many seconds, and then the program begins again at its
/// first line, with nothing in its variables. So a battery lasts for months: measure, tell,
/// sleep. An ESP32 truly sleeps. An RP2040 and an STM32 wait for that long with everything on
/// and begin again as well: the program does the same there, and saves nothing yet.
pub fn deep_sleep(seconds: u32) -> ! {
    sys::deep_sleep(seconds.max(1))
}

/// Takes a number from one range to another: `scale(knob, (0, 1000), (0, 180))` makes a
/// knob's share of full scale an angle for a servo. A number outside the first range is
/// taken as its nearest end.
pub fn scale(value: i32, from: (i32, i32), to: (i32, i32)) -> i32 {
    if from.0 == from.1 {
        return to.0;
    }
    let value = i64::from(value.clamp(from.0.min(from.1), from.0.max(from.1)));
    let (from_start, from_end) = (i64::from(from.0), i64::from(from.1));
    let (to_start, to_end) = (i64::from(to.0), i64::from(to.1));
    (to_start + (value - from_start) * (to_end - to_start) / (from_end - from_start)) as i32
}

/// Microseconds since the board started.
pub fn microsec() -> u64 {
    sys::microsec()
}

/// Milliseconds since the board started.
pub fn milsec() -> u64 {
    sys::microsec() / 1000
}

/// As `microsec`. The word was `micsec` in build 14.
#[doc(hidden)]
pub fn micsec() -> u64 {
    microsec()
}

/// As `microsec`. The word was `micros` before 15 December 2026, and a sketch written then
/// still builds.
#[doc(hidden)]
pub fn micros() -> u64 {
    microsec()
}

/// As `milsec`. The word was `millis` before 15 December 2026, and a sketch written then
/// still builds.
#[doc(hidden)]
pub fn millis() -> u64 {
    milsec()
}

/// Waits so many microseconds. A millionth of a second each.
pub fn wait_us(microseconds: u32) {
    sys::wait_us(microseconds);
}

/// Waits so many milliseconds. A thousandth of a second each.
pub fn wait_ms(milliseconds: u32) {
    let until = microsec() + u64::from(milliseconds) * 1000;
    loop {
        // Read the clock once. A second read could already be past the deadline.
        let left = until.saturating_sub(microsec());
        if left == 0 {
            break;
        }
        sys::wait_us(left.min(10_000) as u32);
    }
}

#[doc(hidden)]
pub fn _print(what: core::fmt::Arguments) {
    sys::print(what);
}

/// Writes to the serial monitor, with no new line at the end.
#[macro_export]
macro_rules! print {
    ($($what:tt)*) => {
        $crate::_print(format_args!($($what)*))
    };
}

/// Writes a line to the serial monitor.
#[macro_export]
macro_rules! println {
    () => {
        $crate::_print(format_args!("\n"))
    };
    ($($what:tt)*) => {{
        $crate::_print(format_args!($($what)*));
        $crate::_print(format_args!("\n"));
    }};
}

/// One pin of the board, by its number. What it does is set as the program runs: it can
/// be an output now and an input a moment later, which some parts need.
pub struct Pin {
    raw: sys::RawPin,
    number: u8,
    level: bool,
}

impl Pin {
    fn take(number: u8) -> Pin {
        Pin { raw: sys::RawPin::take(number), number, level: false }
    }

    /// The number of the pin.
    pub fn number(&self) -> u8 {
        self.number
    }

    /// Makes the pin drive its wire high or low.
    pub fn as_output(&mut self) {
        // The level goes with it, so that the wire does not twitch as the pin begins to
        // drive it.
        self.raw.output(self.level);
    }

    /// Makes the pin listen, with nothing pulling it either way.
    pub fn as_input(&mut self) {
        self.raw.input(0);
    }

    /// Makes the pin listen, held high by a resistor inside the chip. A button to ground
    /// then reads low when pressed.
    pub fn as_input_pullup(&mut self) {
        self.raw.input(1);
    }

    /// Makes the pin listen, held low by a resistor inside the chip.
    pub fn as_input_pulldown(&mut self) {
        self.raw.input(-1);
    }

    /// Makes the pin able only to pull its wire low or to let it go, which is how wires
    /// are shared by several parts. A resistor inside the chip pulls it high.
    pub fn as_open_drain(&mut self) {
        self.level = true;
        self.raw.open_drain();
    }

    /// Drives the wire high: 3.3 V on these boards.
    pub fn high(&mut self) {
        self.set(true);
    }

    /// Drives the wire low: 0 V.
    pub fn low(&mut self) {
        self.set(false);
    }

    /// Drives the wire high for `true` and low for `false`.
    pub fn set(&mut self, high: bool) {
        self.level = high;
        self.raw.set(high);
    }

    /// Changes the wire to the other level: high if it was driven low, low if it was driven
    /// high.
    pub fn toggle(&mut self) {
        self.set(!self.level);
    }

    /// Whether the wire is high at this moment.
    pub fn is_high(&self) -> bool {
        self.raw.get()
    }

    /// Whether the wire is low at this moment.
    pub fn is_low(&self) -> bool {
        !self.raw.get()
    }

    /// Waits until the pin reads high (or low), but no longer than so many microseconds.
    /// Gives how long it took, or nothing if the time ran out.
    pub fn wait_for(&self, high: bool, at_most_us: u32) -> Option<u32> {
        let from = microsec();
        while self.raw.get() != high {
            if microsec() - from > u64::from(at_most_us) {
                return None;
            }
        }
        Some((microsec() - from) as u32)
    }

    /// Measures one pulse: waits for the pin to go to the level, then times how long it
    /// stays there. Nothing if either took longer than `at_most_us`.
    pub fn pulse_us(&self, high: bool, at_most_us: u32) -> Option<u32> {
        self.wait_for(high, at_most_us)?;
        self.wait_for(!high, at_most_us)
    }
}

/// The pin a part goes on: its number, or a pin you already took from the board.
///
/// `Servo::new(PIN_A)` and `Servo::new(board.pin(PIN_A))` do the same. The board has to be
/// started first, and a pin can be taken once.
#[diagnostic::on_unimplemented(
    message = "a part goes on a pin, and `{Self}` is neither a pin nor the number of one",
    label = "a pin's number goes here, like `PIN_A`",
    note = "the number of a pin is a `u8`"
)]
pub trait PinOrNumber {
    /// The pin itself, for the part that asked for it.
    #[doc(hidden)]
    #[track_caller]
    fn taken(self) -> Pin;
}

impl PinOrNumber for Pin {
    fn taken(self) -> Pin {
        self
    }
}

impl PinOrNumber for u8 {
    #[track_caller]
    fn taken(self) -> Pin {
        take(self)
    }
}

/// The pins a part with four wires goes on.
#[track_caller]
pub(crate) fn four(pins: [impl PinOrNumber; 4]) -> [Pin; 4] {
    let [first, second, third, fourth] = pins;
    [first.taken(), second.taken(), third.taken(), fourth.taken()]
}

/// The place of a pin among those that are in use. Nothing for a number no chip has.
fn place_of(number: u8) -> u64 {
    1_u64.checked_shl(u32::from(number)).unwrap_or(0)
}

/// Writes down that a pin is in use, and stops the program if it was already.
#[track_caller]
fn claim(number: u8) {
    let before = critical_section::with(|cs| {
        let taken = TAKEN.borrow(cs);
        taken.replace(taken.get() | place_of(number))
    });
    if before & place_of(number) != 0 {
        panic!("Pin {} is already in use by another part of the program.", number);
    }
}

/// Takes a pin by its number, for the board's own words and for the parts.
#[track_caller]
fn take(number: u8) -> Pin {
    if !critical_section::with(|cs| STARTED.borrow(cs).get()) {
        panic!("The board was not started. Write `let mut board = Board::start();` before the first part.");
    }
    if !board::PINS.contains(&number) {
        panic!("The {} has no pin {} for a program to use.", board::NAME, number);
    }
    claim(number);
    Pin::take(number)
}

/// A light: the one on the board, or an LED of your own on a pin. On a board whose
/// light is a colored one, it can show colors.
pub struct Light {
    plain: Option<Pin>,
    /// The same pin, once the light was given a brightness.
    dimmed: Option<Pwm>,
    low_is_on: bool,
    pixel: Option<sys::Pixel>,
    lit: bool,
    color: (u8, u8, u8),
    percent: u8,
}

impl Light {
    /// An LED of your own: from the pin, through a resistor of 220 to 1000 ohm, to ground.
    #[track_caller]
    pub fn at(pin: impl PinOrNumber) -> Light {
        let mut pin = pin.taken();
        pin.low();
        pin.as_output();
        Light { plain: Some(pin), ..Light::nowhere() }
    }

    /// A light that is on no pin yet, and dark.
    fn nowhere() -> Light {
        Light {
            plain: None,
            dimmed: None,
            low_is_on: false,
            pixel: None,
            lit: false,
            color: (40, 12, 0),
            percent: 100,
        }
    }

    fn show(&mut self) {
        let percent = if self.lit { u32::from(self.percent) } else { 0 };
        if let Some(pin) = &mut self.plain {
            pin.set(self.lit != self.low_is_on);
        }
        if let Some(beat) = &mut self.dimmed {
            beat.percent(if self.low_is_on { 100 - percent } else { percent });
        }
        if let Some(pixel) = &mut self.pixel {
            let part_of = |color: u8| (u32::from(color) * percent / 100) as u8;
            pixel.show(part_of(self.color.0), part_of(self.color.1), part_of(self.color.2));
        }
    }

    /// Switches the light on.
    pub fn on(&mut self) {
        self.set(true);
    }

    /// Switches the light off.
    pub fn off(&mut self) {
        self.set(false);
    }

    /// Switches the light on for `true` and off for `false`.
    pub fn set(&mut self, lit: bool) {
        self.lit = lit;
        self.show();
    }

    /// Changes the light to the other state: on if it was off, off if it was on.
    pub fn toggle(&mut self) {
        self.set(!self.lit);
    }

    /// Whether the light is on.
    pub fn is_on(&self) -> bool {
        self.lit
    }

    /// How bright it is, from 0 to 100, and switches it on. It stays that bright until it
    /// is told another. The eye takes little for a lot: 20 looks about half as bright as
    /// 100.
    pub fn brightness(&mut self, percent: u32) {
        self.lit = percent > 0;
        if self.lit {
            // Not for 0: `on` brings back the brightness it had.
            self.percent = percent.min(100) as u8;
        }
        if let Some(pin) = self.plain.take() {
            self.dimmed = Some(Pwm::at(pin));
        }
        self.show();
    }

    /// Whether the light of this board can show colors.
    pub fn has_color(&self) -> bool {
        self.pixel.is_some()
    }

    /// Shows a color: how much red, green and blue, each from 0 to 255. On a board with a
    /// plain light, anything but black switches it on.
    pub fn color(&mut self, red: u8, green: u8, blue: u8) {
        self.color = (red, green, blue);
        self.lit = (red, green, blue) != (0, 0, 0);
        self.show();
    }

    /// As `color`. The word was `colour` before 15 December 2026, and a sketch written
    /// then still builds.
    #[doc(hidden)]
    pub fn colour(&mut self, red: u8, green: u8, blue: u8) {
        self.color(red, green, blue);
    }

    /// As `has_color`. The word was `has_colour` before 15 December 2026.
    #[doc(hidden)]
    pub fn has_colour(&self) -> bool {
        self.has_color()
    }
}

/// A button: the one on the board, or one of your own between a pin and ground.
pub struct Button {
    pin: Option<Pin>,
    was_down: bool,
}

impl Button {
    /// A button of your own, from the pin to ground. The pin is held high from inside the
    /// chip, so it reads low while the button is down, and no resistor is needed.
    #[track_caller]
    pub fn at(pin: impl PinOrNumber) -> Button {
        let mut pin = pin.taken();
        pin.as_input_pullup();
        Button { pin: Some(pin), was_down: false }
    }

    /// Whether it has been pressed since this was last asked: true once for each press,
    /// however long the button is held. Ask it every few milliseconds.
    pub fn was_pressed(&mut self) -> bool {
        let down = self.is_pressed();
        let pressed = down && !self.was_down;
        if down != self.was_down {
            // The contacts bounce for a moment. Wait until they have settled.
            wait_ms(20);
        }
        self.was_down = down;
        pressed
    }

    /// Whether it is held down at this moment.
    pub fn is_pressed(&mut self) -> bool {
        match &self.pin {
            Some(pin) => pin.is_low(),
            None => sys::board_button(),
        }
    }

    /// Waits for one press: down, and up again. The short waits let the contacts settle.
    pub fn wait_for_press(&mut self) {
        while !self.is_pressed() {
            wait_ms(1);
        }
        wait_ms(30);
        while self.is_pressed() {
            wait_ms(1);
        }
        wait_ms(30);
    }
}

/// Something that is due every so often. Ask it each time round the loop: it says yes
/// once when its time has come, and the loop is free to do other things in between. A
/// wait does not let it: while a program waits, it does nothing else.
///
/// Nothing to wire: it reads the clock of the board. Make one for each thing that has a
/// rhythm of its own.
pub struct Every {
    each_us: u64,
    next: u64,
}

impl Every {
    /// Due every so many milliseconds, the first time that long from now.
    pub fn ms(milliseconds: u32) -> Every {
        let each_us = u64::from(milliseconds.max(1)) * 1000;
        Every { each_us, next: microsec() + each_us }
    }

    /// Whether its time has come round again. It says yes once each time, so ask it every
    /// time round the loop. It keeps its rhythm, and a loop that was held up for longer
    /// than that does not make it hurry afterwards.
    pub fn is_due(&mut self) -> bool {
        let now = microsec();
        if now < self.next {
            return false;
        }
        self.next += self.each_us;
        if self.next <= now {
            self.next = now + self.each_us;
        }
        true
    }

    /// Changes how often it is due. The new rhythm counts from now.
    pub fn set_ms(&mut self, milliseconds: u32) {
        self.each_us = u64::from(milliseconds.max(1)) * 1000;
        self.next = microsec() + self.each_us;
    }
}

/// How many letters a line holds. The longest sentence of a GPS has 82.
const LINE_ROOM: usize = 96;

/// A line that was typed in the serial monitor and sent to the board, or that a part sent
/// over a `Serial`. It holds 96 letters at most: what came beyond that is left out.
///
/// What is typed comes over the cable that `println!` goes out by, so there is nothing more
/// to plug in.
#[derive(Clone, Copy)]
pub struct Line {
    letters: [u8; LINE_ROOM],
    count: usize,
}

impl Line {
    pub(crate) const fn empty() -> Line {
        Line { letters: [0; LINE_ROOM], count: 0 }
    }

    /// Takes one more letter. At a line end it gives the line that is whole now, and begins
    /// an empty one.
    pub(crate) fn typed(&mut self, letter: u8) -> Option<Line> {
        match letter {
            b'\n' | b'\r' => {
                // A line end is often two letters, and a line of nothing is not a line.
                let line = core::mem::replace(self, Line::empty());
                return (!line.text().is_empty()).then_some(line);
            }
            // The key that takes a letter back, from a terminal that sends every key.
            8 | 127 => self.count = self.count.saturating_sub(1),
            _ => {
                if self.count < LINE_ROOM {
                    self.letters[self.count] = letter;
                    self.count += 1;
                }
            }
        }
        None
    }

    /// The line as text, without the spaces at its two ends.
    pub fn text(&self) -> &str {
        let letters = &self.letters[..self.count];
        let whole = match core::str::from_utf8(letters) {
            Ok(text) => text,
            // A letter of several bytes was cut in two at the end. What is whole is kept.
            Err(cut) => core::str::from_utf8(&letters[..cut.valid_up_to()]).unwrap_or(""),
        };
        whole.trim()
    }

    /// Whether the line is this word. Large and small letters are the same to it: "ON",
    /// "On" and "on" are all `line.is("on")`.
    pub fn is(&self, word: &str) -> bool {
        self.text().eq_ignore_ascii_case(word.trim())
    }

    /// The line as a whole number, if it is one: "250" gives 250 and "-4" gives -4.
    /// Nothing for a line that is not a number.
    pub fn number(&self) -> Option<i32> {
        self.text().parse().ok()
    }

    /// The number after a word: for the line "blink 200", `line.number_after("blink")`
    /// gives 200. Nothing if the line begins with another word, or no number follows.
    pub fn number_after(&self, word: &str) -> Option<i32> {
        let mut words = self.text().split_whitespace();
        if !words.next()?.eq_ignore_ascii_case(word.trim()) {
            return None;
        }
        words.next()?.parse().ok()
    }
}

impl core::fmt::Display for Line {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.text())
    }
}

/// What is being typed, until its line is whole.
static TYPING: Mutex<Cell<Line>> = Mutex::new(Cell::new(Line::empty()));

/// A line that was typed in the serial monitor, once it was sent with Send or the Enter
/// key. Ask every time round the loop: it gives each line once, and nothing while no
/// whole line has come. A loop that waits long between asking hears late.
pub fn heard() -> Option<Line> {
    let mut so_far = critical_section::with(|cs| TYPING.borrow(cs).get());
    let mut whole = None;
    while let Some(letter) = sys::typed() {
        whole = so_far.typed(letter);
        if whole.is_some() {
            break;
        }
    }
    critical_section::with(|cs| TYPING.borrow(cs).set(so_far));
    whole
}

/// A pin that measures a voltage.
pub struct Analog {
    raw: sys::RawAnalog,
}

impl Analog {
    /// The voltage at the pin in millivolts. One volt is 1000 millivolts.
    #[allow(non_snake_case)]
    pub fn milVolts(&mut self) -> u32 {
        self.raw.millivolts()
    }

    /// The pin voltage in microvolts. This changes the unit, not the precision of the pin.
    #[allow(non_snake_case)]
    pub fn microVolts(&mut self) -> u32 {
        self.milVolts() * 1000
    }

    /// The reading on a scale of 0 to 1000. Half of the full range gives 500.
    pub fn kilo(&mut self) -> u32 {
        (self.milVolts() * 1000 / sys::ANALOG_FULL_MV).min(1000)
    }

    /// As `milVolts`. The word was `millivolts` through build 14.
    #[doc(hidden)]
    pub fn millivolts(&mut self) -> u32 {
        self.milVolts()
    }

    /// As `kilo`. The word was `per_thousand` in build 14.
    #[doc(hidden)]
    pub fn per_thousand(&mut self) -> u32 {
        self.kilo()
    }

    /// As `kilo`. The word was `per_mille` before 15 December 2026.
    #[doc(hidden)]
    pub fn per_mille(&mut self) -> u32 {
        self.kilo()
    }
}

/// How many times a second a `Pwm` switches its pin on, if it is told nothing else.
const PWM_BEATS: u32 = 1000;

/// How long the pin of a `Pwm` is on in each beat.
#[derive(Clone, Copy)]
enum On {
    /// So many thousandths of the beat.
    Kilo(u32),
    /// So many microseconds, however long the beat is.
    Pulse(u32),
}

/// A pin that the chip switches on and off by itself, many times a second. The longer it is
/// on in each beat, the brighter an LED looks and the faster a motor turns. This is PWM,
/// pulse width modulation.
///
/// The program says how much, once, and goes on with something else: the chip keeps the
/// beat.
pub struct Pwm {
    raw: sys::RawPwm,
    on: On,
}

impl Pwm {
    /// A pin of your own, off to begin with. It beats 1000 times a second.
    #[track_caller]
    pub fn at(pin: impl PinOrNumber) -> Pwm {
        let pin = pin.taken();
        let number = pin.number();
        // The pin is handed on to the part of the chip that keeps the beat.
        core::mem::forget(pin);
        match sys::RawPwm::take(number, PWM_BEATS) {
            Ok(raw) => Pwm { raw, on: On::Kilo(0) },
            Err(why) => panic!("Pin {} cannot do PWM: {}.", number, why),
        }
    }

    /// How much of the time the pin is on, from 0 to 100.
    pub fn percent(&mut self, share: u32) {
        self.kilo(share.min(100) * 10);
    }

    /// How much of the time the pin is on, from 0 to 1000. It is the scale an `Analog` pin
    /// reads on, so a knob sets a light with `lamp.kilo(knob.kilo())`.
    pub fn kilo(&mut self, share: u32) {
        self.on = On::Kilo(share.min(1000));
        self.show();
    }

    /// Switches the pin off until it is told something else.
    pub fn off(&mut self) {
        self.kilo(0);
    }

    /// How many times a second the pin goes on, from 10 to 40,000. A light wants 200 or
    /// more, a small motor about 1000, a servo exactly 50. Pins that keep one beat between
    /// them change together: on an RP2040 a pin and its neighbor (2 and 3, 4 and 5), on an
    /// STM32 all of them, up to 4000.
    pub fn hertz(&mut self, beats: u32) {
        self.raw.beats(beats.clamp(sys::PWM_SLOWEST, sys::PWM_FASTEST));
        self.show();
    }

    /// Keeps the pin on for so many microseconds in each beat. A servo and the driver of a
    /// brushless motor go by that: 50 beats a second, and 1000 to 2000 microseconds.
    pub fn pulse_us(&mut self, microseconds: u32) {
        self.on = On::Pulse(microseconds);
        self.show();
    }

    fn show(&mut self) {
        match self.on {
            On::Kilo(share) => self.raw.on_for(share, 1000),
            On::Pulse(long) => {
                let beat = 1_000_000 / self.raw.hertz();
                self.raw.on_for(long.min(beat), beat);
            }
        }
    }
}

/// The board: its light, its button, and its pins.
pub struct Board {
    /// The light on the board. Where a board has no light of its own, an LED you put on
    /// the pin `LED`.
    pub led: Light,
    /// The button on the board: the one marked BOOT on most.
    pub button: Button,
    /// Nothing but `start` makes a board.
    _started: (),
}

impl Board {
    /// Starts the chip and hands over the board. Call it once, first thing in `main`.
    #[track_caller]
    pub fn start() -> Board {
        let again = critical_section::with(|cs| STARTED.borrow(cs).replace(true));
        if again {
            panic!("Board::start() was called twice. A board is started once.");
        }
        let pixel = sys::start();
        let mut board = Board {
            led: Light { low_is_on: board::LED_LIT_WHEN_LOW, ..Light::nowhere() },
            button: Button { pin: None, was_down: false },
            _started: (),
        };
        if board::LED_IS_PIXEL {
            board.led.pixel = pixel;
            claim(board::LED);
        } else if board::HAS_LED {
            claim(board::LED);
            let mut pin = Pin::take(board::LED);
            pin.set(board::LED_LIT_WHEN_LOW);
            pin.as_output();
            board.led.plain = Some(pin);
        }
        if board::BUTTON_IS_A_PIN {
            claim(board::BUTTON);
            let mut pin = Pin::take(board::BUTTON);
            pin.as_input_pullup();
            board.button.pin = Some(pin);
        }
        board.led.show();
        board
    }

    /// Takes a pin by its number. A pin can be taken once: two parts on one pin is a
    /// mistake in the wiring or in the program, and it is better to hear of it at once.
    /// A part takes the number as well: `Servo::new(PIN_A)` is `Servo::new(board.pin(PIN_A))`.
    #[track_caller]
    pub fn pin(&mut self, number: u8) -> Pin {
        take(number)
    }

    /// A pin that drives its wire, low to begin with.
    #[track_caller]
    pub fn output(&mut self, number: u8) -> Pin {
        let mut pin = self.pin(number);
        pin.as_output();
        pin
    }

    /// A pin that listens.
    #[track_caller]
    pub fn input(&mut self, number: u8) -> Pin {
        let mut pin = self.pin(number);
        pin.as_input();
        pin
    }

    /// A pin that listens and is held high from inside the chip: for a button to ground.
    #[track_caller]
    pub fn input_pullup(&mut self, number: u8) -> Pin {
        let mut pin = self.pin(number);
        pin.as_input_pullup();
        pin
    }

    /// A pin that measures a voltage. Only some pins of a chip can.
    #[track_caller]
    pub fn analog(&mut self, number: u8) -> Analog {
        let in_use = critical_section::with(|cs| TAKEN.borrow(cs).get()) & place_of(number) != 0;
        if in_use {
            panic!("Pin {} is already in use by another part of the program.", number);
        }
        match sys::RawAnalog::take(number) {
            Some(raw) => {
                claim(number);
                Analog { raw }
            }
            None => panic!("Pin {} of this board cannot measure a voltage.", number),
        }
    }

    /// A pin that the chip switches on and off by itself, many times a second: to dim an
    /// LED or to slow a motor down.
    #[track_caller]
    pub fn pwm(&mut self, number: u8) -> Pwm {
        Pwm::at(self.pin(number))
    }

    /// A serial port for a part that talks that way: a GPS, a Bluetooth module, a modem.
    /// First the pin that listens, then the pin that sends, then the baud rate of the part.
    #[track_caller]
    pub fn serial(&mut self, rx: u8, tx: u8, baud: u32) -> Serial {
        Serial::on(self.pin(rx), self.pin(tx), baud)
    }

    /// An I2C bus on two pins: data and clock. Many parts can share the two wires: hand
    /// each of them `&bus`.
    #[track_caller]
    pub fn i2c(&mut self, sda: u8, scl: u8) -> I2c {
        I2c::new(self.pin(sda), self.pin(scl))
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;

    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::string::String;

    use super::*;
    use crate::parts::{Bh1750, Buzzer, Ds3231, Keypad, Servo, Stepper, Ultrasonic};

    /// A board that was started, without the light and the button that `start` puts on pins.
    fn a_board() -> Board {
        critical_section::with(|cs| STARTED.borrow(cs).set(true));
        Board { led: Light::at(Pin::take(63)), button: Button::at(Pin::take(62)), _started: () }
    }

    /// The words a program stops with.
    fn stopped_with<T>(what: impl FnOnce() -> T) -> String {
        let Err(stop) = catch_unwind(AssertUnwindSafe(what)) else {
            panic!("it went on where it had to stop");
        };
        match stop.downcast::<String>() {
            Ok(words) => *words,
            Err(stop) => String::from(*stop.downcast::<&str>().unwrap()),
        }
    }

    #[test]
    fn tenths_print_with_one_digit_after_the_point() {
        assert_eq!(format!("{}", Tenths(234)), "23.4");
        assert_eq!(format!("{}", Tenths(5)), "0.5");
        assert_eq!(format!("{}", Tenths(-5)), "-0.5");
        assert_eq!(format!("{}", Tenths(-101)), "-10.1");
        assert_eq!(format!("{}", Tenths(0)), "0.0");
        assert_eq!(Tenths(-101).whole(), -10);
    }

    #[test]
    fn a_number_is_taken_from_one_range_to_another() {
        assert_eq!(scale(500, (0, 1000), (0, 180)), 90);
        assert_eq!(scale(0, (0, 1000), (0, 180)), 0);
        assert_eq!(scale(1000, (0, 1000), (0, 180)), 180);
        // Outside the range is its nearest end, and a range may run backwards.
        assert_eq!(scale(1500, (0, 1000), (0, 180)), 180);
        assert_eq!(scale(250, (0, 1000), (100, 0)), 75);
        assert_eq!(scale(7, (3, 3), (10, 20)), 10);
    }

    #[test]
    fn random_numbers_stay_below_what_was_asked() {
        let mut seen = [false; 6];
        for _ in 0..600 {
            seen[random(6) as usize] = true;
        }
        assert!(seen.iter().all(|&face| face), "a die of six sides never showed one of them");
        assert_eq!(random(0), 0);
        assert_eq!(random(1), 0);
    }

    #[test]
    fn what_is_due_every_so_often_says_so_once_each_time() {
        let mut slow = Every::ms(10_000);
        assert!(!slow.is_due(), "it is not due the moment it is made");
        // A loop that goes round far more often than that: it is due about every 20 ms,
        // once each time, and never twice running. The clock is read before it is made,
        // so that it cannot be due more often than is counted here: after 20, 40, 60, 80
        // and 100 ms. A computer that was busy with something else for a moment can make
        // it miss a turn, and never gain one: this test failed with six on a busy laptop
        // on 14 December 2026, when the clock was read after.
        let began = microsec();
        let mut every = Every::ms(20);
        let (mut times, mut before) = (0, false);
        while microsec() - began < 110_000 {
            let due = every.is_due();
            assert!(!(due && before), "due twice running");
            before = due;
            times += u32::from(due);
        }
        assert!((3..=5).contains(&times), "{times} times in 110 ms");
        // Held up for several of its turns, it is due once, and then keeps to its rhythm
        // from there: it does not make up for the turns it missed.
        wait_ms(90);
        assert!(every.is_due());
        assert!(!every.is_due());
        // And its rhythm can be changed. The new one counts from now.
        every.set_ms(10_000);
        assert!(!every.is_due());
        every.set_ms(5);
        wait_ms(6);
        assert!(every.is_due());
    }

    #[test]
    fn a_line_that_was_typed_is_heard_once_it_is_whole() {
        // This is the one test that types: what is typed is kept in one place.
        assert!(heard().is_none(), "a line was heard and nothing was typed");
        crate::sys::type_in("on\n");
        let line = heard().expect("a whole line was typed");
        assert_eq!(line.text(), "on");
        assert!(line.is("on") && line.is("ON") && line.is(" On "));
        assert!(!line.is("off"));
        assert_eq!(format!("{line}"), "on");
        assert!(heard().is_none(), "the same line was given twice");

        // Half a line is not a line yet. A line end of two letters ends one line, not two.
        crate::sys::type_in("of");
        assert!(heard().is_none());
        crate::sys::type_in("f\r\n  \r\n");
        assert!(heard().is_some_and(|line| line.is("off")));
        assert!(heard().is_none(), "a line of nothing was given as a line");

        // Two lines that came together are given one at a time, in their order.
        crate::sys::type_in("250\n-4\nfast\n");
        assert_eq!(heard().and_then(|line| line.number()), Some(250));
        assert_eq!(heard().and_then(|line| line.number()), Some(-4));
        assert_eq!(heard().and_then(|line| line.number()), None);

        // A word and its number.
        crate::sys::type_in("Blink 200\nblink\nfade 3\nblink fast\n");
        assert_eq!(heard().and_then(|line| line.number_after("blink")), Some(200));
        assert_eq!(heard().and_then(|line| line.number_after("blink")), None);
        assert_eq!(heard().and_then(|line| line.number_after("blink")), None);
        assert_eq!(heard().and_then(|line| line.number_after("blink")), None);

        // The key that takes a letter back.
        crate::sys::type_in("onn\u{8}\n");
        assert!(heard().is_some_and(|line| line.is("on")));

        // A line that is too long is cut, and the line after it is whole.
        let long = "x".repeat(LINE_ROOM + 36);
        crate::sys::type_in(&format!("{long}\nnext\n"));
        assert_eq!(heard().map(|line| line.text().len()), Some(LINE_ROOM));
        assert!(heard().is_some_and(|line| line.is("next")));

        // A letter of several bytes that was cut in two is left out, not shown broken.
        let wide = format!("{}\u{e9}\n", "y".repeat(LINE_ROOM - 1));
        crate::sys::type_in(&wide);
        assert_eq!(heard().map(|line| line.text().len()), Some(LINE_ROOM - 1));
    }

    #[test]
    fn a_pin_is_handed_out_once() {
        // The board of these tests has the pins 0 to 29. The table of pins in use is one for
        // the whole program, so each test keeps to pins of its own.
        let mut board = a_board();
        let _first = board.pin(6);
        assert_eq!(stopped_with(|| board.pin(6)), "Pin 6 is already in use by another part of the program.");
        assert_eq!(
            stopped_with(|| board.pin(40)),
            "The board of the tests has no pin 40 for a program to use."
        );
        assert_eq!(
            stopped_with(|| board.pin(200)),
            "The board of the tests has no pin 200 for a program to use."
        );
        // A pin that measures is in use like any other, and a number no chip has is no pin.
        let _knob = board.analog(26);
        assert_eq!(stopped_with(|| board.pin(26)), "Pin 26 is already in use by another part of the program.");
        assert_eq!(stopped_with(|| board.analog(26)), "Pin 26 is already in use by another part of the program.");
        assert_eq!((place_of(63), place_of(64), place_of(255)), (1 << 63, 0, 0));
    }

    #[test]
    fn a_part_takes_the_number_of_a_pin_or_the_pin() {
        let mut board = a_board();
        let _by_number = Servo::new(10);
        let _by_name = Buzzer::new(crate::pins::MOSI);
        let _by_pin = Servo::new(board.pin(12));
        for number in [10, 11, 12] {
            assert_eq!(
                stopped_with(|| Light::at(number)),
                format!("Pin {number} is already in use by another part of the program.")
            );
        }
        assert_eq!(
            stopped_with(|| Button::at(77)),
            "The board of the tests has no pin 77 for a program to use."
        );
        // Several at once: all numbers, or all pins, or one of each.
        let _distance = Ultrasonic::new(13, board.pin(14));
        let _motor = Stepper::new([15, 16, 17, 18]);
        let _keys = Keypad::new([board.pin(19), board.pin(20), board.pin(21), board.pin(22)], [0, 1, 2, 3]);
        assert_eq!(stopped_with(|| board.pin(18)), "Pin 18 is already in use by another part of the program.");
        assert_eq!(stopped_with(|| board.pin(3)), "Pin 3 is already in use by another part of the program.");
    }

    #[test]
    fn a_pin_beats_for_as_much_of_the_time_as_it_is_told() {
        let mut board = a_board();
        let mut lamp = board.pwm(28);
        assert_eq!((lamp.raw.number, lamp.raw.hertz, lamp.raw.on), (28, 1000, 0));
        lamp.percent(25);
        assert_eq!(lamp.raw.on, 250_000);
        lamp.percent(400);
        assert_eq!(lamp.raw.on, 1_000_000);
        lamp.kilo(5);
        assert_eq!(lamp.raw.on, 5_000);
        lamp.off();
        assert_eq!(lamp.raw.on, 0);
        // A knob in the middle sets a light to the middle.
        let mut knob = board.analog(27);
        lamp.kilo(knob.kilo());
        assert_eq!(lamp.raw.on, 500_000);
        // A servo in the middle: 1500 of the 20,000 microseconds of a beat. The pulse stays
        // as long as it is when the beat gets shorter, and is never longer than the beat.
        lamp.hertz(50);
        assert_eq!(lamp.raw.on, 500_000);
        lamp.pulse_us(1500);
        assert_eq!(lamp.raw.on, 75_000);
        lamp.hertz(100);
        assert_eq!(lamp.raw.on, 150_000);
        lamp.pulse_us(90_000);
        assert_eq!(lamp.raw.on, 1_000_000);
        lamp.hertz(1_000_000);
        assert_eq!(lamp.raw.hertz, 40_000);
        lamp.hertz(0);
        assert_eq!(lamp.raw.hertz, 10);
        assert_eq!(stopped_with(|| board.pin(28)), "Pin 28 is already in use by another part of the program.");
    }

    #[test]
    fn a_light_that_was_dimmed_comes_back_as_bright_as_it_was() {
        let _board = a_board();
        let mut lamp = Light::at(29);
        let beat = |lamp: &Light| lamp.dimmed.as_ref().map(|pwm| pwm.raw.on);
        lamp.on();
        assert_eq!(beat(&lamp), None, "a light that is only on or off needs no beat");
        lamp.brightness(20);
        assert_eq!((beat(&lamp), lamp.is_on()), (Some(200_000), true));
        lamp.off();
        assert_eq!((beat(&lamp), lamp.is_on()), (Some(0), false));
        lamp.toggle();
        assert_eq!(beat(&lamp), Some(200_000));
        lamp.brightness(0);
        assert_eq!((beat(&lamp), lamp.is_on()), (Some(0), false));
        lamp.on();
        assert_eq!(beat(&lamp), Some(200_000));
        // The light of many a board is on when its pin is low.
        lamp.low_is_on = true;
        lamp.brightness(20);
        assert_eq!(beat(&lamp), Some(800_000));
        lamp.off();
        assert_eq!(beat(&lamp), Some(1_000_000));
    }

    #[test]
    fn nobody_answers_on_a_bus_with_nothing_on_it() {
        let mut board = a_board();
        let bus = board.i2c(4, 5);
        // On the pins of these tests a wire reads what was last written to it, so the
        // "heard" bit is never pulled low: no part is there.
        assert_eq!(bus.write(0x3C, &[0x00]), Err(I2cError::NoAnswer));
        assert!(!bus.is_there(0x3C));
        assert_eq!(bus.scan().count(), 0);
        // Two parts can be given the same bus.
        let mut light = Bh1750::new(&bus);
        let mut clock = Ds3231::new(&bus);
        assert_eq!(light.lux(), None);
        assert_eq!(clock.time(), None);
    }

    #[test]
    fn the_four_bases_print_without_changing_the_number() {
        let n = 42_u8;
        assert_eq!(format!("{} {} {} {}", dec(n), hex(n), bin(n), oct(n)), "42 2A 101010 52");
        assert_eq!(n, 42);
        assert_eq!(format!("{} {} {} {}", dec(0), hex(0), bin(0), oct(0)), "0 0 0 0");
        assert_eq!(format!("{}", hex(u64::MAX)), "FFFFFFFFFFFFFFFF");
        assert_eq!(format!("{}", bin(-1_i8)), "11111111");
        assert_eq!(format!("{:04}", hex(42_u16)), "002A");
        assert_eq!(format!("{}", dec(Tenths(-15))), "-1.5");
        assert_eq!(Tenths(-15).dec(), -1.5);
    }

    #[test]
    fn half_scale_is_five_hundred_not_five_hundred_millivolts() {
        let mut knob = Analog { raw: sys::RawAnalog::take(0).unwrap() };
        assert_eq!(knob.kilo(), 500);
        assert_eq!(knob.milVolts(), 1650);
        assert_eq!(knob.microVolts(), 1_650_000);
        assert_eq!(knob.millivolts(), knob.milVolts());
        assert_eq!(knob.per_mille(), knob.kilo());
        assert_eq!(knob.per_thousand(), knob.kilo());
    }

    #[test]
    fn the_words_of_before_15_december_2026_still_do_the_same() {
        // `colour`, `has_colour`, `millis`, `micros` and `as_f32` were the words until the
        // owner asked for ones that read more easily. A sketch written with them builds.
        let mut light = Light::at(Pin::take(61));
        light.colour(0, 255, 0);
        assert!(light.is_on());
        light.color(0, 0, 0);
        assert!(!light.is_on());
        light.colour(1, 0, 0);
        assert!(light.is_on());
        assert_eq!(light.has_colour(), light.has_color());
        assert_eq!(Tenths(234).as_f32(), Tenths(234).dec());
        assert_eq!(Tenths(234).as_decimal(), Tenths(234).dec());
        let before = micsec();
        assert!(microsec() >= before);
        let before = millis();
        assert!(milsec() >= before);
        let before = micros();
        assert!(microsec() >= before);
    }
}
