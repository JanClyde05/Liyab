//! What a beginner's slip is called, and the line that mends it.
//!
//! The compiler gives an error a number, and words for a number have to fit every way of making
//! it. Tried on 131 sketches with one slip each, the words for the number alone were right for
//! about thirty. What is missing stands in the message, in the places it marks and in the
//! sketch: `E0308` for a text where a number belongs is another matter than `E0308` behind an
//! `if`.
//!
//! So each rule here looks at all of them, and answers two things: what to say, and what becomes
//! of the change that goes in with one press. The compiler's own stays when it is good. It goes
//! when it would lead astray: `in` for `int`, or an `unwrap()` that stops the chip as soon as a
//! sensor is silent. And where Lia knows the line that is meant, hers stands in its place.
//!
//! A line is only offered when it is sure to be right, because one press puts it in. Where a rule
//! would have to guess, it says what is wrong and leaves the line to the person.
//!
//! The slips that were tried, what was said of them before and what is said now:
//! `docs/research/30-what-goes-wrong-and-how-it-is-said.md`.

mod asks;
mod beginning;
mod big_library;
mod bus;
#[cfg(test)]
mod by_hand;
mod calls;
mod cases;
mod files;
mod kinds;
mod lending;
mod names;
mod once;
mod pins;
pub mod put_in;
mod shape;
mod shelf;
mod signs;
mod sketch;
mod structs;
mod sums;
mod takes;
mod texts;
mod things;
pub mod tips;
mod unset;
mod wants;
pub(crate) mod words;
mod written;

use crate::elsewhere::{self, kept, kept_steps, Known, Said};
use crate::explain::Help;
use crate::kit_guide;
use crate::project;
use crate::runner::{By, Change, Diagnostic, Fix, Level};
use sketch::Sheet;

/// A place the compiler marks in the sketch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
    /// What it writes under the place.
    pub label: String,
    /// Whether the message is about this place, and not only explained by it.
    pub primary: bool,
    /// The whole line the place begins in.
    pub source: String,
}

/// What becomes of the change that goes in with one press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mend {
    /// This one, whatever the compiler proposes.
    Own(Fix),
    /// The compiler's, when it has one.
    Keep,
    /// None: the compiler's would lead astray.
    Drop,
}

/// What was found out about an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// What to say of it. Nothing when the words for the number of the error are right.
    pub help: Option<Help>,
    pub mend: Mend,
}

/// Looks for the slip behind an error. `known` is the sketch as it was built.
pub fn found(diagnostic: &Diagnostic, marks: &[Mark], known: &Known) -> Option<Found> {
    if diagnostic.level != Level::Error {
        return None;
    }
    // Where the compiler cannot read a line, its proposal is a guess at one letter.
    let theirs = diagnostic.fix.as_ref();
    let leads_nowhere = theirs.is_some_and(|fix| !written::reads_further(fix, known));
    let Some(mut found) = Slip::of(diagnostic, marks, known).found() else {
        return leads_nowhere.then_some(Found {
            help: None,
            mend: Mend::Drop,
        });
    };
    let is_no_help = match &found.mend {
        Mend::Own(fix) => !written::reads_further(fix, known),
        Mend::Keep => leads_nowhere,
        Mend::Drop => false,
    };
    if is_no_help {
        found.mend = Mend::Drop;
    }
    found.mend = once::given_out_once(shape::below_the_first_lines(found.mend, known), known);
    if matches!(&found.mend, Mend::Own(fix) if !holds(fix, known)) {
        found.mend = Mend::Drop;
    }
    Some(found)
}

/// Whether a change goes into the sketch, changes something in it and leaves it no worse: what
/// could be read as Rust before can still be read after.
fn holds(fix: &Fix, known: &Known) -> bool {
    let before = known.text();
    let Some((after, _)) = fix.applied(before) else {
        return false;
    };
    !before.is_empty() && after != before && (syn::parse_file(before).is_err() || syn::parse_file(&after).is_ok())
}

/// One error, with everything a rule may ask of it.
struct Slip<'a> {
    /// `E0308`. Empty when the compiler gave no number.
    code: &'a str,
    message: &'a str,
    /// What the message has in backticks, one after the other.
    names: Vec<&'a str>,
    /// What stands under the place.
    label: &'a str,
    /// What the compiler advises.
    advice: &'a [String],
    fix: Option<&'a Fix>,
    /// The whole message as the compiler prints it.
    rendered: &'a str,
    /// The place in the sketch, counted from one. Zero when the message is about none.
    line: usize,
    column: usize,
    end_line: usize,
    end_column: usize,
    /// The whole line the place begins in.
    source: &'a str,
    marks: &'a [Mark],
    sheet: Sheet<'a>,
}

