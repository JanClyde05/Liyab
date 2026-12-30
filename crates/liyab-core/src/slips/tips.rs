//! What builds, and still stops the board or does something else than it says.
//!
//! The compiler is content with a sketch that gives one pin to two parts, that makes a servo anew in
//! every round, or that measures on a pin that cannot. The board is not: the program stops at that
//! line, and says why in the serial monitor, where a beginner does not look. A light that goes on
//! and off with nothing between is no error anywhere, and nobody sees it blink.
//!
//! So a sketch that has built is read once more, and what is sure to go wrong is said before it goes
//! to the board. Sure is the word: every program of the lessons, the examples and the recipes is read
//! by the same rules in a test, and not one may get a tip. The words of the message are those the
//! board itself would write.

use super::kinds::whole_of;
use super::pins::{self, without_its_kind};
use super::sketch::{arguments, bracketed, names_in};
use super::things::kind_of;
use super::*;
use crate::boards::{pin_number, Board, Family};

/// What a pin has to be able to do for what it is given out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Job {
    /// Listen, or something that is not seen here: every pin can.
    Listens,
    Drives,
    /// Held high by a resistor inside the chip.
    HeldHigh,
    Measures,
}

/// The words of the board that give pins out, and what each of the pins has to do. The baud rate
/// of a serial port is no pin.
const GIVES_OUT: [(&str, &[Job]); 8] = [
    ("output", &[Job::Drives]),
    ("input", &[Job::Listens]),
    ("input_pullup", &[Job::HeldHigh]),
    ("pin", &[Job::Listens]),
    ("analog", &[Job::Measures]),
    ("pwm", &[Job::Drives]),
    ("serial", &[Job::Listens, Job::Drives]),
    ("i2c", &[Job::Drives, Job::Drives]),
];
/// The same for parts that are made from one pin.
const PART_DOES: [(&str, Job); 7] = [
    ("Light::at(", Job::Drives),
    ("Pwm::at(", Job::Drives),
    ("Servo::new(", Job::Drives),
    ("Buzzer::new(", Job::Drives),
    ("Dht::new(", Job::Drives),
    ("Strip::new(", Job::Drives),
    ("Button::at(", Job::HeldHigh),
];
/// Words that let time pass, or wait for something: a loop that has one is no race.
const LETS_TIME_PASS: [&str; 17] = [
    "wait_ms", "wait_us", "wait", "milsec", "microsec", "is_due", "heard", "turn_to", "play", "tone", "beep", "read",
    "delay", "block", "ramp_to", "ask", "fill",
];

/// A pin that the sketch takes: on which line, where in it, and how it is written.
struct Claim {
    line: usize,
    column: usize,
    value: String,
    number: u8,
    job: Job,
}

/// The first of what is sure to go wrong with a sketch that builds, and the rest behind it.
pub fn of(text: &str, board: &Board) -> Vec<Diagnostic> {
    if !project::uses_kit(text) || syn::parse_file(text).is_err() {
        return Vec::new();
    }
    let known = Known::of(text);
    let sheet = Sheet::of(&known);
    let claims = claims_of(&sheet, board);
    let mut found = started_twice(&sheet);
    found.extend(on_pins_that_cannot(&claims, &sheet, board));
    found.extend(made_again(&claims, &sheet));
    found.extend(taken_twice(&claims, &sheet, board));
    found.extend(no_serial_port(&sheet, board));
    found.extend(more_than_all(&sheet, board));
    found.extend(minus_behind_equals(&sheet));
    found.extend(too_fast(&sheet));
    found.extend(never_shown(&sheet));
    found.sort_by_key(|tip| (tip.line, tip.column));
    // One line, one tip: the first thing that stops it is what counts.
    found.dedup_by_key(|tip| tip.line);
    found
}

/// A tip as a warning of the compiler looks, so that everything that shows one shows it too.
fn tip(sheet: &Sheet, place: (usize, usize, usize), message: String, help: Help, fix: Option<Fix>) -> Diagnostic {
    let (line, column, end_column) = place;
    let source = sheet.line(line).to_string();
    Diagnostic {
        level: Level::Warning,
        code: None,
        rendered: format!("{}{message}\n --> line {line}\n  | {}", crate::runner::LIAS_OWN, source.trim_end()),
        message,
        line,
        column,
        end_line: line,
        end_column,
        label: String::new(),
        help: Vec::new(),
        in_sketch: true,
        one_primary: true,
        fix,
        said: Some(help),
    }
}

// ------------------------------------------------------------------------- the pins that are taken

/// The number of a pin as a sketch writes it: `5`, `PIN_A`, or a constant of its own for one.
fn number_of(sheet: &Sheet, board: &Board, value: &str, line: usize) -> Option<u8> {
    let value = without_its_kind(value);
    if let Ok(number) = value.parse::<u8>() {
        return Some(number);
    }
    if let Some(made) = sheet.made(value, line) {
        let is_fixed = made.word == "const" || made.word == "let" && !sheet.bare(made.line).contains("let mut ");
        return made.value.trim().parse().ok().filter(|_| is_fixed);
    }
    let of_the_board = match value {
        "LED" => board.led.map(|led| led.pin),
        "BUTTON" => board.button,
        // An STM32 has names for its pins, and they are the ones a sketch writes: `PA3`.
        name if board.family == Family::Stm32 && name.starts_with('P') && pin_number(name).is_some() => Some(name),
        _ => board.wires()?.list().into_iter().find(|(job, _)| *job == value).map(|(_, pin)| pin),
    };
    pin_number(of_the_board?)
}

