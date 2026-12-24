//! A name where the number of a pin belongs, and no line that says which pin it is:
//! `Servo::new(SERVO_PIN)`, `Ultrasonic::new(TRIG, ECHO)`, `board.i2c(sda, scl)`.
//!
//! Whoever left out one such line has mostly left out all of them. So the names of a call are
//! looked at together, and one press is enough for the whole call.

use super::names::brackets_at;
use super::pins::{in_their_places, is_on_the_board, leg};
use super::sketch::{bracket_around, names_in, places_of, set_in_of, titled, value_before, values_in};
use super::things::{self, in_a_row, BUTTONS, LIGHTS};
use super::*;
use crate::suggest;

/// The words of the board that take the number of a pin.
pub(super) const TAKES_A_NUMBER: [&str; 6] = [".pin", ".output", ".input", ".input_pullup", ".analog", ".i2c"];

/// The pins of the bus, in the order in which the board takes them.
const OF_THE_BUS: [&str; 2] = ["SDA", "SCL"];

/// A place where the number of a pin belongs.
struct Place {
    /// The word of the board that takes it there: `.output`. Nothing for a part.
    asks: Option<&'static str>,
    /// The column at which the call opens its brackets, when it does so on this line.
    open: Option<usize>,
    /// How many pins belong there: four for the name of a list.
    pins: usize,
    /// Whether the call is right but for its names. `Light::new(LAMP)` is not.
    is_right: bool,
}

/// Whether a name on a line stands where the number of a pin belongs, and is all that stands
/// there.
fn place_at(sheet: &Sheet, line: usize, column: usize, name: &str) -> Option<Place> {
    let bare = sheet.bare(line);
    let before = cut(bare, 1, column);
    let behind = cut(bare, column + name.chars().count(), usize::MAX);
    let (before, behind) = (before.trim_end(), behind.trim_start());
    let begins_there = before.is_empty() || before.ends_with(['(', '[', ',']);
    let ends_there = behind.is_empty() || behind.starts_with([')', ']', ',']) || behind.starts_with("as ");
    if !begins_there || !ends_there {
        return None;
    }
    let open = match bracket_around(bare, column) {
        Some(('[', list)) => bracket_around(bare, list),
        other => other,
    };
    let open = open.map(|(_, open)| open);
    if let Some(leg) = leg(sheet, line, column) {
        return Some(Place {
            asks: None,
            open,
            pins: leg.pins,
            is_right: leg.is_its_word,
        });
    }
    let call = cut(bare, 1, open?);
    let asks = TAKES_A_NUMBER.into_iter().find(|word| call.ends_with(word))?;
    Some(Place {
        asks: Some(asks),
        open,
        pins: 1,
        is_right: true,
    })
}

/// A name that stands at such a place, and is made nowhere.
struct Unset {
    name: String,
    column: usize,
    /// How many pins it stands for.
    pins: usize,
}

impl Unset {
    /// The change that writes something in place of the name.
    fn becomes(&self, slip: &Slip, put: impl Into<String>) -> Change {
        let behind = self.column + self.name.chars().count();
        slip.sheet.change(slip.line, self.column, behind, put)
    }
}

/// Every such name in the call around a slip, from left to right. That of the slip is one; of
/// the others those that stand nowhere in the sketch but for a pin.
fn every_unset(slip: &Slip, name: &str, call: &Place) -> Vec<Unset> {
    let sheet = &slip.sheet;
    let stands_for_pins = |name: &str| {
        let mut places = sheet.places_of(name).into_iter();
        places.all(|(line, column)| place_at(sheet, line, column, name).is_some())
    };
    let is_unset = |other: &String| {
        other == name || !PINS.contains(&other.as_str()) && sheet.every_made(other).is_empty() && stands_for_pins(other)
    };
    let bare = sheet.bare(slip.line);
    let mut names = names_in(bare);
    names.sort();
    names.dedup();
    let mut every = Vec::new();
    for name in names.into_iter().filter(is_unset) {
        for column in places_of(bare, &name) {
            let place = place_at(sheet, slip.line, column, &name);
            if let Some(place) = place.filter(|place| place.open == call.open) {
                every.push(Unset {
                    name: name.clone(),
                    column,
                    pins: place.pins,
                });
            }
        }
    }
    every.sort_by_key(|unset| unset.column);
    every
}