impl<'a> Slip<'a> {
    fn of(diagnostic: &'a Diagnostic, marks: &'a [Mark], known: &'a Known) -> Slip<'a> {
        let place = marks.iter().find(|mark| mark.primary);
        let number = |of: fn(&Mark) -> usize| place.map_or(0, of);
        Slip {
            code: diagnostic.code.as_deref().unwrap_or(""),
            message: &diagnostic.message,
            names: in_backticks(&diagnostic.message),
            label: place.map_or(&diagnostic.label, |mark| &mark.label),
            advice: &diagnostic.help,
            fix: diagnostic.fix.as_ref(),
            rendered: &diagnostic.rendered,
            line: number(|mark| mark.line),
            column: number(|mark| mark.column),
            end_line: number(|mark| mark.end_line),
            end_column: number(|mark| mark.end_column),
            source: place.map_or("", |mark| &mark.source),
            marks,
            sheet: Sheet::of(known),
        }
    }

    /// The same error, seen from another of its places.
    fn at(&self, mark: &'a Mark) -> Slip<'a> {
        Slip {
            names: self.names.clone(),
            label: &mark.label,
            line: mark.line,
            column: mark.column,
            end_line: mark.end_line,
            end_column: mark.end_column,
            source: &mark.source,
            sheet: Sheet::of(self.sheet.known),
            ..*self
        }
    }

    fn found(&self) -> Option<Found> {
        if let Some(found) = written::with_a_number(self).or_else(|| files::found(self)) {
            return Some(found);
        }
        if let Some(found) = shape::zeros_behind_a_comma(self).or_else(|| shape::a_mark_left_out(self)) {
            return Some(found);
        }
        let found = match self.code {
            "" | "E0463" | "E0601" | "E0758" | "E0762" | "E0763" | "E0765" => shape::found(self),
            "E0405" | "E0412" | "E0422" | "E0423" | "E0424" | "E0425" | "E0432" | "E0433" | "E0531" => {
                names::found(self)
            }
            "E0308" => lending::from_a_list(self).or_else(|| kinds::found(self)),
            "E0277" => pins::found(self)
                .or_else(|| bus::found(self))
                .or_else(|| signs::found(self))
                .or_else(|| wants::found(self)),
            "E0368" | "E0369" | "E0600" => texts::repeated(self).or_else(|| signs::found(self)),
            "E0608" => texts::a_letter_by_its_number(self).or_else(|| asks::found(self)),
            "E0560" | "E0599" | "E0609" | "E0610" | "E0615" | "E0616" | "E0689" => asks::found(self),
            _ => takes::found(self),
        };
        found.or_else(|| {
            let (_, help) = words::BY_NUMBER.iter().find(|(number, _)| *number == self.code)?;
            say(*help, Mend::Keep)
        })
    }

    // ----------------------------------------------------------------------- what it says

    fn has(&self, part: &str) -> bool {
        self.message.contains(part)
    }

    fn begins(&self, part: &str) -> bool {
        self.message.starts_with(part)
    }

    /// What the message names, counted from zero. Empty when it names less.
    fn name(&self, at: usize) -> &'a str {
        self.names.get(at).copied().unwrap_or("")
    }

    fn advises(&self, part: &str) -> bool {
        self.advice.iter().any(|line| line.contains(part))
    }

    /// The first mark with these words under it.
    fn mark_saying(&self, part: &str) -> Option<&'a Mark> {
        self.marks.iter().find(|mark| mark.label.contains(part))
    }

    // -------------------------------------------------------------------- where it stands

    /// The marked letters, as far as they stand on their first line.
    fn marked(&self) -> String {
        let to = if self.end_line == self.line {
            self.end_column
        } else {
            usize::MAX
        };
        cut(self.source, self.column, to)
    }

    fn before(&self) -> String {
        cut(self.source, 1, self.column)
    }

    /// What stands behind the place on its line.
    fn behind(&self) -> String {
        if self.end_line == self.line {
            cut(self.source, self.end_column, usize::MAX)
        } else {
            String::new()
        }
    }

