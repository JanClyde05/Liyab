//! Numbers with their unit: `wait_ms(500ms);`, `servo.turn_to(90°, 500);`, `let level = 50%;`.

use super::*;
use Measure::{Current, Frequency, Length, Plain, Time, Voltage};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Measure {
    Time,
    Length,
    Voltage,
    Current,
    Frequency,
    /// Percent, degrees and thousands: a number like any other.
    Plain,
}

/// What is measured, and how many of the smallest parts there are in one.
type Unit = (Measure, u64);

const MICROSECONDS: Unit = (Time, 1);
const MILLISECONDS: Unit = (Time, 1_000);
const SECONDS: Unit = (Time, 1_000_000);
const THOUSANDS: Unit = (Plain, 1_000);

const UNITS: [(&[&str], Unit); 18] = [
    (
        &[
            "us",
            "µs",
            "μs",
            "usec",
            "usecs",
            "micros",
            "microsec",
            "microsecs",
            "microsecond",
            "microseconds",
        ],
        MICROSECONDS,
    ),
    (
        &[
            "ms",
            "msec",
            "msecs",
            "milsec",
            "millis",
            "millisec",
            "millisecs",
            "millisecond",
            "milliseconds",
        ],
        MILLISECONDS,
    ),
    (&["s", "sec", "secs", "second", "seconds"], SECONDS),
    (&["min", "mins", "minute", "minutes"], (Time, 60_000_000)),
    (&["mm", "millimeter", "millimeters"], (Length, 1)),
    (&["cm", "centimeter", "centimeters"], (Length, 10)),
    (&["m", "meter", "meters"], (Length, 1_000)),
    (&["uV", "µV", "μV"], (Voltage, 1)),
    (&["mV", "millivolt", "millivolts"], (Voltage, 1_000)),
    (&["V", "volt", "volts"], (Voltage, 1_000_000)),
    (&["uA", "µA", "μA"], (Current, 1)),
    (&["mA", "milliamp", "milliamps"], (Current, 1_000)),
    (&["A", "amp", "amps"], (Current, 1_000_000)),
    (&["Hz", "hz", "hertz"], (Frequency, 1)),
    (&["kHz", "khz"], (Frequency, 1_000)),
    (&["MHz"], (Frequency, 1_000_000)),
    (&["%", "°", "deg", "degree", "degrees", "percent"], (Plain, 1)),
    (&["k", "K"], THOUSANDS),
];

/// What a call counts in: its name, which of its values, and the unit.
const COUNTED: [(&[&str], usize, Unit); 10] = [
    (
        &[
            "wait_ms",
            "ms",
            "set_ms",
            "delay_ms",
            "delay_millis",
            "from_millis",
            "after_millis",
            "code",
        ],
        0,
        MILLISECONDS,
    ),
    (&["turn_to", "tone"], 1, MILLISECONDS),
    (&["wait_us", "delay_us", "from_micros"], 0, MICROSECONDS),
    (&["step", "pulse_us", "wait_for"], 1, MICROSECONDS),
    (&["from_secs"], 0, SECONDS),
    (&["tone"], 0, (Frequency, 1)),
    (&["speed"], 0, (Frequency, 1_000)),
    (
        &["turn_to", "turn", "brightness", "write", "random", "color"],
        0,
        (Plain, 1),
    ),
    (&["color"], 1, (Plain, 1)),
    (&["color"], 2, (Plain, 1)),
];

/// How a name ends that says what it counts in.
const ENDINGS: [(&str, Unit); 15] = [
    ("_ms", MILLISECONDS),
    ("_us", MICROSECONDS),
    ("_s", SECONDS),
    ("_cm", (Length, 10)),
    ("_mm", (Length, 1)),
    ("_mv", (Voltage, 1_000)),
    ("_ma", (Current, 1_000)),
    ("_hz", (Frequency, 1)),
    ("_khz", (Frequency, 1_000)),
    ("milVolts", (Voltage, 1_000)),
    ("microVolts", (Voltage, 1)),
    ("milAmps", (Current, 1_000)),
    ("microAmps", (Current, 1)),
    ("milsec", MILLISECONDS),
    ("microsec", MICROSECONDS),
];

struct Measured {
    /// The piece behind the number and its unit.
    behind: usize,
    digits: String,
    unit: Unit,
}

/// The unit a word stands for. Short ones only as they are written: `mV` is no `MV`.
fn unit_of(name: &str) -> Option<Unit> {
    let is_long = name.chars().count() > 2;
    let is_it = |known: &&str| *known == name || is_long && known.eq_ignore_ascii_case(name);
    UNITS
        .iter()
        .find(|(names, _)| names.iter().any(is_it))
        .map(|(_, unit)| *unit)
}