/// Every pin that is taken in `main`, by the board or for a part.
fn claims_of(sheet: &Sheet, board: &Board) -> Vec<Claim> {
    let Some((first, last)) = sheet.main() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut take = |line: usize, column: usize, value: &str, job: Job| {
        if let Some(number) = number_of(sheet, board, value, line) {
            found.push(Claim { line, column, value: value.trim().to_string(), number, job });
        }
    };
    // What stands right before a pin, or before the word that gives it out, may say more.
    let of_the_part = |before: &str| PART_DOES.iter().find(|(part, _)| before.ends_with(part)).map(|(_, job)| *job);
    if let Some((name, _)) = sheet.board() {
        for line in first..=last {
            let bare = sheet.bare(line);
            for (word, jobs) in GIVES_OUT {
                let asks = format!("{name}.{word}(");
                for (at, _) in bare.match_indices(&asks) {
                    let is_whole = !bare[..at].ends_with(|letter: char| letter.is_alphanumeric() || letter == '_');
                    let open = at + asks.len() - 1;
                    let Some((inside, _)) = bracketed(&bare[open..]).filter(|_| is_whole) else {
                        continue;
                    };
                    let mut column = bare[..=open].chars().count() + 1;
                    for (value, job) in arguments(&inside).into_iter().zip(jobs) {
                        take(line, column, &value, of_the_part(&bare[..at]).unwrap_or(*job));
                        column += value.chars().count() + 2;
                    }
                }
            }
        }
    }
    for (line, value) in pins::handed_to_parts(sheet) {
        let is_in_main = first <= line && line <= last;
        // `board.pin(5)` was counted with the words of the board.
        if is_in_main && !value.contains('(') {
            let before = sheet.bare(line).find(value.as_str()).map_or("", |at| &sheet.bare(line)[..at]);
            take(line, before.chars().count() + 1, &value, of_the_part(before).unwrap_or(Job::Listens));
        }
    }
    found.sort_by_key(|claim| (claim.line, claim.column));
    found
}

fn place_of(claim: &Claim) -> (usize, usize, usize) {
    (claim.line, claim.column, claim.column + claim.value.chars().count())
}

/// The pins that can measure a voltage, by the chip: `RawAnalog::take` of the libraries.
fn measures(board: &Board) -> &'static [u8] {
    match board.chip_name {
        "esp32c3" => &[0, 1, 2, 3, 4],
        "esp32c6" => &[0, 1, 2, 3, 4, 5, 6],
        "esp32" => &[32, 33, 34, 35, 36, 39],
        "esp32s2" | "esp32s3" => &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        "rp2040" => &[26, 27, 28, 29],
        name if name.starts_with("stm32") => &[0, 1, 2, 3, 4, 5, 6, 7, 16, 17],
        _ => &[],
    }
}

/// The pins that can only listen: nothing in them drives a wire, and no resistor holds them high.
fn only_listens(board: &Board) -> &'static [u8] {
    match board.chip_name {
        "esp32" => &[34, 35, 36, 37, 38, 39],
        "esp32s2" => &[46],
        _ => &[],
    }
}

fn on_pins_that_cannot(claims: &[Claim], sheet: &Sheet, board: &Board) -> Vec<Diagnostic> {
    let there = project::kit_pins(board);
    let measuring = measures(board);
    let listening = only_listens(board);
    let mut found = Vec::new();
    for claim in claims {
        if !there.is_empty() && !there.contains(&claim.number) {
            let message = format!("The {} has no pin {} for a program to use.", board.name, claim.number);
            found.push(tip(sheet, place_of(claim), message, words::PIN_NOT_FREE, None));
        } else if claim.job == Job::Drives && listening.contains(&claim.number) {
            let message = format!("Pin {} of this board can only listen. It drives no wire.", claim.number);
            found.push(tip(sheet, place_of(claim), message, words::ONLY_LISTENS, None));
        } else if claim.job == Job::HeldHigh && listening.contains(&claim.number) {
            let message = format!("Pin {} of this board has no resistor inside that holds it high.", claim.number);
            found.push(tip(sheet, place_of(claim), message, words::NOT_HELD_HIGH, None));
        } else if claim.job == Job::Measures && !measuring.is_empty() && !measuring.contains(&claim.number) {
            let message = format!("Pin {} of this board cannot measure a voltage.", claim.number);
            let is_free = |name: &str| {
                let number = number_of(sheet, board, name, claim.line);
                number.is_some() && !claims.iter().any(|other| Some(other.number) == number)
            };
            let other = ["ANALOG", "ANALOG_B"].into_iter().find(|name| is_free(name) && !sheet.known.makes(name));
            let fix = other.map(|name| {
                let (line, from, to) = place_of(claim);
                Fix {
                    changes: vec![sheet.change(line, from, to, name)],
                    says: format!("`{name}` is a pin of this board that can."),
                    by: By::Lia,
                }
            });
            found.push(tip(sheet, place_of(claim), message, words::CANNOT_MEASURE, fix));
        }
    }
    found
}

// ------------------------------------------------------------------------------- the serial ports

/// How many serial ports a chip has for parts: `SERIAL_PORTS` of the libraries.
fn serial_ports(board: &Board) -> usize {
    match board.chip_name {
        "esp32" | "esp32s3" | "rp2040" => 2,
        name if name.starts_with("stm32f1") => 2,
        _ => 1,
    }
}

/// Why two pins are no serial port of a chip, in the words of the libraries: `RawSerial::take`.
/// An ESP32 leads a port to any pins.
fn why_no_port(board: &Board, listens: u8, sends: u8) -> Option<&'static str> {
    const TURNED: &str = "they are the wrong way round, and the one that listens (RX) comes first";
    match board.family {
        Family::Rp => {
            let port_of = |pin: u8| (pin + 4) / 8 % 2;
            if listens % 4 == 0 && sends % 4 == 1 {
                Some(TURNED)
            } else if listens % 4 != 1 || sends % 4 != 0 || port_of(listens) != port_of(sends) {
                Some("on this chip RX and TX can be 1 and 0, 5 and 4, 9 and 8, 13 and 12, 17 and 16 or 21 and 20")
            } else {
                None
            }
        }
        Family::Stm32 => {
            // A3 and A2, and on the Blue Pill B11 and B10 as well.
            let has_a_third = serial_ports(board) == 2;
            match (listens, sends) {
                (3, 2) => None,
                (27, 26) if has_a_third => None,
                (2, 3) | (26, 27) => Some(TURNED),
                _ if has_a_third => Some("on this chip RX and TX can be PA3 and PA2, or PB11 and PB10"),
                _ => Some("on this chip RX and TX can be PA3 and PA2"),
            }
        }
        _ => None,
    }
}