    /// The whole line with nothing but its code, letter for letter as long as it was.
    fn bare(&self) -> String {
        if self.sheet.line(self.line) == self.source {
            self.sheet.bare(self.line).to_string()
        } else {
            sketch::bare(self.source)
        }
    }

    // ------------------------------------------------------------- what is put in its place

    fn in_place_of(&self, mark: &Mark, put: impl Into<String>) -> Change {
        Change {
            end_line: mark.end_line,
            end_column: mark.end_column,
            ..self.sheet.change(mark.line, mark.column, mark.column, put)
        }
    }

    fn at_mark(&self, put: impl Into<String>) -> Change {
        Change {
            end_line: self.end_line,
            end_column: self.end_column,
            ..self.before_mark(put)
        }
    }

    fn before_mark(&self, put: impl Into<String>) -> Change {
        self.sheet.change(self.line, self.column, self.column, put)
    }

    fn behind_mark(&self, put: impl Into<String>) -> Change {
        self.sheet.change(self.end_line, self.end_column, self.end_column, put)
    }

    /// The line as it stands once the change is made. Nothing when it is more than one, or too
    /// long to be read in a sentence.
    fn line_after(&self, mend: &Mend) -> Option<String> {
        const READABLE: usize = 72;
        let is_sound = |fix: &Fix| holds(fix, self.sheet.known) && written::reads_further(fix, self.sheet.known);
        let fix = match mend {
            Mend::Own(fix) if is_sound(fix) => fix,
            Mend::Keep => self.fix?,
            _ => return None,
        };
        let shown = fix.shown(self.sheet.known.text());
        let [(_, line)] = shown.as_slice() else {
            return None;
        };
        let line = line.trim();
        let is_readable = !line.is_empty() && line.chars().count() <= READABLE && !line.contains('`');
        is_readable.then(|| line.to_string())
    }

    // ------------------------------------------------------------- what several rules share

    /// What the translator makes of the line.
    fn read(&self) -> Option<Said> {
        elsewhere::read(self.source, self.sheet.known, self.line)
    }

    /// A line written anew, with what it asks of a part of the libraries in that part's own
    /// words: `board.led.set(true);` for `board.led.write(HIGH);`.
    fn in_the_words_of_each(&self, line: &str) -> String {
        let board = self.board().unwrap_or_else(|| "board".to_string());
        let mut line = line.to_string();
        for name in sketch::names_in(&line) {
            let long = name.chars().count();
            // From the right, so that the places to the left of a change stay where they are.
            for column in sketch::places_of(&line, &name).into_iter().rev() {
                let before = cut(&line, 1, column);
                let kind = match name.as_str() {
                    "led" if before.ends_with(&format!("{board}.")) => Some("Light"),
                    "button" if before.ends_with(&format!("{board}.")) => Some("Button"),
                    _ if before.ends_with('.') => None,
                    _ => self
                        .sheet
                        .made(&name, self.line)
                        .and_then(|made| things::kind_of(&made.value)),
                };
                let behind = cut(&line, column + long, usize::MAX);
                let (Some(kind), Some(asked)) = (kind, calls::Asked::of(&behind)) else {
                    continue;
                };
                if calls::does(kind, &asked.word).is_some() {
                    continue;
                }
                if let Some(put) = calls::in_its_words(kind, &asked) {
                    let rest = cut(&line, column + long + asked.long, usize::MAX);
                    line = format!("{before}{name}.{put}{rest}");
                }
            }
        }
        line
    }

    /// The words about another language, and the line as it is written here.
    fn in_rust(&self, said: Said) -> Option<Found> {
        let line = said.line.map(|line| self.in_the_words_of_each(&line));
        let line = line.map(|line| shape::as_it_is_used(self, &line).unwrap_or(line));
        let line = line.map(|line| names::with_its_mut(&self.sheet, self.line, line));
        let mend = match line.as_deref() {
            Some("") => own(vec![self.sheet.line_out(self.line)], "This line is not needed here."),
            Some(line) if self.brings_only_what_is_there(line) => own(
                vec![self.sheet.line_anew(self.line, line)],
                "The same, the way it is written here.",
            ),
            _ => Mend::Drop,
        };
        say(said.help, mend)
    }