/// A number with its unit, when one begins here.
fn measured(line: &Written, at: usize) -> Option<Measured> {
    if !line.is(at, Is::Number) {
        return None;
    }
    let word = line.word(at);
    let is_no_digit = |letter: char| !letter.is_ascii_digit() && !matches!(letter, '_' | '.');
    let (digits, glued) = word.split_at(word.find(is_no_digit).unwrap_or(word.len()));
    let digits = digits.trim_end_matches('_').to_string();
    if !glued.is_empty() {
        let unit = unit_of(glued)?;
        return Some(Measured {
            behind: at + 1,
            digits,
            unit,
        });
    }
    let behind = match line.word(at + 1) {
        "°" if line.word(at + 2) == "C" => at + 3,
        "%" | "°" => at + 2,
        _ if line.is(at + 1, Is::Word) => at + 2,
        _ => return None,
    };
    let unit = unit_of(line.word(at + 1))?;
    let ends_here = matches!(
        line.word(behind),
        "" | ")" | "," | ";" | "]" | "}" | "{" | "&&" | "||" | ":"
    ) || line.is_one_of(behind, &["and", "or", "then", "do"]);
    ends_here.then_some(Measured { behind, digits, unit })
}

/// The call a piece is handed over to, and which of its values it is.
fn call_around<'l>(line: &'l Written, at: usize) -> Option<(&'l str, usize)> {
    let mut depth = 0usize;
    let mut place = 0;
    for before in (0..at).rev() {
        match line.word(before) {
            ")" | "]" | "}" => depth += 1,
            "(" if depth == 0 => {
                let name = before.checked_sub(1).filter(|name| line.is(*name, Is::Word))?;
                return Some((line.word(name), place));
            }
            "[" | "{" if depth == 0 => return None,
            "(" | "[" | "{" => depth -= 1,
            "," if depth == 0 => place += 1,
            _ => {}
        }
    }
    None
}

/// What is counted here: the call it is handed to says it, or a name on the line.
fn wanted(line: &Written, at: usize) -> Option<Unit> {
    if let Some((called, place)) = call_around(line, at) {
        let counted = COUNTED
            .iter()
            .find(|(names, which, _)| *which == place && names.contains(&called));
        if let Some((_, _, unit)) = counted {
            return Some(*unit);
        }
    }
    let said_by = |name: &str| {
        ENDINGS
            .iter()
            .find(|(ending, _)| name.ends_with(*ending))
            .map(|(_, unit)| *unit)
    };
    let mut nearest = (0..at)
        .rev()
        .chain(at + 1..line.count())
        .filter(|at| line.is(*at, Is::Word));
    nearest.find_map(|at| said_by(line.word(at)))
}

/// The number as it has to stand here. Nothing when it would not be a whole one.
fn counted_in(measured: &Measured, wanted: Option<Unit>) -> Option<String> {
    let (measure, parts) = measured.unit;
    let is_free = wanted.is_none();
    let (_, wanted) = match wanted {
        _ if measured.unit == THOUSANDS => (Plain, 1),
        Some(unit) if unit.0 == measure => unit,
        Some(_) => return None,
        // Nothing says what is counted. The small units can stay away without harm.
        None => match measured.unit {
            (Time | Voltage | Current, 1 | 1_000) | (Length, 1 | 10) | (Frequency | Plain, 1) => measured.unit,
            _ => return None,
        },
    };
    if parts == wanted && (is_free || !measured.digits.contains('.')) {
        return Some(measured.digits.clone());
    }
    let digits = measured.digits.replace('_', "");
    let (whole, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
    let number: u128 = format!("{whole}{fraction}").parse().ok()?;
    let number = number.checked_mul(u128::from(parts))?;
    let below = 10u128
        .checked_pow(fraction.len() as u32)?
        .checked_mul(u128::from(wanted))?;
    number.is_multiple_of(below).then(|| in_groups(number / below))
}

/// `10_000` for ten thousand.
fn in_groups(number: u128) -> String {
    let digits = number.to_string();
    if digits.len() < 5 {
        return digits;
    }
    let mut anew = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            anew.push('_');
        }
        anew.push(digit);
    }
    anew
}

pub(super) fn unit_behind(line: &Written) -> Option<Anew> {
    let mut puts = Vec::new();
    let mut at = 0;
    while at < line.count() {
        let Some(measured) = measured(line, at) else {
            at += 1;
            continue;
        };
        let Some(number) = counted_in(&measured, wanted(line, at)) else {
            return only_words(words::UNIT_BEHIND);
        };
        puts.push(line.put(at, measured.behind, number));
        at = measured.behind;
    }
    several(
        line,
        words::UNIT_BEHIND,
        puts,
        "The number stands alone, as this place counts.",
    )
}