/// `board.serial(4, 5, 9600)` on a chip whose ports have pins of their own, and one port more than
/// the chip has.
fn no_serial_port(sheet: &Sheet, board: &Board) -> Vec<Diagnostic> {
    let (Some((name, _)), Some((first, last))) = (sheet.board(), sheet.main()) else {
        return Vec::new();
    };
    let asks = format!("{name}.serial(");
    let mut found = Vec::new();
    let mut there = 0;
    for line in first..=last {
        let bare = sheet.bare(line);
        let Some(open) = bare.find(&asks).map(|at| at + asks.len() - 1) else { continue };
        let Some((inside, _)) = bracketed(&bare[open..]) else { continue };
        let handed = arguments(&inside);
        let [rx, tx, _] = handed.as_slice() else { continue };
        let number = |value: &str| number_of(sheet, board, value, line);
        let (Some(listens), Some(sends)) = (number(rx), number(tx)) else { continue };
        // The two pins, from the one behind the bracket to the end of the other.
        let column = bare[..=open].chars().count() + 1;
        let long = inside.find(tx.as_str()).map_or(0, |at| inside[..at].chars().count() + tx.chars().count());
        let place = (line, column, column + long);
        there += 1;
        if let Some(why) = why_no_port(board, listens, sends) {
            let is_turned = why_no_port(board, sends, listens).is_none();
            let put = if is_turned { format!("{tx}, {rx}") } else { "RX, TX".to_string() };
            let fix = Fix {
                changes: vec![sheet.change(line, place.1, place.2, put)],
                says: "First the pin that listens, then the one that sends.".to_string(),
                by: By::Lia,
            };
            let message = format!("Pins {listens} and {sends} cannot be a serial port: {why}.");
            found.push(tip(sheet, place, message, words::NO_SERIAL_PORT, Some(fix)));
        } else if there > serial_ports(board) {
            let message = format!(
                "Pins {listens} and {sends} cannot be a serial port: every serial port this chip has for parts is in use."
            );
            found.push(tip(sheet, place, message, words::NO_PORT_LEFT, None));
        }
    }
    found
}

// -------------------------------------------------------------------------------- more than there is

/// `lamp.percent(255)`: Arduino counts to 255, MicroPython to 1023 or 65535, and here 100 is all of
/// it. The libraries take a larger number as 100, so a light that was to be dim is simply on.
fn more_than_all(sheet: &Sheet, board: &Board) -> Vec<Diagnostic> {
    const SHARES: [(&str, &str, i64); 6] = [
        ("Pwm", "percent", 100),
        ("Pwm", "kilo", 1000),
        ("Light", "brightness", 100),
        ("Strip", "brightness", 100),
        ("Motor", "speed", 100),
        ("Motor", "ramp_to", 100),
    ];
    let fastest: i64 = if board.family == Family::Stm32 { 4_000 } else { 40_000 };
    let mut found = Vec::new();
    for line in 1..=sheet.count() {
        let bare = sheet.bare(line);
        // Whether what stands before `.percent(` is a part of this kind.
        let is_of_kind = |kind: &str, asks: &str| {
            let Some(at) = bare.find(asks) else { return false };
            let from = bare[..at].rfind(|letter: char| !(letter.is_alphanumeric() || matches!(letter, '_' | '.')));
            let who = &bare[from.map_or(0, |before| before + 1)..at];
            let is_of_the_board = sheet.board().is_some_and(|(board, _)| who == format!("{board}.led"));
            let made = || sheet.made(who, line).and_then(|made| kind_of(&made.value));
            if is_of_the_board { kind == "Light" } else { made() == Some(kind) }
        };
        // The number that is handed to a word of a part of this kind, and the place it stands at.
        let handed_to = |kind: &str, word: &str| {
            let asks = format!(".{word}(");
            let at = bare.find(&asks)?;
            let open = at + asks.len() - 1;
            let (inside, _) = bracketed(&bare[open..]).filter(|_| is_of_kind(kind, &asks))?;
            let first = arguments(&inside).into_iter().next()?;
            let number = whole_of(&first)?;
            let column = bare[..=open].chars().count() + 1;
            Some((number, (line, column, column + first.chars().count())))
        };
        // `lamp.percent(knob.kilo())`: a tenth of the way, and it is fully on.
        for (kind, word, _) in SHARES.into_iter().filter(|(kind, _, all)| *all == 100 && *kind != "Motor") {
            let asks = format!(".{word}(");
            let Some(open) = bare.find(&asks).map(|at| at + asks.len() - 1) else { continue };
            let Some((inside, long)) = bracketed(&bare[open..]) else { continue };
            let knob = inside.trim().strip_suffix(".kilo()");
            let reads = knob.and_then(|knob| sheet.made(knob, line)).and_then(|made| kind_of(&made.value));
            if reads != Some("Analog") || !is_of_kind(kind, &asks) {
                continue;
            }
            let end = bare[..open].chars().count() + long;
            let place = (line, end + 1 - inside.chars().count() - 1, end);
            let fix = Fix {
                changes: vec![sheet.change(line, end, end, " / 10")],
                says: "A tenth of 1000 is 100.".to_string(),
                by: By::Lia,
            };
            let message = format!("`kilo` goes from 0 to 1000 and `{word}` to 100, so from a tenth of the way on it is fully on.");
            found.push(tip(sheet, place, message, words::TWO_SCALES, Some(fix)));
        }
        for (kind, word, all) in SHARES {
            let Some((number, place)) = handed_to(kind, word).filter(|(number, _)| number.abs() > all) else {
                continue;
            };
            let size = number.abs();
            let least = if kind == "Motor" { -all } else { 0 };
            // The scale it was counted on is the smallest that holds it.
            let scale = [255, 1023, 4095, 65_535].into_iter().find(|most| *most > all && size <= *most);
            let share = scale.map(|most| (most, (size * all + most / 2) / most));
            // `percent(255)` was to be all of it, and that is what it does.
            if share.is_some_and(|(_, share)| share == all) {
                continue;
            }
            let fix = share.map(|(most, share)| Fix {
                changes: vec![sheet.change(line, place.1, place.2, (share * number.signum()).to_string())],
                says: format!("{size} of {most} is {share} of {all}."),
                by: By::Lia,
            });
            let taken_as = all * number.signum();
            let message = format!("`{word}` goes from {least} to {all}, so {number} is taken as {taken_as}.");
            found.push(tip(sheet, place, message, words::ALL_IS_A_HUNDRED, fix));
        }
        if let Some((number, place)) = handed_to("Pwm", "hertz").filter(|(number, _)| !(10..=fastest).contains(number)) {
            let taken_as = number.clamp(10, fastest);
            let message = format!("`hertz` goes from 10 to {fastest} on this board, so {number} is taken as {taken_as}.");
            found.push(tip(sheet, place, message, words::NO_SUCH_BEAT, None));
        }
    }
    found
}

