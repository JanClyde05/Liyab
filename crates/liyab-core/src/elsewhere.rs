//! What other languages call things, and what they are called here.
//!
//! Most people who open Liyab for the first time have written something before: an Arduino
//! sketch, a little C, a little Python. They write `digitalWrite(13, HIGH);` and
//! `delay(500);`, because that is what their hands know. The compiler cannot know that. To
//! it, `HIGH` is a name nobody made, and `int count = 5;` is a word with something strange
//! behind it.
//!
//! On 22 December 2026 Lia was shown 131 small sketches with such slips in them
//! (`docs/research/30-what-goes-wrong-and-how-it-is-said.md`). Two of them build. For 30 of
//! the other 129 she had good words. For the rest she had none, or "it may be misspelled",
//! and what "Put it in" offered was at times worse than nothing: `in` for `int`, `fn` for
//! `def`.
//!
//! So the words of those three languages stand in one table here, each with what it means
//! and how it is said with the Liyab libraries. The table is used in three places: the card
//! after a build that failed ([`crate::slips`]), the list of words the editor offers while
//! somebody types ([`offered`]), and [`read`], which reads a whole line of another language
//! and writes it anew.

mod line;

pub(crate) use line::{from_and_below, places_in, simple_type, with_marks_of_rust};
pub use line::{handle_of, read, Known, Said};

use crate::explain::{help, Help};
use crate::project::KIT_LIBRARIES;
use crate::slips::words::SQUARE;
use std::collections::HashSet;
use std::sync::Mutex;

/// Where a word comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    Arduino,
    C,
    Python,
}

impl Home {
    pub fn name(self) -> &'static str {
        match self {
            Home::Arduino => "Arduino",
            Home::C => "C",
            Home::Python => "Python",
        }
    }
}

/// How something is written here, for the list of the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Here {
    /// The line. `|` stands where the cursor goes.
    pub put: &'static str,
    /// What it does, in a few words.
    pub says: &'static str,
}

/// A word of another language.
#[derive(Clone, Copy, Debug)]
pub struct Word {
    /// How it is written there. A few are signs or phrases and no words: `++`.
    pub there: &'static [&'static str],
    pub home: Home,
    pub here: &'static [Here],
    pub help: Help,
}

/// A part that has a library elsewhere, and its name here.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub there: &'static [&'static str],
    /// The word of the Liyab libraries.
    pub here: &'static str,
    pub lesson: &'static str,
}

const fn here(put: &'static str, says: &'static str) -> Here {
    Here { put, says }
}

// ----------------------------------------------------------------- pins and the light

pub(crate) const PIN_MODE: Help = help(
    "`pinMode` is Arduino's: here you ask the board for the pin",
    "There a pin is a number, and the program says once what it is for. Here the board hands you the pin as a thing with a name, already set up as an output or an input. From then on you ask that name.",
    &[
        "Write it once, above the `loop`: `let mut lamp = board.output(5);` for something you switch.",
        "For a button between the pin and ground: `let button = board.input_pullup(5);`.",
        "The light on the board needs no line at all: it is `board.led`.",
    ],
    Some("pins-by-number"),
);

pub(crate) const DIGITAL_WRITE: Help = help(
    "`digitalWrite` is Arduino's: here you ask the pin itself",
    "The pin is a thing with a name, and you tell it `high` or `low`. The light on the board is told `on` or `off`, and it knows by itself which level that is.",
    &[
        "For the light on the board: `board.led.on();`, `board.led.off();` or `board.led.toggle();`.",
        "For another pin, make it once above the `loop`: `let mut lamp = board.output(5);`. Then say `lamp.high();` or `lamp.low();`.",
    ],
    Some("pins-by-number"),
);

pub(crate) const DIGITAL_READ: Help = help(
    "`digitalRead` is Arduino's: here you ask the pin itself",
    "The pin is a thing with a name, and you ask it `is_high` or `is_low`. The answer is `true` or `false`.",
    &[
        "Make the pin once above the `loop`: `let button = board.input_pullup(5);`. Then ask `if button.is_low() { ... }`.",
        "A button wired to ground reads low while it is pressed.",
        "The button on the board is ready as `board.button`, and `board.button.was_pressed()` counts each press once.",
    ],
    Some("pins-by-number"),
);

pub(crate) const LEVELS: Help = help(
    "`HIGH` and `LOW` are `true` and `false` here",
    "A pin has two levels, and `bool` is the type with exactly two values. So a level is `true` or `false`, and most of the time you do not write it at all.",
    &[
        "Say it by name: `lamp.high();` or `lamp.low();`.",
        "When the level is worked out by the program: `lamp.set(level);`, where `level` is `true` or `false`.",
    ],
    Some("pins-by-number"),
);

pub(crate) const BOARD_LIGHT: Help = help(
    "`LED_BUILTIN` is called `board.led` here",
    "The board knows its own light: which pin it is on, and whether it shines when that pin is high or when it is low.",
    &[
        "`board.led.on();`, `board.led.off();` and `board.led.toggle();` work on every board that has a light.",
        "It is not set up first. `Board::start()` has done that.",
    ],
    Some("the-light"),
);

pub(crate) const PY_PIN: Help = help(
    "MicroPython's `Pin` is asked of the board here",
    "There you make a pin from its number. Here the board hands it out, set up as an output or an input, and it is handed out once.",
    &[
        "`let mut led = board.output(2);` for `Pin(2, Pin.OUT)`.",
        "`let button = board.input_pullup(9);` for `Pin(9, Pin.IN, Pin.PULL_UP)`.",
        "The light on the board needs neither: it is `board.led`.",
    ],
    Some("pins-by-number"),
);

// ------------------------------------------------------------------------------ time

pub(crate) const DELAY: Help = help(
    "`delay` is called `wait_ms` here",
    "It waits that many thousandths of a second, as `delay` does. The name says what is counted: milliseconds.",
    &[
        "`wait_ms(500);` waits half a second.",
        "Nothing else happens while it waits. For two things at once there is `Every::ms(500)`, which says `is_due` when it is time.",
    ],
    Some("every-so-often"),
);

pub(crate) const DELAY_US: Help = help(
    "`delayMicroseconds` is called `wait_us` here",
    "It waits that many millionths of a second. The name says what is counted: microseconds.",
    &["`wait_us(10);` waits ten microseconds."],
    Some("every-so-often"),
);

pub(crate) const SLEEP: Help = help(
    "`sleep` is called `wait_ms` here",
    "It counts in milliseconds, so half a second is 500 and never 0.5.",
    &[
        "`wait_ms(500);` where Python has `sleep(0.5)`.",
        "Nothing else happens while it waits. For two things at once there is `Every::ms(500)`, which says `is_due` when it is time.",
    ],
    Some("every-so-often"),
);

// ------------------------------------------------------------- the serial port and text

pub(crate) const SERIAL_PRINT: Help = help(
    "`Serial.print` is called `println!` here",
    "`println!` writes a line to the serial monitor, and `print!` writes without ending the line. The port is ready from the first line of `main` on. A value goes where the text has `{}`.",
    &[
        "A text alone: `println!(\"hello\");`.",
        "A text and a value: `println!(\"distance {} cm\", distance);`.",
        "Several values take one `{}` each, in their order.",
    ],
    Some("the-chip-talks-back"),
);

