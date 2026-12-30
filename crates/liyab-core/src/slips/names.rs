//! A name the compiler cannot find, or one that stands for something else than the line takes it
//! for.
//!
//! "Cannot find value `count` in this scope" has a dozen causes: the `let` was forgotten, the name
//! is made further down, in another function or in a block that has ended, it is spelled another
//! way, or it is a word of Arduino. Each rule here is about one cause. The first that recognises
//! its own speaks, so those that can be sure stand first.

use super::big_library::{self, flatten};
use super::calls::{self, Asked};
use super::sketch::{
    arguments, bracket_around, bracketed, bracketed_bare, is_a_name, names_in, places_of, set_in_of, titled,
    value_before, Made,
};
use super::*;
use crate::elsewhere::{help_of_part, is_made_to_change, kept, kept_steps, maker_of, part_of, simple_type, word_of};
use crate::explain;
use crate::kit_guide::{Kind, Word};
use crate::project::{KitLibrary, KIT_LIBRARIES};
use crate::suggest;

/// The crate every sketch begins with.
const LIBRARIES: &str = "liyab";

const THE_LIST_SHOWS_IT: &str = "The Libraries list shows for each part how it is made.";

const ITS_NAME: &str = "The name the sketch gave it.";

pub(super) fn found(slip: &Slip) -> Option<Found> {
    match slip.code {
        // A trait that is not there: the words for the number are right for all but one.
        "E0405" if slip.marked() == "PinOrNumber" => return pins::the_libraries_own_word(slip),
        "E0405" => return None,
        "E0424" => return itself(slip),
        _ => {}
    }
    let name = slip.name(0).split("::").next().unwrap_or("").trim();
    if name.is_empty() {
        return None;
    }
    let asked = Asked::of(&slip.behind());
    let asked = asked.as_ref();
    let rules: [&dyn Fn() -> Option<Found>; 30] = [
        &|| slip.without_the_kit(name),
        &|| the_libraries(slip, name),
        &|| pins::by_name(slip, name),
        &|| bus::by_name(slip, name),
        &|| a_button_and_a_level(slip, name),
        &|| a_climate_sensor(slip, name),
        &|| of_the_chips_own_crate(slip, name),
        &|| another_language(slip, name),
        &|| a_type_as_a_value(slip, name, asked),
        &|| of_another_library(slip, name),
        &|| structs::a_part_in_a_text(slip),
        &|| its_own_part(slip),
        &|| a_let_left_out(slip),
        &|| made_elsewhere(slip, name, asked),
        &|| a_case_alone(slip, name),
        &|| without_its_let(slip, name),
        &|| given_a_value_below(slip, name),
        &|| counting(slip, name),
        &|| nearly_one_of_the_sketch(slip, name),
        &|| things::found(slip, name, asked),
        &|| big_library::found(slip),
        &|| a_type_from_elsewhere(slip, name),
        &|| of_the_chip(slip, name),
        &|| called_otherwise_here(slip, name),
        &|| slip.to_be_brought_in(),
        &|| a_thing_with_colons(slip, name),
        &|| in_other_letters(slip, name),
        &|| shelf::found(slip),
        &|| spelled(slip, name),
        &|| nowhere(slip, name),
    ];
    rules.iter().find_map(|rule| rule())
}

// ---------------------------------------------------------------------- what several rules ask

/// The name the compiler would write at the place, when its proposal is one name.
pub(super) fn proposed_name<'a>(slip: &Slip<'a>) -> Option<&'a str> {
    let [change] = slip.fix?.changes.as_slice() else {
        return None;
    };
    let its_place = (change.line, change.column, change.end_line, change.end_column);
    let is_at_the_mark = its_place == (slip.line, slip.column, slip.end_line, slip.end_column);
    (is_at_the_mark && is_a_name(&change.put)).then_some(change.put.as_str())
}

/// Whether the compiler proposes one thing to put in, and it begins like this.
fn proposes(slip: &Slip, beginning: &str) -> bool {
    let changes = slip.fix.map_or(&[][..], |fix| fix.changes.as_slice());
    matches!(changes, [change] if change.put.starts_with(beginning))
}

/// Whether the compiler proposes a name because it looks like the one that stands there.
pub(super) fn proposes_a_similar_one(slip: &Slip) -> bool {
    slip.advises("similar name") || slip.fix.is_some_and(|fix| fix.says.contains("similar name"))
}

fn is_the_same_but_for_capitals(one: &str, other: &str) -> bool {
    one != other && one.to_lowercase() == other.to_lowercase()
}

/// `relay.high()` where the sketch has only `const RELAY: u8 = 5;`, and `led.on()` where the
/// board has a pin called `LED`: a number does not become a pin by its capital letters.
fn is_a_number_asked(slip: &Slip, proposed: &str) -> bool {
    let is_a_number = PINS.contains(&proposed) || slip.sheet.numbers(slip.line).iter().any(|name| name == proposed);
    is_a_number && slip.behind().trim_start().starts_with('.')
}

pub(super) fn library(name: &str) -> Option<&'static KitLibrary> {
    KIT_LIBRARIES.iter().find(|library| library.word == name)
}

/// The words that make one of a kind: `new` for `Servo`, `dht22` and `dht11` for `Dht`.
pub(super) fn makers_of(name: &str) -> Vec<&'static Word> {
    let words = kit_guide::part(name).map_or(&[][..], |part| part.words.as_slice());
    words.iter().filter(|word| word.kind == Kind::Makes).collect()
}

/// What stands in the brackets that open at a column of the line, and the column behind them.
pub(super) fn brackets_at(slip: &Slip, column: usize) -> Option<(String, usize)> {
    let (inside, long) = bracketed(&cut(slip.source, column, usize::MAX))?;
    Some((inside, column + long))
}

/// A name with its brackets, written anew. The mark may cover both or the name alone.
pub(super) fn over_the_call(slip: &Slip, name: &str, put: impl Into<String>) -> Option<Change> {
    let (_, to) = brackets_at(slip, slip.column + name.chars().count())?;
    Some(slip.sheet.change(slip.line, slip.column, to, put))
}

/// A line of an example, with the name this sketch has for its board.
pub(super) fn as_in_this_sketch(slip: &Slip, line: &str) -> String {
    match slip.board() {
        Some(board) if board != "board" => line.replace("board.", &format!("{board}.")),
        Some(_) => line.to_string(),
        None => by_its_number(line),
    }
}

/// A line of an example for a sketch that has no name for its board: a part takes the number of
/// its pin by itself, so `Servo::new(board.pin(PIN_A))` is `Servo::new(PIN_A)`.
pub(super) fn by_its_number(line: &str) -> String {
    const ASKED: &str = "board.pin";
    let mut short = String::new();
    let mut rest = line;
    while let Some((before, behind)) = rest.split_once(ASKED) {
        short.push_str(before);
        rest = match bracketed(behind).filter(|_| behind.starts_with('(')) {
            Some((inside, long)) => {
                short.push_str(&inside);
                behind.char_indices().nth(long).map_or("", |(at, _)| &behind[at..])
            }
            None => {
                short.push_str(ASKED);
                behind
            }
        };
    }
    short.push_str(rest);
    short
}

// ------------------------------------------------------------------------------ the first line

/// The line every sketch begins with, written another way: `use lyab::prelude::*;`,
/// `use liyab::prelud::*;`, `use liyab::Servo;`.
fn the_libraries(slip: &Slip, name: &str) -> Option<Found> {
    if !matches!(slip.code, "E0432" | "E0433") {
        return None;
    }
    let stands_there = slip.marked();
    if name != LIBRARIES {
        let is_meant = suggest::slips(&name.to_lowercase(), LIBRARIES) <= 1 && stands_there == name;
        if !is_meant || slip.sheet.known.makes(name) {
            return None;
        }
        let change = slip.at_mark(LIBRARIES);
        return say(
            words::SPELLED,
            own(vec![change], "The libraries are called `liyab`, in small letters."),
        );
    }
    let part = slip.name(0).split("::").nth(1).unwrap_or("").trim();
    if part != "prelude" && suggest::slips(&part.to_lowercase(), "prelude") <= 2 {
        let change = (stands_there == part).then(|| slip.at_mark("prelude"));
        return say(
            words::SPELLED,
            own_if(change, "The words of the libraries stand in their `prelude`."),
        );
    }
    let line = syn::parse_str::<syn::ItemUse>(slip.source.trim()).ok()?;
    let mut paths = Vec::new();
    flatten(&line.tree, &mut Vec::new(), &mut paths);
    if paths
        .iter()
        .any(|path| path.first().map(String::as_str) != Some(LIBRARIES))
    {
        return None;
    }
    let lasts: Vec<&str> = paths
        .iter()
        .filter_map(|path| path.last())
        .map(String::as_str)
        .collect();
    let is_there = |leaf: &str| {
        matches!(leaf, "*" | "prelude" | "parts")
            || is_a_word_of_the_libraries(leaf)
            || KIT_LIBRARIES
                .iter()
                .any(|library| library.word.eq_ignore_ascii_case(leaf))
    };
    let mut names = lasts
        .iter()
        .map(|last| last.split(" as ").next().unwrap_or(last).trim());
    if let Some(unknown) = names.find(|name| !is_there(name)) {
        return say(shelf::not_in_the_libraries(unknown), Mend::Drop);
    }
    // Under another name it would be missed below.
    let is_renamed = lasts.iter().any(|last| last.contains(" as "));
    if !slip.sheet.has("liyab::prelude::*") {
        return if is_renamed {
            say(words::PRELUDE, Mend::Drop)
        } else {
            slip.a_part_alone()
        };
    }
    if slip.bare().contains("::*") {
        return None;
    }
    let line = (!is_renamed).then(|| slip.sheet.line_out(slip.line));
    say(
        words::BROUGHT_IN_ALREADY,
        own_if(line, "The line with the `*` brings it in."),
    )
}

// ----------------------------------------------------------------------------- another language