    /// Whether the sketch has what a line written anew asks for. One written with the chip's
    /// own crate has no `board` and no `wait_ms`.
    fn brings_only_what_is_there(&self, line: &str) -> bool {
        let of_the_kit = |name: &String| name == "board" || stands_alone(name);
        project::uses_kit(self.sheet.known.text())
            || !sketch::names_in(line)
                .iter()
                .filter(|name| sketch::places_of(self.source, name).is_empty())
                .any(of_the_kit)
    }

    /// A word of the Liyab libraries in a sketch that does not bring them in.
    fn without_the_kit(&self, word: &str) -> Option<Found> {
        let sketch = self.sheet.known.text();
        let prints = matches!(word, "print" | "println");
        if sketch.trim().is_empty() || !is_a_word_of_the_libraries(word) || self.sheet.known.makes(word) {
            return None;
        }
        if project::uses_kit(sketch) {
            return self.a_part_alone();
        }
        if !self.is_written_with_the_chips_crate() {
            let line = self.sheet.use_line(project::KIT_LINE);
            return say(
                words::PRELUDE,
                own(vec![line], "This line brings in all of Liyab's words."),
            );
        }
        // The chip's own way has a `println!` and an `I2c` too, and the compiler knows from where.
        if prints {
            return None;
        }
        self.to_be_brought_in()
            .or_else(|| self.waits_the_chips_way(word))
            .or(Some(Found {
                help: Some(words::KIT_WORD),
                mend: Mend::Drop,
            }))
    }

    /// `wait_ms(500)` in a sketch that is written with `esp_hal`: there a `Delay` waits.
    fn waits_the_chips_way(&self, word: &str) -> Option<Found> {
        let here = match word {
            "wait_ms" => "delay_millis",
            "wait_us" => "delay_micros",
            _ => return None,
        };
        let sheet = &self.sheet;
        // A task of Embassy waits with a timer of its own, and lets the others work meanwhile.
        let is_a_task = sheet.has("async fn");
        if is_a_task || self.marked() != word || !project::names(sheet.known.text(), "esp_hal") {
            return None;
        }
        let mut changes = vec![self.at_mark(format!("delay.{here}"))];
        match sheet.every_made("delay").as_slice() {
            [] => {
                changes.push(sheet.above_the_loop(self.line, &["let delay = Delay::new();".to_string()])?);
                if !sheet.has("Delay") {
                    changes.push(sheet.use_line("use esp_hal::delay::Delay;"));
                }
            }
            [made] if made.value.starts_with("Delay::new()") && sheet.reaches(made.line, self.line) => {}
            _ => return None,
        }
        say(
            words::KIT_WORD,
            own(changes, "This is how the chip's own library waits."),
        )
    }

    /// A sketch that brings in a part or two of the libraries by name, and not the rest:
    /// `use liyab::Board;` alone has no `#[entry]` and no `wait_ms`.
    fn a_part_alone(&self) -> Option<Found> {
        if self.sheet.has("liyab::prelude::*") {
            return None;
        }
        let of_the_libraries = |line: &usize| {
            let bare = self.sheet.bare(*line).trim();
            bare.starts_with("use liyab::") && bare.ends_with(';')
        };
        let lines: Vec<usize> = (1..=self.sheet.count()).filter(of_the_libraries).collect();
        let Some((first, others)) = lines.split_first() else {
            // Named only by its path: `liyab::BOARD`.
            let line = self.sheet.use_line(project::KIT_LINE);
            let mend = own(vec![line], "This line brings in all of Liyab's words.");
            return say(words::PRELUDE, mend);
        };
        let mut changes = vec![self.sheet.line_anew(*first, project::KIT_LINE)];
        changes.extend(others.iter().map(|line| self.sheet.line_out(*line)));
        say(
            words::PRELUDE,
            own(changes, "This line brings in all of Liyab's words."),
        )
    }

    /// Whether the sketch speaks to the chip without the Liyab libraries.
    fn is_written_with_the_chips_crate(&self) -> bool {
        const CRATES: [&str; 6] = [
            "esp_hal",
            "embassy_rp",
            "embassy_stm32",
            "embassy_executor",
            "cortex_m_rt",
            "riscv_rt",
        ];
        CRATES.iter().any(|name| project::names(self.sheet.known.text(), name))
    }

    /// A name that exists and only has to be brought in with `use`.
    fn to_be_brought_in(&self) -> Option<Found> {
        if self.advises("consider importing one of these") {
            return say(words::SEVERAL_HOMES, Mend::Drop);
        }
        let brings = |fix: &Fix| {
            fix.changes
                .iter()
                .all(|change| change.put.trim_start().starts_with("use "))
        };
        self.fix.filter(|fix| brings(fix))?;
        say(words::NOT_BROUGHT_IN, Mend::Keep)
    }