pub(crate) const SERIAL_BEGIN: Help = help(
    "The serial port needs no beginning here",
    "`Board::start()` makes the port ready, and Liyab's serial monitor listens at the right speed by itself.",
    &[
        "Remove the line.",
        "Then write to the port with `println!(\"hello\");`.",
    ],
    Some("the-chip-talks-back"),
);

pub(crate) const SERIAL_READ: Help = help(
    "What is typed to the board comes from `heard`",
    "`heard()` hands over a whole line once it has arrived, and nothing while none has. So the program never waits for it.",
    &[
        "`if let Some(line) = heard() { ... }` runs when a line has come.",
        "`line.is(\"on\")` compares it, and `line.number()` reads a number in it.",
    ],
    Some("the-board-listens"),
);

pub(crate) const PRINTF: Help = help(
    "`printf` is called `println!` here",
    "The text comes first and the values after it, as in C. But there is one mark for every kind of value, `{}`, and the compiler counts that marks and values agree.",
    &[
        "`println!(\"count {}\", count);` where C has `printf(\"count %d\\n\", count);`.",
        "`{:.2}` shows two places behind the point, and `{:x}` a number in hex.",
    ],
    Some("the-chip-talks-back"),
);

pub(crate) const PY_PRINT: Help = help(
    "`print` is called `println!` here",
    "The `!` marks a macro: a word that is written out into more lines while the program is built. The text stands between double quotation marks, a value goes where the text has `{}`, and the line ends with a semicolon.",
    &[
        "`println!(\"hello\");` for a text.",
        "`println!(\"count {}\", count);` for a text and a value.",
    ],
    Some("the-chip-talks-back"),
);

pub(crate) const SPRINTF: Help = help(
    "Text is put together with `write!` here",
    "Here the text has a size of its own, and writing more than fits gives an error and never spills over.",
    &[
        "To show it only on the serial monitor, `println!(\"{} C\", degrees);` is enough.",
        "To keep it: `use core::fmt::Write;` and `use heapless::String;` at the top. Then `let mut text: String<32> = String::new();` makes room for 32 letters.",
        "`write!(text, \"{} C\", degrees).ok();` writes into it.",
    ],
    Some("text-on-a-chip"),
);

pub(crate) const IN_TEXT: Help = help(
    "A value goes where the text has `{}`",
    "The text of `println!` stands alone and is written out in the sketch, with a `{}` for each value. The values follow behind a comma, in the same order.",
    &[
        "`println!(\"count {}\", count);` where Arduino has `Serial.println(\"count \" + String(count));`.",
        "Two values take two marks: `println!(\"{} of {}\", done, all);`.",
    ],
    Some("the-chip-talks-back"),
);

pub(crate) const TEXT_TO_NUMBER: Help = help(
    "A text is read as a number with `parse`",
    "Not every text is a number, so the answer comes in a `Result`: the number, or word that it was none.",
    &[
        "`let count: i32 = text.parse().unwrap_or(0);` takes 0 where the text is no number.",
        "For what is typed to the board, `line.number()` does it: a number, or `None`.",
    ],
    Some("result"),
);

pub(crate) const SAME_TEXT: Help = help(
    "Texts are compared with `==` in Rust",
    "In C a text is the place it lies at, so `==` compares places there. In Rust it compares the letters.",
    &[
        "`if name == \"Lia\" { ... }`.",
        "For what is typed to the board: `if line.is(\"on\") { ... }`.",
    ],
    Some("text-on-a-chip"),
);

// ------------------------------------------------------------- voltages, sound, signals

pub(crate) const ANALOG_READ: Help = help(
    "`analogRead` is Arduino's: here a knob or a sensor is asked itself",
    "The pin is made once into a thing with a name. Not every pin can measure a voltage: `ANALOG` is one that can, on every board.",
    &[
        "Once, above the `loop`: `let mut knob = board.analog(ANALOG);`.",
        "`knob.kilo()` gives 0 to 1000 where Arduino gives 0 to 1023. `knob.milVolts()` gives the voltage.",
    ],
    Some("analog-input"),
);

pub(crate) const ANALOG_WRITE: Help = help(
    "`analogWrite` is `percent` here, on a pin made with `board.pwm`",
    "It switches a pin on and off so fast that a light looks dim, or a motor turns slower. The name for that is PWM. The pin is made once into a thing with a name, and the chip keeps the beat.",
    &[
        "Once, above the `loop`: `let mut lamp = board.pwm(PIN_A);`.",
        "`lamp.percent(50);` is on for half of the time, where Arduino writes 128. `lamp.kilo(500);` is the same on a scale of 1000.",
    ],
    Some("part-of-the-time"),
);

pub(crate) const TONE: Help = help(
    "Sound comes from a `Buzzer` here",
    "The buzzer is made once from its pin. After that it is told how high and how long.",
    &[
        "Once, above the `loop`: `let mut buzzer = Buzzer::new(board.pin(PIN_A));`.",
        "`buzzer.tone(440, 200);` plays 440 hertz for 200 milliseconds, and `buzzer.beep();` is the short form.",
    ],
    Some("a-buzzer"),
);

pub(crate) const PULSE_IN: Help = help(
    "`pulseIn` is asked of the pin here",
    "The pin measures how long it stays at a level, in microseconds, and says `None` when no such pulse comes in the time you allow.",
    &[
        "`echo.pulse_us(true, 30_000)` waits for a high pulse, at most 30 milliseconds.",
        "For an ultrasonic sensor it is all done: `Ultrasonic` gives the distance.",
    ],
    Some("distance-by-sound"),
);

pub(crate) const INTERRUPT: Help = help(
    "A press can be caught without an interrupt",
    "An interrupt stops the program wherever it is and runs another piece first. For a button that is seldom needed.",
    &[
        "`board.button.was_pressed()` counts each press once, as long as the `loop` comes round often.",
        "An interrupt is set up with the chip's own crate, and what it shares with `main` needs a guard. The lesson shows both.",
    ],
    Some("a-button-by-interrupt"),
);

pub(crate) const GUARD: Help = help(
    "Here a part of the program is guarded, not the whole chip",
    "What must not be interrupted stands between two braces. At the end of them interrupts are allowed again by themselves, so that cannot be forgotten.",
    &[
        "`critical_section::with(|cs| { ... });` runs what is inside without an interrupt.",
        "Keep it short: nothing else is answered while it runs.",
    ],
    Some("lab-critical-duration"),
);

pub(crate) const SHIFT_OUT: Help = help(
    "`shiftOut` is a part here: `ShiftRegister`",
    "The part keeps its three pins and sends eight bits in one go, the way `shiftOut` and the latch do together.",
    &[
        "Once, above the `loop`: `let mut register = ShiftRegister::new(board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C));`. The pins are data, clock and latch.",
        "`register.write(0b1010_0001);` sets the eight outputs.",
    ],
    Some("a-shift-register"),
);

// ------------------------------------------------- the bus, radio, memory, more at once

pub(crate) const WIRE: Help = help(
    "`Wire` is called the bus here, and the board hands it out",
    "I2C is one pair of wires that many parts share. You make it once, and each part gets it lent.",
    &[
        "Once, above the `loop`: `let bus = board.i2c(SDA, SCL);`.",
        "A part from the Libraries list takes it: `Lcd::new(&bus)`, `Bme280::new(&bus)`.",
        "`bus.scan()` finds what answers. For your own part there are `bus.write`, `bus.read` and `bus.write_read`.",
    ],
    Some("i2c"),
);