/// A word of Arduino, C or Python: `digitalWrite`, `HIGH`, `NULL`.
fn another_language(slip: &Slip, name: &str) -> Option<Found> {
    if slip.sheet.known.makes(name) {
        return None;
    }
    // `cout += 1;` where the sketch has a `count`. C++ prints with it, and then `<<` follows.
    let is_one_of_the_sketch = proposed_name(slip).is_some_and(|proposed| slip.sheet.known.makes(proposed));
    if name == "cout" && is_one_of_the_sketch && !slip.behind().trim_start().starts_with("<<") {
        return None;
    }
    if matches!(name, "min" | "max") {
        // Rust has both, and the compiler knows from where.
        if let Some(found) = slip.to_be_brought_in() {
            return Some(found);
        }
    }
    if let Some(found) = asks::handed_to_the_board(slip) {
        return Some(found);
    }
    if let Some(said) = slip.read() {
        let holds_it = |line: &str| !places_of(&sketch::bare(line), name).is_empty();
        // A line that is not needed takes the name with it.
        let writes_it_anew = said.line.as_deref().is_some_and(|line| !holds_it(line));
        if writes_it_anew || said.names.iter().any(|known| known == name) {
            return slip.in_rust(said);
        }
    }
    // A type has a name of its own here: `int` is `i32`.
    if slip.has("cannot find type") && simple_type(name).is_some() {
        return None;
    }
    let word = word_of(name)?;
    let begins_small = name.starts_with(|letter: char| letter.is_lowercase());
    let is_asked = slip.behind().trim_start().starts_with(['(', '.', ':']);
    (is_asked || !begins_small)
        .then(|| say(word.help, Mend::Drop))
        .flatten()
}

/// A part under the name an Arduino library gives it: `LiquidCrystal_I2C`.
fn of_another_library(slip: &Slip, name: &str) -> Option<Found> {
    if slip.sheet.known.makes(name) || kit_guide::part(name).is_some() {
        return None;
    }
    say(help_of_part(name, part_of(name)?), Mend::Drop)
}

// ------------------------------------------------------------------------ a type where a value belongs

/// `Servo(5)`, `Light.on()`, `u32(x)`, `println("...")`: the name is there and is no value.
fn a_type_as_a_value(slip: &Slip, name: &str, asked: Option<&Asked>) -> Option<Found> {
    if slip.code != "E0423" {
        return None;
    }
    if slip.has("found macro") {
        // `if Some(line) = heard() {`: the name in the brackets is taken for one that exists.
        if super::kinds::put_of(slip) == Some("let ") {
            return say_with_line(slip, words::LET_IN_IF, Mend::Keep);
        }
        let prints = matches!(name, "print" | "println");
        return say(
            if prints {
                words::MACRO_MARK
            } else {
                words::ANY_MACRO_MARK
            },
            Mend::Keep,
        );
    }
    if slip.has("found builtin type") {
        return say(
            elsewhere::CAST,
            own_if(as_another_number(slip, name), "The same number, as another kind."),
        );
    }
    let Some(library) = library(name).filter(|_| !slip.sheet.known.makes(name)) else {
        return a_type_of_the_sketch(slip, name, asked);
    };
    let is_a_call = slip.begins("expected function");
    if let Some(found) = in_small_letters(slip).filter(|_| name == "Board" && !is_a_call) {
        return Some(found);
    }
    if !is_a_call {
        return a_part_asked(slip, library.word, asked);
    }
    if name == "Board" {
        let change = over_the_call(slip, name, "Board::start()");
        return say(
            words::BOARD_START,
            own_if(change, "This starts the board and hands it over."),
        );
    }
    let handed = brackets_at(slip, slip.column + name.chars().count());
    let handed = handed.map_or_else(Vec::new, |(inside, _)| arguments(&inside));
    let made = making(slip, name, &handed).and_then(|made| over_the_call(slip, name, made));
    say(how_it_is_made(slip, name), own_if(made, "This is how one is made."))
}

/// `u32(x)` is written `x as u32` here.
fn as_another_number(slip: &Slip, name: &str) -> Option<Change> {
    const NUMBERS: [&str; 14] = [
        "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64",
    ];
    if !NUMBERS.contains(&name) {
        return None;
    }
    let (inside, to) = brackets_at(slip, slip.column + name.chars().count())?;
    let value = inside.trim();
    let is_a_number = |value: &str| {
        !value.contains(['"', '\''])
            && !value.starts_with('-')
            && !matches!(value, "true" | "false")
            && arguments(value).len() == 1
    };
    if !is_a_number(value) {
        return None;
    }
    let value = if sketch::is_one_piece(value) {
        value.to_string()
    } else {
        format!("({value})")
    };
    let before = slip.before();
    let behind = cut(slip.source, to, usize::MAX);
    // Between two signs it needs brackets around it, as in `2 * (x as u32)`.
    let stands_alone = before.trim_end().ends_with(['=', '(', ',']) && behind.trim_start().starts_with([';', ')', ',']);
    let put = if stands_alone {
        format!("{value} as {name}")
    } else {
        format!("({value} as {name})")
    };
    Some(slip.sheet.change(slip.line, slip.column, to, put))
}

/// How one of a kind is made, with the line of its card.
pub(super) fn how_it_is_made(slip: &Slip, name: &str) -> Help {
    if name == "Pin" {
        return words::PIN_BY_NUMBER;
    }
    let sample = library(name).map_or("", |library| library.sample);
    let lesson = Some(things::lesson_of(name));
    let by_the_board = match name {
        "Analog" => Some("board.analog(ANALOG)"),
        "Pwm" => Some("board.pwm(PIN_A)"),
        "Serial" => Some("board.serial(RX, TX, 9600)"),
        "I2c" => Some("board.i2c(SDA, SCL)"),
        _ => None,
    };
    if let Some(call) = by_the_board {
        let first = as_in_this_sketch(slip, sample.lines().next().unwrap_or(""));
        return Help {
            title: titled(
                format!("`{name}` is made by the board: `{call}`"),
                words::MADE_WITH_NEW.title,
            ),
            means: "The board knows which of its pins can do what, so it is the board that is asked for one.",
            try_this: kept_steps(vec![kept(format!("Write `{first}`."))]),
            lesson,
        };
    }
    let maker = makers_of(name).first().map_or("new", |word| word.name.as_str());
    let holds_the_maker = format!("{name}::");
    let line = sample
        .lines()
        .map(str::trim)
        .find(|line| line.contains(&holds_the_maker));
    // The maker of a keypad stands over several lines.
    let line = line.filter(|line| !line.ends_with('(')).map(|line| {
        let whole = if line.ends_with('{') {
            format!("{line} ... }}")
        } else {
            line.to_string()
        };
        as_in_this_sketch(slip, &whole)
    });
    let buses = slip.sheet.things_of("I2c", slip.line);
    let mut steps = Vec::new();
    if let Some(line) = line {
        if line.contains("&bus") && buses.is_empty() {
            let bus = as_in_this_sketch(slip, "let bus = board.i2c(SDA, SCL);");
            steps.push(kept(format!("First the wires it hangs on: `{bus}`.")));
        }
        let line = match buses.first() {
            Some((bus, _)) => line.replace("&bus", &format!("&{bus}")),
            None => line,
        };
        steps.push(kept(format!("Write `{line}`.")));
    }
    steps.push(THE_LIST_SHOWS_IT);
    let means = format!(
        "`{name}` is the name of a kind of thing. To make one of it, ask the kind itself: `{name}::{maker}(...)`, with \
         what it needs in the brackets."
    );
    Help {
        title: titled(
            format!("`{name}` is made with `{name}::{maker}(...)`"),
            words::MADE_WITH_NEW.title,
        ),
        means: kept(means),
        try_this: kept_steps(steps),
        lesson,
    }
}

/// The call that makes one of a kind out of what was handed over: `Servo::new(board.pin(5))`
/// for `5`. Nothing when it wants something else than what is there.
pub(super) fn making(slip: &Slip, kind: &str, handed: &[String]) -> Option<String> {
    if matches!(kind, "Pwm" | "Serial" | "Gps") {
        return made_by_the_board(slip, kind, handed);
    }
    let makers = makers_of(kind);
    let [maker] = makers.as_slice() else {
        return None;
    };
    if handed.is_empty() || handed.len() != calls::takes(maker) {
        return None;
    }
    let pins = maker_of(kind).map_or(0, |line| line.matches("board.pin(").count());
    let values: Option<Vec<String>> = match pins {
        0 if kind == "Every" || handed.iter().all(|value| value.starts_with('&')) => Some(handed.to_vec()),
        pins if pins == handed.len() => handed.iter().map(|value| as_a_pin_of_a_part(slip, value)).collect(),
        _ => None,
    };
    Some(format!("{kind}::{}({})", maker.name, values?.join(", ")))
}

/// `board.pwm(5)` for `Pwm::new(5)`, `board.serial(RX, TX, 9600)` for `Uart::new(RX, TX)`, and a GPS
/// on such a port. Nothing when it wants something else than what is there.
fn made_by_the_board(slip: &Slip, kind: &str, handed: &[String]) -> Option<String> {
    let board = slip.board()?;
    let pin = |value: &String| {
        let value = pins::number_asked_for(value).unwrap_or(value).trim();
        names_a_pin(slip, value).then(|| things::as_a_pin(slip, value))
    };
    let is_a_baud_rate =
        |value: &String| kinds::whole_of(value).is_some_and(|baud| baud > i64::from(things::LAST_PIN));
    if kind == "Pwm" {
        let [one] = handed else {
            return None;
        };
        return Some(format!("{board}.pwm({})", pin(one)?));
    }
    let port = match handed {
        [] if kind == "Gps" => "RX, TX, 9600".to_string(),
        [baud] if is_a_baud_rate(baud) => format!("RX, TX, {baud}"),
        [rx, tx] => format!("{}, {}, 9600", pin(rx)?, pin(tx)?),
        [rx, tx, baud] if is_a_baud_rate(baud) => format!("{}, {}, {baud}", pin(rx)?, pin(tx)?),
        [baud, rx, tx] if is_a_baud_rate(baud) => format!("{}, {}, {baud}", pin(rx)?, pin(tx)?),
        _ => return None,
    };
    let port = format!("{board}.serial({port})");
    Some(if kind == "Serial" { port } else { format!("Gps::new({port})") })
}

/// What stands where a part wants its pin: `board.pin(5)` for `5`. Nothing for the pin of the
/// light or the button on a board: that one is taken from the start.
pub(super) fn as_a_pin_of_the_board(slip: &Slip, value: &str) -> Option<String> {
    let value = value.trim();
    if is_a_pin_itself(slip, value) {
        return Some(value.to_string());
    }
    let board = slip.board().filter(|_| names_a_pin(slip, value))?;
    Some(format!("{board}.pin({})", things::as_a_pin(slip, value)))
}

