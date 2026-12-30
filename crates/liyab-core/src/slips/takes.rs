//! A call with too many or too few values, a name that is still empty, a list that its own `for`
//! has used up: the slips whose number alone says most of what there is to say.
//!
//! The words for a number stay where they are right. What is added here is the line as it was
//! meant, and other words where the number says one thing and the sketch shows another.

use super::kinds::{
    fraction_of, holds_number, inner, is_readable, size_of, sort_of, still_inside, text_of, turned, unquoted, whole_of,
    Sort,
};
use super::names::{as_a_pin_of_a_part, brackets_at, how_it_is_made, plan_and_thing};
use super::signs::is_of_a_word;
use super::sketch::{
    arguments, bracket_around, bracketed, is_a_name, is_one_piece, names_in, places_of, set_in_of, titled, value_before,
};
use super::things::{in_a_row, lesson_of};
use super::*;
use crate::kit_guide::{handle, Kind, Word};

/// Values to begin with where some are missing: the part, its word, all that it takes, and what
/// is said about them.
const TO_BEGIN_WITH: [(&str, &str, &[&str], &str); 49] = [
    ("", "wait_ms", &["500"], "Half a second. Change it to what suits you."),
    (
        "",
        "wait_us",
        &["500"],
        "Half a thousandth of a second. Change it to what suits you.",
    ),
    (
        "Every",
        "ms",
        &["500"],
        "Every half second. Change it to what suits you.",
    ),
    (
        "Servo",
        "turn_to",
        &["90", "500"],
        "The second number is the time it gets for the way, here half a second.",
    ),
    (
        "Buzzer",
        "tone",
        &["440", "200"],
        "The second number says how long it sounds, in thousandths of a second.",
    ),
    (
        "Board",
        "i2c",
        &["SDA", "SCL"],
        "The two pins of the bus, by their names.",
    ),
    (
        "Light",
        "color",
        &["255", "0", "0"],
        "Red, green and blue, each from 0 to 255.",
    ),
    ("Light", "set", &["true"], "`true` is on, `false` is off."),
    ("Light", "brightness", &["30"], "From 0 to 100."),
    (
        "Strip",
        "color",
        &["0", "0", "60", "0"],
        "Which light, counted from 0, and then its red, green and blue, each from 0 to 255.",
    ),
    ("Strip", "fill", &["0", "60", "0"], "Red, green and blue, each from 0 to 255."),
    ("Strip", "brightness", &["20"], "From 0 to 100."),
    ("Board", "pwm", &["PIN_A"], "The pin the light or the motor driver is on."),
    (
        "Board",
        "serial",
        &["RX", "TX", "9600"],
        "The pin that listens, the pin that sends, and the baud rate of the part.",
    ),
    ("Pwm", "percent", &["50"], "How much of the time it is on, from 0 to 100."),
    ("Pwm", "kilo", &["500"], "How much of the time it is on, from 0 to 1000."),
    ("Pwm", "hertz", &["1000"], "How many times a second it goes on."),
    (
        "Pwm",
        "pulse_us",
        &["1500"],
        "How long it is on each time, in millionths of a second.",
    ),
    (
        "Serial",
        "print",
        &["\"AT\""],
        "Your text goes between the quotation marks.",
    ),
    (
        "Serial",
        "println",
        &["\"AT\""],
        "Your text goes between the quotation marks.",
    ),
    (
        "Serial",
        "ask",
        &["\"AT\"", "1000"],
        "The line, and how long to wait for the answer, in thousandths of a second.",
    ),
    ("Serial", "write", &["&[0x42, 0x4D]"], "Bytes, as the data sheet of the part gives them."),
    (
        "Serial",
        "fill",
        &["&mut bytes", "1000"],
        "The row of bytes to fill, and how long to wait, in thousandths of a second.",
    ),
    (
        "Motor",
        "speed",
        &["60"],
        "From -100 to 100. Below zero it turns the other way.",
    ),
    (
        "Motor",
        "ramp_to",
        &["100", "2000"],
        "The speed, and how long it takes to get there, in thousandths of a second.",
    ),
    ("Pin", "set", &["true"], "`true` is high, `false` is low."),
    (
        "Pin",
        "wait_for",
        &["true", "1000"],
        "It waits for a high pin, here for at most a thousandth of a second.",
    ),
    (
        "Pin",
        "pulse_us",
        &["true", "30000"],
        "How long the pin is high. It waits for at most 30 thousandths of a second.",
    ),
    (
        "Every",
        "set_ms",
        &["500"],
        "Every half second from now on. Change it to what suits you.",
    ),
    ("I2c", "speed", &["100"], "In kilohertz. Every part can follow 100."),
    ("Ds3231", "set_time", &["12", "0", "0"], "Hour, minute and second."),
    ("Ds3231", "set_date", &["2026", "1", "31"], "Year, month and day."),
    (
        "Hx711",
        "grams",
        &["420"],
        "How many counts are one gram. Find yours once, with a weight you know.",
    ),
    (
        "IrRemote",
        "code",
        &["200"],
        "How long it waits for a button, in thousandths of a second.",
    ),
    ("Ads1115", "milVolts", &["0"], "The input, from 0 to 3."),
    ("Ads1115", "microVolts", &["0"], "The input, from 0 to 3."),
    (
        "Oled",
        "go_to",
        &["0", "0"],
        "The column from 0 to 20, and the row from 0 to 7.",
    ),
    (
        "Oled",
        "print",
        &["\"Hello\""],
        "Your text goes between the quotation marks.",
    ),
    (
        "Lcd",
        "go_to",
        &["0", "0"],
        "The column and the row, both counted from 0.",
    ),
    (
        "Lcd",
        "print",
        &["\"Hello\""],
        "Your text goes between the quotation marks.",
    ),
    ("Lcd", "backlight", &["true"], "`true` is on, `false` is off."),
    ("Tm1637", "show_number", &["42"], "A number from -999 to 9999."),
    (
        "Tm1637",
        "show_time",
        &["12", "30", "true"],
        "The two on the left, the two on the right, and whether the colon shines.",
    ),
    ("Tm1637", "brightness", &["4"], "From 0 to 7."),
    (
        "Max7219",
        "row",
        &["0", "0xFF"],
        "The row from 0 to 7, and one bit for each light in it.",
    ),
    ("Max7219", "brightness", &["8"], "From 0 to 15."),
    (
        "Stepper",
        "turn",
        &["90"],
        "In degrees. A number below zero turns it the other way.",
    ),
    (
        "Stepper",
        "step",
        &["100", "2000"],
        "How many steps, and how long each one takes, in millionths of a second.",
    ),
    (
        "ShiftRegister",
        "write",
        &["0xFF"],
        "One bit for each of its eight outputs.",
    ),
];

pub(super) fn found(slip: &Slip) -> Option<Found> {
    match slip.code {
        "E0004" => cases::a_case_left_out(slip),
        "E0005" => a_constants_name(slip).or_else(|| may_fail(slip)),
        "E0015" => made_too_early(slip),
        "E0023" => two_names_for_one(slip),
        "E0061" => Call::of(slip)?.found(),
        "E0063" => parts_without_a_value(slip),
        "E0067" | "E0070" => a_question_with_one_sign(slip).or_else(|| a_constant_changed(slip)),
        "E0069" => beginning::nowhere_to_return(slip),
        "E0106" => a_text_for_good(slip),
        "E0133" | "static_mut_refs" => a_static_that_changes(slip),
        "E0152" => two_panics(slip),
        "E0170" => cases::cases_alone(slip),
        "E0282" | "E0283" | "E0284" => which_kind(slip),
        "E0317" => say(words::IF_GIVES, Mend::Drop),
        "E0381" => still_empty(slip),
        "E0382" => used_up(slip)
            .or_else(|| bus::given_away(slip))
            .or_else(|| lending::a_pin_that_is_gone(slip))
            .or_else(|| lending::given_away(slip)),
        "E0499" | "E0505" => bus::given_away(slip),
        "E0716" => bus::gone_at_once(slip),
        "E0384" => lending::changed_in_a_for(slip)
            .or_else(|| lending::set_in_self(slip))
            .or_else(|| lending::changes_a_copy(slip)),
        "E0435" => the_length_of_a_list(slip),
        "E0508" => pins::out_of_a_list(slip).or_else(|| out_of_a_list(slip)),
        "E0530" => a_constants_name(slip),
        "E0594" | "E0596" => borrowed_to_change(slip).or_else(|| lending::changes_a_copy(slip)),
        "E0604" | "E0605" | "E0606" => turned_with_as(slip),
        "E0614" => a_star(slip),
        "E0618" => called_like_a_function(slip),
        "E0624" => a_bus_of_its_own(slip),
        "E0728" => waits_by_itself(slip),
        "arithmetic_overflow" => too_big(slip),
        "overflowing_literals" => pins::no_such_pin(slip, slip.marked().trim()).or_else(|| a_number_too_big(slip)),
        "unconditional_panic" if slip.label.contains("zero") => say(words::DIVIDE_BY_ZERO, Mend::Drop),
        _ => None,
    }
}

/// The words that stand for an error number, for a line of our own beside them.
fn by_number(code: &str) -> Option<Help> {
    words::BY_NUMBER
        .iter()
        .find(|(number, _)| *number == code)
        .map(|(_, help)| *help)
}

/// A value to begin with, for a place that is empty: `0`, `0.0`, `false` or an empty text.
fn first_value(kind: &str) -> Option<&'static str> {
    match sort_of(kind) {
        Sort::Whole => Some("0"),
        Sort::Fraction => Some("0.0"),
        Sort::Truth => Some("false"),
        Sort::Text => Some("\"\""),
        _ => None,
    }
}

fn is_printed(slip: &Slip) -> bool {
    let line = slip.source.trim_start();
    line.starts_with("println!(") || line.starts_with("print!(")
}

// ------------------------------------------------------------------------ names and their values