pub(crate) const SPI_BUS: Help = help(
    "SPI is set up with the chip's own crate here",
    "The Liyab libraries have parts that speak it with plain pins, such as `Max7219`. The fast SPI of the chip itself is made with esp-hal, embassy-rp or embassy-stm32.",
    &["The lesson on SPI sets it up line by line, for your chip."],
    Some("spi"),
);

pub(crate) const WIFI: Help = help(
    "Wi-Fi comes from the chip's own crates here",
    "On an ESP32 it is `esp-radio` together with `embassy-net`, and such a program is async: it goes on with other things while the radio works. The RP2040 and the STM32 boards here have no radio.",
    &[
        "The lesson on joining a network has the whole program. Begin from that one and put in the name and password of your own network.",
        "Pages, MQTT and ESP-NOW each have a lesson after it.",
    ],
    Some("joining-wifi"),
);

pub(crate) const EEPROM: Help = help(
    "What has to survive without power goes into the flash",
    "There is no `EEPROM` word in the Liyab libraries. A chip has flash instead, and a small memory chip on the bus does the same work with less care.",
    &[
        "The lesson writes to such a memory chip and reads it back after the power was gone.",
        "Write only when a value has changed: flash wears out when one place is written too often.",
    ],
    Some("memory-that-survives"),
);

pub(crate) const ESP_SYSTEM: Help = help(
    "To restart and to sleep are words that stand alone here",
    "There is no ESP in front of them, for they are the same on every board. What is different on every chip, such as its number, comes from the crate of the chip: on an ESP32 that is esp-hal.",
    &[
        "`restart();` starts the program again from the beginning.",
        "`deep_sleep(10);` switches nearly everything off for ten seconds, and then the program begins again.",
    ],
    Some("deep-sleep"),
);

pub(crate) const TASKS: Help = help(
    "Two things at once are async functions here",
    "A task of FreeRTOS has a stack of its own and is stopped from outside. An async function steps aside by itself wherever it waits, and one stack is enough for all of them.",
    &[
        "For two lights that blink at different speeds, two `Every::ms(...)` in one `loop` are enough.",
        "For more, the lesson shows tasks with embassy.",
    ],
    Some("two-things-at-once"),
);

// --------------------------------------------------------------------- numbers and bits

pub(crate) const MAP: Help = help(
    "`map` is called `scale` here",
    "In Rust `map` is a word for lists and for values that may be missing. To move a number from one range into another there is `scale`.",
    &[
        "`scale(value, (0, 1000), (0, 180))` where Arduino has `map(value, 0, 1000, 0, 180)`.",
        "A knob gives 0 to 1000 here, with `knob.kilo()`, where `analogRead` gives 0 to 1023.",
        "The value is an `i32`. A number of another type is changed with `value as i32`.",
    ],
    Some("analog-input"),
);

pub(crate) const NUMBER_DOES_IT: Help = help(
    "Here the number does this itself",
    "In Rust these words belong to the number: its name comes first, then a dot and what it should do.",
    &[
        "`value.clamp(0, 255)` for `constrain(value, 0, 255)`.",
        "`a.min(b)`, `a.max(b)`, `value.abs()` and `value.pow(2)`.",
        "A number written out needs its type before a dot: `2_i32.pow(3)`.",
    ],
    Some("methods"),
);

pub(crate) const ROOTS: Help = help(
    "The square root and the sine come from a small crate",
    "Most of these chips have no circuit for them, so they are worked out by a program. The crate micromath brings that program, and it is quick rather than exact.",
    &[
        "At the top: `use micromath::F32Ext;`. Liyab fetches the crate by itself.",
        "Then the number does it: `value.sqrt()`, `angle.sin()`. The number must be an `f32`.",
    ],
    Some("fractions"),
);

pub(crate) const RANDOM: Help = help(
    "`random` takes one number here",
    "It gives a number from 0 up to, and not including, the one you write. Where it should begin higher, add that.",
    &[
        "`1 + random(6)` is a die, from 1 to 6.",
        "It needs no seed: it takes one by itself.",
    ],
    Some("time-and-printing"),
);

pub(crate) const BITS: Help = help(
    "Bits are set with signs here",
    "Rust has no word for a single bit. A one is moved to its place with `<<`, and put in or taken out with `|` and `&`.",
    &[
        "Read bit 3: `(value >> 3) & 1`.",
        "Set it: `value |= 1 << 3;`. Clear it: `value &= !(1 << 3);`.",
    ],
    Some("bits"),
);

pub(crate) const BINARY: Help = help(
    "A number in bits begins with `0b` here",
    "Arduino has names such as `B1010`. Rust writes the number itself, and a line below may be put anywhere in it to make it easier to read.",
    &["`0b1010` is ten, and `0b1010_0001` is easier to read than `0b10100001`."],
    Some("bits"),
);

pub(crate) const PI: Help = help(
    "`PI` is in `core::f32::consts` here",
    "It is there in two sizes, one for `f32` and one for `f64`. On a chip `f32` is the one to take.",
    &["At the top: `use core::f32::consts::PI;`. Then `PI` can be used as it is."],
    Some("fractions"),
);

pub(crate) const CAST: Help = help(
    "A number is changed into another kind with `as`",
    "The value comes first, then `as` and the type it should become.",
    &[
        "`value as i32` where C has `(int)value`.",
        "A fraction loses what stands behind its point, and a whole number that is too large for the new type is cut.",
    ],
    Some("converting"),
);

pub(crate) const SUFFIX: Help = help(
    "A number has no letter behind it here",
    "In C the letter names the type. Rust works that out from where the number is used.",
    &[
        "`3.3` and `1000` are enough.",
        "Where the type has to be named, it is written out: `1000_u32`, `3.3_f32`.",
    ],
    Some("numbers-have-sizes"),
);

pub(crate) const C_TYPE: Help = help(
    "This is how another language calls this type",
    "Rust says in the name how large a number is and whether it can be below zero: `i32` has 32 bits and a sign, `u8` has 8 bits and none.",
    &[
        "`int` and `long` are `i32`, `unsigned long` is `u32`, `byte` is `u8`.",
        "`float` is `f32`, `boolean` is `bool`, and a text that stays is `&str`.",
    ],
    Some("numbers-have-sizes"),
);

// ------------------------------------------------------------- how a program is put down

pub(crate) const ONE_BEGINNING: Help = help(
    "Rust has one beginning, called `main`",
    "What Arduino writes in `setup` stands at the top of `main`, and what it writes in `loop` stands in the `loop { }` inside it. Names made above the `loop` can be used in it, so nothing has to be global.",
    &[
        "Put the lines of `setup` under `let mut board = Board::start();`.",
        "Put the lines of `loop` between the braces of `loop { }`.",
        "New, in the File menu, gives an empty sketch with both places marked.",
    ],
    Some("first-light"),
);

pub(crate) const NEW_NAME: Help = help(
    "A new name begins with `let` in Rust",
    "The type does not come first: Rust works it out from the value. Write `let mut` when the value will change.",
    &[
        "`let count = 5;` for a value that stays.",
        "`let mut count = 0;` for one that changes.",
        "To name the type yourself: `let level: u8 = 5;`.",
    ],
    Some("names-for-values"),
);