/// What stands where a part takes its pin. In a sketch that has no name for its board that is
/// the number alone, as long as the board was started somewhere: without that no part runs.
pub(super) fn as_a_pin_of_a_part(slip: &Slip, value: &str) -> Option<String> {
    let value = value.trim();
    if slip.board().is_some() || !slip.is_started() || is_a_pin_itself(slip, value) {
        return as_a_pin_of_the_board(slip, value);
    }
    names_a_pin(slip, value).then(|| things::as_a_pin(slip, value))
}

/// `board.pin(5)`, or the name of a pin that was handed out.
fn is_a_pin_itself(slip: &Slip, value: &str) -> bool {
    let pins = slip.sheet.things_of("Pin", slip.line);
    value.contains(".pin(") || pins.iter().any(|(name, _)| name == value)
}

/// Whether a value is the number of a pin or a name for one. Not that of the light or the button
/// on a board.
fn names_a_pin(slip: &Slip, value: &str) -> bool {
    let has_a_number = value.parse::<u8>().is_ok()
        || PINS.contains(&value) && !matches!(value, "LED" | "BUTTON")
        || slip.sheet.numbers(slip.line).iter().any(|name| name == value);
    let is_taken = ["led", "button"]
        .iter()
        .any(|part| things::is_on_a_board(part, slip, value));
    has_a_number && !is_taken
}

pub(super) fn plan_and_thing(name: &str, thing: &str) -> Help {
    Help {
        title: titled(
            format!("`{name}` is the plan, `{thing}` is the thing made from it"),
            words::TYPE_NOT_THING.title,
        ),
        ..words::TYPE_NOT_THING
    }
}

/// `Servo.turn_to(90, 500)`: the kind of thing is asked where the thing is meant.
fn a_part_asked(slip: &Slip, kind: &'static str, asked: Option<&Asked>) -> Option<Found> {
    let Some(asked) = asked else {
        return say(how_it_is_made(slip, kind), Mend::Drop);
    };
    if makers_of(kind).iter().any(|word| word.name == asked.word) {
        let dot = slip.sheet.change(slip.line, slip.end_column, slip.end_column + 1, "::");
        return say(
            words::COLONS_NOT_DOT,
            own(vec![dot], "A kind of thing is asked with two colons."),
        );
    }
    if kind == "Board" {
        let Some(board) = slip.board() else {
            return things::the_board(slip);
        };
        let help = plan_and_thing(kind, &board);
        return say(help, own(vec![slip.at_mark(board)], ITS_NAME));
    }
    let there = slip.sheet.things_of(kind, slip.line);
    if let [(thing, _)] = there.as_slice() {
        let change = || things::asked_of(slip, thing, kind, Some(asked));
        return things::ready_once_made(slip, asked)
            .or_else(|| say(plan_and_thing(kind, thing), own(vec![change()], ITS_NAME)));
    }
    if !there.is_empty() {
        let there: Vec<things::Thing> = there.into_iter().map(|(name, _)| (name, kind)).collect();
        return things::one_of(&there);
    }
    let of_the_board = match kind {
        "Light" => Some(("led", words::LIGHT_ON_THE_BOARD)),
        "Button" => Some(("button", words::BUTTON_ON_THE_BOARD)),
        _ => None,
    };
    if let (Some((part, help)), Some(board)) = (of_the_board, slip.board()) {
        let change = things::asked_of(slip, &format!("{board}.{part}"), kind, Some(asked));
        return say(help, own(vec![change], "The board has set it up already."));
    }
    let made = begun_where_it_is_made(slip, kind, asked).unwrap_or_default();
    say(how_it_is_made(slip, kind), own(made, "This is how one is made."))
}

/// `Servo.attach(9);`, where nothing is made yet: whoever writes it means the line that makes
/// the servo.
fn begun_where_it_is_made(slip: &Slip, kind: &str, asked: &Asked) -> Option<Vec<Change>> {
    let inside = asked.inside.as_deref().filter(|_| things::begins_a_part(asked))?;
    let behind = cut(&slip.bare(), slip.end_column + asked.long, usize::MAX);
    if !slip.before().trim().is_empty() || behind.trim() != ";" {
        return None;
    }
    let line = format!(
        "let mut {} = {};",
        kit_guide::handle(kind),
        making(slip, kind, &arguments(inside))?
    );
    let above = slip.sheet.above_the_loop(slip.line, std::slice::from_ref(&line))?;
    if above.line == slip.line {
        let line = format!("{}{line}", set_in_of(slip.source));
        return Some(vec![slip.sheet.line_anew(slip.line, &line)]);
    }
    Some(vec![above, slip.sheet.line_out(slip.line)])
}

/// `if board.button.read() == LOW {`: a button knows by itself that low means pressed.
fn a_button_and_a_level(slip: &Slip, name: &str) -> Option<Found> {
    if slip.code != "E0425" || !matches!(name, "LOW" | "HIGH") {
        return None;
    }
    let before = slip.before();
    let before = before.trim_end();
    let sign = ["==", "!="].into_iter().find(|sign| before.ends_with(sign))?;
    let at = before.chars().count() - 1;
    let from = value_before(&slip.bare(), at)?;
    let value = cut(slip.source, from, at);
    let (button, _) = value.trim_end().rsplit_once('.')?;
    let made = slip.sheet.made(button, slip.line);
    let is_a_button =
        button.ends_with(".button") || made.is_some_and(|made| things::kind_of(&made.value) == Some("Button"));
    if !is_a_button {
        return None;
    }
    let is_pressed = (name == "LOW") == (sign == "==");
    let put = format!("{}{button}.is_pressed()", if is_pressed { "" } else { "!" });
    let change = slip.sheet.change(slip.line, from, slip.end_column, put);
    say_with_line(
        slip,
        words::BUTTON_KNOWS,
        own(vec![change], "Low at the pin is pressed, and it knows that."),
    )
}

/// `DHT::new(PIN_A, DHT22)`: here each of the two sensors has a word of its own.
fn a_climate_sensor(slip: &Slip, name: &str) -> Option<Found> {
    let made = match name {
        "DHT22" | "AM2302" => "dht22",
        "DHT11" => "dht11",
        _ => return None,
    };
    let bare = slip.bare();
    let ('(', open) = bracket_around(&bare, slip.column).filter(|_| slip.code == "E0425")? else {
        return None;
    };
    let from = value_before(&bare, open)?;
    let (inside, to) = brackets_at(slip, open)?;
    let pin = arguments(&inside)
        .iter()
        .find_map(|value| as_a_pin_of_a_part(slip, value));
    let change = pin.map(|pin| slip.sheet.change(slip.line, from, to, format!("Dht::{made}({pin})")));
    say_with_line(
        slip,
        how_it_is_made(slip, "Dht"),
        own_if(change, "The word says which of the two sensors it is."),
    )
}

/// In a sketch with the chip's own crate: `GPIO8`, `HIGH`, `Delay.delay_millis(500)`, and the wait
/// of a program with tasks.
fn of_the_chips_own_crate(slip: &Slip, name: &str) -> Option<Found> {
    let sheet = &slip.sheet;
    if !slip.is_written_with_the_chips_crate() || sheet.known.makes(name) {
        return None;
    }
    let by_its_path = |word: &str, path: &str| {
        if sheet.has(word) {
            word.to_string()
        } else {
            format!("{path}::{word}")
        }
    };
    let delay = || match sheet.things_of("Delay", slip.line).first() {
        Some((thing, _)) => thing.clone(),
        None => format!("{}::new()", by_its_path("Delay", "esp_hal::delay")),
    };
    match (slip.code, name) {
        ("E0425", pin)
            if pin
                .strip_prefix("GPIO")
                .is_some_and(|number| number.parse::<u8>().is_ok()) =>
        {
            let begins = (1..slip.line)
                .rev()
                .map(|line| sheet.bare(line))
                .find(|line| line.contains("esp_hal::init("))?;
            let whole = names_in(begins)
                .into_iter()
                .find(|word| word != "let" && word != "mut")?;
            let mend = own(
                vec![slip.at_mark(format!("{whole}.{pin}"))],
                "The pin, out of what the chip has.",
            );
            say_with_line(slip, words::PIN_OF_PERIPHERALS, mend)
        }
        ("E0425", "HIGH" | "LOW") if slip.source.contains("Output::new(") => {
            let level = if name == "HIGH" { "High" } else { "Low" };
            let put = format!("{}::{level}", by_its_path("Level", "esp_hal::gpio"));
            say_with_line(
                slip,
                words::LEVEL_OF_A_PIN,
                own(vec![slip.at_mark(put)], "The level the pin begins with."),
            )
        }
        ("E0423", "Delay") => say_with_line(
            slip,
            words::DELAY_ASKED,
            own(vec![slip.at_mark(delay())], "This one can wait."),
        ),
        ("E0433", "Duration" | "Timer") if !sheet.has("embassy") => {
            let inside = slip
                .source
                .trim()
                .strip_prefix("Timer::after(")?
                .strip_suffix(").await;")?;
            let waited = big_library::waited(inside)?;
            let waited = waited
                .replacen("wait_ms(", "delay_millis(", 1)
                .replacen("wait_us(", "delay_micros(", 1);
            let line = format!("{}{}.{waited};", set_in_of(slip.source), delay());
            let mend = own(vec![sheet.line_anew(slip.line, &line)], "The same wait, without tasks.");
            say_with_line(slip, words::DELAY_ASKED, mend)
        }
        _ => None,
    }
}

/// `Board.Led.On();`: the names of things and what they do begin small here.
fn in_small_letters(slip: &Slip) -> Option<Found> {
    let board = slip.board()?;
    let is_of_a_path = |letter: &char| letter.is_alphanumeric() || matches!(letter, '_' | '.');
    let path: String = slip.behind().chars().take_while(is_of_a_path).collect();
    let small: Vec<String> = path.split('.').skip(1).map(begun_small).collect();
    let are_known = small.iter().all(|word| !kit_guide::named(word).is_empty());
    if small.is_empty() || !path.chars().any(char::is_uppercase) || !are_known {
        return None;
    }
    let to = slip.end_column + path.chars().count();
    let change = slip
        .sheet
        .change(slip.line, slip.column, to, format!("{board}.{}", small.join(".")));
    say_with_line(
        slip,
        words::SMALL_LETTERS,
        own(vec![change], "Things and what they do begin small."),
    )
}