/// `let LED = board.output(5);`: the names of the pins are constants, and a `let` with such a name
/// does not make a new one: it compares. The compiler says so under three different numbers.
pub(super) fn a_constants_name(slip: &Slip) -> Option<Found> {
    let name = slip.marked();
    let before = slip.before();
    let is_of_the_sketch = slip
        .sheet
        .every_made(&name)
        .iter()
        .any(|made| matches!(made.word, "const" | "static"));
    let is_a_pin = PINS.contains(&name.as_str());
    if !matches!(before.trim(), "let" | "let mut") || !is_a_name(&name) || !(is_of_the_sketch || is_a_pin) {
        return None;
    }
    let small = name.to_lowercase();
    let behind = slip.behind();
    let value = behind
        .split_once('=')
        .map_or("", |(_, value)| value)
        .trim()
        .trim_end_matches(';');
    let is_told_what_to_do = before.trim() == "let" && things::kind_of(value).is_some() && !value.contains(".input");
    let last = slip
        .sheet
        .function_of(slip.line)
        .map_or(slip.line, |first| slip.sheet.last_of(first));
    let mut changes = Vec::new();
    if small != name && !slip.sheet.known.makes(&small) {
        let put = if is_told_what_to_do {
            format!("mut {small}")
        } else {
            small.clone()
        };
        changes.push(slip.at_mark(put));
        let is_later = |change: &Change| change.line > slip.line && change.line <= last;
        changes.extend(slip.sheet.renamed(&name, &small).into_iter().filter(is_later));
    }
    let general = words::NAME_IS_TAKEN;
    let help = if is_of_the_sketch {
        Help {
            title: titled(format!("`{name}` is a constant of this sketch already"), general.title),
            means: "A `let` with the name of a constant does not make a new name: it compares. And a constant keeps its value for good.",
            ..general
        }
    } else {
        Help {
            title: titled(format!("`{name}` is taken already: it stands for a pin"), general.title),
            ..general
        }
    };
    say_with_line(slip, help, own(changes, "A name of its own, in small letters."))
}

/// `let Some(line) = heard();`: there may be nothing.
fn may_fail(slip: &Slip) -> Option<Found> {
    let pattern = slip.marked();
    let is_one = pattern.starts_with("Some(") || pattern.starts_with("Ok(");
    is_one.then(|| say(words::LET_MAY_FAIL, Mend::Drop)).flatten()
}

/// `if let Some(temp, hum) = dht.read() {`
fn two_names_for_one(slip: &Slip) -> Option<Found> {
    let is_one = slip.has("tuple variant has 1 field") && slip.bare().contains("Some(");
    is_one.then(|| say(words::SOME_HOLDS_ONE, Mend::Drop)).flatten()
}

/// A value that only `main` uses, made there with `let mut` above the loop, under a small name.
fn made_in_main(slip: &Slip, name: &str) -> Option<Vec<Change>> {
    let every = slip.sheet.every_made(name);
    let [made] = every.as_slice() else {
        return None;
    };
    let (first, last) = slip.sheet.main()?;
    let is_inside = |line: usize| (first..=last).contains(&line);
    let places = slip.sheet.places_of(name);
    let used = places.iter().map(|(line, _)| *line).find(|line| is_inside(*line))?;
    let is_used_elsewhere = places.iter().any(|(line, _)| *line != made.line && !is_inside(*line));
    let small = name.to_lowercase();
    let (kind, _) = made.kind.as_ref()?;
    let is_one_line = slip
        .sheet
        .line(made.line)
        .trim()
        .ends_with(&format!("= {};", made.value));
    if is_inside(made.line) || is_used_elsewhere || !is_one_line || small == name || slip.sheet.known.makes(&small) {
        return None;
    }
    let anew = format!("let mut {small}: {kind} = {};", made.value);
    let above = slip
        .sheet
        .above_the_loop(used, &[anew])
        .filter(|above| above.line <= used)?;
    let mut changes = vec![slip.sheet.line_out(made.line), above];
    let elsewhere = |change: &Change| change.line != made.line;
    changes.extend(slip.sheet.renamed(name, &small).into_iter().filter(elsewhere));
    Some(changes)
}

/// `let is_down = level = 0;`: the second `=` is meant to ask.
fn a_question_with_one_sign(slip: &Slip) -> Option<Found> {
    let before = cut(&slip.bare(), 1, slip.column);
    let has_one = before.trim_start().starts_with("let ") && before.contains(" = ");
    (slip.marked() == "=" && has_one)
        .then(|| {
            let mend = own(vec![slip.at_mark("==")], "Two signs ask whether both are the same.");
            say_with_line(slip, words::ONE_EQUALS, mend)
        })
        .flatten()
}

/// `SPEED = 20;` and `COUNT += 1;` with a `const`.
fn a_constant_changed(slip: &Slip) -> Option<Found> {
    let name = text_of(slip.mark_saying("cannot assign to this expression")?);
    if !slip.sheet.every_made(&name).iter().any(|made| made.word == "const") {
        return None;
    }
    let changes = made_in_main(slip, &name).unwrap_or_default();
    say(
        words::CONSTANT_STAYS,
        own(changes, "Made in `main`, where it can change."),
    )
}

/// `COUNT += 1;` with a `static mut`.
fn a_static_that_changes(slip: &Slip) -> Option<Found> {
    if !slip.has("mutable static") {
        return None;
    }
    let changes = made_in_main(slip, &slip.marked()).unwrap_or_default();
    say(
        words::STATIC_MUT,
        own(changes, "Only `main` uses it, so it can be made there."),
    )
}

/// `static KNOB: Every = Every::ms(500);`
fn made_too_early(slip: &Slip) -> Option<Found> {
    let called = slip.name(0).rsplit("::").next().unwrap_or("");
    if let Some(first) = slip.sheet.function_line(called) {
        return a_function_for_a_constant(slip, first);
    }
    let made = slip
        .source
        .trim()
        .split_once(':')
        .and_then(|(made, _)| made.split_whitespace().last());
    let line = made.map(|name| format!("let mut {} = {};", name.to_lowercase(), slip.marked()));
    let help = match line.filter(|line| is_readable(line)) {
        Some(line) => {
            let step = format!("Make it in `main`, above the `loop`: `{line}`.");
            Help {
                try_this: kept_steps(vec![kept(step)]),
                ..words::CONST_MADE
            }
        }
        None => words::CONST_MADE,
    };
    let changes = made.and_then(|name| made_in_main(slip, name)).unwrap_or_default();
    say(help, own(changes, "Made in `main`, when the chip runs already."))
}

/// `const AREA: u32 = area(3, 4);` with a function of the sketch: it says `const fn` when it does
/// nothing but count. One that calls something else is left to whoever wrote it.
fn a_function_for_a_constant(slip: &Slip, first: usize) -> Option<Found> {
    let sheet = &slip.sheet;
    let lines: Vec<&str> = (first..=sheet.last_of(first)).map(|line| sheet.bare(line)).collect();
    let whole = lines.join("\n");
    let (_, inside) = whole.split_once('{')?;
    let only_counts = !inside.replace("!=", "").contains(['(', '!']) && !inside.contains("for ");
    let at = places_of(lines[0], "fn").first().copied().filter(|_| only_counts);
    let change = at.map(|at| sheet.change(first, at, at, "const "));
    say_with_line(
        slip,
        words::CONST_FN,
        own_if(change, "Now the PC can work it out while it builds."),
    )
}

/// `let count: u32;` that is read before anything was put into it.
fn still_empty(slip: &Slip) -> Option<Found> {
    if slip.has("possibly-uninitialized") || slip.has("possibly uninitialized") {
        return say(words::ONE_CASE_EMPTY, Mend::Drop);
    }
    let mend = own(
        filled(slip, slip.name(0)).unwrap_or_default(),
        "A first value, where the name is made.",
    );
    let help = match slip.line_after(&mend) {
        Some(line) => {
            let step = format!("Give it its first value where it is made: `{line}`.");
            Help {
                try_this: kept_steps(vec![kept(step)]),
                ..words::NO_VALUE_YET
            }
        }
        None => words::NO_VALUE_YET,
    };
    say(help, mend)
}

fn filled(slip: &Slip, name: &str) -> Option<Vec<Change>> {
    let made = slip.sheet.made(name, slip.line)?;
    let (kind, _) = made.kind.as_ref()?;
    let value = first_value(kind)?;
    let bare = slip.sheet.bare(made.line);
    let line = bare.trim_end();
    if !line.ends_with(';') || line.contains('=') {
        return None;
    }
    // The column of the `;` at the end.
    let last = line.chars().count();
    let mut changes = vec![slip.sheet.change(made.line, last, last, format!(" = {value}"))];
    let long = name.chars().count();
    let is_given_a_value = |line: usize| {
        let bare = slip.sheet.bare(line);
        places_of(bare, name).iter().any(|column| {
            let behind = cut(bare, column + long, usize::MAX);
            let behind = behind.trim_start();
            behind.starts_with('=') && !behind.starts_with("==")
                || ["+=", "-=", "*=", "/="].iter().any(|sign| behind.starts_with(sign))
        })
    };
    if !line.contains("let mut ") && (1..=slip.sheet.count()).any(is_given_a_value) {
        let at = made.behind - long;
        changes.push(slip.sheet.change(made.line, at, at, "mut "));
    }
    Some(changes)
}

// ------------------------------------------------------------------------------- structs, texts

/// `Spot { x: 1 }`, where `y` is missing.
fn parts_without_a_value(slip: &Slip) -> Option<Found> {
    let (kind, missing) = slip.names.split_last()?;
    let missing: Vec<String> = missing.iter().map(|part| part.to_string()).collect();
    let general = words::EVERY_FIELD;
    let title = format!("`{kind}` wants a value for {} too", in_a_row(&missing));
    let help = Help {
        title: titled(title, general.title),
        ..general
    };
    let change = with_a_value_each(slip, kind, &missing).filter(|_| !slip.has("other field"));
    say_with_line(
        slip,
        help,
        own_if(change, "A value to begin with. Change it to what suits you."),
    )
}

fn with_a_value_each(slip: &Slip, kind: &str, missing: &[String]) -> Option<Change> {
    let parts = slip.sheet.inside_of("struct", kind)?;
    let kinds = slip.sheet.types_inside(kind)?;
    let behind = slip.behind();
    let open = behind.trim_start();
    let (inside, taken) = bracketed(open).filter(|_| open.starts_with('{'))?;
    if inside.contains("..") {
        return None;
    }
    let mut written = arguments(&inside);
    written.retain(|part| !part.is_empty());
    for part in missing {
        let at = parts.iter().position(|own| own == part)?;
        written.push(format!("{part}: {}", first_value(kinds.get(at)?)?));
    }
    let from = slip.end_column + behind.chars().count() - open.chars().count();
    Some(
        slip.sheet
            .change(slip.line, from, from + taken, format!("{{ {} }}", written.join(", "))),
    )
}