pub(crate) const CONSTANT: Help = help(
    "A constant says its type behind its name",
    "A `const` is a value the whole sketch can use, and it never changes. Rust wants its type written out, because others will read it.",
    &[
        "`const PAUSE: u32 = 500;` for a number.",
        "A pin number is a `u8`: `const LAMP: u8 = 5;`.",
    ],
    Some("const-and-static"),
);

pub(crate) const GLOBAL: Help = help(
    "A value that changes is kept inside `main`",
    "In Rust a value that every part of the program can change at any time is a danger, and the compiler refuses it. Inside `main` it does the same work.",
    &[
        "Move the line into `main`, above the `loop`: `let mut count = 0;`.",
        "Give it to a function by lending it: `&mut count`.",
        "An interrupt that shares it needs a guard: see the lesson.",
    ],
    Some("shadowing-and-scope"),
);

pub(crate) const FUNCTION: Help = help(
    "A function begins with `fn` in Rust",
    "Each value it takes stands as a name and a type, and what it gives back stands behind an arrow.",
    &[
        "`fn blink() { ... }` takes nothing and gives nothing back.",
        "`fn add(a: i32, b: i32) -> i32 { a + b }`: the last line without a semicolon is what comes back.",
    ],
    Some("functions"),
);

pub(crate) const PROTOTYPE: Help = help(
    "A function needs no announcement here",
    "Rust reads the whole sketch before it asks where a function is. So a function may stand below the place where it is called.",
    &["Remove the line. The function itself, with its braces, is enough."],
    Some("functions"),
);

pub(crate) const ARRAY: Help = help(
    "A list stands in square brackets here",
    "Rust counts the values itself, and they all have one type.",
    &[
        "`let pins = [2, 3, 4];` for values you know.",
        "`let mut seen = [0; 10];` makes ten zeros.",
    ],
    Some("tuples-and-arrays"),
);

pub(crate) const CLASS: Help = help(
    "A class is a struct and an `impl` here",
    "The struct says what belongs to it, and the `impl` below says what it can do. There is no inheriting: what several of them can do is a trait.",
    &[
        "`struct Lamp { level: u8 }` holds the values.",
        "`impl Lamp { fn dim(&mut self) { ... } }` holds the functions, and `self` is the one that was asked.",
    ],
    Some("methods"),
);

pub(crate) const EXCEPTION: Help = help(
    "A failure is a value here, not an exception",
    "A function that can fail gives back a `Result` or an `Option`. So the line that calls it says at once what happens when it fails, and nothing jumps.",
    &[
        "`if let Some(value) = sensor.read() { ... }` runs only when there is a value.",
        "`match` looks at both cases.",
    ],
    Some("result"),
);

pub(crate) const IMPORT: Help = help(
    "Rust brings things in with `use`, and here one line is enough",
    "`use liyab::prelude::*;` at the top brings the board, the light, waiting, printing and the parts.",
    &[
        "Remove the line.",
        "Another crate is added from the Libraries list, on its Crates tab.",
    ],
    Some("one-line-at-the-top"),
);

pub(crate) const INCLUDE: Help = help(
    "Rust has no `#include`",
    "Things are brought in by name, with `use`. `use liyab::prelude::*;` at the top brings the board, the light, waiting, printing and the parts.",
    &[
        "Remove the line.",
        "Another crate is added from the Libraries list, on its Crates tab.",
    ],
    Some("one-line-at-the-top"),
);

pub(crate) const DEFINE: Help = help(
    "`#define` is called `const` here",
    "In C it swaps one text for another before anything is read. A `const` is a value with a name and a type, and the compiler checks it.",
    &[
        "`const PAUSE: u32 = 500;` for a number.",
        "A pin number is a `u8`: `const LAMP: u8 = 5;`.",
    ],
    Some("const-and-static"),
);

pub(crate) const ONE_CHIP: Help = help(
    "Lines for one chip only are marked another way",
    "In C the lines between `#if` and `#endif` are left out before the program is read. In Rust a mark above one thing says when it belongs to the program.",
    &[
        "`#[cfg(...)]` above a function or a line is that mark.",
        "Most sketches need none: `LED`, `PIN_A` and the other names fit the board you chose.",
    ],
    Some("one-sketch-two-boards"),
);

pub(crate) const REMARK: Help = help(
    "A remark begins with two strokes in Rust",
    "What stands behind `//` is for people, and the compiler skips it to the end of the line. In Rust `#` begins a mark such as `#[entry]`.",
    &["Write `// turn the light on` where Python has `# turn the light on`."],
    None,
);

pub(crate) const NOTHING: Help = help(
    "Rust has no empty value that looks like a real one",
    "What may be missing has the type `Option`: it is `Some(value)` or `None`, and the compiler makes sure that you look before you use it.",
    &[
        "`let mut found: Option<u32> = None;` for something that is not there yet.",
        "`if let Some(value) = found { ... }` runs only when it is there.",
    ],
    Some("option"),
);

pub(crate) const NOT_A_NUMBER: Help = help(
    "A sensor that is silent says `None` here",
    "On Arduino a reading that failed is a number that is no number, and it is easy to forget to ask. Here the reading comes in an `Option`.",
    &[
        "`if let Some(climate) = sensor.read() { ... }` runs only when the sensor has answered.",
        "A fraction that you worked out yourself can still be asked: `value.is_nan()`.",
    ],
    Some("option"),
);

pub(crate) const SIZE_OF: Help = help(
    "`sizeof` is asked of a type here",
    "How many bytes a type takes is a question to `core::mem`. How many values a list has, the list tells itself.",
    &[
        "`core::mem::size_of::<u32>()` is 4.",
        "`list.len()` counts the values, whatever their size.",
    ],
    Some("tuples-and-arrays"),
);

pub(crate) const LENGTH: Help = help(
    "The list tells its length itself",
    "In Rust the name comes first, then a dot and what you ask of it.",
    &["`list.len()` for `len(list)`. A text has it too, counted in bytes."],
    Some("tuples-and-arrays"),
);

pub(crate) const MEMORY: Help = help(
    "Memory is not asked for by hand here",
    "A value has its place from the moment it is made, and the place is free again where its name ends. Nothing has to be given back, so nothing can be forgotten.",
    &[
        "`let lamp = Lamp::new();` where C++ has `new Lamp()`.",
        "A list that grows gets its largest size at the start: `heapless::Vec<u16, 32>`.",
    ],
    Some("heapless"),
);

// ---------------------------------------------------------------- choosing and repeating

pub(crate) const C_FOR: Help = help(
    "A `for` of C counts for itself, one of Rust goes through a range",
    "The range says where to begin and where to stop, so there is nothing to add up and nothing to forget.",
    &[
        "`for i in 0..10 { ... }` where C has `for (int i = 0; i < 10; i++)`.",
        "`0..=10` goes up to and with 10. `(0..10).rev()` counts down. `.step_by(2)` takes every second.",
    ],
    Some("choosing-and-repeating"),
);

pub(crate) const ENDLESS: Help = help(
    "What never ends is written `loop`",
    "Rust has a word of its own for it, so that the compiler knows that nothing comes after.",
    &["`loop { ... }` goes round for ever, and `break;` leaves it."],
    Some("choosing-and-repeating"),
);