/// `is_pressed` for `IsPressed`, `led` for `LED`.
pub(super) fn begun_small(word: &str) -> String {
    if !word.chars().any(char::is_lowercase) {
        return word.to_lowercase();
    }
    let mut small = String::new();
    for letter in word.chars() {
        if letter.is_uppercase() && !small.is_empty() && !small.ends_with('_') {
            small.push('_');
        }
        small.extend(letter.to_lowercase());
    }
    small
}

/// A type the sketch makes itself, where a value belongs: `Spot(1, 2)`, `State.On`, `Lamp.on()`.
fn a_type_of_the_sketch(slip: &Slip, name: &str, asked: Option<&Asked>) -> Option<Found> {
    let sheet = &slip.sheet;
    let wants_colons = proposes(slip, "::");
    if sheet.types("enum").iter().any(|own| own == name) {
        return wants_colons.then(|| say(words::COLONS_NOT_DOT, Mend::Keep)).flatten();
    }
    if !sheet.types("struct").iter().any(|own| own == name) {
        return None;
    }
    if slip.begins("expected function") {
        if wants_colons {
            let help = Help {
                title: titled(
                    format!("`{name}` is made with `{name}::new(...)`"),
                    words::MADE_WITH_NEW.title,
                ),
                lesson: Some("methods"),
                ..words::MADE_WITH_NEW
            };
            return say(own_words_for_making(help, name), Mend::Keep);
        }
        return a_struct_in_brackets(slip, name);
    }
    let Some(asked) = asked else {
        if wants_colons {
            return say(words::COLONS_NOT_DOT, Mend::Keep);
        }
        let parts = sheet.inside_of("struct", name)?;
        let parts: Vec<String> = parts.iter().map(|part| format!("{part}: ...")).collect();
        let step = format!("Write `{name} {{ {} }}`, with a value for each.", parts.join(", "));
        let help = Help {
            try_this: kept_steps(vec![kept(step)]),
            ..words::EVERY_FIELD
        };
        return say(help, Mend::Drop);
    };
    if is_asked_of_the_type(slip, &asked.word) {
        let dot = slip.sheet.change(slip.line, slip.end_column, slip.end_column + 1, "::");
        return say(
            words::COLONS_NOT_DOT,
            own(vec![dot], "A kind of thing is asked with two colons."),
        );
    }
    let there: Vec<things::Thing> = sheet
        .things_of(name, slip.line)
        .into_iter()
        .map(|(thing, _)| (thing, ""))
        .collect();
    match there.as_slice() {
        [] => say(words::TYPE_NOT_THING, Mend::Drop),
        [(thing, _)] => say(
            plan_and_thing(name, thing),
            own(vec![slip.at_mark(thing.as_str())], ITS_NAME),
        ),
        several => things::one_of(several),
    }
}

/// The words for a part of the libraries speak of pins. A type of the sketch has none.
fn own_words_for_making(help: Help, name: &str) -> Help {
    let means = format!(
        "`{name}` is the name of a kind of thing. This sketch has a function that makes one of it, and it is asked \
         through the name: `{name}::new(...)`."
    );
    let step = format!("Write `{name}::new(...)`, with what the function takes in the brackets.");
    Help {
        means: kept(means),
        try_this: kept_steps(vec![kept(step)]),
        ..help
    }
}

/// Whether a function of a type is asked through the name of the type: it takes no `self`.
pub(super) fn is_asked_of_the_type(slip: &Slip, word: &str) -> bool {
    let begins = format!("fn {word}(");
    (1..=slip.sheet.count()).any(|line| {
        let bare = slip.sheet.bare(line);
        let Some(at) = bare.find(&begins).filter(|_| bare.starts_with([' ', '\t'])) else {
            return false;
        };
        let takes = bracketed_bare(&bare[at + begins.len() - 1..]);
        !takes.is_some_and(|(inside, _)| inside.contains("self"))
    })
}

/// `Spot(1, 2)` for a struct whose parts have names: `Spot { x: 1, y: 2 }`.
fn a_struct_in_brackets(slip: &Slip, name: &str) -> Option<Found> {
    let parts = slip.sheet.inside_of("struct", name)?;
    let handed = brackets_at(slip, slip.column + name.chars().count());
    let handed = handed.map_or_else(Vec::new, |(inside, _)| arguments(&inside));
    let agree = handed.len() == parts.len();
    let with_values: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(at, part)| match handed.get(at).filter(|_| agree) {
            Some(value) if value == part => part.clone(),
            Some(value) => format!("{part}: {value}"),
            None => format!("{part}: ..."),
        })
        .collect();
    let written = format!("{name} {{ {} }}", with_values.join(", "));
    let step = kept(format!("Write `{written}`, with a value for every part."));
    let help = Help {
        try_this: kept_steps(vec![step]),
        ..words::STRUCT_IN_BRACES
    };
    let change = over_the_call(slip, name, written).filter(|_| agree);
    say(help, own_if(change, "Each value with the name of its part."))
}

// ----------------------------------------------------------------------- made, but not for this line

/// `count += 1` in a method, where `count` is a part of the thing: `self.count`.
fn its_own_part(slip: &Slip) -> Option<Found> {
    let changes = slip.fix.map_or(&[][..], |fix| fix.changes.as_slice());
    let goes_through_self = !changes.is_empty() && changes.iter().all(|change| change.put.starts_with("self."));
    if !goes_through_self {
        return None;
    }
    let every = parts_without_self(slip).unwrap_or_default();
    let holds_the_same = changes.iter().all(|change| every.contains(change));
    let mend = if holds_the_same && every.len() > changes.len() {
        own(
            every,
            "Each of them is a part of the thing itself, so each goes through `self`.",
        )
    } else {
        Mend::Keep
    };
    say(words::SELF_NEEDED, mend)
}

/// Every part of a `struct` that stands in this method without its `self.`. The compiler marks
/// one of them at a time, and `self.x + y` alone would only move the error on.
fn parts_without_self(slip: &Slip) -> Option<Vec<Change>> {
    let sheet = &slip.sheet;
    let first = sheet.function_of(slip.line)?;
    let head = (1..first)
        .rev()
        .map(|line| names_in(sheet.bare(line)))
        .find(|names| names.first().is_some_and(|word| word == "impl"))?;
    let of = head.iter().skip_while(|word| *word != "for").nth(1).or(head.get(1))?;
    let is_made_here = |part: &String| {
        let made = sheet.every_made(part);
        made.iter().any(|made| sheet.function_of(made.line) == Some(first))
    };
    let mut changes = Vec::new();
    for part in sheet.inside_of("struct", of)?.iter().filter(|part| !is_made_here(part)) {
        for line in first..=sheet.last_of(first) {
            let bare = sheet.bare(line);
            for column in places_of(bare, part) {
                let before = cut(bare, 1, column);
                let behind = cut(bare, column + part.chars().count(), usize::MAX);
                let is_asked_of_a_thing = before.ends_with('.') && !before.ends_with("..");
                // `Rect { width, height }`: the short way to write `width: width`.
                let is_short = before.trim_end().ends_with(['{', ','])
                    && behind.trim_start().starts_with(['}', ','])
                    && structs::is_in_a_struct(&before);
                if is_short {
                    changes.push(sheet.change(line, column, column, format!("{part}: self.")));
                } else if !is_asked_of_a_thing && !behind.trim_start().starts_with([':', '(', '!']) {
                    changes.push(sheet.change(line, column, column, "self."));
                }
            }
        }
    }
    Some(changes)
}

/// `} else if Some(pause) = line.number() {`: the name in the brackets is a new one, and further down
/// there may be another of it.
fn a_let_left_out(slip: &Slip) -> Option<Found> {
    let before = slip.before();
    let taken_out = ["Some(", "Ok("].iter().find_map(|case| before.strip_suffix(case))?;
    let is_a_question = ["if", "while"].iter().any(|word| taken_out.trim_end().ends_with(word));
    let is_set = slip
        .behind()
        .trim_start()
        .strip_prefix(')')?
        .trim_start()
        .starts_with("= ");
    if !is_a_question || !is_set {
        return None;
    }
    let at = taken_out.chars().count() + 1;
    let mend = own(
        vec![slip.sheet.change(slip.line, at, at, "let ")],
        "With `let` it takes the value out.",
    );
    say_with_line(slip, words::LET_IN_IF, mend)
}

/// The sketch makes this name with `let`, but where this line cannot see it.
fn made_elsewhere(slip: &Slip, name: &str, asked: Option<&Asked>) -> Option<Found> {
    if !slip.begins("cannot find value") {
        return None;
    }
    let sheet = &slip.sheet;
    let every: Vec<Made> = sheet
        .every_made(name)
        .into_iter()
        .filter(|made| made.word != "fn")
        .collect();
    if let Some(same) = every
        .iter()
        .find(|made| made.line == slip.line && slip.column >= made.behind)
    {
        return asked_of_the_board(slip, name, asked).or_else(|| of_its_own_value(slip, name, same));
    }
    if let Some(found) = asked_of_the_board(slip, name, asked) {
        return Some(found);
    }
    let here = sheet.function_of(slip.line);
    let is_of_this_function = |made: &&Made| made.word == "let" && sheet.function_of(made.line) == here;
    let of_this_function: Vec<&Made> = every.iter().filter(is_of_this_function).collect();
    if slip.advises("available in a different scope") || of_this_function.iter().any(|made| made.line < slip.line) {
        return say(words::OTHER_SCOPE, Mend::Drop);
    }
    if let Some(below) = of_this_function.first() {
        return made_below(slip, below);
    }
    in_another_function(slip, name, every.first()?, asked)
}

/// `let mut buzzer = Buzzer::new(buzzer.pin(5));`: a pin is asked of the board.
fn asked_of_the_board(slip: &Slip, name: &str, asked: Option<&Asked>) -> Option<Found> {
    let word = asked?.word.as_str();
    let is_the_boards = calls::does("Board", word).is_some() && things::owners_of(word).is_empty();
    let board = slip.board().filter(|board| is_the_boards && board != name)?;
    let help = Help {
        title: titled(
            format!("`{word}` is asked of `{board}`, not of `{name}`"),
            words::WORD_OF_ANOTHER.title,
        ),
        lesson: Some("the-board"),
        ..words::WORD_OF_ANOTHER
    };
    let mend = own(vec![slip.at_mark(board)], "It is the board that has the pins.");
    say_with_line(slip, help, mend)
}