/// `fn name() -> &str {` and `name: &str,` in a struct. Not where a text is handed in: then what
/// comes back may be a piece of that one.
fn a_text_for_good(slip: &Slip) -> Option<Found> {
    let is_a_text = slip.marked() == "&" && slip.behind().starts_with("str");
    if !is_a_text || slip.before().contains('&') {
        return None;
    }
    let mend = own(
        vec![slip.behind_mark("'static ")],
        "A text between quotation marks stays for good.",
    );
    say_with_line(slip, words::TEXT_FOR_GOOD, mend)
}

/// `use panic_halt as _;` beside the libraries, which have a panic handler of their own.
fn two_panics(slip: &Slip) -> Option<Found> {
    if !slip.has("panic_impl") || !project::uses_kit(slip.sheet.known.text()) {
        return None;
    }
    let brings_one = |number: &usize| {
        let line = slip.sheet.line(*number).trim();
        line.starts_with("use panic_") && line.ends_with("as _;") || line == "use esp_backtrace as _;"
    };
    let Some(number) = (1..=slip.sheet.count()).find(brings_one) else {
        let changes = own_handler(slip).unwrap_or_default();
        return say(
            words::OWN_PANIC,
            own(changes, "The one of the libraries stands in its place."),
        );
    };
    let step = kept(format!("Take the line `{}` out.", slip.sheet.line(number).trim()));
    let help = Help {
        try_this: kept_steps(vec![step]),
        ..words::TWO_PANICS
    };
    say(
        help,
        own(vec![slip.sheet.line_out(number)], "This line is not needed here."),
    )
}

/// The lines of a panic handler the sketch has written itself, from its `#[panic_handler]` to its
/// last brace, and the `use` line that only it needs.
fn own_handler(slip: &Slip) -> Option<Vec<Change>> {
    const BRINGS: &str = "use core::panic::PanicInfo;";
    let sheet = &slip.sheet;
    let is_the_mark = |line: &usize| sheet.bare(*line).trim() == "#[panic_handler]";
    let mut first = (slip.line.saturating_sub(3).max(1)..=slip.line)
        .rev()
        .find(is_the_mark)?;
    let last = sheet.last_of(slip.line);
    let is_empty = |line: usize| sheet.line(line).trim().is_empty();
    // One of the two empty lines around it goes with it.
    if last < sheet.count() && is_empty(last + 1) && first > 1 && is_empty(first - 1) {
        first -= 1;
    }
    let mut lines: Vec<usize> = (first..=last).collect();
    let others = |line: &usize| !(first..=last).contains(line);
    let elsewhere: Vec<usize> = sheet
        .places_of("PanicInfo")
        .into_iter()
        .map(|(line, _)| line)
        .filter(others)
        .collect();
    if let [only] = elsewhere.as_slice() {
        if sheet.line(*only).trim() == BRINGS {
            lines.push(*only);
        }
    }
    lines.sort_unstable();
    Some(lines.into_iter().map(|line| sheet.line_out(line)).collect())
}

// --------------------------------------------------------------------------- what kind it should be

fn which_kind(slip: &Slip) -> Option<Found> {
    let point = slip.mark_saying("type must be known").map(text_of).unwrap_or_default();
    let marked = slip.marked();
    let name = marked.strip_prefix("mut ").unwrap_or(&marked);
    let gets_a_name = matches!(slip.before().trim(), "let" | "let mut") && is_a_name(name);
    if slip.has("`[_; 0]`") {
        return say(words::ARRAY_STAYS, Mend::Drop);
    }
    if slip.has("`Option<_>`") {
        return say(words::NEEDS_ITS_KIND, Mend::Drop);
    }
    if point == "collect" {
        return say(words::COLLECT_ARRAY, Mend::Drop);
    }
    if point == "sum" || point == "product" {
        let kind = kind_of_the_values(slip).filter(|_| gets_a_name);
        let change = kind.map(|kind| slip.behind_mark(format!(": {kind}")));
        return say_with_line(
            slip,
            words::SUM_NEEDS_KIND,
            own_if(change, "The kind of the values that are added up."),
        );
    }
    if point != "parse" && marked != "parse" && !slip.bare().contains(".parse()") {
        return None;
    }
    let is_a_fraction = slip
        .source
        .split('"')
        .nth(1)
        .is_some_and(|word| fraction_of(word).is_some());
    let kind = if is_a_fraction { "f32" } else { "i32" };
    let change = if gets_a_name {
        Some(slip.behind_mark(format!(": {kind}")))
    } else if marked == "parse" && slip.behind().starts_with('(') {
        Some(slip.behind_mark(format!("::<{kind}>")))
    } else {
        None
    };
    let help = words::WHICH_TYPE_PARSED;
    say_with_line(
        slip,
        help,
        own_if(change, format!("`{kind}` is the kind of number it becomes.")),
    )
}

/// The kind of what a list holds that is added up: `let all = list.iter().sum();`
fn kind_of_the_values(slip: &Slip) -> Option<String> {
    let value = slip.source.split_once('=')?.1.trim();
    let list = value.split_once(".iter()")?.0.trim();
    let list = if list.starts_with('[') {
        list.to_string()
    } else {
        let made = slip.sheet.made(list, slip.line)?;
        if let Some((kind, _)) = &made.kind {
            return Some(kind.strip_prefix('[')?.split(';').next()?.trim().to_string());
        }
        made.value.clone()
    };
    let inside = list.strip_prefix('[')?.strip_suffix(']')?;
    let first = arguments(inside.split(';').next()?).first()?.clone();
    if whole_of(&first).is_some() {
        Some("i32".to_string())
    } else {
        fraction_of(&first).map(|_| "f32".to_string())
    }
}

/// `"5" as u32`, `climate.temperature as f32`, `count as char`: `as` is only for numbers.
fn turned_with_as(slip: &Slip) -> Option<Found> {
    let marked = slip.marked();
    let (value, kind) = marked.rsplit_once(" as ")?;
    let (value, kind) = (value.trim(), kind.trim());
    let is_whole = sort_of(kind) == Sort::Whole;
    let is_fraction = sort_of(kind) == Sort::Fraction;
    let is_one = is_one_piece(value);
    if slip.code == "E0604" {
        let change =
            (is_one && sort_of(slip.name(2)) == Sort::Whole).then(|| slip.at_mark(format!("{value} as u8 as char")));
        return say_with_line(
            slip,
            words::LETTER_FROM_NUMBER,
            own_if(change, "The letter that has this number."),
        );
    }
    let from = slip.name(0);
    match sort_of(from) {
        Sort::Text if is_whole || is_fraction => {
            let nothing = if is_fraction { "0.0" } else { "0" };
            let put = format!("{value}.parse::<{kind}>().unwrap_or({nothing})");
            let mend = own_if(
                is_one.then(|| slip.at_mark(put)),
                format!("`{nothing}` counts when the text is no number."),
            );
            say_with_line(slip, elsewhere::TEXT_TO_NUMBER, mend)
        }
        Sort::Maybe if is_whole || is_fraction => {
            let held = inner(from);
            let put = first_value(held)
                .filter(|_| is_one && matches!(sort_of(held), Sort::Whole | Sort::Fraction))
                .map(|nothing| format!("{value}.unwrap_or({nothing}) as {kind}"));
            let says = "`0` counts when there is no value. Change it to what suits you.";
            say_with_line(
                slip,
                still_inside(value, from),
                own_if(put.map(|put| slip.at_mark(put)), says),
            )
        }
        Sort::Tenths if is_whole || is_fraction => {
            let put = match kind {
                "f32" => format!("{value}.dec()"),
                "i32" => format!("{value}.whole()"),
                _ if is_fraction => format!("{value}.dec() as {kind}"),
                _ => format!("{value}.whole() as {kind}"),
            };
            let says = if is_fraction {
                "The value with its fraction."
            } else {
                "The value without its tenths."
            };
            say_with_line(slip, words::TENTHS, own_if(is_one.then(|| slip.at_mark(put)), says))
        }
        Sort::Truth if is_fraction => {
            let put = format!("{value} as u32 as {kind}");
            say_with_line(
                slip,
                words::TRUTH_COUNTED,
                own_if(is_one.then(|| slip.at_mark(put)), "Yes counts as 1, no as 0."),
            )
        }
        Sort::Whole | Sort::Fraction if sort_of(kind) == Sort::Text => {
            let change = is_printed(slip).then(|| slip.at_mark(value));
            say_with_line(
                slip,
                words::NUMBER_TO_TEXT,
                own_if(change, "It becomes its digits by itself where it is printed."),
            )
        }
        _ => say(words::ONLY_NUMBERS, Mend::Drop),
    }
}

// ----------------------------------------------------------------------------------- lists, stars

/// `led = board.led;` below `let mut led = board.led;`: the name holds it already, so the
/// second line has nothing to do.
fn held_already(slip: &Slip) -> Option<Found> {
    let moved = slip
        .mark_saying("value moved here")
        .filter(|mark| mark.line < slip.line)?;
    let value = slip.marked();
    let bare = slip.bare();
    let (into, behind) = bare.split_once('=')?;
    let into = into.trim();
    let into = into.strip_prefix("let ").unwrap_or(into).trim_start();
    let name = into.strip_prefix("mut ").unwrap_or(into).trim();
    let holds_it = |made: &super::sketch::Made| made.line == moved.line && made.value == value;
    let is_all = is_a_name(name) && behind.trim() == format!("{value};");
    if !is_all || !slip.sheet.every_made(name).iter().any(holds_it) || !slip.sheet.reaches(moved.line, slip.line) {
        return None;
    }
    let general = words::HAS_IT_ALREADY;
    let help = Help {
        title: titled(format!("`{name}` holds it already"), general.title),
        ..general
    };
    say(
        help,
        own(vec![slip.sheet.line_out(slip.line)], "The line further up has done it."),
    )
}

/// `for mut lamp in lamps {` inside the loop, and the board that a part was taken out of.
fn used_up(slip: &Slip) -> Option<Found> {
    if let Some(found) = held_already(slip) {
        return Some(found);
    }
    let is_the_board = slip.board().is_some_and(|board| slip.names.contains(&board.as_str()));
    if slip.has("partially moved") && is_the_board {
        return say(words::BOARD_NOT_WHOLE, Mend::Drop);
    }
    let before = slip.before();
    let walks = before.trim_start();
    if slip.mark_saying(".into_iter()").is_none() || !walks.starts_with("for ") {
        return None;
    }
    let list = slip.marked();
    let mut changes = vec![slip.behind_mark(".iter_mut()")];
    if walks.starts_with("for mut ") {
        let from = set_in_of(slip.source).chars().count() + 1 + "for ".len();
        changes.push(slip.sheet.change(slip.line, from, from + "mut ".len(), ""));
    }
    changes.extend(made_to_change(slip, &list, slip.line));
    say_with_line(
        slip,
        words::LIST_USED_UP,
        own(changes, "It lends them one after the other, and keeps them."),
    )
}