pub(crate) const DO_WHILE: Help = help(
    "Rust has no `do ... while`",
    "A `loop` with a way out at its end does the same: the lines run once before anything is asked.",
    &["`loop { ...; if !again { break; } }` where C has `do { ... } while (again);`."],
    Some("choosing-and-repeating"),
);

pub(crate) const TERNARY: Help = help(
    "Rust uses `if` where C writes `?` and `:`",
    "An `if` in Rust is a value, so it can stand to the right of a `=`.",
    &["`let pause = if fast { 100 } else { 500 };` where C has `fast ? 100 : 500`."],
    Some("choosing-and-repeating"),
);

pub(crate) const SIGN_WORDS: Help = help(
    "`and`, `or` and `not` are signs in Rust",
    "The words mean the same, they are only written shorter.",
    &["`&&` is and, `||` is or, and `!` in front of something is not."],
    Some("choosing-and-repeating"),
);

pub(crate) const ELIF: Help = help(
    "`elif` is written out in Rust: `else if`",
    "What belongs to it stands between braces, like all that belongs to an `if`.",
    &["`} else if count > 3 { ... }` where Python has `elif count > 3:`."],
    Some("choosing-and-repeating"),
);

pub(crate) const COLON: Help = help(
    "Rust holds lines together with braces, not with a colon",
    "Python sees by the space at the beginning of a line what belongs together. In Rust the space is for the eye alone, and the braces say it.",
    &[
        "Write `{` where the colon is, and `}` below the last line that belongs to it.",
        "Auto format, in the Tools menu, then sets the lines in.",
    ],
    Some("choosing-and-repeating"),
);

pub(crate) const BRACES: Help = help(
    "What an `if` does stands between braces",
    "C lets one line follow without them. Rust always wants them, so a second line added later cannot fall out of the `if` unseen.",
    &["`if pressed { board.led.on(); }`."],
    Some("choosing-and-repeating"),
);

pub(crate) const RANGE: Help = help(
    "`range(10)` is written `0..10` in Rust",
    "The first number is where it begins, the last one is not reached: the same ten numbers as in Python.",
    &[
        "`for i in 0..10 { ... }`, with braces around what is repeated.",
        "`(0..10).step_by(2)` takes every second, and `(0..10).rev()` counts down.",
    ],
    Some("choosing-and-repeating"),
);

pub(crate) const TRUE_FALSE: Help = help(
    "`True` and `False` begin with a small letter in Rust",
    "They are words of the language, and those are all small.",
    &["`true` and `false`."],
    Some("choosing-and-repeating"),
);

pub(crate) const PASS: Help = help(
    "An empty block is written `{ }` in Rust",
    "The braces are there even when nothing is between them, so no word is needed to fill the place.",
    &["Remove the line."],
    Some("choosing-and-repeating"),
);

pub(crate) const SWITCH: Help = help(
    "Rust's `switch` is called `match`",
    "Each case has an arrow instead of a colon, and it ends by itself: there is no `break`. The compiler checks that no case was forgotten.",
    &[
        "`match count { 1 => board.led.on(), 2 => board.led.off(), _ => {} }`.",
        "Several lines for one case stand between braces: `1 => { ... }`.",
        "`_` is what C calls `default`.",
    ],
    Some("match"),
);

pub(crate) const PLUS_PLUS: Help = help(
    "Rust has no `++`",
    "One is added with a sign that works for every number, and the name must have been made with `let mut`.",
    &[
        "`count += 1;` where C has `count++;`.",
        "Above, where the name is made: `let mut count = 0;`.",
    ],
    Some("names-for-values"),
);

// ---------------------------------------------------------------------------- the table

use Home::{Arduino, Python, C};

const fn word(there: &'static [&'static str], home: Home, here: &'static [Here], help: Help) -> Word {
    Word {
        there,
        home,
        here,
        help,
    }
}

const WAITS: Here = here("wait_ms(|500);", "Waits half a second: 500 milliseconds");
const A_LINE: Here = here("println!(\"|\");", "Writes a line to the serial monitor");
const A_VALUE: Here = here("println!(\"count {}\", |count);", "Writes a text with a value in it");