/// `let count = count + 1;` inside the loop: the value from before is missing.
fn of_its_own_value(slip: &Slip, name: &str, made: &Made) -> Option<Found> {
    let sheet = &slip.sheet;
    let bare = slip.bare();
    let before_the_name = cut(&bare, 1, made.behind);
    let from = before_the_name
        .rfind("let ")
        .map(|at| before_the_name[..at].chars().count() + 1);
    let (kind, to) = match &made.kind {
        Some((kind, column)) => (format!(": {kind}"), column + kind.chars().count()),
        None => (String::new(), made.behind),
    };
    let first = first_value(&cut(&bare, to, usize::MAX));
    let mend = || {
        let first = first?;
        let above = sheet.above_the_loop(slip.line, &[format!("let mut {name}{kind} = {first};")])?;
        Some(vec![above, sheet.change(slip.line, from?, to, name)])
    };
    say(
        words::LET_BEFORE_COUNTING,
        mend().map_or(Mend::Drop, |changes| {
            own(changes, "Made once, and counted on in each round.")
        }),
    )
}

/// What a counter begins with: 0, and `0.0` when fractions are added to it. Nothing when no
/// number stands there to tell.
fn first_value(right: &str) -> Option<&'static str> {
    let is_of_a_number = |letter: char| letter.is_alphanumeric() || matches!(letter, '_' | '.');
    let tokens = right.split(|letter: char| !is_of_a_number(letter));
    let numbers: Vec<&str> = tokens
        .filter(|token| token.starts_with(|letter: char| letter.is_ascii_digit()))
        .collect();
    let has_a_fraction = numbers
        .iter()
        .any(|number| number.contains('.') && !number.contains(".."));
    (!numbers.is_empty()).then_some(if has_a_fraction { "0.0" } else { "0" })
}

/// The `let` stands below the line that needs it.
pub(super) fn made_below(slip: &Slip, made: &Made) -> Option<Found> {
    let sheet = &slip.sheet;
    let value = made.value.as_str();
    let is_plain = value.parse::<f64>().is_ok()
        || matches!(value, "true" | "false" | "Board::start()")
        || value.len() > 1 && value.starts_with('"') && sketch::bare(value).chars().all(|letter| letter == '"');
    let line = sheet.line(made.line).trim();
    let is_the_whole_line = sheet.bare(made.line).trim_start().starts_with("let ") && line.ends_with(';');
    // Right below it, the two lines change places. What the upper one makes, the lower must not need.
    let is_next = (slip.line + 1..made.line).all(|line| sheet.bare(line).trim().is_empty())
        && sheet.function_of(made.line) == sheet.function_of(slip.line);
    let upper = sheet.bare(slip.line).trim();
    let own_names = upper.split_once("let ").and_then(|(_, code)| code.split_once(" = "));
    let needs_it =
        own_names.is_some_and(|(names, _)| names_in(names).iter().any(|name| !places_of(value, name).is_empty()));
    let mend = || {
        if is_next && is_the_whole_line && !needs_it && upper.ends_with([';', '{']) {
            let line = sheet.line(made.line);
            return Some(vec![sheet.before_line(slip.line, line), sheet.line_out(made.line)]);
        }
        if !is_plain || !is_the_whole_line {
            return None;
        }
        let above = sheet.above_the_loop(slip.line, &[line.to_string()]).unwrap_or_else(|| {
            let set_in = set_in_of(sheet.line(slip.line));
            sheet.before_line(slip.line, &format!("{set_in}{line}"))
        });
        Some(vec![above, sheet.line_out(made.line)])
    };
    say(
        words::MADE_BELOW,
        mend().map_or(Mend::Drop, |changes| own(changes, "The same line, further up.")),
    )
}

/// Another function made it: it has to be handed over, or is there already under the name this
/// function gave it.
fn in_another_function(slip: &Slip, name: &str, made: &Made, asked: Option<&Asked>) -> Option<Found> {
    let sheet = &slip.sheet;
    let kind = things::kind_of(&made.value);
    if let Some(kind) = kind {
        let there: Vec<things::Thing> = sheet
            .things_of(kind, slip.line)
            .into_iter()
            .map(|(thing, _)| (thing, kind))
            .collect();
        match there.as_slice() {
            [] => {}
            [(thing, _)] => {
                if !things::SEVERAL.contains(&kind) || is_handed_in(slip, name) {
                    return things::called_here(slip, thing, kind, asked);
                }
            }
            several => return things::one_of(several),
        }
    }
    let written = made.kind.as_ref().map(|(kind, _)| kind.as_str());
    let is_simple =
        |kind: &&str| matches!(*kind, "bool" | "char" | "&str") || simple_type(kind).is_some_and(|same| same == *kind);
    let simple = written.or(literal_type(&made.value)).filter(is_simple);
    let is_in_main = sheet
        .main()
        .is_some_and(|(first, last)| first < slip.line && slip.line <= last);
    let help = if is_in_main {
        given_back(slip, name, made.line, kind.or(simple))
    } else {
        match (kind, simple) {
            (Some("I2c"), _) => things::handed_over(slip, name, "&I2c", &format!("&{name}")),
            (Some(kind), _) => things::handed_over(slip, name, &format!("&mut {kind}"), &format!("&mut {name}")),
            (None, Some(kind)) => things::handed_over(slip, name, kind, name),
            (None, None) => words::OTHER_FUNCTION,
        }
    };
    say(help, Mend::Drop)
}

/// The type of a value that is written out. A whole number is an `i32` when nothing else is
/// said, and would then not fit where another size is wanted, so it has none here.
fn literal_type(value: &str) -> Option<&'static str> {
    match value {
        "true" | "false" => Some("bool"),
        _ if value.starts_with('"') => Some("&str"),
        _ => None,
    }
}

/// Whether this function is called with that name in its brackets: `turn(&mut servo)`.
fn is_handed_in(slip: &Slip, name: &str) -> bool {
    let sheet = &slip.sheet;
    let Some(first) = sheet.function_of(slip.line) else {
        return false;
    };
    let Some(function) = function_on(slip, first) else {
        return false;
    };
    (1..=sheet.count()).filter(|line| *line != first).any(|line| {
        places_of(sheet.bare(line), &function).into_iter().any(|column| {
            let behind = cut(sheet.bare(line), column + function.chars().count(), usize::MAX);
            bracketed(&behind).is_some_and(|(inside, _)| !places_of(&inside, name).is_empty())
        })
    })
}

/// The name of the function that begins on a line.
pub(super) fn function_on(slip: &Slip, line: usize) -> Option<String> {
    let (_, behind) = slip.sheet.bare(line).split_once("fn ")?;
    names_in(behind).into_iter().next()
}

/// `main` wants what another function has worked out: that one has to give it back.
fn given_back(slip: &Slip, name: &str, made: usize, kind: Option<&str>) -> Help {
    let sheet = &slip.sheet;
    let first = sheet.function_of(made);
    let Some((first, maker)) = first.and_then(|first| Some((first, function_on(slip, first)?))) else {
        return words::OTHER_FUNCTION;
    };
    let takes_nothing = sheet.bare(first).contains(&format!("{maker}()"));
    let takes = if takes_nothing { "" } else { "..." };
    let step = match kind {
        Some(kind) => format!(
            "Let `{maker}` give it back: `fn {maker}({takes}) -> {kind} {{ ... }}`, and take it with `let {name} = {maker}({takes});`."
        ),
        None => format!("Let `{maker}` give it back, and take it where it is called: `let {name} = {maker}({takes});`."),
    };
    Help {
        try_this: kept_steps(vec![kept(step)]),
        ..words::OTHER_FUNCTION
    }
}

/// The value that a statement gives to a name: `true` in `is_on = true;`. Nothing when the line
/// does something else, or makes the new value of the old one.
fn value_given(sheet: &Sheet, line: usize, name: &str) -> Option<String> {
    let bare = sheet.bare(line);
    let rest = bare.trim_start().strip_prefix(name)?.trim_start();
    let right = rest.strip_prefix('=').filter(|right| !right.starts_with(['=', '>']))?;
    let column = bare.chars().count() - right.chars().count() + 1;
    let value = cut(sheet.line(line), column, usize::MAX);
    let value = value.split("//").next()?.trim().strip_suffix(';')?.trim().to_string();
    places_of(&value, name).is_empty().then_some(value)
}

/// Whether the thing under a name is told to change on a line: `count += 1;`, `list[0] = 5;`.
fn is_changed_on(sheet: &Sheet, line: usize, name: &str) -> bool {
    let bare = sheet.bare(line).trim_start();
    let Some(mut rest) = bare.strip_prefix(name).map(str::trim_start) else {
        return false;
    };
    if rest.starts_with('[') {
        let long: usize = bracketed_bare(rest).map_or(0, |(_, long)| rest.chars().take(long).map(char::len_utf8).sum());
        rest = rest[long..].trim_start();
    }
    let counts = ["+=", "-=", "*=", "/=", "%=", "|=", "&=", "^="]
        .iter()
        .any(|sign| rest.starts_with(sign));
    counts || rest.starts_with('=') && !rest.starts_with("==") && !rest.starts_with("=>")
}

/// Whether what is made on a line changes later: it is counted on, taken to be changed, or it is a
/// part that is told what to do.
fn changes_later(sheet: &Sheet, line: usize, name: &str, value: &str) -> bool {
    let kind = things::kind_of(value).filter(|_| !value.contains(".input"));
    let is_told_what_to_do = matches!(kind, Some("Pin" | "Analog")) || kind.is_some_and(is_made_to_change);
    let is_lent = ["", "("]
        .iter()
        .any(|before| sheet.has(&format!("{before}&mut {name}")));
    is_told_what_to_do
        || is_lent
        || sheet.has(&format!("{name}.as_mut()"))
        || (line + 1..=sheet.count()).any(|other| is_changed_on(sheet, other, name))
}

/// `let mut count = 0;` for `let count = 0;`, when the sketch counts on further down. For a line that
/// comes from another language, where no word says so.
pub(super) fn with_its_mut(sheet: &Sheet, line: usize, anew: String) -> String {
    let made = anew
        .trim_start()
        .strip_prefix("let ")
        .and_then(|code| code.split_once(" = "));
    let Some((name, value)) = made.map(|(name, value)| (name.split(':').next().unwrap_or(name).trim(), value)) else {
        return anew;
    };
    if anew.contains('\n') || !is_a_name(name) || !changes_later(sheet, line, name, value) {
        return anew;
    }
    anew.replacen("let ", "let mut ", 1)
}