/// Looks at a name that nothing in the sketch has, where the number of a pin belongs.
pub(super) fn found(slip: &Slip, name: &str) -> Option<Found> {
    let call = place_at(&slip.sheet, slip.line, slip.column, name)?;
    let every = every_unset(slip, name, &call);
    by_its_number(slip, name, &call, &every)
        .or_else(|| of_the_bus(slip, &call, &every))
        .or_else(|| in_capitals(slip, name, &every))
        .or_else(|| a_letter_off(slip, name, &call))
        .or_else(|| say_which(slip, name, &call, &every))
}

/// The numbers that the names of a call speak of, by themselves: `5, 6` for `D5, D6`.
pub(super) fn numbers_of_the_names(slip: &Slip, name: &str) -> Mend {
    match place_at(&slip.sheet, slip.line, slip.column, name) {
        Some(call) => as_numbers(slip, &every_unset(slip, name, &call)),
        None => Mend::Drop,
    }
}

fn as_numbers(slip: &Slip, every: &[Unset]) -> Mend {
    let as_a_number = |unset: &Unset| Some(unset.becomes(slip, things::pin_in(&unset.name)?.to_string()));
    let changes: Vec<Change> = every.iter().filter_map(as_a_number).collect();
    let says = if changes.len() == 1 {
        "The number of the pin, by itself."
    } else {
        "The numbers of the pins, by themselves."
    };
    own(changes, says)
}

/// `board.output(GPIO5)`: the name speaks of a pin, and its number is enough. Where a part takes
/// the pin, this is said in `pins`.
fn by_its_number(slip: &Slip, name: &str, call: &Place, every: &[Unset]) -> Option<Found> {
    let asks = call.asks?;
    things::pin_in(name)?;
    let mut help = words::PIN_BY_NUMBER;
    if asks == ".i2c" {
        // The other steps are about pins that do something else.
        help.try_this = &help.try_this[..1];
    }
    say_with_line(slip, help, as_numbers(slip, every))
}

/// `board.i2c(sda, scl)`: the two pins of the bus have names on every board.
fn of_the_bus(slip: &Slip, call: &Place, every: &[Unset]) -> Option<Found> {
    call.asks.filter(|asks| *asks == ".i2c")?;
    let bare = slip.bare();
    let values = values_in(&bare, call.open?);
    if values.len() != OF_THE_BUS.len() {
        return None;
    }
    let mut changes = Vec::new();
    for ((from, to), pin) in values.into_iter().zip(OF_THE_BUS) {
        let value = cut(&bare, from, to);
        // One that has a number says where the wires are.
        let is_open = OF_THE_BUS.contains(&value.as_str()) || every.iter().any(|unset| unset.column == from);
        if !is_open {
            return None;
        }
        if value != pin {
            changes.push(slip.sheet.change(slip.line, from, to, pin));
        }
    }
    let mend = own(changes, "The two pins that every board has for the bus.");
    say_with_line(slip, words::I2C_PINS, mend)
}