/// A part that is made inside the loop. In the second round its pin is taken: by itself.
fn made_again(claims: &[Claim], sheet: &Sheet) -> Vec<Diagnostic> {
    let mut found: Vec<Diagnostic> = Vec::new();
    for claim in claims.iter().filter(|claim| once::is_done_again(sheet, claim.line)) {
        if found.iter().any(|tip| tip.line == claim.line) {
            continue;
        }
        let message = format!("Pin {} is already in use by another part of the program.", claim.number);
        let fix = once::above_its_loop(sheet, claim.line);
        found.push(tip(sheet, place_of(claim), message, words::MADE_IN_EVERY_ROUND, fix));
    }
    found
}

/// One pin for two parts, or for a part and for the light the board has on it.
fn taken_twice(claims: &[Claim], sheet: &Sheet, board: &Board) -> Vec<Diagnostic> {
    let of_the_board = |pin: Option<&str>| pin.and_then(pin_number);
    let light = of_the_board(board.led.filter(|led| !led.pixel).map(|led| led.pin));
    let button = of_the_board(board.button);
    let Some((main, last)) = sheet.main() else {
        return Vec::new();
    };
    // Only what stands in no block of its own: one of two branches is done, and not both.
    let is_always_done = |claim: &&Claim| depth(sheet, main, claim.line) == 1 && claim.line <= last;
    let mut taken: Vec<(u8, usize)> = Vec::new();
    let mut found = Vec::new();
    for claim in claims.iter().filter(is_always_done) {
        let message = format!("Pin {} is already in use by another part of the program.", claim.number);
        if Some(claim.number) == light || Some(claim.number) == button {
            let help = if Some(claim.number) == light { words::PIN_OF_THE_LIGHT } else { words::PIN_OF_THE_BUTTON };
            found.push(tip(sheet, place_of(claim), message, help, None));
        } else if let Some((_, first)) = taken.iter().find(|(number, _)| *number == claim.number) {
            let help = Help {
                means: kept(format!("Line {first} has this pin. {}", words::PIN_TAKEN_TWICE.means)),
                ..words::PIN_TAKEN_TWICE
            };
            found.push(tip(sheet, place_of(claim), message, help, None));
        } else {
            taken.push((claim.number, claim.line));
        }
    }
    found
}

/// How many braces are open where a line begins, from the line of `main` on.
fn depth(sheet: &Sheet, main: usize, line: usize) -> usize {
    let letters = (main..line).flat_map(|number| sheet.bare(number).chars().collect::<Vec<char>>());
    letters.fold(0, |open: usize, letter| match letter {
        '{' => open + 1,
        '}' => open.saturating_sub(1),
        _ => open,
    })
}

fn started_twice(sheet: &Sheet) -> Vec<Diagnostic> {
    let starts: Vec<usize> = (1..=sheet.count()).filter(|line| sheet.bare(*line).contains("Board::start(")).collect();
    let is_again = |line: &usize| once::is_done_again(sheet, *line);
    let second = starts.get(1).or_else(|| starts.first().filter(|line| is_again(line)));
    let Some(&line) = second else { return Vec::new() };
    let bare = sheet.bare(line);
    let column = bare.find("Board::start(").map_or(1, |at| bare[..at].chars().count() + 1);
    let message = "Board::start() was called twice. A board is started once.".to_string();
    vec![tip(sheet, (line, column, column + 14), message, words::STARTED_AGAIN, None)]
}

// ------------------------------------------------------------------- what is said by one sign too few