/// `key = keys.wait_for_key();` where `key` is only used further down: the `let` is missing. A name
/// that looks like it has nothing to do with it.
fn without_its_let(slip: &Slip, name: &str) -> Option<Found> {
    let sheet = &slip.sheet;
    if !slip.begins("cannot find value") || !sheet.every_made(name).is_empty() {
        return None;
    }
    let value = value_given(sheet, slip.line, name)?;
    let others: Vec<usize> = sheet.places_of(name).into_iter().map(|(line, _)| line).collect();
    let others: Vec<usize> = others.into_iter().filter(|line| *line != slip.line).collect();
    let is_seen_by_all = others.iter().all(|line| sheet.reaches(slip.line, *line));
    if others.is_empty() || !is_seen_by_all {
        return None;
    }
    let changes = changes_later(sheet, slip.line, name, &value);
    let word = if changes { "let mut " } else { "let " };
    let mend = own(vec![slip.before_mark(word)], "Here the name begins.");
    say_with_line(slip, words::LET, mend)
}

/// `if moving != was_moving {` and further down `was_moving = moving;`: the name was never made. It
/// has to be there before the first round.
fn given_a_value_below(slip: &Slip, name: &str) -> Option<Found> {
    let sheet = &slip.sheet;
    if !slip.begins("cannot find value") || !sheet.every_made(name).is_empty() {
        return None;
    }
    // Where it stands on one line alone, it may as well be a slip in spelling.
    if sheet.places_of(name).iter().all(|(line, _)| *line == slip.line) {
        return None;
    }
    let function = sheet.function_of(slip.line);
    let mut lines = (1..=sheet.count()).filter(|line| sheet.function_of(*line) == function);
    let given = |line: usize| value_given(sheet, line, name);
    let counted = |line: usize| {
        let bare = sheet.bare(line).trim_start();
        let right = bare
            .strip_prefix(name)?
            .trim_start()
            .strip_prefix(['+', '-'])?
            .strip_prefix('=')?;
        first_value(right)
    };
    let first = match lines.clone().find_map(given) {
        Some(value) => before_the_first_round(sheet, &value, slip.line),
        // `seconds += 1;` further down.
        None => Some(lines.find_map(counted)?),
    };
    let line = first.map(|first| format!("let mut {name} = {first};"));
    let step = line.as_ref().map(|line| {
        kept(format!(
            "Write `{line}` above the `loop`. The word `mut` says that it will change."
        ))
    });
    let help = Help {
        try_this: step.map_or(words::GIVEN_BUT_NOT_MADE.try_this, |step| kept_steps(vec![step])),
        ..words::GIVEN_BUT_NOT_MADE
    };
    let above = line.and_then(|line| sheet.above_the_loop(slip.line, &[line]));
    say(
        help,
        own_if(above, "It is there before the first round, and keeps its value."),
    )
}

/// What a name holds before it gets such a value: `false` where it is given an answer, and 0 where
/// it is given a number.
fn before_the_first_round(sheet: &Sheet, value: &str, line: usize) -> Option<&'static str> {
    const ASKS: [&str; 6] = [" == ", " != ", " < ", " > ", " && ", " || "];
    const COUNTS: [&str; 6] = [
        "milsec()",
        "microsec()",
        ".kilo()",
        ".milVolts()",
        "random(",
        ".number()",
    ];
    let made = sheet.made(value, line).map(|made| made.value);
    let value = made.as_deref().unwrap_or(value).trim();
    let last = value.rsplit('.').next().unwrap_or("");
    let is_an_answer = matches!(value, "true" | "false")
        || value.starts_with('!')
        || ASKS.iter().any(|sign| value.contains(sign))
        || (last.starts_with("is_") || last.starts_with("was_")) && last.ends_with(')');
    if is_an_answer {
        return Some("false");
    }
    let is_a_number = value.parse::<i64>().is_ok() || COUNTS.iter().any(|word| value.contains(word));
    let is_a_fraction = value.contains('.') && value.parse::<f64>().is_ok();
    match (is_a_number, is_a_fraction) {
        (true, _) => Some("0"),
        (_, true) => Some("0.0"),
        _ => None,
    }
}

/// `count += 1;` where no `count` was made, and `count = 5;` without its `let`.
fn counting(slip: &Slip, name: &str) -> Option<Found> {
    if !slip.begins("cannot find value") {
        return None;
    }
    let bare = slip.bare();
    let begins_with_it = places_of(&bare, name).first() == Some(&(set_in_of(&bare).chars().count() + 1));
    let behind = cut(&bare, slip.column + name.chars().count(), usize::MAX);
    let behind = behind.trim_start();
    // It stands nowhere else, and the sketch has a name that is nearly the same.
    let stands_alone = slip.sheet.places_of(name).len() == 1;
    if stands_alone && proposed_name(slip).is_some_and(|proposed| slip.sheet.known.makes(proposed)) {
        return None;
    }
    let counts = |sign: &str| behind.starts_with(sign);
    let goes_on_from_itself = behind
        .strip_prefix('=')
        .is_some_and(|right| !right.starts_with('=') && !places_of(right, name).is_empty());
    let is_counted = ["+=", "-=", "*=", "/="].into_iter().any(counts) || goes_on_from_itself;
    if begins_with_it && is_counted && slip.sheet.every_made(name).is_empty() {
        // Times nothing is nothing for ever.
        let first = first_value(behind).map(|first| match first {
            "0" if counts("*=") || counts("/=") => "1",
            "0.0" if counts("*=") || counts("/=") => "1.0",
            _ => first,
        });
        let above = first.and_then(|first| {
            slip.sheet
                .above_the_loop(slip.line, &[format!("let mut {name} = {first};")])
        });
        return say(
            words::LET_BEFORE_COUNTING,
            own_if(above, "Made once, and counted on in each round."),
        );
    }
    let proposes_let = proposes(slip, "let ");
    proposes_let.then(|| say(words::LET, Mend::Keep)).flatten()
}

// -------------------------------------------------------------------------- spelled another way

/// `let state = On;` where the enum has to be named: `State::On`.
fn a_case_alone(slip: &Slip, name: &str) -> Option<Found> {
    const NOT_FOUND: [&str; 5] = [
        "cannot find value",
        "cannot find function",
        "cannot find tuple struct",
        "cannot find unit struct",
        "cannot find struct",
    ];
    let begins_big = name.starts_with(|letter: char| letter.is_uppercase());
    if !begins_big || slip.marked() != name || !NOT_FOUND.iter().any(|part| slip.begins(part)) {
        return None;
    }
    let sheet = &slip.sheet;
    let having = |same: &dyn Fn(&str) -> bool| -> Vec<(String, String)> {
        let its_case = |own: String| {
            let case = sheet.inside_of("enum", &own)?.into_iter().find(|case| same(case))?;
            Some((own, case))
        };
        sheet.types("enum").into_iter().filter_map(its_case).collect()
    };
    let mut cases = having(&|case| case == name);
    if cases.is_empty() {
        cases = having(&|case| is_the_same_but_for_capitals(case, name));
    }
    match cases.as_slice() {
        [] => None,
        [(own_type, case)] => {
            let whole = format!("{own_type}::{case}");
            let help = Help {
                title: titled(
                    format!("A case is named with its enum: `{whole}`"),
                    words::CASE_OF_ENUM.title,
                ),
                try_this: kept_steps(vec![kept(format!("Write `{whole}`."))]),
                ..words::CASE_OF_ENUM
            };
            let mut changes = vec![slip.at_mark(whole)];
            // `if state = On {`: one sign asks for nothing, it sets.
            let before = slip.before();
            let asks = ["if ", "while ", "else if ", "} else if "];
            let is_asked = asks.iter().any(|word| before.trim_start().starts_with(word));
            if is_asked && before.ends_with(" = ") && !before.contains("let ") {
                changes.push(sheet.change(slip.line, slip.column - 2, slip.column - 1, "=="));
            }
            say(help, own(changes, "The case with the name of its enum."))
        }
        several => {
            let types: Vec<String> = several.iter().map(|(own_type, _)| own_type.clone()).collect();
            let step = format!(
                "This sketch has it in {}: write the one you mean.",
                things::in_a_row(&types)
            );
            let help = Help {
                try_this: kept_steps(vec![kept(step)]),
                ..words::CASE_OF_ENUM
            };
            say(help, Mend::Drop)
        }
    }
}

/// `conut` where the sketch has a `count`.
fn nearly_one_of_the_sketch(slip: &Slip, name: &str) -> Option<Found> {
    let proposed = proposed_name(slip).filter(|proposed| slip.sheet.known.makes(proposed))?;
    let small = name.to_lowercase();
    // What stands for the light and the button on the board is looked at more closely.
    if things::LIGHTS.contains(&small.as_str()) || things::BUTTONS.contains(&small.as_str()) {
        return None;
    }
    let shorter = name.chars().count().min(proposed.chars().count());
    let most = match shorter {
        0..=2 => 0,
        3 | 4 => 1,
        _ => 2,
    };
    let is_near = is_the_same_but_for_capitals(name, proposed) || suggest::slips(name, proposed) <= most;
    if !is_near || is_a_number_asked(slip, proposed) {
        return None;
    }
    let lines_with = |name: &str| {
        let mut lines: Vec<usize> = slip.sheet.places_of(name).into_iter().map(|(line, _)| line).collect();
        lines.dedup();
        lines.len()
    };
    // `key` on two lines beside a `keys`: perhaps two names, and a line is missing. Nobody can tell.
    if !is_the_same_but_for_capitals(name, proposed) && lines_with(name) > 1 {
        let steps = vec![
            kept(format!("If you mean `{proposed}`, write that name.")),
            kept(format!(
                "If `{name}` is another one, the line that makes it is missing: `let {name} = ...;`."
            )),
        ];
        let help = Help {
            try_this: kept_steps(steps),
            ..words::SPELLED
        };
        return say(help, Mend::Drop);
    }
    say(words::SPELLED, Mend::Keep)
}