/// The `mut` that is missing where a name is made, when what it holds is to be changed on a line.
pub(super) fn made_to_change(slip: &Slip, name: &str, line: usize) -> Option<Change> {
    let made = slip.sheet.made(name, line).filter(|made| made.word == "let")?;
    let at = made.behind - name.chars().count();
    let is_missing = !slip.sheet.line(made.line).contains("let mut ");
    is_missing.then(|| slip.sheet.change(made.line, at, at, "mut "))
}

/// `fn blink(light: &Light) { light.toggle(); }`: the compiler writes the missing `mut` into the
/// line of the function. Every line that calls it has to say it too, or the error only moves on.
fn borrowed_to_change(slip: &Slip) -> Option<Found> {
    let [written] = slip.fix?.changes.as_slice() else {
        return None;
    };
    let sheet = &slip.sheet;
    let line = sheet.function_of(slip.line).filter(|line| *line == written.line)?;
    if written.put != "mut " || !slip.has("behind a `&` reference") {
        return None;
    }
    let bare = sheet.bare(line);
    let name = names_in(bare).into_iter().skip_while(|word| word != "fn").nth(1)?;
    let long = name.chars().count();
    let taken = beginnings(bare, places_of(bare, &name).first()? + long)?;
    let which = taken.iter().rposition(|from| *from <= written.column)?;
    // In a call the thing itself stands in front of the dot and not among the values.
    let first = names_in(&cut(bare, *taken.first()?, usize::MAX));
    let is_a_method = first
        .iter()
        .find(|word| *word != "mut")
        .is_some_and(|word| word == "self");
    if is_a_method || bare.contains('<') {
        return None;
    }
    let mut changes = vec![written.clone()];
    for (number, column) in sheet.places_of(&name) {
        let bare = sheet.bare(number);
        let open = column + long;
        let is_a_call = cut(bare, open, open + 1) == "(" && !cut(bare, 1, column).ends_with('.');
        if number == line || !is_a_call {
            continue;
        }
        let from = *beginnings(bare, open)?.get(which)?;
        let handed = cut(bare, from, usize::MAX);
        if handed.starts_with("&mut ") {
            continue;
        }
        let lent = handed.strip_prefix('&')?;
        let of = names_in(lent).into_iter().next()?;
        let here = [
            Some(sheet.change(number, from + 1, from + 1, "mut ")),
            made_to_change(slip, &of, number),
        ];
        for change in here.into_iter().flatten() {
            if !changes.contains(&change) {
                changes.push(change);
            }
        }
    }
    let is_called = changes.len() > 1;
    let says = "The function borrows it to change it, and each line that calls it says so too.";
    is_called.then(|| only(own(changes, says))).flatten()
}

/// The first column of each value between the brackets that open at a column. Nothing when they
/// close on another line.
pub(super) fn beginnings(bare: &str, open: usize) -> Option<Vec<usize>> {
    let mut places = Vec::new();
    let mut depth = 0usize;
    let mut is_awaited = false;
    for (at, letter) in bare.chars().enumerate().skip(open.checked_sub(1)?) {
        let closes = matches!(letter, ')' | ']' | '}');
        if is_awaited && letter != ' ' && !closes {
            places.push(at + 1);
            is_awaited = false;
        }
        match letter {
            '(' | '[' | '{' => {
                depth += 1;
                is_awaited |= depth == 1;
            }
            ',' if depth == 1 => is_awaited = true,
            _ if closes => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(places);
                }
            }
            _ => {}
        }
    }
    None
}

/// `let mut first = lamps[0];`
fn out_of_a_list(slip: &Slip) -> Option<Found> {
    let help = by_number("E0508")?;
    if !slip.has("liyab::") {
        return say(help, Mend::Keep);
    }
    let before = slip.before();
    let Some(made) = before.trim().strip_prefix("let ").filter(|made| made.ends_with('=')) else {
        return say(help, Mend::Drop);
    };
    let mut changes = vec![slip.before_mark("&mut ")];
    if made.starts_with("mut ") {
        let from = set_in_of(slip.source).chars().count() + 1 + "let ".len();
        changes.push(slip.sheet.change(slip.line, from, from + "mut ".len(), ""));
    }
    let marked = slip.marked();
    changes.extend(
        marked
            .split_once('[')
            .and_then(|(list, _)| made_to_change(slip, list, slip.line)),
    );
    say(help, own(changes, "Borrowed from the list, which keeps it."))
}

/// `let list = [0; size];`
fn the_length_of_a_list(slip: &Slip) -> Option<Found> {
    if slip.mark_saying("need to be a `const`").is_some() {
        return say(words::LENGTH_HANDED_IN, Mend::Drop);
    }
    let changes = as_a_constant(slip, &slip.marked()).unwrap_or_default();
    say(
        words::ARRAY_SIZE,
        own(changes, "A constant, known when the program is built."),
    )
}

fn as_a_constant(slip: &Slip, name: &str) -> Option<Vec<Change>> {
    let made = slip.sheet.made(name, slip.line).filter(|made| made.word == "let")?;
    let line = slip.sheet.line(made.line);
    let is_a_count = whole_of(&made.value).is_some_and(|number| number >= 0);
    let is_one_line = line.trim().ends_with(&format!("= {};", made.value)) && line.matches(';').count() == 1;
    // Somewhere else it may be wanted as another kind of number.
    let is_only_here = slip
        .sheet
        .places_of(name)
        .iter()
        .all(|(line, _)| *line == made.line || *line == slip.line);
    let big = name.to_uppercase();
    if !is_a_count || !is_one_line || !is_only_here || slip.sheet.known.makes(&big) || PINS.contains(&big.as_str()) {
        return None;
    }
    let constant = format!("{}const {big}: usize = {};", set_in_of(line), made.value);
    let mut changes = vec![slip.sheet.line_anew(made.line, &constant)];
    let is_here = |change: &Change| change.line == slip.line;
    changes.extend(slip.sheet.renamed(name, &big).into_iter().filter(is_here));
    Some(changes)
}

/// `*count` of a plain number, and `count ** 2`.
fn a_star(slip: &Slip) -> Option<Found> {
    if slip.before().ends_with('*') {
        let read = slip.read().and_then(|said| slip.in_rust(said));
        return read.or_else(|| say(elsewhere::NUMBER_DOES_IT, Mend::Drop));
    }
    let marked = slip.marked();
    let value = marked.strip_prefix('*')?;
    say_with_line(
        slip,
        by_number("E0614")?,
        own(vec![slip.at_mark(value)], "Without the star."),
    )
}

/// `wait_ms(500).await`
fn waits_by_itself(slip: &Slip) -> Option<Found> {
    let dot = slip.column.checked_sub(1)?;
    let from = value_before(&slip.bare(), dot)?;
    let value = cut(slip.source, from, dot);
    let word = value.split('(').next().unwrap_or("").trim();
    stands_alone(word)
        .then(|| say_with_line(slip, words::AWAIT_NOT_NEEDED, wants::without_await(slip)))
        .flatten()
}

/// `1 << 40` and `(small * 200) as u32`.
fn too_big(slip: &Slip) -> Option<Found> {
    let marked = slip.marked();
    let is_a_shift = slip.label.contains("attempt to shift");
    if let Some((change, says)) = a_bigger_kind_written(slip) {
        let help = if is_a_shift {
            words::SHIFT_TOO_FAR
        } else {
            words::SUM_TOO_BIG
        };
        return say_with_line(slip, help, own(vec![change], says));
    }
    if is_a_shift {
        let put = marked
            .split_once("<<")
            .map(|(one, by)| (one.trim(), by.trim()))
            .filter(|(one, by)| whole_of(one).is_some() && whole_of(by).is_some_and(|by| (0..64).contains(&by)))
            .filter(|_| is_printed(slip))
            .map(|(one, by)| slip.at_mark(format!("{one}_u64 << {by}")));
        return say_with_line(slip, words::SHIFT_TOO_FAR, own_if(put, "A number with 64 places."));
    }
    say_with_line(
        slip,
        words::SUM_TOO_BIG,
        own_if(
            in_a_bigger_kind(slip, &marked),
            "Made bigger first, and then counted with.",
        ),
    )
}

/// `let both: u8 = 200 + 100;`, `let far: u32 = 5 - 10;`: a kind with room for it, where the name
/// is only shown or compared with a plain number afterwards.
fn a_bigger_kind_written(slip: &Slip) -> Option<(Change, &'static str)> {
    let before = slip.before();
    let named = before
        .trim()
        .strip_suffix('=')?
        .trim_end()
        .strip_prefix("let ")?
        .trim_start();
    let (name, kind) = named.strip_prefix("mut ").unwrap_or(named).split_once(':')?;
    let (name, kind) = (name.trim(), kind.trim());
    let (bits, goes_below_zero) = size_of(kind).filter(|_| slip.behind().trim() == ";" && !kind.ends_with("size"))?;
    let marked = slip.marked();
    let places = marked.split_once("<<").and_then(|(_, by)| whole_of(by));
    let needs_more = places.is_some_and(|places| places >= 32);
    let (bigger, says) = match (bits, goes_below_zero) {
        (8 | 16 | 32, false) if slip.label.contains(" - ") => ("i32", "`i32` goes below zero too."),
        (8 | 16, false) if !needs_more => ("u32", "`u32` has room for it."),
        (8 | 16, true) if !needs_more => ("i32", "`i32` has room for it."),
        (8 | 16 | 32, false) => ("u64", "`u64` has room for it."),
        (8 | 16 | 32, true) => ("i64", "`i64` has room for it."),
        _ => return None,
    };
    let has_room =
        places.is_none_or(|places| places < 64) && whole_of(&marked).is_none_or(|number| holds_number(bigger, number));
    let holds_as_much = |kind: &str| match (size_of(kind), size_of(bigger)) {
        (Some((bits, below)), Some((wanted, goes_below))) => bits >= wanted && (below || !goes_below),
        _ => matches!(kind, "f32" | "f64"),
    };
    let is_only_looked_at = |(line, column): (usize, usize)| {
        let bare = slip.sheet.bare(line);
        let alone = bare.trim();
        let asked = alone
            .strip_prefix("if ")
            .and_then(|asked| asked.strip_suffix('{'))
            .unwrap_or("");
        let pieces: Vec<&str> = asked.split_whitespace().collect();
        let is_compared = matches!(pieces[..], [one, "==" | "!=" | "<" | ">" | "<=" | ">=", other]
            if one == name && whole_of(other).is_some());
        // `wait_ms(far as u32)`: whatever kind it is made with, it is turned into this one there.
        let behind = cut(bare, column + name.chars().count(), usize::MAX);
        let turned_into = behind
            .strip_prefix(" as ")
            .and_then(|rest| rest.split(|letter| !is_of_a_word(letter)).next());
        line == slip.line
            || alone.starts_with("println!(")
            || alone.starts_with("print!(")
            || is_compared
            || turned_into.is_some_and(holds_as_much)
    };
    let is_free = slip.sheet.places_of(name).into_iter().all(is_only_looked_at);
    let (_, column) = slip.sheet.made(name, slip.line)?.kind?;
    let to = column + kind.chars().count();
    (has_room && is_free).then(|| (slip.sheet.change(slip.line, column, to, bigger), says))
}