/// Every word of another language that is known here.
pub static WORDS: &[Word] = &[
    word(
        &["pinMode", "OUTPUT", "INPUT", "INPUT_PULLUP", "INPUT_PULLDOWN"],
        Arduino,
        &[
            here(
                "let mut lamp = board.output(|5);",
                "An output, made once above the loop",
            ),
            here(
                "let button = board.input_pullup(|5);",
                "An input for a button that goes to ground",
            ),
        ],
        PIN_MODE,
    ),
    word(
        &["digitalWrite", "digitalToggle"],
        Arduino,
        &[
            here("board.led.on();|", "Switches the light of the board on"),
            here("lamp.high();|", "Sets an output that you made above the loop"),
        ],
        DIGITAL_WRITE,
    ),
    word(
        &["digitalRead"],
        Arduino,
        &[
            here("button.is_low()|", "Asks an input that you made above the loop"),
            here(
                "board.button.was_pressed()|",
                "Counts each press of the board's button once",
            ),
        ],
        DIGITAL_READ,
    ),
    word(&["HIGH", "LOW"], Arduino, &[], LEVELS),
    word(
        &["LED_BUILTIN", "BUILTIN_LED"],
        Arduino,
        &[here("board.led|", "The light on the board")],
        BOARD_LIGHT,
    ),
    word(&["delay"], Arduino, &[WAITS], DELAY),
    word(
        &["delayMicroseconds"],
        Arduino,
        &[here("wait_us(|10);", "Waits ten microseconds")],
        DELAY_US,
    ),
    word(
        &[
            "sleep",
            "time.sleep",
            "utime.sleep",
            "time.sleep_ms",
            "utime.sleep_ms",
            "time.sleep_us",
            "utime.sleep_us",
            "sleep_ms",
            "sleep_us",
            "usleep",
            "Thread.sleep",
            "time",
            "utime",
        ],
        Python,
        &[WAITS],
        SLEEP,
    ),
    word(
        &[
            "Serial.println",
            "Serial.print",
            "Serial.printf",
            "Serial.write",
            "Serial",
            "console.log",
            "console",
        ],
        Arduino,
        &[A_LINE, A_VALUE],
        SERIAL_PRINT,
    ),
    word(
        &["Serial.begin", "Serial.end", "Serial.flush", "Serial.setTimeout"],
        Arduino,
        &[],
        SERIAL_BEGIN,
    ),
    word(
        &[
            "Serial.read",
            "Serial.available",
            "Serial.readString",
            "Serial.readStringUntil",
            "Serial.parseInt",
            "Serial.parseFloat",
        ],
        Arduino,
        &[here(
            "if let Some(line) = heard() { | }",
            "Runs when a line was typed to the board",
        )],
        SERIAL_READ,
    ),
    word(
        &["input", "scanf", "cin", "std::cin"],
        Python,
        &[here(
            "if let Some(line) = heard() { | }",
            "Runs when a line was typed to the board",
        )],
        SERIAL_READ,
    ),
    word(
        &[
            "printf",
            "puts",
            "cout",
            "std::cout",
            "endl",
            "System.out.println",
            "System",
        ],
        C,
        &[A_VALUE],
        PRINTF,
    ),
    word(&["print"], Python, &[], PY_PRINT),
    word(&["sprintf", "snprintf", "dtostrf", "itoa", "str"], C, &[], SPRINTF),
    word(&["atoi", "atof", "strtol", "atol"], C, &[], TEXT_TO_NUMBER),
    word(&["strcmp", "strncmp"], C, &[], SAME_TEXT),
    word(
        &["analogRead", "analogReadMilliVolts", "analogReadResolution", "A0", "A1"],
        Arduino,
        &[
            here(
                "let mut knob = board.analog(ANALOG);|",
                "A pin that measures, made once above the loop",
            ),
            here("knob.kilo()|", "The knob, from 0 to 1000"),
        ],
        ANALOG_READ,
    ),
    word(
        &[
            "analogWrite",
            "ledcWrite",
            "ledcSetup",
            "ledcAttach",
            "ledcAttachPin",
            "analogWriteFreq",
            "analogWriteResolution",
            "PWM",
            "machine.PWM",
        ],
        Arduino,
        &[
            here(
                "let mut lamp = board.pwm(PIN_A);|",
                "A pin that is on for part of the time, made once above the loop",
            ),
            here("lamp.percent(|50);", "On for half of the time"),
        ],
        ANALOG_WRITE,
    ),
    word(
        &["tone", "noTone"],
        Arduino,
        &[
            here(
                "let mut buzzer = Buzzer::new(board.pin(PIN_A));|",
                "A buzzer, made once above the loop",
            ),
            here("buzzer.tone(|440, 200);", "Plays 440 hertz for 200 milliseconds"),
        ],
        TONE,
    ),
    word(
        &["pulseIn", "pulseInLong"],
        Arduino,
        &[here(
            "echo.pulse_us(true, |30_000)",
            "Measures a high pulse, in microseconds",
        )],
        PULSE_IN,
    ),
    word(
        &[
            "attachInterrupt",
            "detachInterrupt",
            "digitalPinToInterrupt",
            "RISING",
            "FALLING",
            "CHANGE",
            "IRAM_ATTR",
        ],
        Arduino,
        &[here(
            "board.button.was_pressed()|",
            "Counts each press of the board's button once",
        )],
        INTERRUPT,
    ),
    word(&["noInterrupts", "interrupts", "cli", "sei"], Arduino, &[], GUARD),
    word(
        &["shiftOut", "shiftIn", "MSBFIRST", "LSBFIRST"],
        Arduino,
        &[here(
            "register.write(|0b1010_0001);",
            "Sets the eight outputs of a shift register",
        )],
        SHIFT_OUT,
    ),
    word(
        &[
            "Wire",
            "Wire.begin",
            "Wire.beginTransmission",
            "Wire.endTransmission",
            "Wire.requestFrom",
            "Wire.write",
            "Wire.read",
            "Wire.available",
            "Wire.setClock",
        ],
        Arduino,
        &[here(
            "let bus = board.i2c(SDA, SCL);|",
            "The bus, made once above the loop",
        )],
        WIRE,
    ),
    word(
        &[
            "SPI",
            "SPI.begin",
            "SPI.transfer",
            "SPI.beginTransaction",
            "SPI.endTransaction",
        ],
        Arduino,
        &[],
        SPI_BUS,
    ),
    word(
        &[
            "WiFi",
            "WiFiClient",
            "WiFiServer",
            "WebServer",
            "HTTPClient",
            "WiFiManager",
            "BluetoothSerial",
            "PubSubClient",
            "AsyncWebServer",
            "WL_CONNECTED",
        ],
        Arduino,
        &[],
        WIFI,
    ),
    word(&["EEPROM", "Preferences", "SPIFFS", "LittleFS"], Arduino, &[], EEPROM),
    word(&["ESP", "ESP.restart"], Arduino, &[], ESP_SYSTEM),
    word(
        &["xTaskCreate", "xTaskCreatePinnedToCore", "vTaskDelay", "TaskHandle_t"],
        C,
        &[],
        TASKS,
    ),
    word(
        &["map"],
        Arduino,
        &[here(
            "scale(|value, (0, 1000), (0, 180))",
            "Moves a number from one range into another",
        )],
        MAP,
    ),
    word(
        &[
            "constrain",
            "min",
            "max",
            "abs",
            "sq",
            "pow",
            "fabs",
            "fmin",
            "fmax",
            "**",
        ],
        Arduino,
        &[],
        NUMBER_DOES_IT,
    ),
    word(
        &[
            "sqrt",
            "sin",
            "cos",
            "tan",
            "atan",
            "atan2",
            "asin",
            "acos",
            "exp",
            "log",
            "log10",
            "floor",
            "ceil",
            "round",
            "math",
            "math.sqrt",
            "math.sin",
            "math.cos",
            "math.tan",
            "math.atan2",
            "math.floor",
            "math.ceil",
        ],
        C,
        &[],
        ROOTS,
    ),
    word(
        &[
            "random",
            "randomSeed",
            "randint",
            "random.randint",
            "random.random",
            "random.choice",
            "rand",
            "srand",
        ],
        Arduino,
        &[],
        RANDOM,
    ),
    word(
        &[
            "bitRead", "bitSet", "bitClear", "bitWrite", "bit", "lowByte", "highByte",
        ],
        Arduino,
        &[],
        BITS,
    ),
    word(&["B1010"], Arduino, &[], BINARY),
    word(&["PI", "M_PI", "math.pi"], C, &[], PI),
    word(&["(int)", "(float)", "(byte)"], C, &[], CAST),
    word(&["3.3f", "1000UL"], C, &[], SUFFIX),
    word(
        &[
            "int", "long", "unsigned", "short", "float", "double", "byte", "boolean", "word", "size_t", "uint8_t",
            "int8_t", "uint16_t", "int16_t", "uint32_t", "int32_t", "uint64_t", "int64_t", "string",
        ],
        C,
        &[],
        C_TYPE,
    ),
    word(
        &["void setup", "void loop", "int main", "setup", "__name__"],
        Arduino,
        &[],
        ONE_BEGINNING,
    ),
    word(&["var", "auto", "val", "int x", ":="], C, &[], NEW_NAME),
    word(&["const int"], C, &[], CONSTANT),
    word(&["static int", "volatile"], C, &[], GLOBAL),
    word(&["def", "function", "func", "fun", "void"], Python, &[], FUNCTION),
    word(&["void blink();"], C, &[], PROTOTYPE),
    word(&["int list[]"], C, &[], ARRAY),
    word(&["class"], C, &[], CLASS),
    word(
        &["try", "except", "catch", "finally", "throw", "raise"],
        Python,
        &[],
        EXCEPTION,
    ),
    word(
        &["import", "from", "using"],
        Python,
        &[here(
            "use liyab::prelude::*;|",
            "The one line at the top: it brings everything",
        )],
        IMPORT,
    ),
    word(&["#include"], C, &[], INCLUDE),
    word(&["#define"], C, &[], DEFINE),
    word(&["#if", "#ifdef", "#ifndef", "#else", "#endif"], C, &[], ONE_CHIP),
    word(&["#"], Python, &[], REMARK),
    word(&["NULL", "nullptr", "null", "nil"], C, &[], NOTHING),
    word(&["isnan"], Arduino, &[], NOT_A_NUMBER),
    word(&["sizeof"], C, &[], SIZE_OF),
    word(&["len", "strlen"], Python, &[], LENGTH),
    word(
        &["malloc", "calloc", "realloc", "free", "new", "delete"],
        C,
        &[],
        MEMORY,
    ),
    word(
        &["Pin", "ADC", "machine", "machine.Pin", "machine.ADC"],
        Python,
        &[],
        PY_PIN,
    ),
    word(&["for (int i = 0; i < 10; i++)"], C, &[], C_FOR),
    word(&["while (1)", "for (;;)", "while True:"], C, &[], ENDLESS),
    word(&["do"], C, &[], DO_WHILE),
    word(&["? :"], C, &[], TERNARY),
    word(&["and", "or", "not"], Python, &[], SIGN_WORDS),
    word(&["elif", "elseif", "elsif"], Python, &[], ELIF),
    word(&["if x:"], Python, &[], COLON),
    word(&["if (x) y();"], C, &[], BRACES),
    word(&["range"], Python, &[], RANGE),
    word(&["True", "False", "TRUE", "FALSE"], Python, &[], TRUE_FALSE),
    word(&["pass"], Python, &[], PASS),
    word(
        &["switch", "case", "default"],
        C,
        &[here(
            "match |count { 1 => {} _ => {} }",
            "Chooses by a value, one arm for each case",
        )],
        SWITCH,
    ),
    word(&["++", "--"], C, &[], PLUS_PLUS),
];