/// `Servo::new(pin_a)`: a name that every board has, written otherwise.
///
/// `LED` and `BUTTON` are the ones on the board itself. Whoever writes `led` may as well mean a
/// light of their own, so those two are not among them.
fn in_capitals(slip: &Slip, name: &str, every: &[Unset]) -> Option<Found> {
    let letters = |name: &str| name.replace('_', "").to_uppercase();
    let meant = |name: &str| {
        let mut pins = PINS.into_iter().filter(|pin| !is_on_the_board(pin));
        pins.find(|pin| letters(pin) == letters(name))
    };
    meant(name)?;
    let (mut changes, mut pins) = (Vec::new(), Vec::new());
    for unset in every {
        if let Some(pin) = meant(&unset.name) {
            changes.push(unset.becomes(slip, pin));
            pins.push(pin.to_string());
        }
    }
    pins.dedup();
    let (title, says) = if pins.len() == 1 {
        (
            format!("The name of the pin is in capitals: {}", in_a_row(&pins)),
            "The same name, in capital letters.",
        )
    } else {
        (
            format!("The names of the pins are in capitals: {}", in_a_row(&pins)),
            "The same names, in capital letters.",
        )
    };
    let help = Help {
        title: titled(title, words::PIN_IN_CAPITALS.title),
        ..words::PIN_IN_CAPITALS
    };
    say_with_line(slip, help, own(changes, says))
}

/// `board.pin(PI_C)`: a letter less than in a name that every board has.
fn a_letter_off(slip: &Slip, name: &str, call: &Place) -> Option<Found> {
    let measures = call.asks == Some(".analog");
    let is_near = |pin: &&str| {
        let is_of_the_kind = pin.starts_with("ANALOG") == measures;
        is_of_the_kind && pin.len() > 3 && !is_on_the_board(pin) && suggest::slips(&name.to_uppercase(), pin) == 1
    };
    let mut near = PINS.into_iter().filter(is_near);
    let (pin, None) = (near.next()?, near.next()) else {
        return None;
    };
    let help = Help {
        title: titled(
            format!("Every board has a `{pin}`, and this is nearly its name"),
            words::SPELLED.title,
        ),
        lesson: words::PIN_IN_CAPITALS.lesson,
        ..words::SPELLED
    };
    let mend = own(vec![slip.at_mark(pin)], "The name as every board has it.");
    say_with_line(slip, help, mend)
}

// ---------------------------------------------------------------------- a name without a number

/// Whether a name is written like a fixed one, in capital letters. Such a name is made above
/// `main`, and another one where it is needed.
fn is_fixed(name: &str) -> bool {
    !name.contains(char::is_lowercase)
}

/// `Servo::new(SERVO_PIN)`: which pin that is, no line says. The lines that say it are written
/// for all such names of the call.
fn say_which(slip: &Slip, name: &str, call: &Place, every: &[Unset]) -> Option<Found> {
    let mut missing: Vec<&Unset> = Vec::new();
    for unset in every.iter().filter(|unset| is_fixed(&unset.name) == is_fixed(name)) {
        if missing.iter().all(|other| other.name != unset.name) {
            missing.push(unset);
        }
    }
    let is_a_list = missing.iter().any(|unset| unset.pins > 1);
    let is_one = missing.len() == 1 && !is_a_list;
    let numbers = numbers_left(slip, call, every.iter().map(|unset| unset.pins).sum());
    let with_numbers = lines_for(&missing, &numbers);
    let on_the_board = the_one_on_the_board(slip, name);
    // The bus takes no pin at will, and what the chip's own crate has in use is not to be seen.
    let can_go_in = on_the_board.is_none() && call.asks != Some(".i2c") && !slip.is_written_with_the_chips_crate();
    let wanted = missing.iter().map(|unset| unset.pins).sum();
    let free = can_go_in
        .then(|| things::free_pins(slip, call.asks == Some(".analog"), wanted, |_| true))
        .flatten();

    let place = if is_fixed(name) {
        "above `main`"
    } else {
        "above this line"
    };
    let (first, mend) = match &free {
        Some(pins) => {
            let lines = lines_for(&missing, pins);
            let change = put_in(slip, &missing, &lines);
            let step = format!("Write {} {place}.", in_a_row(&lines));
            (step, own(vec![change], things::change_them(pins)))
        }
        None if is_one => {
            let step = format!(
                "Write {} {place}, with the number of your pin.",
                in_a_row(&with_numbers)
            );
            (step, Mend::Drop)
        }
        None if with_numbers.len() <= 4 => {
            let step = format!(
                "Write {} {place}, with the numbers of your pins.",
                in_a_row(&with_numbers)
            );
            (step, Mend::Drop)
        }
        None => {
            let step = format!(
                "Write `{}` {place}, and one like it for each of the others, with the numbers of your pins.",
                with_numbers.first()?
            );
            (step, Mend::Drop)
        }
    };
    let another = free.and_then(|_| {
        let line = with_numbers.first()?;
        Some(if is_one {
            format!("If yours is another pin, write its number there: `{line}`.")
        } else {
            format!("If yours are other pins, write their numbers there: `{line}`.")
        })
    });
    let in_the_call = call_with(slip, call, every, &numbers).map(|call| {
        if is_one && every.len() == 1 {
            format!("The number can also stand in the brackets by itself: `{call}`.")
        } else {
            format!("The numbers can also stand in the brackets by themselves: `{call}`.")
        }
    });
    let steps = [Some(first), another, in_the_call, on_the_board];
    let help = Help {
        title: titled(what_is_missing(&missing, is_a_list), words::PIN_WITHOUT_NUMBER.title),
        try_this: kept_steps(steps.into_iter().flatten().map(kept).collect()),
        ..words::PIN_WITHOUT_NUMBER
    };
    say(help, mend)
}