/// `count =- 1;`: one is not taken away. The name is made minus one.
fn minus_behind_equals(sheet: &Sheet) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for line in 1..=sheet.count() {
        let bare = sheet.bare(line);
        for (signs, right) in [("=-", "-="), ("=+", "+=")] {
            for (at, _) in bare.match_indices(signs) {
                let before = &bare[..at];
                let behind = &bare[at + signs.len()..];
                let stands_alone = !before.ends_with(['=', '<', '>', '!', '+', '-', '*', '/', '%', '&', '|', '^']);
                let is_a_name = before.trim_end().ends_with(|letter: char| letter.is_alphanumeric() || letter == '_');
                let is_new = before.contains("let ") || before.contains("const ") || before.contains("static ");
                let has_a_gap = behind.starts_with(' ') && !behind.trim_start().starts_with(['-', '+']);
                if !(stands_alone && is_a_name && has_a_gap) || is_new {
                    continue;
                }
                let column = before.chars().count() + 1;
                let fix = Fix {
                    changes: vec![sheet.change(line, column, column + 2, right)],
                    says: "The sign stands before the `=`.".to_string(),
                    by: By::Lia,
                };
                let message = format!("`{signs}` gives the name a value with that sign. It takes nothing away and adds nothing.");
                found.push(tip(sheet, (line, column, column + 2), message, words::SIGN_BEFORE_EQUALS, Some(fix)));
            }
        }
    }
    found
}

// ------------------------------------------------------------------------------ faster than an eye

/// `light.on();` and `light.off();` with nothing between them, and a loop that toggles a light and
/// never waits.
fn too_fast(sheet: &Sheet) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    let asked = |line: usize| {
        let code = sheet.bare(line).trim().strip_suffix("();")?;
        let (who, word) = code.rsplit_once('.')?;
        Some((who.to_string(), word.to_string()))
    };
    let next_of = |line: usize| (line + 1..=sheet.count()).find(|next| !sheet.bare(*next).trim().is_empty());
    for line in 1..=sheet.count() {
        let Some((who, word)) = asked(line).filter(|(_, word)| word == "on" || word == "off") else {
            continue;
        };
        let other = next_of(line).and_then(|next| Some((next, asked(next)?)));
        let Some((next, (_, _))) = other.filter(|(_, (whose, what))| *whose == who && *what != word && (what == "on" || what == "off")) else {
            continue;
        };
        if word == "off" {
            // Off and on again: what is seen is a light that is on. That can be meant.
            continue;
        }
        let set_in: String = sheet.line(next).chars().take_while(|letter| letter.is_whitespace()).collect();
        let mut changes = vec![sheet.before_line(next, &format!("{set_in}wait_ms(500);"))];
        let waits = |line: usize| LETS_TIME_PASS.iter().any(|word| names_in(sheet.bare(line)).iter().any(|name| name == word));
        if let Some(behind) = next_of(next).filter(|behind| !waits(*behind)) {
            changes.push(sheet.before_line(behind, &format!("{set_in}wait_ms(500);")));
        }
        let fix = Fix { changes, says: "Half a second on, half a second off.".to_string(), by: By::Lia };
        let long = sheet.line(next).trim_end().chars().count() + 1;
        let place = (next, set_in.chars().count() + 1, long);
        let message = "Between on and off no time passes, so nobody sees this light go on.".to_string();
        found.push(tip(sheet, place, message, words::TOO_FAST_TO_SEE, Some(fix)));
    }
    if let Some((first, last)) = sheet.main() {
        for line in first..=last {
            if sheet.repeats(line) != Some("loop") {
                continue;
            }
            let inside: Vec<usize> = (line + 1..sheet.last_of(line)).filter(|line| !sheet.bare(*line).trim().is_empty()).collect();
            let is_plain = inside.iter().all(|line| {
                let code = sheet.bare(*line).trim();
                code.ends_with(");") && !code.contains(['{', '}'])
            });
            let passes = |line: &usize| {
                names_in(sheet.bare(*line)).iter().any(|name| LETS_TIME_PASS.iter().any(|word| name.contains(word)))
            };
            let toggles = inside.iter().find(|line| sheet.bare(**line).trim().ends_with(".toggle();"));
            let (Some(&toggles), true, false) = (toggles, is_plain, inside.iter().any(passes)) else {
                continue;
            };
            let set_in: String = sheet.line(toggles).chars().take_while(|letter| letter.is_whitespace()).collect();
            let fix = Fix {
                changes: vec![sheet.before_line(toggles + 1, &format!("{set_in}wait_ms(500);"))],
                says: "It changes twice a second then.".to_string(),
                by: By::Lia,
            };
            let long = sheet.line(toggles).trim_end().chars().count() + 1;
            let place = (toggles, set_in.chars().count() + 1, long);
            let message = "The loop has no wait, so the light changes thousands of times a second.".to_string();
            found.push(tip(sheet, place, message, words::TOO_FAST_TO_SEE, Some(fix)));
        }
    }
    found
}

// ------------------------------------------------------------------------------ told, and not shown