/// The parts whose library has another name elsewhere, or the same one.
pub static PARTS: &[Part] = &[
    part(&["LiquidCrystal_I2C", "LiquidCrystal"], "Lcd", "a-character-lcd"),
    part(&["DHT", "DHT_Unified", "dht.DHT22", "dht.DHT11"], "Dht", "a-dht22"),
    part(&["Adafruit_SSD1306", "U8G2", "SSD1306_I2C"], "Oled", "an-oled-display"),
    part(&["OneWire", "DallasTemperature"], "Ds18b20", "one-wire"),
    part(&["HX711"], "Hx711", "a-load-cell"),
    part(&["RTC_DS3231", "RTClib"], "Ds3231", "a-real-time-clock"),
    part(&["Adafruit_BME280", "Adafruit_BMP280"], "Bme280", "bme280"),
    part(&["MPU6050", "Adafruit_MPU6050"], "Mpu6050", "mpu6050"),
    part(&["TM1637Display"], "Tm1637", "a-four-digit-display"),
    part(&["IRrecv", "IRremote"], "IrRemote", "an-infrared-remote"),
    part(&["BH1750"], "Bh1750", "a-light-sensor"),
    part(&["Adafruit_INA219"], "Ina219", "current-and-power"),
    part(&["ADS1115", "Adafruit_ADS1115"], "Ads1115", "a-finer-converter"),
    part(&["Stepper", "AccelStepper"], "Stepper", "a-stepper-motor"),
    part(&["Encoder"], "RotaryEncoder", "a-rotary-encoder"),
    part(&["NewPing"], "Ultrasonic", "distance-by-sound"),
    part(&["LedControl"], "Max7219", "an-led-matrix"),
    part(&["Adafruit_AHTX0"], "Aht20", "aht20"),
    part(&["Adafruit_SHT31"], "Sht31", "sht31"),
    part(&["PCF8574"], "Pcf8574", "more-pins"),
    part(&["Servo", "ESP32Servo"], "Servo", "a-servo"),
    part(&["TinyGPS", "TinyGPSPlus", "TinyGPS++", "Adafruit_GPS"], "Gps", "a-gps-module"),
    part(&["L298N", "L298NX2", "AFMotor", "AF_DCMotor", "TB6612FNG", "DRV8833"], "Motor", "a-dc-motor"),
    part(&["SoftwareSerial", "HardwareSerial"], "Serial", "a-part-that-talks"),
    part(&["Keypad"], "Keypad", "a-keypad"),
    part(
        &["Adafruit_NeoPixel", "FastLED", "CRGB", "NeoPixel", "neopixel.NeoPixel"],
        "Strip",
        "a-strip-of-lights",
    ),
];

const fn part(there: &'static [&'static str], here: &'static str, lesson: &'static str) -> Part {
    Part { there, here, lesson }
}

/// The word of another language written this way, letter by letter.
pub fn word_of(name: &str) -> Option<&'static Word> {
    WORDS.iter().find(|word| word.there.contains(&name))
}

/// The part that is called this elsewhere.
pub fn part_of(name: &str) -> Option<&'static Part> {
    PARTS.iter().find(|part| part.there.contains(&name))
}

/// How the table writes a word that somebody wrote: the word itself, or the one that
/// differs only in small and large letters, `digitalwrite` for `digitalWrite`.
///
/// Letters are only looked over where that cannot be another word: the name in the table
/// has a dot in it, or a large letter in the middle of small ones. `High` may well be a name
/// a student made, and `pin` most often is.
pub fn spelled(name: &str) -> Option<&'static str> {
    let every = || WORDS.iter().flat_map(|word| word.there.iter().copied());
    if let Some(same) = every().find(|there| *there == name) {
        return Some(same);
    }
    every().find(|there| {
        let inner_capital = there.chars().skip(1).any(|letter| letter.is_ascii_uppercase())
            && there.chars().any(|letter| letter.is_ascii_lowercase());
        (there.contains('.') || inner_capital) && !there.contains(' ') && there.eq_ignore_ascii_case(name)
    })
}

/// What the editor offers for a word of another language that somebody has begun to write:
/// where it is from, how it is written there, and a line that does the same here.
pub fn offered(typed: &str) -> Vec<(Home, &'static str, &'static Here)> {
    /// From how many letters on. With fewer, half of the table begins the same way.
    const FROM: usize = 4;
    if typed.chars().count() < FROM {
        return Vec::new();
    }
    let begins = |there: &str| {
        there
            .get(..typed.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(typed))
    };
    WORDS
        .iter()
        .filter_map(|word| {
            let there = word.there.iter().find(|there| begins(there))?;
            Some(word.here.iter().map(move |here| (word.home, *there, here)))
        })
        .flatten()
        .collect()
}

/// The line that makes a part of the Liyab libraries, as its card in the Libraries list
/// shows it: `let mut servo = Servo::new(board.pin(PIN_A));`.
///
/// Nothing for a part that may be missing when it is asked, such as a display on the bus:
/// it is made inside an `if let`, which is more than one line.
pub fn maker_of(word: &str) -> Option<&'static str> {
    let made = format!(" = {word}::");
    let library = KIT_LIBRARIES.iter().find(|library| library.word == word)?;
    library
        .sample
        .lines()
        .find(|line| line.starts_with("let ") && line.contains(&made) && line.ends_with(';'))
}

/// Whether a part of the Liyab libraries is made to be changed: its card makes it with `mut`.
pub fn is_made_to_change(word: &str) -> bool {
    let made = format!(" = {word}::");
    let library = KIT_LIBRARIES.iter().find(|library| library.word == word);
    library.is_some_and(|library| {
        library
            .sample
            .lines()
            .any(|line| line.contains(&made) && line.contains("mut "))
    })
}