/// `color(300, 0, 0)`, `let big: u8 = 300;`
fn a_number_too_big(slip: &Slip) -> Option<Found> {
    let bare = slip.bare();
    let is_of_a_color = bracket_around(&bare, slip.column)
        .is_some_and(|(sign, open)| sign == '(' && cut(&bare, 1, open).ends_with(".color"));
    if is_of_a_color && whole_of(&slip.marked()).is_some_and(|number| number > 255) {
        return only(own(vec![slip.at_mark("255")], "255 is the brightest."));
    }
    let (change, says) = a_bigger_kind_written(slip)?;
    only(own(vec![change], says))
}

/// `I2c::new(6, 7)`: the board hands out its bus.
fn a_bus_of_its_own(slip: &Slip) -> Option<Found> {
    if slip.marked() != "new" || !slip.before().ends_with("I2c::") {
        return None;
    }
    let (inside, to) = brackets_at(slip, slip.end_column)?;
    let handed = arguments(&inside);
    let numbers = slip.sheet.numbers(slip.line);
    let is_a_number = |pin: &String| pin.parse::<u8>().is_ok() || PINS.contains(&pin.as_str()) || numbers.contains(pin);
    let are_two = handed.len() == 2 && handed.iter().all(is_a_number);
    let pins = if are_two {
        handed.join(", ")
    } else {
        "SDA, SCL".to_string()
    };
    let from = slip.column - "I2c::".len();
    let change = slip
        .board()
        .map(|board| slip.sheet.change(slip.line, from, to, format!("{board}.i2c({pins})")));
    say_with_line(
        slip,
        how_it_is_made(slip, "I2c"),
        own_if(change, "The board hands out its bus."),
    )
}

/// `list(0)` and `delay(500)`: round brackets behind something that is no function.
fn called_like_a_function(slip: &Slip) -> Option<Found> {
    let kind = slip.name(0).trim_start_matches('&');
    let (inside, to) = brackets_at(slip, slip.end_column)?;
    let handed = arguments(&inside);
    let [only_one] = handed.as_slice() else {
        return None;
    };
    if kind.starts_with('[') {
        let of_another_kind =
            sums::kind_of(slip, only_one, true).filter(|kind| kind != "usize" && size_of(kind).is_some());
        let which = if of_another_kind.is_some() {
            turned(only_one, "usize")
        } else {
            only_one.clone()
        };
        let change = slip.sheet.change(slip.line, slip.end_column, to, format!("[{which}]"));
        return say_with_line(
            slip,
            words::LIST_BY_PLACE,
            own(vec![change], "The places are counted from 0."),
        );
    }
    if kind.rsplit("::").next() != Some("Delay") {
        return None;
    }
    let change = slip
        .sheet
        .change(slip.line, slip.end_column, to, format!(".delay_millis({only_one})"));
    say_with_line(
        slip,
        words::DELAY_ASKED,
        own(vec![change], "Counted in thousandths of a second."),
    )
}

/// `(small * 200) as u32` counts in the small kind first, `small as u32 * 200` does not.
fn in_a_bigger_kind(slip: &Slip, marked: &str) -> Option<Change> {
    let inside = marked.strip_prefix('(')?.strip_suffix(')')?;
    let (one, sign, other) = [" * ", " + "]
        .iter()
        .find_map(|sign| inside.split_once(sign).map(|(one, other)| (one, *sign, other)))?;
    let behind = slip.behind();
    let typed = behind.strip_prefix(" as ")?;
    let kind: String = typed
        .chars()
        .take_while(|letter| letter.is_ascii_alphanumeric())
        .collect();
    let is_alone = typed[kind.len()..].starts_with([')', ',', ';']);
    let fits = is_alone && sort_of(&kind) == Sort::Whole && is_one_piece(one) && whole_of(other).is_some();
    let to = slip.end_column + " as ".len() + kind.len();
    fits.then(|| {
        slip.sheet
            .change(slip.line, slip.column, to, format!("{one} as {kind}{sign}{other}"))
    })
}

// ---------------------------------------------------------------------- too many or too few values

/// `scale(knob.kilo(), 0, 180)`: as many values as it takes, and two of them are no ranges.
pub(super) fn scale_without_ranges(slip: &Slip) -> Option<Found> {
    if slip.marked() != "scale" || slip.before().ends_with('.') || slip.sheet.function_line("scale").is_some() {
        return None;
    }
    let (inside, end) = brackets_at(slip, slip.end_column)?;
    let handed = arguments(&inside);
    let [value, low, high] = handed.as_slice() else {
        return None;
    };
    if low.starts_with('(') || high.starts_with('(') {
        return None;
    }
    let is_a_reading = |value: &str| value.ends_with(".kilo()");
    let holds_one = |name: &str| {
        let made = slip.sheet.made(name, slip.line);
        made.is_some_and(|made| made.kind.is_none() && is_a_reading(&made.value))
    };
    let bare = value.strip_suffix(" as i32").unwrap_or(value);
    let are_numbers = whole_of(low).is_some() && whole_of(high).is_some();
    let change = (are_numbers && (is_a_reading(bare) || holds_one(bare))).then(|| {
        let put = format!("({bare} as i32, (0, 1000), ({low}, {high}))");
        slip.sheet.change(slip.line, slip.end_column, end, put)
    });
    let says = "A knob gives 0 to 1000, so that is its first range.";
    say_with_line(slip, words::SCALE_IN_PAIRS, own_if(change, says))
}

/// `board.serial(9600, RX, TX)`: the baud rate stands first, as it does elsewhere.
pub(super) fn a_baud_rate_first(slip: &Slip) -> Option<Found> {
    let asks = format!("{}.serial(", slip.board()?);
    let bare = slip.bare();
    let open = bare.find(&asks)? + asks.len() - 1;
    let column = bare[..open].chars().count() + 1;
    let (inside, end) = brackets_at(slip, column)?;
    let handed = arguments(&inside);
    let [baud, rx, tx] = handed.as_slice() else {
        return None;
    };
    whole_of(baud).filter(|baud| *baud > i64::from(things::LAST_PIN))?;
    let known = kit_guide::named("serial").into_iter().find(|known| known.owner == "Board")?;
    let general = words::KIT_CALL;
    let help = Help {
        title: titled(format!("It is called like this: `{}`", known.written), general.title),
        lesson: Some("a-part-that-talks"),
        ..general
    };
    let change = slip.sheet.change(slip.line, column, end, format!("({rx}, {tx}, {baud})"));
    say_with_line(slip, help, own(vec![change], "First the two pins, then the baud rate."))
}

/// `write!(module, "count {}\r\n", count)` for `module.println("count {}", count)`: the values go into
/// the text, and the text to the port.
pub(super) fn filled_and_sent(
    slip: &Slip,
    from: usize,
    to: usize,
    port: &str,
    word: &str,
    handed: &[String],
) -> Option<Change> {
    let (text, values) = handed.split_first()?;
    let text = text.strip_suffix('"').filter(|text| text.starts_with('"'))?;
    let line_end = if word == "println" { "\\r\\n" } else { "" };
    let mut parts = vec![port.to_string(), format!("{text}{line_end}\"")];
    parts.extend(values.iter().cloned());
    Some(slip.sheet.change(slip.line, from, to, format!("write!({})", parts.join(", "))))
}

/// A call that brings another number of values than it should.
struct Call<'s, 'a> {
    slip: &'s Slip<'a>,
    /// The name as it stands there: `wait_ms`, `Board::start` or `turn_to`. And its last piece.
    name: String,
    word: String,
    /// What stands before the dot: `servo`. Nothing when it stands alone.
    of: String,
    inside: String,
    /// The column behind the closing bracket.
    end: usize,
    handed: Vec<String>,
    takes: usize,
}

impl<'s, 'a> Call<'s, 'a> {
    fn of(slip: &'s Slip<'a>) -> Option<Self> {
        let name = slip.marked();
        let (inside, end) = brackets_at(slip, slip.end_column)?;
        let takes = slip.message.split_once(" takes ")?.1.split(' ').next()?.parse().ok()?;
        let is_asked_of_a_thing = slip.before().ends_with('.');
        let dot = slip.column - usize::from(is_asked_of_a_thing);
        let from = if is_asked_of_a_thing {
            value_before(&slip.bare(), dot).unwrap_or(dot)
        } else {
            dot
        };
        let mut handed = arguments(&inside);
        handed.retain(|value| !value.is_empty());
        Some(Call {
            word: name.rsplit("::").next().unwrap_or(&name).to_string(),
            of: cut(slip.source, from, dot),
            name,
            inside,
            end,
            handed,
            takes,
            slip,
        })
    }