fn what_is_missing(missing: &[&Unset], is_a_list: bool) -> String {
    let names: Vec<String> = missing.iter().map(|unset| unset.name.clone()).collect();
    match (names.len(), is_a_list) {
        (1, false) => format!("{} has no number yet", in_a_row(&names)),
        (1, true) => format!("{} has no pins yet", in_a_row(&names)),
        (2..=4, false) => format!("{} have no numbers yet", in_a_row(&names)),
        (2..=4, true) => format!("{} have no pins yet", in_a_row(&names)),
        _ => "The names of these pins have no numbers yet".to_string(),
    }
}

/// The lines that say which pins these are: `const TRIG: u8 = PIN_A;` for a name in capital
/// letters, `let trig = PIN_A;` for another one.
fn lines_for(missing: &[&Unset], pins: &[String]) -> Vec<String> {
    let taken: Vec<usize> = missing.iter().map(|unset| unset.pins).collect();
    let line = |(unset, value): (&&Unset, String)| match unset.pins {
        _ if !is_fixed(&unset.name) => format!("let {} = {value};", unset.name),
        1 => format!("const {}: u8 = {value};", unset.name),
        many => format!("const {}: [u8; {many}] = {value};", unset.name),
    };
    missing.iter().zip(in_their_places(&taken, pins)).map(line).collect()
}

/// The change that puts such lines in: above `main`, or above the statement in which the first
/// of the names stands.
fn put_in(slip: &Slip, missing: &[&Unset], lines: &[String]) -> Change {
    let sheet = &slip.sheet;
    if missing.iter().all(|unset| is_fixed(&unset.name)) {
        return sheet.below_the_use_lines(&lines.join("\n"));
    }
    let function = sheet.function_of(slip.line);
    let first = missing
        .iter()
        .flat_map(|unset| sheet.places_of(&unset.name))
        .map(|(line, _)| line)
        .filter(|line| sheet.function_of(*line) == function)
        .min();
    let statement = sheet.statement_of(first.unwrap_or(slip.line));
    let set_in = set_in_of(sheet.line(statement));
    let lines: Vec<String> = lines.iter().map(|line| format!("{set_in}{line}")).collect();
    sheet.before_line(sheet.room_above(statement), &lines.join("\n"))
}

/// Numbers of pins that the sketch does not use yet, for an example.
fn numbers_left(slip: &Slip, call: &Place, wanted: usize) -> Vec<String> {
    let taken = things::pins_by_number(slip);
    let first = if call.asks == Some(".analog") { 2 } else { 5 };
    let left = (first..=things::LAST_PIN).filter(|pin| !taken.contains(pin));
    left.take(wanted).map(|pin| pin.to_string()).collect()
}