    /// The board under the name the sketch gives it, when it is started above the place and in
    /// the same function.
    fn board(&self) -> Option<String> {
        let (name, line) = self.sheet.board()?;
        let is_seen = line < self.line && self.sheet.function_of(line) == self.sheet.function_of(self.line);
        is_seen.then_some(name)
    }

    /// Whether the board is started before the place is reached, with a name for it or without:
    /// further up, or in another function.
    fn is_started(&self) -> bool {
        let sheet = &self.sheet;
        let starts_it = |line: &usize| sheet.bare(*line).contains("Board::start(");
        let is_before = |line: usize| line < self.line || sheet.function_of(line) != sheet.function_of(self.line);
        (1..=sheet.count()).filter(starts_it).any(is_before)
    }
}

/// The pins every board has a name for.
const PINS: [&str; 16] = [
    "ANALOG", "ANALOG_B", "BUTTON", "CS", "LED", "MISO", "MOSI", "PIN_A", "PIN_B", "PIN_C", "PIN_D", "RX", "SCK",
    "SCL", "SDA", "TX",
];

/// Whether `use liyab::prelude::*;` brings a word in: a part, a function, a pin or a macro.
fn is_a_word_of_the_libraries(word: &str) -> bool {
    matches!(word, "print" | "println" | "entry")
        || PINS.contains(&word)
        || kit_guide::part(word).is_some()
        || stands_alone(word)
}

/// Whether a word of the Liyab libraries is called by itself, without a thing in front:
/// `wait_ms`, and `heard`, although that one stands on the card of the `Line` it gives.
fn stands_alone(word: &str) -> bool {
    kit_guide::named(word)
        .iter()
        .any(|known| known.kind == kit_guide::Kind::Alone)
}

/// An answer in words of its own.
fn say(help: Help, mend: Mend) -> Option<Found> {
    Some(Found { help: Some(help), mend })
}

/// The same, with the line as it will stand in the first step. The words for a slip show one
/// from another sketch there.
fn say_with_line(slip: &Slip, help: Help, mend: Mend) -> Option<Found> {
    let Some(line) = slip.line_after(&mend) else {
        return say(help, mend);
    };
    let first = kept(format!("Write `{line}`."));
    let others = help.try_this.iter().skip(1).copied();
    let steps = std::iter::once(first).chain(others).collect();
    let help = Help {
        try_this: kept_steps(steps),
        ..help
    };
    say(help, mend)
}

/// The words for the number of the error are right: only the change is looked at.
fn only(mend: Mend) -> Option<Found> {
    Some(Found { help: None, mend })
}

/// A change of Lia's. `says` is one short sentence about it.
fn own(changes: Vec<Change>, says: impl Into<String>) -> Mend {
    if changes.is_empty() {
        return Mend::Drop;
    }
    Mend::Own(Fix {
        changes,
        says: says.into(),
        by: By::Lia,
    })
}

/// The same for a change that may not be there: then none is offered.
fn own_if(change: Option<Change>, says: impl Into<String>) -> Mend {
    change.map_or(Mend::Drop, |change| own(vec![change], says))
}

/// The letters of a line from one column to another, counted from one.
fn cut(line: &str, from: usize, to: usize) -> String {
    line.chars()
        .take(to.saturating_sub(1))
        .skip(from.saturating_sub(1))
        .collect()
}