/// `servo::turn_to(90, 500)` where a `servo` was made: a thing is asked with a dot.
fn a_thing_with_colons(slip: &Slip, name: &str) -> Option<Found> {
    if slip.code != "E0433" || slip.marked() != name {
        return None;
    }
    let sheet = &slip.sheet;
    if !sheet.holds(name, slip.line) {
        return None;
    }
    let bare: Vec<char> = slip.bare().chars().collect();
    let mut at = slip.end_column - 1;
    let mut words_behind = Vec::new();
    let mut changes = Vec::new();
    while bare.get(at) == Some(&':') && bare.get(at + 1) == Some(&':') {
        changes.push(sheet.change(slip.line, at + 1, at + 3, "."));
        at += 2;
        let from = at;
        while bare
            .get(at)
            .is_some_and(|letter| letter.is_alphanumeric() || *letter == '_')
        {
            at += 1;
        }
        words_behind.push(bare[from..at].iter().collect::<String>());
    }
    let makes_one = words_behind
        .iter()
        .any(|word| matches!(word.as_str(), "new" | "start" | "at" | ""));
    if changes.is_empty() || makes_one {
        return None;
    }
    say(
        words::DOT_NOT_COLONS,
        own(changes, "A thing that is there is asked with a dot."),
    )
}

/// `true` for `True`, `Board` for `board`.
fn in_other_letters(slip: &Slip, name: &str) -> Option<Found> {
    let proposed = proposed_name(slip).filter(|proposed| is_the_same_but_for_capitals(proposed, name))?;
    (!is_a_number_asked(slip, proposed))
        .then(|| say(words::SPELLED, Mend::Keep))
        .flatten()
}

/// The compiler knows a name that looks like this one.
fn spelled(slip: &Slip, name: &str) -> Option<Found> {
    if !proposes_a_similar_one(slip) {
        return None;
    }
    if let Some(proposed) = proposed_name(slip) {
        // Two letters are soon alike, and `Ok` and `Some` are near to many a short word.
        let is_soon_alike = name.chars().count() < 3 || matches!(proposed, "Ok" | "Err" | "Some" | "None");
        if is_a_number_asked(slip, proposed) || is_soon_alike && !is_the_same_but_for_capitals(proposed, name) {
            return None;
        }
    }
    say(words::SPELLED, Mend::Keep)
}

// ----------------------------------------------------------------------- called otherwise here

fn is_about_a_type(slip: &Slip) -> bool {
    ["cannot find type", "cannot find struct", "undeclared type"]
        .iter()
        .any(|part| slip.has(part))
}

/// A type of the big standard library, or of another language.
fn a_type_from_elsewhere(slip: &Slip, name: &str) -> Option<Found> {
    if !is_about_a_type(slip) || slip.sheet.known.makes(name) {
        return None;
    }
    let brings_the_small_one = |fix: &Fix| fix.changes.iter().any(|change| change.put.contains("use heapless::"));
    if slip.fix.is_some_and(brings_the_small_one) {
        return say(words::NOT_BROUGHT_IN, Mend::Keep);
    }
    match name {
        "HashMap" | "BTreeMap" => return say(words::NO_MAP, Mend::Drop),
        "String" => {
            return say(
                big_library::heap()?,
                own_if(a_text_that_stays(slip), "A text that never changes is a `&str`."),
            )
        }
        "Vec" | "Box" | "Rc" | "Arc" | "VecDeque" | "HashSet" | "BTreeSet" | "BinaryHeap" => {
            return say(big_library::heap()?, Mend::Drop);
        }
        _ => {}
    }
    let here = match simple_type(name).filter(|here| *here != name)? {
        "&str" => lent_text(slip),
        here => here,
    };
    let help = Help {
        title: titled(format!("`{name}` is called `{here}` here"), elsewhere::C_TYPE.title),
        ..elsewhere::C_TYPE
    };
    say(
        help,
        own(vec![slip.at_mark(here)], "The same kind of value, by its name in Rust."),
    )
}

/// The type of a text at this place. What a struct holds and what a function gives back has to
/// say that the text is there for as long as the program runs.
fn lent_text(slip: &Slip) -> &'static str {
    let bare = slip.bare();
    let is_held = ["let ", "const ", "static ", "fn "]
        .iter()
        .all(|word| !bare.contains(word))
        && slip.sheet.function_of(slip.line).is_none();
    let is_given_back = cut(&bare, 1, slip.column).trim_end().ends_with("->");
    if is_held || is_given_back {
        "&'static str"
    } else {
        "&str"
    }
}

/// A line with a `String` whose letters never change, written with a `&str`.
fn a_text_that_stays(slip: &Slip) -> Option<Change> {
    const FROM: &str = "String::from(";
    const AS_ONE: [&str; 3] = [".to_string()", ".to_owned()", ".into()"];
    let bare: Vec<char> = slip.bare().chars().collect();
    let letters: Vec<char> = slip.source.chars().collect();
    let stands = |at: usize, part: &str| bare[at..].iter().copied().take(part.len()).eq(part.chars());
    let mut line = String::new();
    let mut at = 0;
    let mut closes = None;
    while at < bare.len() {
        let is_whole = at == 0 || !(bare[at - 1].is_alphanumeric() || matches!(bare[at - 1], '_' | ':'));
        let behind_a_text = at > 0 && bare[at - 1] == '"';
        if is_whole && stands(at, FROM) && bare.get(at + FROM.len()) == Some(&'"') {
            // The text, and the bracket that closes behind it.
            let end = (at + FROM.len()..bare.len()).find(|place| bare[*place] != '"')?;
            if bare[end] != ')' {
                return None;
            }
            closes = Some(end);
            at += FROM.len();
        } else if closes == Some(at) {
            at += 1;
        } else if let Some(call) = AS_ONE.iter().find(|call| behind_a_text && stands(at, call)) {
            at += call.len();
        } else if is_whole && stands(at, "String") && !stands(at, "String::") {
            let before = line.trim_end();
            if let Some(before) = before.strip_suffix('&') {
                line = before.to_string();
            } else if !before.ends_with(':') {
                return None;
            }
            line.push_str(lent_text(slip));
            at += "String".len();
        } else {
            line.push(letters[at]);
            at += 1;
        }
    }
    let after = sketch::bare(&line);
    if !places_of(&after, "String").is_empty() {
        return None;
    }
    if let Some((before, value)) = after.split_once(" = ") {
        let value = value.trim().trim_end_matches(';').trim_end();
        let name = names_in(before.split(':').next()?).pop()?;
        let sketch = slip.sheet.known.text();
        let is_changed = [".push", " +=", ".insert", ".clear", "+="]
            .iter()
            .any(|part| sketch.contains(&format!("{name}{part}")));
        if value.is_empty() || value.chars().any(|letter| letter != '"') || is_changed {
            return None;
        }
    }
    (line != slip.source).then(|| slip.sheet.line_anew(slip.line, &line))
}

/// `Output::new(...)` in a sketch for the Liyab libraries: a word of the chip's own crate.
fn of_the_chip(slip: &Slip, name: &str) -> Option<Found> {
    const WORDS: [&str; 23] = [
        "Adc",
        "AnyPin",
        "DriveMode",
        "Executor",
        "Flex",
        "Gpio",
        "Input",
        "InputConfig",
        "InputPin",
        "Io",
        "Level",
        "Output",
        "OutputConfig",
        "OutputPin",
        "Peripherals",
        "Pull",
        "Rmt",
        "Rng",
        "Rtc",
        "Spawner",
        "Spi",
        "Timer",
        "TimerGroup",
    ];
    let is_of_the_kit = project::uses_kit(slip.sheet.known.text());
    if !is_of_the_kit || slip.is_written_with_the_chips_crate() || slip.sheet.known.makes(name) {
        return None;
    }
    if name == "Delay" {
        return say(elsewhere::DELAY, Mend::Drop);
    }
    // The libraries do the same with a word of their own: a `Serial`, and a `Pwm`.
    if matches!(name, "Uart" | "Ledc") {
        return None;
    }
    let brings_the_chips =
        |change: &Change| change.put.contains("use esp_hal::") || change.put.contains("use embassy_");
    let is_proposed = slip.fix.is_some_and(|fix| fix.changes.iter().any(brings_the_chips));
    (is_proposed || WORDS.contains(&name))
        .then(|| say(words::CHIP_WORD, Mend::Drop))
        .flatten()
}

/// `Led` for a `Light`, `Potentiometer` for an `Analog`: a part under a name of its own.
fn called_otherwise_here(slip: &Slip, name: &str) -> Option<Found> {
    let begins_big = name.starts_with(|letter: char| letter.is_uppercase());
    let is_of_the_kit = project::uses_kit(slip.sheet.known.text());
    if !begins_big || !is_of_the_kit || !is_about_a_type(slip) || slip.sheet.known.makes(name) {
        return None;
    }
    let small = name.to_lowercase();
    let is_a_part = |library: &&KitLibrary| !matches!(library.word, "Board" | "println!" | "Line");
    let fitting: Vec<&KitLibrary> = KIT_LIBRARIES
        .iter()
        .filter(is_a_part)
        // One `Led` is a Light. A Strip is searched for as "led strip", and has many of them.
        .filter(|library| library.known_as(&small) && !(library.word == "Strip" && small == "led"))
        .collect();
    let library = match fitting.as_slice() {
        [] => return None,
        [one] => one,
        several => {
            let names: Vec<String> = several.iter().map(|library| library.word.to_string()).collect();
            let step = format!(
                "It could be {}: their cards in the Libraries list say which.",
                things::in_a_row(&names)
            );
            let help = Help {
                try_this: kept_steps(vec![kept(step)]),
                ..words::OTHER_NAME_HERE
            };
            return say(help, Mend::Drop);
        }
    };
    let here = library.word;
    let behind = slip.behind();
    let is_made = behind.starts_with("::");
    if is_made && matches!(here, "Pin" | "Analog" | "Pwm" | "Serial" | "I2c") {
        let line = as_in_this_sketch(slip, library.sample.lines().next().unwrap_or(""));
        let help = Help {
            title: titled(
                format!("The board makes this one: it is a `{here}`"),
                words::OTHER_NAME_HERE.title,
            ),
            try_this: kept_steps(vec![kept(format!("Write `{line}`."))]),
            lesson: Some(things::lesson_of(here)),
            ..words::OTHER_NAME_HERE
        };
        let maker = behind[2..].chars().take_while(|letter| letter.is_alphanumeric() || *letter == '_').count();
        let made = brackets_at(slip, slip.end_column + 2 + maker).and_then(|(inside, end)| {
            let handed: Vec<String> = arguments(&inside).into_iter().filter(|value| !value.is_empty()).collect();
            let made = making(slip, here, &handed)?;
            Some(slip.sheet.change(slip.line, slip.column, end, made))
        });
        return say(help, own_if(made, "The same, made by the board."));
    }
    let help = Help {
        title: titled(
            format!("`{name}` is called `{here}` here"),
            words::OTHER_NAME_HERE.title,
        ),
        try_this: kept_steps(vec![
            kept(format!("Write `{here}` here.")),
            words::OTHER_NAME_HERE.try_this[0],
        ]),
        ..words::OTHER_NAME_HERE
    };
    say(
        help,
        own(vec![by_its_name_here(slip, here, is_made)], "The name on its card."),
    )
}