/// `strip.color(0, 0, 60, 0);` in a sketch that never says `strip.show();`: the strip stays dark.
fn never_shown(sheet: &Sheet) -> Vec<Diagnostic> {
    // Whatever is shown may be the strip, under another name in a function it was lent to.
    if (1..=sheet.count()).any(|line| sheet.bare(line).contains(".show(")) {
        return Vec::new();
    }
    let Some((first, last)) = sheet.main() else { return Vec::new() };
    let mut found = Vec::new();
    // At the last bracket of main all that was made in it has ended.
    for (name, _) in sheet.things_of("Strip", last.saturating_sub(1).max(first)) {
        let asks = ["color", "fill", "turn"].map(|word| format!("{name}.{word}("));
        let told = |line: &usize| asks.iter().any(|asks| sheet.bare(*line).contains(asks));
        let (Some(line), Some(end)) = ((first..=last).find(told), (first..=last).rev().find(told)) else {
            continue;
        };
        let set_in: String = sheet.line(end).chars().take_while(|letter| letter.is_whitespace()).collect();
        let fix = Fix {
            changes: vec![sheet.before_line(end + 1, &format!("{set_in}{name}.show();"))],
            says: "Sends the colors down the wire.".to_string(),
            by: By::Lia,
        };
        let from = sheet.line(line).chars().take_while(|letter| letter.is_whitespace()).count() + 1;
        let place = (line, from, sheet.line(line).trim_end().chars().count() + 1);
        let message = format!("`{name}` is told its colors and never asked to show them, so it stays dark.");
        found.push(tip(sheet, place, message, words::NEVER_SHOWN, Some(fix)));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::in_the_loop;
    use super::*;
    use crate::{answers, boards, examples, lessons};

    fn small() -> &'static Board {
        boards::find("esp32-c3-supermini").unwrap()
    }

    fn sketch(above: &str, inside: &str) -> String {
        format!(
            "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {{\n    let mut board = Board::start();\n{above}\n    loop {{\n{inside}\n    }}\n}}\n"
        )
    }

    /// The titles of the tips, each with its line.
    fn titles(text: &str, board: &Board) -> Vec<(usize, &'static str)> {
        of(text, board).iter().map(|tip| (tip.line, tip.said.unwrap().title)).collect()
    }

    fn mended(text: &str) -> String {
        let tip = of(text, small()).into_iter().next().expect("a tip");
        tip.fix.expect("a line that mends it").applied(text).expect("a change that goes in").0
    }

    /// Whatever Liyab shows as right gets no tip, on any board: this is what "sure" means.
    #[test]
    fn no_program_of_our_own_gets_a_tip() {
        let mut read = 0;
        for board in boards::all().iter().filter(|board| board.can_build()) {
            let mut programs: Vec<(String, String)> = examples::for_family(board.family)
                .into_iter()
                .map(|example| (format!("example {}", example.id), example.for_board(board)))
                .collect();
            for lesson in lessons::all().iter().filter(|lesson| lesson.fits(board.family)) {
                for step in &lesson.steps {
                    let Some(name) = &step.code else { continue };
                    if step.check.as_deref() == Some("fails") {
                        continue;
                    }
                    if let Some(code) = lesson.code_for(name, board) {
                        programs.push((format!("{} / {name}", lesson.id), code));
                    }
                }
            }
            for note in answers::all().iter().filter(|note| note.put) {
                programs.push((format!("recipe {}", note.id), sketch(&note.more, "        wait_ms(500);")));
            }
            for (name, text) in programs {
                read += 1;
                let found = titles(&text, board);
                assert!(found.is_empty(), "{name} for {}: {found:?}\n{text}", board.id);
            }
        }
        assert!(read > 1000, "only {read} programs were read");
    }

    #[test]
    fn a_part_that_is_made_in_the_loop_goes_above_it() {
        for line in ["let mut servo = Servo::new(PIN_A);", "let mut lamp = board.output(5);", "let mut lamp = Light::at(board.pin(PIN_B));"] {
            let text = sketch("", &format!("        {line}\n        wait_ms(500);"));
            assert_eq!(titles(&text, small()), [(11, words::MADE_IN_EVERY_ROUND.title)], "{line}");
            let after = mended(&text);
            assert!(titles(&after, small()).is_empty(), "{after}");
            assert_eq!(after.lines().nth(9).map(str::trim), Some(line), "{after}");
        }
        // Another pin in every round is no fault.
        let row = sketch("    for spot in [5, 6, 7] {\n        let mut lamp = Light::at(spot);\n        lamp.on();\n    }", "        wait_ms(500);");
        assert!(titles(&row, small()).is_empty());
    }

    #[test]
    fn one_pin_for_two_parts_is_told_with_the_line_of_the_first() {
        let text = sketch("    let mut servo = Servo::new(5);\n    let mut lamp = board.output(PIN_LAMP);", "        wait_ms(500);")
            .replace("#[entry]", "const PIN_LAMP: u8 = 5;\n\n#[entry]");
        let tips = of(&text, small());
        assert_eq!(tips.len(), 1);
        assert_eq!((tips[0].line, tips[0].message.as_str()), (12, "Pin 5 is already in use by another part of the program."));
        assert!(tips[0].said.unwrap().means.starts_with("Line 11 has this pin."));
        // One of two branches is done, and not both.
        let either = sketch(
            "    let far = board.button.is_pressed();\n    if far {\n        let _lamp = board.output(5);\n    } else {\n        let _lamp = board.output(5);\n    }",
            "        wait_ms(500);",
        );
        assert!(titles(&either, small()).is_empty());
    }

    #[test]
    fn what_the_board_holds_itself_and_what_a_pin_cannot_is_told_for_the_board_that_is_chosen() {
        let light = sketch("    let mut lamp = board.output(LED);", "        wait_ms(500);");
        assert_eq!(titles(&light, small()), [(9, words::PIN_OF_THE_LIGHT.title)]);
        // The light of the RP2040-Zero is a colored one, which is no plain pin of the libraries.
        let knob = sketch("    let mut knob = board.analog(PIN_A);", "        println!(\"{}\", knob.percent());\n        wait_ms(500);");
        for board in boards::all().iter().filter(|board| board.can_build()) {
            let number = board.wires().and_then(|wires| {
                wires.list().into_iter().find(|(job, _)| *job == "PIN_A").and_then(|(_, pin)| pin_number(pin))
            });
            let can = number.is_some_and(|number| measures(board).contains(&number));
            let found = titles(&knob, board);
            assert_eq!(found.is_empty(), can, "{}: {found:?}", board.id);
        }
        let after = mended(&knob.replace("PIN_A", "10"));
        assert!(after.contains("board.analog(ANALOG)"), "{after}");
        let far = sketch("    let mut lamp = board.output(99);", "        wait_ms(500);");
        assert_eq!(titles(&far, small()), [(9, words::PIN_NOT_FREE.title)]);
    }

    #[test]
    fn a_number_that_was_counted_to_255_is_told_and_brought_to_a_hundred() {
        for (above, line, after) in [
            ("let mut lamp = board.pwm(PIN_A);", "lamp.percent(128);", "lamp.percent(50);"),
            ("let mut lamp = board.pwm(PIN_A);", "lamp.kilo(2048);", "lamp.kilo(500);"),
            ("let mut lamp = Light::at(board.pin(PIN_A));", "lamp.brightness(512);", "lamp.brightness(50);"),
            ("let mut lamp = board.pwm(PIN_A);", "board.led.brightness(200);", "board.led.brightness(78);"),
            ("let mut wheel = Motor::new(PIN_A, PIN_B);", "wheel.speed(-200);", "wheel.speed(-78);"),
            ("let mut wheel = Motor::new(PIN_A, PIN_B);", "wheel.ramp_to(180, 2000);", "wheel.ramp_to(71, 2000);"),
        ] {
            let text = sketch(&format!("    {above}"), &format!("        {line}\n        wait_ms(500);"));
            assert_eq!(titles(&text, small()), [(11, words::ALL_IS_A_HUNDRED.title)], "{line}");
            let mended = mended(&text);
            assert!(mended.contains(after), "{mended}");
            assert!(titles(&mended, small()).is_empty(), "{mended}");
        }
        // All of it is all of it on any scale. And the brightness of a display is counted its own way.
        for (above, line) in [
            ("let mut lamp = board.pwm(PIN_A);", "lamp.percent(255);"),
            ("let mut lamp = board.pwm(PIN_A);", "lamp.kilo(1000);"),
            ("let mut screen = Max7219::new(PIN_A, PIN_B, PIN_C);", "screen.brightness(200);"),
        ] {
            let text = sketch(&format!("    {above}"), &format!("        {line}\n        wait_ms(500);"));
            assert!(titles(&text, small()).is_empty(), "{line}");
        }
        // A knob gives up to 1000.
        let above = "    let mut knob = board.analog(ANALOG);\n    let mut lamp = board.pwm(PIN_A);";
        for (line, after) in [
            ("lamp.percent(knob.kilo());", "lamp.percent(knob.kilo() / 10);"),
            ("board.led.brightness(knob.kilo());", "board.led.brightness(knob.kilo() / 10);"),
        ] {
            let text = sketch(above, &format!("        {line}\n        wait_ms(20);"));
            assert_eq!(titles(&text, small()), [(12, words::TWO_SCALES.title)], "{line}");
            let mended = mended(&text);
            assert!(mended.contains(after), "{mended}");
            assert!(titles(&mended, small()).is_empty(), "{mended}");
        }
        let fits = sketch(above, "        lamp.kilo(knob.kilo());\n        wait_ms(20);");
        assert!(titles(&fits, small()).is_empty());
        let slow = sketch("    let mut lamp = board.pwm(PIN_A);", "        lamp.hertz(1);\n        wait_ms(500);");
        assert_eq!(titles(&slow, small()), [(11, words::NO_SUCH_BEAT.title)]);
        let fast = slow.replace("hertz(1)", "hertz(20_000)");
        assert!(titles(&fast, small()).is_empty());
        let blue = boards::find("bluepill").unwrap();
        assert_eq!(of(&fast, blue)[0].message, "`hertz` goes from 10 to 4000 on this board, so 20000 is taken as 4000.");
    }

    #[test]
    fn a_pin_that_can_only_listen_is_told_where_it_should_drive_or_be_held_high() {
        let classic = boards::find("esp32-devkit-v1").unwrap();
        let above = |line: &str| sketch(&format!("    {line}"), "        wait_ms(500);");
        for line in [
            "let mut relay = board.output(34);",
            "let mut lamp = board.pwm(35);",
            "let mut lamp = Light::at(board.pin(36));",
            "let mut lamp = Light::at(39);",
            "let mut port = board.serial(16, 34, 9600);",
        ] {
            assert_eq!(titles(&above(line), classic), [(9, words::ONLY_LISTENS.title)], "{line}");
        }
        for line in ["let mut door = Button::at(board.pin(34));", "let door = board.input_pullup(35);"] {
            assert_eq!(titles(&above(line), classic), [(9, words::NOT_HELD_HIGH.title)], "{line}");
        }
        for line in ["let door = board.input(34);", "let mut knob = board.analog(35);", "let mut port = board.serial(34, 17, 9600);"] {
            assert!(titles(&above(line), classic).is_empty(), "{line}");
        }
    }

    #[test]
    fn two_pins_that_are_no_serial_port_and_one_port_too_many_are_told() {
        let above = |line: &str| sketch(&format!("    {line}"), "        wait_ms(500);");
        let on = |id: &str| boards::find(id).unwrap();
        for (id, asked, after) in [
            ("rp2040-zero", "board.serial(0, 1, 9600)", "board.serial(1, 0, 9600)"),
            ("rp2040-zero", "board.serial(TX, RX, 9600)", "board.serial(RX, TX, 9600)"),
            ("rp2040-zero", "board.serial(2, 3, 9600)", "board.serial(RX, TX, 9600)"),
            ("bluepill", "board.serial(PB12, PB13, 9600)", "board.serial(RX, TX, 9600)"),
            ("blackpill-f411", "board.serial(PB13, PB12, 9600)", "board.serial(RX, TX, 9600)"),
        ] {
            let text = above(&format!("let mut port = {asked};"));
            let tips = of(&text, on(id));
            assert_eq!(titles(&text, on(id)), [(9, words::NO_SERIAL_PORT.title)], "{id}: {asked}");
            let mended = tips[0].fix.clone().expect("a line that mends it").applied(&text).expect("it goes in").0;
            assert!(mended.contains(after), "{mended}");
            assert!(titles(&mended, on(id)).is_empty(), "{mended}");
        }
        for (id, asked) in [
            ("rp2040-zero", "board.serial(5, 4, 115_200)"),
            ("bluepill", "board.serial(PB11, PB10, 9600)"),
            // An ESP32 leads a port to any two pins.
            ("esp32-c3-supermini", "board.serial(5, 6, 9600)"),
        ] {
            assert!(titles(&above(&format!("let mut port = {asked};")), on(id)).is_empty(), "{id}: {asked}");
        }
        let two = above("let mut gps = board.serial(4, 5, 9600);\n    let mut modem = board.serial(7, 10, 9600);");
        assert_eq!(titles(&two, small()), [(10, words::NO_PORT_LEFT.title)]);
        assert!(titles(&two.replace("(7, 10", "(16, 17"), on("esp32-devkit-v1")).is_empty());
    }

    /// The numbers in this file are those of the libraries.
    #[test]
    fn the_ports_and_the_beat_are_those_of_the_libraries() {
        let file = |name: &str| project::KIT_FILES.iter().find(|(file, _)| *file == name).expect("a file of the kit").1;
        let esp = file("esp.rs");
        assert!(esp.contains("#[cfg(any(feature = \"esp32\", feature = \"esp32s3\"))]\npub const SERIAL_PORTS: usize = 2;"));
        assert!(esp.contains("feature = \"esp32s2\"))]\npub const SERIAL_PORTS: usize = 1;"));
        assert!(file("rp.rs").contains("pub const SERIAL_PORTS: usize = 2;"));
        let stm = file("stm.rs");
        assert!(stm.contains("#[cfg(feature = \"stm-f1\")]\npub const SERIAL_PORTS: usize = 2;"));
        assert!(stm.contains("pub const PWM_FASTEST: u32 = 4000;"));
        for name in ["esp.rs", "rp.rs"] {
            assert!(file(name).contains("pub const PWM_FASTEST: u32 = 40_000;"), "{name}");
        }
        for name in ["esp.rs", "rp.rs", "stm.rs"] {
            assert!(file(name).contains("pub const PWM_SLOWEST: u32 = 10;"), "{name}");
        }
        for id in ["esp32-devkit-v1", "esp32-s3-devkitc-1", "rp2040-zero", "pico", "bluepill"] {
            assert_eq!(serial_ports(boards::find(id).unwrap()), 2, "{id}");
        }
        for id in ["esp32-c3-supermini", "esp32-c6-devkitc-1", "esp32-s2-mini", "blackpill-f411"] {
            assert_eq!(serial_ports(boards::find(id).unwrap()), 1, "{id}");
        }
    }

    #[test]
    fn a_sign_behind_the_equals_and_a_light_too_fast_to_see_are_told() {
        let count = in_the_loop("let mut count = 5;\ncount =- 1;\nprintln!(\"{count}\");");
        assert_eq!(titles(&count, small()).first().map(|(_, title)| *title), Some(words::SIGN_BEFORE_EQUALS.title));
        assert!(mended(&count).contains("count -= 1;"));
        for fine in ["let mut low = -1;\nlow = -low;\nprintln!(\"{low}\");", "let far = 5;\nif far >= -1 { println!(\"{far}\"); }"] {
            assert!(titles(&in_the_loop(fine), small()).is_empty(), "{fine}");
        }
        let quick = sketch("", "        board.led.on();\n        board.led.off();");
        assert_eq!(titles(&quick, small()), [(12, words::TOO_FAST_TO_SEE.title)]);
        let after = mended(&quick);
        assert_eq!(after.matches("wait_ms(500);").count(), 2, "{after}");
        assert!(titles(&after, small()).is_empty());
        let race = sketch("", "        board.led.toggle();");
        assert_eq!(titles(&race, small()), [(11, words::TOO_FAST_TO_SEE.title)]);
        assert!(titles(&mended(&race), small()).is_empty());
    }

    #[test]
    fn a_strip_that_is_told_its_colors_and_never_shown_is_told() {
        let above = "    let mut strip = Strip::new(PIN_A, 8);\n    strip.brightness(20);";
        let dark = sketch(above, "        for light in 0..8 {\n            strip.color(light, 0, 60, 0);\n            wait_ms(100);\n        }");
        assert_eq!(titles(&dark, small()), [(13, words::NEVER_SHOWN.title)]);
        let after = mended(&dark);
        assert!(after.contains("            strip.color(light, 0, 60, 0);\n            strip.show();\n"), "{after}");
        assert!(titles(&after, small()).is_empty(), "{after}");
        // It comes behind the last of them.
        let two = sketch(above, "        strip.fill(0, 0, 0);\n        strip.color(0, 0, 60, 0);\n        wait_ms(100);");
        assert!(mended(&two).contains("strip.color(0, 0, 60, 0);\n        strip.show();"), "{}", mended(&two));
        // One that was lent to a function may be shown there, and one that is only made is dark on purpose.
        let lent = format!("{}\nfn paint(lights: &mut Strip) {{\n    lights.fill(9, 0, 0);\n    lights.show();\n}}\n", sketch(above, "        paint(&mut strip);\n        wait_ms(100);"));
        assert!(titles(&lent, small()).is_empty());
        assert!(titles(&sketch(above, "        wait_ms(100);"), small()).is_empty());
        // Arduino counts how bright from 0 to 255.
        let bright = sketch("    let mut strip = Strip::new(PIN_A, 8);\n    strip.brightness(128);", "        strip.show();\n        wait_ms(100);");
        assert_eq!(titles(&bright, small()), [(10, words::ALL_IS_A_HUNDRED.title)]);
        assert!(mended(&bright).contains("strip.brightness(50);"));
        // A pin that can only listen lights nothing.
        let listens = sketch("    let mut strip = Strip::new(34, 8);", "        strip.show();\n        wait_ms(100);");
        assert_eq!(titles(&listens, boards::find("esp32-devkit-v1").unwrap()), [(9, words::ONLY_LISTENS.title)]);
    }
}