/// What is said of a part of another library: how it is called and made here.
pub fn help_of_part(there: &str, part: &Part) -> Help {
    if part.here == "Strip" {
        return help(
            "A row of colored lights is a `Strip` here",
            "NeoPixel and WS2812 are the same lights, one or a hundred of them on one wire. The strip is made once, from its pin and from how many lights it has. What you tell the lights is seen at the next `show`.",
            &[
                "Once, above the `loop`: `let mut strip = Strip::new(board.pin(PIN_A), 8);`.",
                "`strip.color(0, 0, 60, 0);` makes the first light green, and `strip.show();` sends it down the wire.",
                "The one light on the board itself is there already: `board.led.color(0, 60, 0);`.",
            ],
            Some(part.lesson),
        );
    }
    let title = if there == part.here {
        kept(format!("`{}` is made with `new` here", part.here))
    } else {
        kept(format!("`{there}` is called `{}` here", part.here))
    };
    let mut steps = Vec::new();
    match maker_of(part.here) {
        Some(maker) => steps.push(kept(format!("Once, above the `loop`: `{maker}`."))),
        None => {
            steps.push("Once, above the `loop`: `let bus = board.i2c(SDA, SCL);`.");
            steps.push(kept(format!(
                "Then `if let Some(mut screen) = {}::new(&bus) {{ ... }}`, because it may not be there.",
                part.here
            )));
        }
    }
    steps.push("What it can do is on its card in the Libraries list.");
    help(
        title,
        "The part is made once, above the `loop`, from the pins or the bus it hangs on. After that its name knows everything: there is no `attach` and no `begin`.",
        kept_steps(steps),
        Some(part.lesson),
    )
}

/// A text that was put together from what somebody wrote, kept for as long as the program
/// runs.
///
/// A [`Help`] holds texts that are part of the program. A few are made for one sketch, and
/// each of those is kept once, however often it is asked for: the window looks an
/// explanation up every time it is drawn.
pub(crate) fn kept(text: String) -> &'static str {
    static KEPT: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let mut held = KEPT.lock().unwrap_or_else(|broken| broken.into_inner());
    let held = held.get_or_insert_with(HashSet::new);
    if let Some(known) = held.get(text.as_str()) {
        return known;
    }
    let text: &'static str = Box::leak(text.into_boxed_str());
    held.insert(text);
    text
}

/// The same for a list of steps.
pub(crate) fn kept_steps(steps: Vec<&'static str>) -> &'static [&'static str] {
    static KEPT: Mutex<Option<HashSet<&'static [&'static str]>>> = Mutex::new(None);
    let mut held = KEPT.lock().unwrap_or_else(|broken| broken.into_inner());
    let held = held.get_or_insert_with(HashSet::new);
    if let Some(known) = held.get(steps.as_slice()) {
        return known;
    }
    let steps: &'static [&'static str] = Box::leak(steps.into_boxed_slice());
    held.insert(steps);
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{kit_guide, lessons};

    /// Every explanation here, with the word it is about.
    fn every_help() -> Vec<(String, Help)> {
        let of_words = WORDS.iter().map(|word| (word.there[0].to_string(), word.help));
        let of_parts = PARTS.iter().flat_map(|part| {
            part.there
                .iter()
                .map(|there| (there.to_string(), help_of_part(there, part)))
        });
        of_words
            .chain(of_parts)
            .chain([("a value in a text".to_string(), IN_TEXT)])
            .collect()
    }

    #[test]
    fn what_is_said_about_another_language_is_short_and_plain() {
        for (there, help) in every_help() {
            assert!(!help.title.ends_with('.'), "{there}: a title has no full stop");
            assert!(help.title.chars().count() <= 72, "{there}: the title is long");
            assert!(help.means.ends_with('.'), "{there}: what it means is a sentence");
            assert!(help.means.chars().count() <= 330, "{there}: too much to read at once");
            assert!(!help.try_this.is_empty(), "{there}: nothing to try");
            for step in help.try_this {
                assert!(step.ends_with('.'), "{there}: '{step}' is not a sentence");
                assert!(step.chars().count() <= 220, "{there}: '{step}' is long");
            }
            for text in [help.title, help.means].iter().chain(help.try_this) {
                let marks = text.matches('`').count();
                assert!(marks % 2 == 0, "{there}: a mark for code is not closed in '{text}'");
                for never in [
                    "\u{2014}",
                    "\u{2013}",
                    "trait bound",
                    "lifetime",
                    "borrow checker",
                    "monomorph",
                ] {
                    assert!(!text.contains(never), "{there}: '{never}' in '{text}'");
                }
            }
            if let Some(lesson) = help.lesson {
                assert!(lessons::find(lesson).is_some(), "{there}: there is no lesson {lesson}");
            }
        }
    }

    #[test]
    fn a_word_stands_in_the_table_once() {
        let mut seen = HashSet::new();
        for word in WORDS {
            for there in word.there {
                assert!(seen.insert(*there), "{there} stands in the table twice");
            }
        }
        for part in PARTS {
            for there in part.there {
                assert!(seen.insert(*there), "{there} is a part and stands in the table already");
            }
        }
    }

    #[test]
    fn a_part_is_a_word_of_the_liyab_libraries() {
        for part in PARTS {
            assert!(kit_guide::part(part.here).is_some(), "there is no {}", part.here);
            let made = KIT_LIBRARIES.iter().any(|library| library.word == part.here);
            assert!(made, "{} is on no card", part.here);
        }
    }

    #[test]
    fn what_is_offered_has_one_place_for_the_cursor() {
        for word in WORDS {
            for here in word.here {
                assert_eq!(here.put.matches('|').count(), 1, "{}", here.put);
                assert!(!here.says.ends_with('.') && !here.says.is_empty(), "{}", here.put);
            }
        }
    }

    #[test]
    fn the_editor_can_offer_a_line_for_a_word_somebody_brings_along() {
        let of = |typed: &str| {
            offered(typed)
                .into_iter()
                .map(|(home, there, here)| (home, there, here.put.replace('|', "")))
                .collect::<Vec<_>>()
        };
        let writes = of("digitalWr");
        assert_eq!(
            writes[0],
            (Home::Arduino, "digitalWrite", "board.led.on();".to_string())
        );
        assert_eq!(writes[1].2, "lamp.high();");
        // However it is written.
        assert_eq!(of("digitalwr"), writes);
        assert_eq!(of("delay")[0].2, "wait_ms(500);");
        assert_eq!(of("Serial.pr")[0].2, "println!(\"\");");
        // Three letters may still become anything.
        assert!(of("del").is_empty());
        assert!(of("board").is_empty());
        assert!(of("count").is_empty());
    }

    #[test]
    fn a_part_is_made_the_way_its_card_makes_it() {
        assert_eq!(maker_of("Servo"), Some("let mut servo = Servo::new(board.pin(PIN_A));"));
        // A display may not be there when it is asked, so it is made inside an `if let`.
        assert_eq!(maker_of("Lcd"), None);
        let help = help_of_part("LiquidCrystal_I2C", part_of("LiquidCrystal_I2C").unwrap());
        assert_eq!(help.title, "`LiquidCrystal_I2C` is called `Lcd` here");
        assert!(help.try_this[1].contains("Lcd::new(&bus)"), "{:?}", help.try_this);
        // One that is called the same is still made another way.
        let servo = help_of_part("Servo", part_of("Servo").unwrap());
        assert_eq!(servo.title, "`Servo` is made with `new` here");
    }

    #[test]
    fn a_text_is_kept_once_however_often_it_is_asked_for() {
        let first = kept(format!("one {}", 1));
        let again = kept("one 1".to_string());
        assert!(std::ptr::eq(first, again));
        assert!(std::ptr::eq(kept_steps(vec![first]), kept_steps(vec![again])));
    }
}