/// The call with numbers in place of its names: `Ultrasonic::new(5, 6)`. Nothing when it goes on
/// over more than a line. What turned the name into a `u8` is not needed for a number.
fn call_with(slip: &Slip, call: &Place, every: &[Unset], numbers: &[String]) -> Option<String> {
    const TURNED: &str = " as u8";
    let open = call.open.filter(|_| call.is_right)?;
    let from = value_before(&slip.bare(), open)?;
    let (_, to) = brackets_at(slip, open)?;
    let taken: Vec<usize> = every.iter().map(|unset| unset.pins).collect();
    let mut at = from;
    let mut written = String::new();
    for (unset, value) in every.iter().zip(in_their_places(&taken, numbers)) {
        written.push_str(&cut(slip.source, at, unset.column));
        written.push_str(&value);
        at = unset.column + unset.name.chars().count();
        if cut(slip.source, at, at + TURNED.len()) == TURNED {
            at += TURNED.len();
        }
    }
    written.push_str(&cut(slip.source, at, to));
    (!written.contains('`')).then_some(written)
}

/// `Light::at(led)`: perhaps the light on the board itself is meant. That one is there already,
/// and its pin cannot be taken a second time.
fn the_one_on_the_board(slip: &Slip, name: &str) -> Option<String> {
    let (part, asked) = if things::says_only(name, &LIGHTS) {
        ("light", "led.on()")
    } else if things::says_only(name, &BUTTONS) {
        ("button", "button.is_pressed()")
    } else {
        return None;
    };
    Some(match slip.sheet.board() {
        Some((board, _)) => {
            format!("The {part} that sits on the board itself is there already: `{board}.{asked}`.")
        }
        None => format!(
            "The {part} that sits on the board itself is there already. Give the board a name, \
             `let mut board = Board::start();`, and write `board.{asked}`."
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_main, lead_to, ByHand};

    /// A name that is made nowhere, marked in a line of `main`. Other lines may stand above it.
    fn unset(lines: &str) -> ByHand {
        let name = lines.split(['«', '»']).nth(1).unwrap_or("");
        let message = format!("cannot find value `{name}` in this scope");
        let lines: String = lines.lines().map(|line| format!("    {line}\n")).collect();
        error("E0425", &message, &in_main(&format!("{lines}    loop {{}}\n")))
    }

    fn steps(slip: &ByHand) -> String {
        let help = slip.found().and_then(|found| found.help).expect("words");
        help.try_this.join("\n")
    }

    #[test]
    fn every_name_of_a_call_gets_its_line_at_once() {
        lead_to(&[
            (
                unset("let mut servo = Servo::new(«SERVO_PIN»);"),
                &["const SERVO_PIN: u8 = PIN_A;"],
            ),
            (
                unset("let mut far = Ultrasonic::new(«TRIG», ECHO);"),
                &["const TRIG: u8 = PIN_A;", "const ECHO: u8 = PIN_B;"],
            ),
            (
                unset("let mut far = Ultrasonic::new(trig, «echo»);"),
                &["let trig = PIN_A;", "let echo = PIN_B;"],
            ),
            (
                unset("let mut motor = Stepper::new(«COILS»);"),
                &["const COILS: [u8; 4] = [PIN_A, PIN_B, PIN_C, PIN_D];"],
            ),
            (
                unset("let mut soil = board.analog(«SOIL»);"),
                &["const SOIL: u8 = ANALOG;"],
            ),
            // The part has another word for it, and the name is still that of a pin.
            (
                unset("let mut dht = Dht::new(«DHTPIN», DHT22);"),
                &["const DHTPIN: u8 = PIN_A;"],
            ),
        ]);
        let slip = unset("let mut far = Ultrasonic::new(«TRIG», ECHO);");
        assert_eq!(slip.title(), "`TRIG` and `ECHO` have no numbers yet");
        assert!(steps(&slip).contains("`Ultrasonic::new(5, 6)`"), "{}", steps(&slip));
        let slip = unset("let mut keys = Keypad::new(«ROWS», COLS);");
        assert_eq!(slip.title(), "`ROWS` and `COLS` have no pins yet");
    }

    #[test]
    fn a_line_in_small_letters_goes_above_its_statement_and_the_remark_before_it() {
        let slip = unset("let pause = 300;\n\n// On its pin.\nlet mut servo = Servo::new(\n    «servo_pin»,\n);");
        let after = slip.after();
        let wanted =
            "    let pause = 300;\n    let servo_pin = PIN_A;\n    \n    // On its pin.\n    let mut servo = Servo::new(\n";
        assert!(after.contains(wanted), "{after}");
    }

    #[test]
    fn a_pin_that_is_in_use_is_not_proposed() {
        lead_to(&[
            (
                unset("let mut lamp = Light::at(PIN_A);\nlet mut servo = Servo::new(«SERVO»);"),
                &["const SERVO: u8 = PIN_B;"],
            ),
            // `PIN_A` is GPIO5 on the ESP32-C3 SuperMini.
            (
                unset("let mut lamp = Light::at(5);\nlet mut servo = Servo::new(«SERVO»);"),
                &["const SERVO: u8 = PIN_B;"],
            ),
            (
                unset("let mut far = Ultrasonic::new(PIN_A, «ECHO»);"),
                &["const ECHO: u8 = PIN_B;"],
            ),
            // Four of them have a name, and eight are wanted.
            (unset("let mut keys = Keypad::new(«ROWS», COLS);"), &[]),
        ]);
    }

    #[test]
    fn a_name_that_every_board_has_is_written_as_the_boards_have_it() {
        let bus = &["let bus = board.i2c(SDA, SCL);"];
        let servo = &["let mut servo = Servo::new(PIN_A);"];
        lead_to(&[
            (unset("let bus = board.i2c(«sda», scl);"), bus),
            (unset("let bus = board.i2c(«scl», sda);"), bus),
            (unset("let bus = board.i2c(SDA, «scl»);"), bus),
            (unset("let bus = board.i2c(«SDA_PIN», SCL_PIN);"), bus),
            (unset("let mut servo = Servo::new(«pin_a»);"), servo),
            (unset("let mut servo = Servo::new(«pinA»);"), servo),
            (unset("let mut servo = Servo::new(«PINA»);"), servo),
            (
                unset("let mut far = Ultrasonic::new(«pin_b», pin_a);"),
                &["let mut far = Ultrasonic::new(PIN_B, PIN_A);"],
            ),
            // One of the two wires has its number: the other is not where the board's own is.
            (unset("let bus = board.i2c(«PIN_SDA», 9);"), &[]),
        ]);
    }

    #[test]
    fn a_name_that_speaks_of_a_number_becomes_that_number() {
        lead_to(&[
            (
                unset("let bus = board.i2c(«GPIO8», GPIO9);"),
                &["let bus = board.i2c(8, 9);"],
            ),
            (
                unset("let mut far = Ultrasonic::new(«D5», D6);"),
                &["let mut far = Ultrasonic::new(5, 6);"],
            ),
            (
                unset("let mut lamp = board.output(«GPIO5»);"),
                &["let mut lamp = board.output(5);"],
            ),
        ]);
    }

    #[test]
    fn the_light_on_the_board_is_not_taken_a_second_time() {
        for line in [
            "let mut lamp = Light::at(«led»);",
            "let mut lamp = board.output(«LED_PIN»);",
        ] {
            let slip = unset(line);
            assert!(slip.lines().is_empty(), "{line}: {:?}", slip.lines());
            assert!(steps(&slip).contains("`board.led.on()`"), "{}", steps(&slip));
        }
        let slip = unset("let mut door = Button::at(«button»);");
        assert!(steps(&slip).contains("`board.button.is_pressed()`"), "{}", steps(&slip));
        // One of another color is a light of its own.
        let slip = unset("let mut lamp = Light::at(«RED_LED»);");
        assert_eq!(slip.lines(), ["const RED_LED: u8 = PIN_A;"]);
    }
}