    fn found(&self) -> Option<Found> {
        if let Some(found) = self.a_comma_in_a_number() {
            return Some(found);
        }
        // A function of the sketch may have the name of a word of the libraries.
        if self.of.is_empty() && !self.name.contains("::") && self.slip.sheet.function_line(&self.word).is_some() {
            return self.a_function_of_the_sketch();
        }
        let rules: [&dyn Fn() -> Option<Found>; 22] = [
            &|| bus::with_other_values(self.slip),
            &|| self.a_port_by_its_baud_rate(),
            &|| self.a_part_on_a_port(),
            &|| self.a_pin_of_the_board(),
            &|| self.the_settings_too(),
            &|| self.a_random_number(),
            &|| self.two_ranges(),
            &|| self.asked_of_the_plan(),
            &|| self.a_row_in_brackets(),
            &|| self.a_color_by_its_name(),
            &|| self.a_color_in_one_number(),
            &|| self.nothing_to_hand_over(),
            &|| self.something_to_begin_with(),
            &|| self.a_bus_with_its_speed(),
            &|| self.a_part_from_a_pin(),
            &|| self.a_text_with_places(),
            &|| self.the_biggest_of_a_list(),
            &|| self.pins_into_a_list(),
            &|| self.a_part_takes_its_pin(),
            &|| self.too_many_at_the_end(),
            &|| self.a_word_of_the_libraries(),
            &|| self.a_function_of_the_sketch(),
        ];
        rules.iter().find_map(|rule| rule())
    }

    fn brackets_anew(&self, values: &[String]) -> Change {
        let put = format!("({})", values.join(", "));
        self.slip
            .sheet
            .change(self.slip.line, self.slip.end_column, self.end, put)
    }