/// What a message has in backticks.
fn in_backticks(message: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = message.split('`').collect();
    if parts.len().is_multiple_of(2) {
        // The last mark opens and nothing closes it.
        parts.pop();
    }
    parts.into_iter().skip(1).step_by(2).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{read_message, Does, Message, ShownLine};
    use crate::{explain, lessons};
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;

    /// A sketch with one slip in it, the first error the compiler gives for it on an ESP32-C3,
    /// and what has to be said of it.
    #[derive(Clone, Debug, Default, Deserialize)]
    #[serde(default)]
    struct Tried {
        id: String,
        /// The whole sketch.
        code: String,
        /// The message as cargo writes it with `--message-format=json`.
        says: serde_json::Value,
        /// The files that lay beside the sketch.
        files: Vec<String>,
        title: String,
        lesson: String,
        /// The lines that go in with one press, as they stand afterwards, each with its number.
        mend: Vec<String>,
    }

    /// What is said of it now.
    #[derive(Clone, Debug, Default, Serialize)]
    struct Said {
        id: String,
        title: String,
        means: String,
        steps: Vec<String>,
        lesson: String,
        mend: Vec<String>,
        /// The change as the card draws it, to be read by whoever makes the rows anew: a sign
        /// before each line, and what is lit between `«` and `»`.
        card: Vec<String>,
        /// What is said of the change, and who proposes it.
        says: String,
        by: String,
        /// The whole sketch with the change made.
        after: String,
    }

    fn from_the_environment(name: &str) -> Option<PathBuf> {
        std::env::var_os(name).map(PathBuf::from)
    }

    fn tried() -> Vec<Tried> {
        let others = from_the_environment("LIYAB_TRIED").map(|file| std::fs::read_to_string(file).unwrap());
        let rows = others.as_deref().unwrap_or(include_str!("../slips/tried.jsonl"));
        rows.lines().map(|row| serde_json::from_str(row).unwrap()).collect()
    }

    fn read(tried: &Tried) -> Diagnostic {
        let known = Known::of(&tried.code).with_files(tried.files.clone());
        match read_message(&tried.says.to_string(), &known) {
            Message::Diagnostic(diagnostic) => diagnostic,
            _ => panic!("no message of the compiler: {}", tried.says),
        }
    }

    fn drawn(line: &ShownLine) -> String {
        let mut marked = line.text.clone();
        for part in line.lit.iter().rev() {
            marked.insert(part.end, '»');
            marked.insert(part.start, '«');
        }
        let sign = match line.does {
            Does::Stays => ' ',
            Does::Was | Does::Goes => '-',
            Does::Changes => '~',
            Does::Comes => '+',
        };
        format!("{sign} {}: {marked}", line.number)
    }

    fn said(tried: &Tried) -> Said {
        let diagnostic = read(tried);
        let mut said = Said {
            id: tried.id.clone(),
            ..Said::default()
        };
        if let Some(help) = explain::of(&diagnostic) {
            said.title = help.title.to_string();
            said.means = help.means.to_string();
            said.steps = help.try_this.iter().map(|step| step.to_string()).collect();
            said.lesson = help.lesson.unwrap_or("").to_string();
        }
        if let Some(fix) = diagnostic.fix {
            let shown = fix.shown(&tried.code);
            said.mend = shown
                .into_iter()
                .map(|(line, text)| format!("{line}: {text}"))
                .collect();
            said.card = fix.lines(&tried.code).iter().map(drawn).collect();
            said.says = fix.says.clone();
            said.by = format!("{:?}", fix.by);
            said.after = fix.applied(&tried.code).map(|(after, _)| after).unwrap_or_default();
        }
        said
    }

    /// `LIYAB_TRIED` names other rows to read. With `LIYAB_TRIED_OUT` what is said of each is
    /// written to that file and not compared. That is how the rows are made anew after a rule
    /// has changed, and they are to be read before they are kept.
    #[test]
    fn every_slip_that_was_tried_gets_its_words_and_its_line() {
        let rows = tried();
        let all: Vec<Said> = rows.iter().map(said).collect();
        if let Some(file) = from_the_environment("LIYAB_TRIED_OUT") {
            let lines: Vec<String> = all.iter().map(|said| serde_json::to_string(said).unwrap()).collect();
            std::fs::write(file, lines.join("\n") + "\n").unwrap();
            return;
        }
        let mut other = Vec::new();
        for (row, said) in rows.iter().zip(&all) {
            if (&said.title, &said.lesson, &said.mend) != (&row.title, &row.lesson, &row.mend) {
                other.push(format!(
                    "{}:\n  wanted '{}' ({}) {:#?}\n  said   '{}' ({}) {:#?}",
                    row.id, row.title, row.lesson, row.mend, said.title, said.lesson, said.mend
                ));
            }
        }
        assert!(
            other.is_empty(),
            "{} of {} are said otherwise:\n{}",
            other.len(),
            rows.len(),
            other.join("\n")
        );
    }

    /// What is put together from the sketch follows the same rules as a text that is always the
    /// same.
    #[test]
    fn whatever_is_said_can_be_taken_in_at_once() {
        for said in tried().iter().map(said).filter(|said| !said.title.is_empty()) {
            let about = &said.id;
            assert!(!said.title.ends_with('.'), "{about}: a title has no full stop");
            assert!(
                said.title.chars().count() <= 72,
                "{about}: '{}' is a long title",
                said.title
            );
            assert!(said.means.ends_with('.'), "{about}: '{}' is not a sentence", said.means);
            assert!(!said.steps.is_empty(), "{about}: nothing to try");
            for step in &said.steps {
                assert!(step.ends_with(['.', '?', ':']), "{about}: '{step}' is not a sentence");
            }
            for text in [&said.title, &said.means].into_iter().chain(&said.steps) {
                assert!(
                    text.matches('`').count() % 2 == 0,
                    "{about}: a mark for code is not closed in '{text}'"
                );
                assert!(
                    !text.contains(['\u{2014}', '\u{2013}']),
                    "{about}: a long dash in '{text}'"
                );
            }
            if !said.lesson.is_empty() {
                assert!(
                    lessons::find(&said.lesson).is_some(),
                    "{about}: there is no lesson {}",
                    said.lesson
                );
            }
        }
    }

    #[test]
    fn the_words_for_slips_are_short_and_plain() {
        let by_number = words::BY_NUMBER.iter().map(|(_, help)| *help);
        for help in words::EVERY.iter().copied().chain(by_number) {
            let title = help.title;
            assert!(!title.ends_with('.') && title.chars().count() <= 72, "{title}");
            assert!(
                help.means.ends_with('.') && help.means.chars().count() <= 330,
                "{title}: {}",
                help.means
            );
            assert!(!help.try_this.is_empty(), "{title}: nothing to try");
            for step in help.try_this {
                assert!(step.ends_with('.') && step.chars().count() <= 220, "{title}: '{step}'");
            }
            for text in [help.title, help.means].iter().chain(help.try_this) {
                assert!(
                    text.matches('`').count() % 2 == 0,
                    "a mark for code is not closed in '{text}'"
                );
                for never in [
                    "\u{2014}",
                    "\u{2013}",
                    "trait bound",
                    "lifetime",
                    "borrow checker",
                    "monomorph",
                ] {
                    assert!(!text.contains(never), "{title}: '{never}' in '{text}'");
                }
            }
            if let Some(lesson) = help.lesson {
                assert!(lessons::find(lesson).is_some(), "{title}: there is no lesson {lesson}");
            }
        }
    }

    /// A message can be about a sketch that is not the one at hand: a place behind the end of a
    /// line, a line that is gone, letters that take more than one byte.
    #[test]
    fn no_sketch_brings_a_rule_to_a_stop() {
        for row in tried() {
            let lines: Vec<&str> = row.code.lines().collect();
            let mut others: Vec<String> = (0..lines.len()).map(|count| lines[..count].join("\n")).collect();
            others.push(format!("\n\n{}", row.code));
            others.push(row.code.replace('e', "é").replace(' ', "\u{a0}"));
            others.push(row.code.replace("    ", "\t"));
            others.push(row.code.replace('\n', "\r\n"));
            others.push(row.code.replace(['(', ')'], ""));
            for sketch in others {
                let row = Tried { code: sketch, ..row.clone() };
                let diagnostic = read(&row);
                if let Some(fix) = &diagnostic.fix {
                    fix.shown(&row.code);
                }
            }
        }
    }

    #[test]
    fn a_word_of_the_libraries_that_stands_alone_is_known() {
        for word in ["heard", "wait_ms", "random"] {
            assert!(is_a_word_of_the_libraries(word) && stands_alone(word), "{word}");
        }
        assert!(is_a_word_of_the_libraries("Servo") && !stands_alone("Servo"));
        assert!(
            !is_a_word_of_the_libraries("turn_to") && !stands_alone("turn_to"),
            "it is said of a servo"
        );
    }

    #[test]
    fn a_name_that_ended_at_a_brace_is_told_from_one_that_never_was() {
        let sketch = by_hand::in_the_loop("{\n    let far = 5;\n}\nprintln!(\"{}\", «far»);");
        let never = by_hand::error("E0425", "cannot find value `far` in this scope", &sketch);
        let ended = by_hand::error("E0425", "cannot find value `far` in this scope", &sketch)
            .advice(&["the binding `far` is available in a different scope in the same function"]);
        assert_eq!(ended.title(), words::OTHER_SCOPE.title);
        assert_ne!(never.title(), "");
    }
}