/// The name a part has here, and with it the word that makes one: `Light::at(board.pin(5))` for
/// `Led::new(5)`.
fn by_its_name_here(slip: &Slip, here: &str, is_made: bool) -> Change {
    let whole = || {
        let behind = slip.behind();
        let word = names_in(behind.strip_prefix("::")?).into_iter().next()?;
        let to = slip.end_column + 2 + word.chars().count();
        let makers = makers_of(here);
        let [maker] = makers.as_slice() else {
            return None;
        };
        let (inside, behind) = brackets_at(slip, to)?;
        let anew = match making(slip, here, &arguments(&inside)) {
            Some(made) => slip.sheet.change(slip.line, slip.column, behind, made),
            None => slip
                .sheet
                .change(slip.line, slip.column, to, format!("{here}::{}", maker.name)),
        };
        Some(anew)
    };
    whole().filter(|_| is_made).unwrap_or_else(|| slip.at_mark(here))
}

// ------------------------------------------------------------------------------- the rest

/// `self` in a function that does not take it.
fn itself(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let changes_the_thing = || {
        let first = sheet.function_of(slip.line)?;
        let does = |line: usize| {
            let bare = sheet.bare(line).trim();
            bare.starts_with("self.") && bare.ends_with(';')
        };
        Some((first + 1..=sheet.last_of(first)).any(does))
    };
    let Some(fix) = slip.fix.filter(|_| changes_the_thing() == Some(true)) else {
        return say(words::SELF_NEEDED, Mend::Keep);
    };
    let anew = |change: &Change| Change {
        put: change.put.replace("&self", "&mut self"),
        ..change.clone()
    };
    let changes = fix.changes.iter().map(anew).collect();
    say(
        words::SELF_NEEDED,
        own(
            changes,
            "The function takes the thing it belongs to, and may change it.",
        ),
    )
}

/// Nothing is known of the name.
fn nowhere(slip: &Slip, name: &str) -> Option<Found> {
    if slip.begins("cannot find function") {
        if slip.has("in this scope") {
            return beginning::nowhere_to_exit(slip).or_else(|| say(words::NO_FUNCTION, Mend::Drop));
        }
        return say(explain::of_code("E0433", slip.message)?, Mend::Keep);
    }
    if !slip.begins("cannot find value") {
        return None;
    }
    let is_taken = slip.sheet.every_made(name).iter().any(|made| made.word == "fn");
    if is_taken {
        return say(words::OTHER_FUNCTION, Mend::Drop);
    }
    // `if far < NEAR {`: a number with a fixed name, and the line that says which.
    let is_fixed = name.chars().count() > 1 && !name.contains(char::is_lowercase);
    if !is_fixed {
        return say(words::NO_NAME, Mend::Drop);
    }
    let line = format!("const {name}: u32 = 5;");
    let line = shape::as_it_is_used(slip, &line).unwrap_or(line);
    let line = line.trim_end_matches(';');
    let steps = vec![
        kept(format!("Write `{line};` above `main`, with the number you mean.")),
        "Or check the spelling, letter by letter. The editor offers the names it knows as you type.",
    ];
    let help = Help {
        title: titled(format!("`{name}` has no value yet"), words::NO_NAME.title),
        try_this: kept_steps(steps),
        lesson: Some("const-and-static"),
        ..words::NO_NAME
    };
    say(help, Mend::Drop)
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_main, in_the_loop, lead_to, ByHand};

    /// A name that is made nowhere, marked in the loop.
    fn unknown(lines: &str) -> ByHand {
        let name = lines.split(['«', '»']).nth(1).unwrap_or("");
        let message = format!("cannot find value `{name}` in this scope");
        error("E0425", &message, &in_the_loop(lines))
    }

    #[test]
    fn a_name_that_is_used_further_down_lacks_only_its_let() {
        lead_to(&[
            (
                unknown("«far» = sonar.distance_cm();\nprintln!(\"{:?}\", far);"),
                &["let far = sonar.distance_cm();"],
            ),
            // Counted on later, or a part that is told what to do: it changes.
            (unknown("«found» = 0;\nfound += 1;"), &["let mut found = 0;"]),
            (
                unknown("«servo» = Servo::new(5);\nservo.turn_to(90, 500);"),
                &["let mut servo = Servo::new(5);"],
            ),
            // The compiler finds a name that looks like it, on the same line.
            (
                unknown("let mut keys = 5;\n«key» = keys;\nprintln!(\"{}\", key);").proposes_instead("keys"),
                &["let key = keys;"],
            ),
            // Used nowhere else, it may as well be a slip in spelling.
            (unknown("let mut count = 5;\n«conut» = 6;"), &[]),
        ]);
    }

    #[test]
    fn a_name_that_gets_its_value_further_down_is_made_above_the_loop() {
        lead_to(&[
            (
                unknown("let moving = door.is_high();\nif moving != «was_moving» {}\nwas_moving = moving;"),
                &["let mut was_moving = false;"],
            ),
            (
                unknown("if milsec() - «last» > 500 {}\nlast = milsec();"),
                &["let mut last = 0;"],
            ),
            // What it holds before the first round, nobody can tell.
            (unknown("println!(\"{}\", «state»);\nstate = next_one(5);"), &[]),
        ]);
        let slip = unknown("if «is_on» {}\nis_on = true;");
        assert_eq!(slip.title(), "This name gets a value further down, but was never made");
    }

    #[test]
    fn a_name_out_of_a_pattern_is_a_thing_too() {
        let colons = |lines: &str| {
            let message = "cannot find module or crate `climate` in this scope";
            error("E0433", message, &in_the_loop(lines))
        };
        lead_to(&[
            (
                colons("if let Some(climate) = dht.read() {\n    println!(\"{}\", «climate»::humidity);\n}"),
                &["println!(\"{}\", climate.humidity);"],
            ),
            (
                colons("match dht.read() {\n    Some(climate) => println!(\"{}\", «climate»::humidity),\n    None => {}\n}"),
                &["Some(climate) => println!(\"{}\", climate.humidity),"],
            ),
            // Out of reach, it is no thing of this line.
            (
                colons("if let Some(climate) = dht.read() {}\nprintln!(\"{}\", «climate»::humidity);"),
                &[],
            ),
        ]);
    }

    #[test]
    fn a_name_used_again_and_again_is_no_slip_of_the_keys() {
        let slip = unknown("let mut keys = 5;\nprintln!(\"{}\", «key»);\nwait_ms(key);").proposes_instead("keys");
        assert!(slip.lines().is_empty(), "{:?}", slip.lines());
        let slip = unknown("let mut count = 5;\nwait_ms(«conut»);").proposes_instead("count");
        assert_eq!(slip.lines(), ["wait_ms(count);"]);
        // C++ prints with `cout`, and the sketch counts.
        let slip = unknown("let mut count = 5;\n«cout» += 1;").proposes_instead("count");
        assert_eq!(slip.lines(), ["count += 1;"]);
    }

    #[test]
    fn a_line_that_stands_too_late_goes_above_the_one_that_needs_it() {
        let late = |lines: &str| {
            let name = lines.split(['«', '»']).nth(1).unwrap_or("");
            error(
                "E0425",
                &format!("cannot find value `{name}` in this scope"),
                &in_the_loop(lines),
            )
        };
        let slip =
            late("let share = scale(«level», (0, 1000), (0, 100));\nlet level = knob.kilo() as i32;\nwait_ms(5);");
        let wanted = "        let level = knob.kilo() as i32;\n        let share = scale(level, (0, 1000), (0, 100));\n        wait_ms(5);\n";
        assert!(slip.after().contains(wanted), "{}", slip.after());
        // Each of the two needs the other.
        let slip = late("let share = «level» + 1;\nlet level = share * 2;");
        assert!(slip.lines().is_empty(), "{:?}", slip.lines());
    }

    #[test]
    fn a_question_without_its_let_is_not_about_a_name_further_down() {
        let slip = unknown("if Some(«pause») = line.number() {\n    let pause = pause * 2;\n}");
        assert_eq!(slip.lines(), ["if let Some(pause) = line.number() {"]);
    }

    #[test]
    fn a_pin_is_asked_of_the_board_and_of_nothing_else() {
        let slip = error(
            "E0425",
            "cannot find value `buzzer` in this scope",
            &in_main("    let mut buzzer = Buzzer::new(«buzzer».pin(5));\n    loop {}\n"),
        );
        assert_eq!(slip.lines(), ["let mut buzzer = Buzzer::new(board.pin(5));"]);
        assert_eq!(slip.title(), "`pin` is asked of `board`, not of `buzzer`");
    }

    #[test]
    fn the_name_of_a_pin_with_a_letter_less_is_that_pin() {
        let pin = |line: &str| {
            let name = line.split(['«', '»']).nth(1).unwrap_or("");
            let message = format!("cannot find value `{name}` in this scope");
            error("E0425", &message, &in_main(&format!("    {line}\n    loop {{}}\n")))
        };
        lead_to(&[
            (
                pin("let mut servo = Servo::new(«PI_C»);"),
                &["let mut servo = Servo::new(PIN_C);"],
            ),
            (
                pin("let mut knob = board.analog(«ANALO»);"),
                &["let mut knob = board.analog(ANALOG);"],
            ),
            // `MOSI` or `MISO`, nobody can tell: it gets a pin of its own.
            (pin("let mut lamp = Light::at(«MISI»);"), &["const MISI: u8 = PIN_A;"]),
        ]);
    }
}