    fn kind_of_the_thing(&self) -> Option<&'static str> {
        if self.of.ends_with(".led") {
            return Some("Light");
        }
        if self.of.ends_with(".button") {
            return Some("Button");
        }
        if self.slip.board().is_some_and(|board| board == self.of) {
            return Some("Board");
        }
        let sheet = &self.slip.sheet;
        let made = sheet
            .made(&self.of, self.slip.line)
            .and_then(|made| things::kind_of(&made.value));
        // `let Some(mut screen) = Oled::new(&bus) else {`
        let is_one = |kind: &&'static str| {
            sheet
                .things_of(kind, self.slip.line)
                .iter()
                .any(|(name, _)| *name == self.of)
        };
        let mut kinds = project::KIT_LIBRARIES.iter().map(|library| library.word);
        made.or_else(|| kinds.find(is_one))
    }

    /// The word of the libraries that is called here.
    fn of_the_kit(&self) -> Option<&'static Word> {
        let all = kit_guide::named(&self.word);
        if let Some((owner, _)) = self.name.rsplit_once("::") {
            let owner = owner.rsplit("::").next().unwrap_or(owner);
            return all.into_iter().find(|known| known.owner == owner);
        }
        if self.of.is_empty() {
            return all.into_iter().find(|known| known.kind == Kind::Alone);
        }
        let does: Vec<&'static Word> = all.into_iter().filter(|known| known.kind == Kind::Does).collect();
        match self.kind_of_the_thing() {
            Some(kind) => does.into_iter().find(|known| known.owner == kind),
            // Only one part has this word, so it is that one.
            None => (does.len() == 1).then(|| does[0]),
        }
    }

    /// How a word of the libraries is called, as its own line in the list says it.
    fn called_like_this(&self, known: &'static Word) -> Help {
        let general = words::KIT_CALL;
        let written = known.written.split(" -> ").next().unwrap_or("");
        let steps = if known.kind == Kind::Makes && !known.owner.is_empty() {
            how_it_is_made(self.slip, &known.owner).try_this
        } else {
            let takes = kept(format!("It takes this, in this order: `{written}`."));
            kept_steps(vec![takes, general.try_this[0]])
        };
        Help {
            title: titled(format!("It is called like this: `{written}`"), general.title),
            try_this: steps,
            lesson: if known.owner.is_empty() {
                general.lesson
            } else {
                Some(lesson_of(&known.owner))
            },
            ..general
        }
    }

    /// `wait_ms(1,000)`: the comma stands between two values here.
    fn a_comma_in_a_number(&self) -> Option<Found> {
        let is_digits = |value: &str| !value.is_empty() && value.bytes().all(|letter| letter.is_ascii_digit());
        let mut numbers: Vec<String> = Vec::new();
        for (at, value) in self.handed.iter().enumerate() {
            let hangs_on = at > 0
                && value.len() == 3
                && is_digits(value)
                && is_digits(&self.handed[at - 1])
                && self.inside.contains(&format!("{},{value}", self.handed[at - 1]));
            match numbers.last_mut() {
                Some(last) if hangs_on => last.push_str(value),
                _ => numbers.push(value.clone()),
            }
        }
        if numbers.len() == self.handed.len() || numbers.len() != self.takes {
            return None;
        }
        let mend = own(vec![self.brackets_anew(&numbers)], "The number without its comma.");
        say_with_line(self.slip, words::NO_COMMA, mend)
    }

    /// `random(1, 7)`, as Arduino has it.
    fn a_random_number(&self) -> Option<Found> {
        if self.word != "random" || !self.of.is_empty() {
            return None;
        }
        if self.handed.is_empty() {
            let mend = own(
                vec![self.brackets_anew(&["100".to_string()])],
                "A number from 0 to 99. Change it to what suits you.",
            );
            return say_with_line(self.slip, elsewhere::RANDOM, mend);
        }
        let read = self.slip.read().and_then(|said| self.slip.in_rust(said));
        read.or_else(|| say(elsewhere::RANDOM, Mend::Drop))
    }

    /// `scale(500, 0, 1000, 0, 180)`
    fn two_ranges(&self) -> Option<Found> {
        if self.word != "scale" || !self.of.is_empty() {
            return None;
        }
        let change = match self.handed.as_slice() {
            [value, low, high, to_low, to_high] => {
                let pairs = [
                    value.clone(),
                    format!("({low}, {high})"),
                    format!("({to_low}, {to_high})"),
                ];
                Some(self.brackets_anew(&pairs))
            }
            // The two pairs are there, and something behind them.
            [value, from, to, ..] if from.starts_with('(') && to.starts_with('(') => {
                Some(self.brackets_anew(&[value.clone(), from.clone(), to.clone()]))
            }
            _ => None,
        };
        say_with_line(
            self.slip,
            words::SCALE_IN_PAIRS,
            own_if(change, "The two ranges, each in brackets of its own."),
        )
    }

    /// `Spot::show()`: the plan is asked, and what was meant is a thing made from it.
    fn asked_of_the_plan(&self) -> Option<Found> {
        let (path, _) = self.name.rsplit_once("::")?;
        let kind = path.rsplit("::").next().unwrap_or(path);
        let missing = self.slip.mark_saying("of type `&")?;
        if !missing.label.contains(kind) || self.handed.len() >= self.takes {
            return None;
        }
        let things = self.slip.sheet.things_of(kind, self.slip.line);
        let on_the_board = match kind {
            "Light" => self.slip.board().map(|board| format!("{board}.led")),
            "Button" => self.slip.board().map(|board| format!("{board}.button")),
            _ => None,
        };
        let thing = match things.as_slice() {
            [(only, _)] => Some(only.clone()),
            [] => on_the_board,
            _ => None,
        };
        let shown = thing.clone().unwrap_or_else(|| handle(kind));
        let word_at = self.slip.end_column - self.word.chars().count();
        let change = thing.map(|thing| {
            self.slip
                .sheet
                .change(self.slip.line, self.slip.column, word_at, format!("{thing}."))
        });
        say_with_line(
            self.slip,
            plan_and_thing(kind, &shown),
            own_if(change, "Asked of the thing, not of its plan."),
        )
    }

    /// `color((255, 0, 0))`: one pair of brackets too many. And `color(RED)`, where `RED` stands
    /// for three numbers together.
    fn a_row_in_brackets(&self) -> Option<Found> {
        let [only] = self.handed.as_slice() else {
            return None;
        };
        if self.takes < 2 {
            return None;
        }
        let row_of = |value: &str| {
            let (inside, taken) = bracketed(value).filter(|_| value.starts_with(['(', '[']))?;
            let values = arguments(&inside);
            (values.len() == self.takes && taken == value.chars().count()).then_some(values)
        };
        let (values, says) = match row_of(only) {
            Some(values) => (values, "One pair of brackets is enough."),
            None => {
                let made = self.slip.sheet.made(only, self.slip.line).filter(|_| is_a_name(only))?;
                row_of(&made.value)?;
                let parts = (0..self.takes).map(|place| format!("{only}.{place}")).collect();
                (parts, "The numbers that stand together, one by one.")
            }
        };
        let help = self.called_like_this(self.of_the_kit()?);
        say_with_line(self.slip, help, own(vec![self.brackets_anew(&values)], says))
    }

    /// `color("red")`
    fn a_color_by_its_name(&self) -> Option<Found> {
        let [only] = self.handed.as_slice() else {
            return None;
        };
        if self.word != "color" {
            return None;
        }
        let numbers = asks::color_of(&unquoted(only)?.to_lowercase()).map(str::to_string);
        let help = self.called_like_this(self.of_the_kit()?);
        let change = numbers.map(|numbers| self.brackets_anew(&[numbers]));
        say_with_line(
            self.slip,
            help,
            own_if(change, "Red, green and blue, each from 0 to 255."),
        )
    }

    /// `color(0xFF8800)`: one number for all three, as the web writes it.
    fn a_color_in_one_number(&self) -> Option<Found> {
        let [only] = self.handed.as_slice() else {
            return None;
        };
        let digits = only
            .strip_prefix("0x")
            .filter(|digits| digits.len() == 6 && self.word == "color")?;
        let number = u32::from_str_radix(digits, 16).ok()?;
        let parts = [number >> 16, (number >> 8) & 255, number & 255].map(|part| part.to_string());
        let help = self.called_like_this(self.of_the_kit()?);
        let mend = own(
            vec![self.brackets_anew(&parts)],
            "Red, green and blue, each from 0 to 255.",
        );
        say_with_line(self.slip, help, mend)
    }

    /// `Stepper::new(PIN_A, PIN_B, PIN_C, PIN_D)`: a motor takes its four pins as one list, and a
    /// keypad takes two of them.
    fn pins_into_a_list(&self) -> Option<Found> {
        let known = self.of_the_kit().filter(|known| known.kind == Kind::Makes)?;
        if !known.written.contains("[Pin; ") {
            return None;
        }
        let lists = pins::in_its_lists(known, &self.handed);
        let mend = lists.map_or(Mend::Drop, |lists| {
            own(
                vec![self.brackets_anew(&lists)],
                "The same pins, in the lists it takes.",
            )
        });
        let has_a_list = self.handed.iter().any(|value| value.starts_with('['));
        let help = if has_a_list {
            self.called_like_this(known)
        } else {
            pins::a_list_for(&known.owner, words::LIST_IN_SQUARE_BRACKETS)
        };
        say_with_line(self.slip, help, mend)
    }

    /// `Servo::new(board.output(5), 50)`, `Button::at(board, 5)`: the pin is all it takes. Of two
    /// pins with names nobody can tell which one is meant.
    fn a_part_takes_its_pin(&self) -> Option<Found> {
        let known = self
            .of_the_kit()
            .filter(|known| known.kind == Kind::Makes && self.takes == 1)?;
        if !known.written.contains("(pin: Pin)") {
            return None;
        }
        let named = self
            .handed
            .iter()
            .filter(|value| things::is_a_pins_name(self.slip, value));
        if named.count() > 1 {
            return say(self.called_like_this(known), Mend::Drop);
        }
        let pin = self
            .handed
            .iter()
            .find_map(|value| as_a_pin_of_a_part(self.slip, pins::number_asked_for(value).unwrap_or(value)))?;
        let mend = own(vec![self.brackets_anew(&[pin])], "The pin it hangs on is all it takes.");
        say_with_line(self.slip, self.called_like_this(known), mend)
    }

    /// `Output::new(peripherals.GPIO8, Level::Low)` of the chip's own crate: its settings are missing.
    fn the_settings_too(&self) -> Option<Found> {
        let settings = ["OutputConfig", "InputConfig"]
            .into_iter()
            .find(|kind| self.slip.mark_saying(kind).is_some())?;
        let is_there = self.slip.sheet.has(settings);
        let path = if is_there {
            settings.to_string()
        } else {
            format!("esp_hal::gpio::{settings}")
        };
        let mut values = self.handed.clone();
        values.push(format!("{path}::default()"));
        let change = (values.len() == self.takes).then(|| self.brackets_anew(&values));
        say_with_line(
            self.slip,
            words::SETTINGS_TOO,
            own_if(change, "The settings as they are for most."),
        )
    }

    /// `board.led.on(500)`, `milsec(5)` and `Board::start(8)`.
    fn nothing_to_hand_over(&self) -> Option<Found> {
        if self.takes != 0 {
            return None;
        }
        let known = self.of_the_kit();
        let is_the_start = known.is_some_and(|known| known.owner == "Board") && self.word == "start";
        if is_the_start && self.slip.board().is_some() {
            return say(words::STARTED_ALREADY, Mend::Drop);
        }
        // `far.abs(1)`: a word of Rust itself, behind a dot.
        let is_of_rust = !self.of.is_empty() && self.slip.sheet.function_line(&self.word).is_none();
        if known.is_none() && !is_of_rust {
            return None;
        }
        let general = words::TAKES_NOTHING;
        let title = format!("`{}` takes nothing between its brackets", self.word);
        let help = Help {
            title: titled(title, general.title),
            ..general
        };
        say_with_line(
            self.slip,
            help,
            own(vec![self.brackets_anew(&[])], "The brackets stay, and stay empty."),
        )
    }

    /// `servo.turn_to(90)`, `board.i2c()` and `wait_ms()`: what is missing, with a value to begin with.
    fn something_to_begin_with(&self) -> Option<Found> {
        let known = self.of_the_kit()?;
        let (_, _, all, says) = TO_BEGIN_WITH
            .iter()
            .find(|(owner, word, ..)| known.owner == *owner && known.name == *word)?;
        let numbers = self.slip.sheet.numbers(self.slip.line);
        let is_a_number = |value: &String| value.parse::<i64>().is_ok() || numbers.contains(value);
        let fits_in_front = match self.word.as_str() {
            "i2c" => self.handed.first().is_none_or(|pin| pin == "SDA"),
            "color" => self.handed.iter().all(is_a_number),
            _ => true,
        };
        if self.handed.len() >= all.len() || !fits_in_front {
            return None;
        }
        let missing = all.iter().skip(self.handed.len()).map(|value| value.to_string());
        let values: Vec<String> = self.handed.iter().cloned().chain(missing).collect();
        say_with_line(
            self.slip,
            self.called_like_this(known),
            own(vec![self.brackets_anew(&values)], *says),
        )
    }

    /// `board.serial(9600)`: the pins of the port are missing, and not the baud rate.
    fn a_port_by_its_baud_rate(&self) -> Option<Found> {
        let known = self.of_the_kit().filter(|known| known.owner == "Board" && known.name == "serial")?;
        let [baud] = self.handed.as_slice() else {
            return None;
        };
        whole_of(baud).filter(|baud| *baud > i64::from(things::LAST_PIN))?;
        let change = self.brackets_anew(&["RX".to_string(), "TX".to_string(), baud.clone()]);
        let says = "`RX` and `TX` are a serial port on every board: the first listens, the second sends.";
        say_with_line(self.slip, self.called_like_this(known), own(vec![change], says))
    }

    /// `Gps::new(RX, TX)`: a part that talks over a serial port gets the port, and the port the pins.
    fn a_part_on_a_port(&self) -> Option<Found> {
        let known = self
            .of_the_kit()
            .filter(|known| known.kind == Kind::Makes && known.written.contains("(port: Serial)"))?;
        let board = self.slip.board()?;
        let bare = |value: &String| pins::number_asked_for(value).unwrap_or(value).to_string();
        let (pins, baud) = match self.handed.as_slice() {
            [] => (["RX".to_string(), "TX".to_string()], "9600"),
            [rx, tx] => ([bare(rx), bare(tx)], "9600"),
            [rx, tx, baud] if whole_of(baud).is_some() => ([bare(rx), bare(tx)], baud.as_str()),
            _ => return say(self.called_like_this(known), Mend::Drop),
        };
        let port = format!("{board}.serial({}, {}, {baud})", pins[0], pins[1]);
        let mend = own(vec![self.brackets_anew(&[port])], "The board makes the port from the two pins.");
        say_with_line(self.slip, self.called_like_this(known), mend)
    }

    /// `board.i2c(SDA, SCL, 100)`: how fast the bus runs is told on a line of its own.
    fn a_bus_with_its_speed(&self) -> Option<Found> {
        let known = self.of_the_kit()?;
        let [data, clock, speed] = self.handed.as_slice() else {
            return None;
        };
        if known.owner != "Board" || self.word != "i2c" {
            return None;
        }
        let help = self.called_like_this(known);
        let given = whole_of(speed).unwrap_or(0);
        let kilohertz = if given >= 1_000 { given / 1_000 } else { given };
        let brackets = self.brackets_anew(&[data.clone(), clock.clone()]);
        if kilohertz == 100 {
            let mend = own(vec![brackets], "It runs with 100 kilohertz from the start.");
            return say_with_line(self.slip, help, mend);
        }
        let source = self.slip.source;
        let made = source
            .trim_start()
            .strip_prefix("let ")
            .and_then(|rest| rest.split('=').next());
        let name = made.map(|name| name.trim().trim_start_matches("mut ").trim().to_string());
        let ends_here = cut(source, self.end, usize::MAX).trim() == ";";
        let next = name
            .filter(|name| is_a_name(name) && ends_here && (1..=400).contains(&kilohertz))
            .map(|name| {
                let line = format!("{}{name}.speed({kilohertz});", set_in_of(source));
                self.slip.sheet.before_line(self.slip.line + 1, &line)
            });
        let changes = next.map_or_else(Vec::new, |next| vec![brackets, next]);
        say(
            help,
            own(changes, "How fast it runs is told on a line of its own, in kilohertz."),
        )
    }

    /// `board.output()`: which pin that shall be, nothing says.
    fn a_pin_of_the_board(&self) -> Option<Found> {
        let known = self.of_the_kit().filter(|known| known.owner == "Board")?;
        let measures = self.word == "analog";
        let is_one = measures || matches!(self.word.as_str(), "pin" | "output" | "input" | "input_pullup");
        if !is_one || !self.handed.is_empty() {
            return None;
        }
        let pin = things::free_pins(self.slip, measures, 1, |_| true);
        let mend = pin.map_or(Mend::Drop, |pin| {
            let says = "That pin is free on every board. Change it to where yours hangs.";
            own(vec![self.brackets_anew(&pin)], says)
        });
        say_with_line(self.slip, self.called_like_this(known), mend)
    }

    /// `Servo::new()` and `Ultrasonic::new(TRIG)`: the pin it hangs on is missing, or one of them.
    fn a_part_from_a_pin(&self) -> Option<Found> {
        let known = self.of_the_kit().filter(|known| known.kind == Kind::Makes)?;
        let taken = pins::pins_of(known);
        let goes_on_pins = !taken.is_empty() && taken.iter().all(|pins| *pins == 1);
        let is_one_missing = self.handed.is_empty() || goes_on_pins && self.handed.len() < taken.len();
        if !is_one_missing {
            return None;
        }
        let slip = self.slip;
        let mend = if goes_on_pins {
            self.the_missing_pins(known, taken.len())
                .map(|(values, says)| (self.brackets_anew(&values), says))
        } else {
            let hangs_on_a_bus = known.written.contains("(bus: ");
            let buses = slip.sheet.things_of("I2c", slip.line);
            match buses.as_slice() {
                [(bus, _)] if hangs_on_a_bus && self.takes == 1 => Some((
                    self.brackets_anew(&[format!("&{bus}")]),
                    "It hangs on the wires of the bus.",
                )),
                _ => None,
            }
        };
        let mend = mend.map_or(Mend::Drop, |(change, says)| own(vec![change], says));
        say_with_line(slip, self.called_like_this(known), mend)
    }

    /// The pins of a part, with those that are missing: first the ones the sketch has names for,
    /// and only when no such name is left the ones that are free on every board.
    fn the_missing_pins(&self, known: &Word, wanted: usize) -> Option<(Vec<String>, &'static str)> {
        let slip = self.slip;
        let handed = &self.handed;
        let missing = wanted - handed.len();
        let is_a_pins_number = |value: &String| value.parse::<u8>().is_ok_and(|number| number <= things::LAST_PIN);
        if !handed
            .iter()
            .all(|value| is_a_pins_number(value) || things::is_a_pins_name(slip, value))
        {
            return None;
        }
        // Written like the ones that stand there.
        let by_the_board = match handed.first() {
            Some(first) => first.contains(".pin("),
            None => slip.board().is_some(),
        };
        let as_there = |pin: &String| match slip.board() {
            Some(board) if by_the_board => Some(format!("{board}.pin({pin})")),
            _ => (!by_the_board && slip.is_started()).then(|| pin.clone()),
        };
        let with = |others: &[String]| {
            let others: Option<Vec<String>> = others.iter().map(as_there).collect();
            Some(handed.iter().cloned().chain(others?).collect::<Vec<String>>())
        };
        let waiting = things::pins_waiting(slip);
        if waiting.is_empty() {
            let free = |pin: &&&str| {
                things::is_free_everywhere(slip, pin) && !handed.iter().any(|value| value.contains(**pin))
            };
            let four = ["PIN_A", "PIN_B", "PIN_C", "PIN_D"];
            let others: Vec<String> = four
                .iter()
                .filter(free)
                .take(missing)
                .map(|pin| pin.to_string())
                .collect();
            let says = if missing == 1 {
                "That pin is free on every board. Change it to where yours hangs."
            } else {
                "Those pins are free on every board. Change them to where yours hang."
            };
            return with(&others)
                .filter(|values| values.len() == wanted)
                .map(|values| (values, says));
        }
        // The names say which leg each is for, or only one is left.
        let by_its_leg = || {
            let named = things::pins_for_its_legs(slip, &known.owner, wanted)?;
            let (first, others) = named.split_at(handed.len());
            let number = |value: &String| pins::number_asked_for(value).unwrap_or(value).to_string();
            let agrees = first.iter().zip(handed).all(|(named, handed)| *named == number(handed));
            (agrees && others.iter().all(|pin| waiting.contains(pin))).then(|| others.to_vec())
        };
        let the_only_one = || {
            let [pin] = waiting.as_slice() else {
                return None;
            };
            (missing == 1 && things::may_be_for(pin, &known.owner)).then(|| vec![pin.clone()])
        };
        let others = by_its_leg().or_else(the_only_one)?;
        with(&others).map(|values| (values, "The sketch has a name for it already."))
    }

    /// `screen.print("{} cm", far)`: a display takes a text that is finished. And so does a serial
    /// port, but `write!` fills the braces of a text and sends it there.
    fn a_text_with_places(&self) -> Option<Found> {
        let has_places = self.handed.len() > 1 && self.handed[0].starts_with('"') && self.handed[0].contains('{');
        if !has_places || self.of.is_empty() {
            return None;
        }
        if matches!(self.word.as_str(), "print" | "println") && self.kind_of_the_thing() == Some("Serial") {
            let from = value_before(&self.slip.bare(), self.slip.column - 1)?;
            let change = filled_and_sent(self.slip, from, self.end, &self.of, &self.word, &self.handed)?;
            let mend = own(vec![change], "`write!` fills the braces, as `println!` does.");
            return say_with_line(self.slip, words::PORT_TAKES_ONE, mend);
        }
        (self.word == "print")
            .then(|| say(elsewhere::SPRINTF, Mend::Drop))
            .flatten()
    }

    /// `list.max()` asks a list as if it were one number.
    fn the_biggest_of_a_list(&self) -> Option<Found> {
        if !matches!(self.word.as_str(), "max" | "min") || !self.handed.is_empty() {
            return None;
        }
        let made = self.slip.sheet.made(&self.of, self.slip.line)?;
        if !made.value.starts_with('[') {
            return None;
        }
        let which = if self.word == "max" { "biggest" } else { "smallest" };
        let change = self.slip.at_mark(format!("iter().{}", self.word));
        let mend = own(
            vec![change],
            format!("The {which} one, or nothing when the list is empty."),
        );
        say_with_line(self.slip, words::WALK_ALONG, mend)
    }

    /// `servo.turn_to(90, 500, 1)`: it takes the first ones as they stand, and what is behind
    /// them is too many.
    fn too_many_at_the_end(&self) -> Option<Found> {
        const LABEL: &str = "unexpected argument";
        let known = self.of_the_kit()?;
        let extra: Vec<&str> = self
            .slip
            .marks
            .iter()
            .filter_map(|mark| mark.label.split_once(LABEL))
            .map(|(_, rest)| rest)
            .collect();
        let is_behind = |rest: &&str| {
            let number = rest
                .trim_start()
                .strip_prefix('#')
                .map(|number| number.split(' ').next().unwrap_or(""));
            number.map_or(self.handed.len() == 1, |number| {
                number.parse().is_ok_and(|number: usize| number > self.takes)
            })
        };
        if extra.is_empty() || !extra.iter().all(is_behind) || self.handed.len() <= self.takes {
            return None;
        }
        let change = self.brackets_anew(&self.handed[..self.takes]);
        say_with_line(
            self.slip,
            self.called_like_this(known),
            own(vec![change], "What is too many is gone."),
        )
    }

    fn a_word_of_the_libraries(&self) -> Option<Found> {
        let known = self.of_the_kit()?;
        say(self.called_like_this(known), Mend::Drop)
    }

    fn a_function_of_the_sketch(&self) -> Option<Found> {
        let general = words::HOW_MANY;
        let line = self.slip.sheet.function_line(&self.word)?;
        let first = self.slip.sheet.line(line).trim();
        if !is_readable(first) {
            return say(general, Mend::Drop);
        }
        let step = format!("Its first line is `{first}`: bring what stands between those brackets, in that order.");
        let help = Help {
            title: titled(format!("`{}` takes another number of values", self.word), general.title),
            try_this: kept_steps(vec![kept(step)]),
            ..general
        };
        say(help, Mend::Drop)
    }
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_main, in_the_loop, lead_to, ByHand};

    #[test]
    fn a_line_goes_that_gives_a_name_what_it_holds_already() {
        let moved = |first: &str, second: &str| {
            let sketch = in_main(&format!("    {first}\n    {second}\n    loop {{}}\n"));
            error("E0382", "use of moved value: `board.led`", &sketch)
                .labels(&["value used here after move", "value moved here"])
        };
        for second in [
            "led = «board.led»;",
            "let led = «board.led»;",
            "let mut led = «board.led»; // the light",
        ] {
            let slip = moved("let mut led = ‹board.led›;", second);
            assert_eq!(slip.after(), in_main("    let mut led = board.led;\n    loop {}\n"));
            assert_eq!(slip.title(), "`led` holds it already");
        }
        // Another name would have to share it, and that is another matter.
        let slip = moved("let mut led = ‹board.led›;", "let mut lamp = «board.led»;");
        assert_ne!(slip.title(), "`led` holds it already");
        assert!(slip.after().contains("lamp"), "{}", slip.after());
    }

    fn a_call(message: &str, labels: &[&str], line: &str) -> ByHand {
        error("E0061", message, &in_the_loop(line)).labels(labels)
    }

    #[test]
    fn values_too_many_at_the_end_go() {
        let four = "this method takes 3 arguments but 4 arguments were supplied";
        lead_to(&[
            (
                a_call(
                    four,
                    &["", "unexpected argument #4 of type `{integer}`"],
                    "board.led.«color»(255, 0, 0, ‹9›);",
                ),
                &["board.led.color(255, 0, 0);"],
            ),
            (
                a_call(
                    "this function takes 1 argument but 2 arguments were supplied",
                    &["", "unexpected argument #2 of type `{integer}`"],
                    "«wait_ms»(500, ‹1000›);",
                ),
                &["wait_ms(500);"],
            ),
            // The one too many stands in front, so the last one is not it.
            (
                a_call(
                    four,
                    &["", "unexpected argument #1 of type `&'static str`"],
                    "board.led.«color»(‹\"red\"›, 255, 0, 0);",
                ),
                &[],
            ),
        ]);
    }

    /// Every word in the table is one of the libraries, and gets as many values as it takes.
    #[test]
    fn what_a_word_begins_with_fits_the_word() {
        for (owner, word, values, says) in super::TO_BEGIN_WITH {
            let known = super::kit_guide::named(word)
                .into_iter()
                .find(|known| known.owner == *owner);
            let known = known.unwrap_or_else(|| panic!("{owner} has no {word}"));
            assert_eq!(super::calls::takes(known), values.len(), "{owner} {word}");
            assert!(says.ends_with('.'), "{owner} {word}: {says}");
        }
        let missing = |line: &str| a_call("this method takes 2 arguments but 1 argument was supplied", &[], line);
        let line = "if let Some(mut screen) = Lcd::new(&bus) {\n    screen.«go_to»(0);\n}";
        assert_eq!(missing(line).lines(), ["screen.go_to(0, 0);"]);
    }

    #[test]
    fn what_a_word_cannot_take_goes() {
        let much = |line: &str| a_call("this method takes 0 arguments but 1 argument was supplied", &[], line);
        assert_eq!(much("if far.«abs»(1) < 500 {}").lines(), ["if far.abs() < 500 {}"]);
        let message = "this function takes 3 arguments but 4 arguments were supplied";
        assert_eq!(
            a_call(message, &[], "let far = «scale»(5, (0, 1000), (0, 180), 1);").lines(),
            ["let far = scale(5, (0, 1000), (0, 180));"]
        );
    }

    #[test]
    fn the_board_is_told_which_pin() {
        let empty = |line: &str| a_call("this method takes 1 argument but 0 arguments were supplied", &[], line);
        lead_to(&[
            (
                empty("let mut relay = board.«output»();"),
                &["let mut relay = board.output(PIN_A);"],
            ),
            (
                empty("let mut knob = board.«analog»();"),
                &["let mut knob = board.analog(ANALOG);"],
            ),
        ]);
    }

    #[test]
    fn one_sign_gives_a_value_and_two_ask() {
        let slip = error(
            "E0070",
            "invalid left-hand side of assignment",
            &in_the_loop("let is_down = level «=» 0;"),
        );
        assert_eq!(slip.lines(), ["let is_down = level == 0;"]);
    }

    #[test]
    fn a_number_gets_a_kind_with_room_for_it_where_nothing_stands_against_it() {
        let too_big = |below: &str| {
            error(
                "overflowing_literals",
                "literal out of range for `u8`",
                &in_the_loop(&format!("let pause: u8 = «500»;\n{below}")),
            )
        };
        lead_to(&[
            (too_big("println!(\"{}\", pause);"), &["let pause: u32 = 500;"]),
            (too_big("wait_ms(pause as u32);"), &["let pause: u32 = 500;"]),
            (
                too_big("if pause > 200 {\n    wait_ms(pause as u64);\n}"),
                &["let pause: u32 = 500;"],
            ),
            // Turned into a smaller kind it would be another number again.
            (too_big("board.led.color(pause as u8, 0, 0);"), &[]),
            // Handed on as it is, it has to stay what it is.
            (too_big("board.led.color(pause, 0, 0);"), &[]),
        ]);
    }
}
