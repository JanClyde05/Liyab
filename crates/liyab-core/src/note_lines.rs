//! The lines Lia shows under her words, made into sketches the compiler can read.
//!
//! What a student copies has to build. The recipes were held to that from the start
//! (`answers::recipes_sketch`), since a button puts them into the sketch. The lines under the
//! other notes were not. On 22 December 2026 all of them were built for the first time: five of
//! ninety-seven did not, and one that did would have stopped nine boards of ten.
//!
//! The lines stay in their note. `answers/lines.toml` says what stands around them: the names a
//! note takes for granted (a `reading`, a `sensor`), and for which chips the lines are. A note
//! with lines that is not on that list fails a test, so a new note cannot leave this out.
//! `liyab-check notes --board ID` builds the sketches.

use crate::answers;
use crate::boards::{Board, Family};
use crate::data::{self, Files, Kind};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// What the lines of a note are written with, and so what they are built with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum With {
    /// The Liyab libraries, or plain Rust: every board.
    Kit,
    /// `esp-hal`: the ESP32 family.
    Esp,
    /// The same, for those of the family with a RISC-V processor.
    Riscv,
    /// `cortex-m-rt`: the RP2040 and the STM32.
    Arm,
    /// `embassy-rp`: the RP2040.
    Rp,
    /// No Rust: commands, a table, a file of another kind.
    Text,
    /// A test that runs on a computer, built by hand.
    Pc,
}

/// What stands around the lines of one note.
#[derive(Clone, Debug, Deserialize)]
pub struct Around {
    pub note: String,
    #[serde(rename = "for")]
    pub with: With,
    /// Rust, with `@@` where the lines go.
    #[serde(default = "in_main")]
    around: String,
    /// Words taken out before the lines are built, since a program has one of them.
    #[serde(default)]
    cut: Vec<String>,
    /// The error the lines are there to show: they have to fail with it.
    #[serde(default)]
    pub wrong: Option<String>,
    /// For what is not built: what it is.
    #[serde(default)]
    pub why: String,
}

/// The lines stand in a function that is handed the board, as `main` would have it.
fn in_main() -> String {
    "fn lines(mut board: Board) {\n@@\n}\n".to_string()
}

impl Around {
    /// Whether the lines need nothing but the board that is started: they build inside `main` as they stand.
    pub fn stand_alone(&self) -> bool {
        self.with == With::Kit && self.around == in_main() && self.cut.is_empty() && self.wrong.is_none()
    }
}

#[derive(Deserialize)]
struct File {
    lines: Vec<Around>,
}

/// What stands around the lines of every note that has some, in the order of the list.
pub fn all() -> &'static [Around] {
    static READ: OnceLock<Vec<Around>> = OnceLock::new();
    READ.get_or_init(|| {
        let file: File = toml::from_str(include_str!("../answers/lines.toml"))
            .unwrap_or_else(|problem| panic!("answers/lines.toml: {problem}"));
        file.lines
    })
}

/// A sketch that is built and never run.
pub struct Sketch {
    /// The name of its project.
    pub name: String,
    pub source: String,
    /// The notes whose lines are in it.
    pub notes: Vec<&'static str>,
    /// The error it has to fail with. Nothing for one that has to build.
    pub wrong: Option<&'static str>,
}

impl Sketch {
    /// The files its lines take in from beside a sketch, each as a new one of its kind begins.
    pub fn files(&self) -> Files {
        let named: BTreeMap<String, String> = data::taken_in(&self.source)
            .into_iter()
            .map(|(name, _)| {
                let holds = Kind::of(&name).begins_as().to_string();
                (name, holds)
            })
            .collect();
        if named.is_empty() {
            Files::None
        } else {
            Files::With(named.into_iter().collect())
        }
    }
}

/// The sketches with every line of every note that is meant for a board: one with those written
/// with the Liyab libraries, one with those written with the crates of the chip, and one for each
/// note that shows a mistake.
pub fn sketches(board: &Board) -> Vec<Sketch> {
    let is_for_the_chip = |with: With| match board.family {
        Family::EspRiscv => matches!(with, With::Esp | With::Riscv),
        Family::EspXtensa => with == With::Esp,
        Family::Rp => matches!(with, With::Arm | With::Rp),
        Family::Stm32 => with == With::Arm,
        _ => false,
    };
    let mut made = Vec::new();
    let groups: [(&str, &str, &dyn Fn(With) -> bool); 2] = [
        ("notes-kit", KIT, &|with| with == With::Kit),
        ("notes-chip", of_the_chip(board.family), &is_for_the_chip),
    ];
    for (name, frame, is_meant) in groups {
        let meant = || all().iter().filter(|around| is_meant(around.with));
        let right: Vec<&'static Around> = meant().filter(|around| around.wrong.is_none()).collect();
        if !right.is_empty() {
            made.push(sketch(name.to_string(), frame, &right, board));
        }
        for wrong in meant().filter(|around| around.wrong.is_some()) {
            made.push(sketch(format!("note-{}", wrong.note), frame, &[wrong], board));
        }
    }
    made
}

fn sketch(name: String, frame: &str, notes: &[&'static Around], board: &Board) -> Sketch {
    let uses_the_kit = frame.contains("liyab::prelude");
    let mut source = frame.to_string();
    for around in notes {
        let mut lines = answers::find(&around.note).map_or_else(String::new, |note| note.more.clone());
        for word in &around.cut {
            lines = lines.replace(word.as_str(), "");
        }
        let module = around.note.replace('-', "_");
        let kit = if uses_the_kit { "    use liyab::prelude::*;\n" } else { "" };
        let inside = around.around.replace("@@", &lines);
        source.push_str(&format!("\nmod note_{module} {{\n{kit}{inside}\n}}\n"));
    }
    Sketch {
        name,
        source: board.fill(&source),
        notes: notes.iter().map(|around| around.note.as_str()).collect(),
        wrong: notes.first().and_then(|around| around.wrong.as_deref()),
    }
}

/// How a sketch with the Liyab libraries begins, and its `main`.
const KIT: &str = "\
#![no_std]
#![no_main]
#![allow(unused, unreachable_code)]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let _board = Board::start();
    loop {}
}
";

/// The same with the crates of the chip itself.
fn of_the_chip(family: Family) -> &'static str {
    match family {
        Family::EspRiscv | Family::EspXtensa => {
            "\
#![no_std]
#![no_main]
#![allow(unused, unreachable_code)]

use esp_backtrace as _;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    loop {}
}
"
        }
        // The crate of the chip brings the memory of an STM32 and the first bytes an RP2040
        // starts from. A sketch that does not name it is not linked with it.
        Family::Rp => {
            "\
#![no_std]
#![no_main]
#![allow(unused, unreachable_code)]

use embassy_rp as _;
use panic_halt as _;

#[cortex_m_rt::entry]
fn main() -> ! {
    loop {}
}
"
        }
        _ => {
            "\
#![no_std]
#![no_main]
#![allow(unused, unreachable_code)]

use embassy_stm32 as _;
use panic_halt as _;

#[cortex_m_rt::entry]
fn main() -> ! {
    loop {}
}
"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards;
    use std::collections::BTreeSet;

    #[test]
    fn every_note_with_lines_is_on_the_list_and_nothing_else_is() {
        let with_lines: BTreeSet<&str> = answers::all()
            .iter()
            .filter(|note| !note.more.is_empty() && !note.put)
            .map(|note| note.id.as_str())
            .collect();
        let listed: Vec<&str> = all().iter().map(|around| around.note.as_str()).collect();
        let each_once: BTreeSet<&str> = listed.iter().copied().collect();
        assert_eq!(listed.len(), each_once.len(), "a note is on the list twice");
        let missing: Vec<&&str> = with_lines.difference(&each_once).collect();
        let gone: Vec<&&str> = each_once.difference(&with_lines).collect();
        assert!(missing.is_empty(), "answers/lines.toml does not say how these are built: {missing:?}");
        assert!(gone.is_empty(), "these are on the list and have no lines: {gone:?}");
        for around in all() {
            let is_built = !matches!(around.with, With::Text | With::Pc);
            assert!(around.around.matches("@@").count() == 1, "{}: one place for the lines", around.note);
            assert_eq!(around.why.is_empty(), is_built, "{}: what is not built says what it is", around.note);
        }
    }

    #[test]
    fn a_file_the_lines_take_in_is_beside_the_sketch_they_are_built_in() {
        let board = boards::find("rp2040-zero").unwrap();
        let sketches = sketches(board);
        let kit = sketches.iter().find(|sketch| sketch.name == "notes-kit").unwrap();
        let Files::With(files) = kit.files() else {
            panic!("no file beside the lines of the notes");
        };
        let page = files.iter().find(|(name, _)| name == "index.html").expect("the page of the notes");
        assert!(page.1.contains("<h1>"));
    }

    #[test]
    fn the_sketches_can_be_read_and_every_line_is_in_one_of_them() {
        let mut built: BTreeSet<&str> = BTreeSet::new();
        for board in boards::all().iter().filter(|board| board.can_build()) {
            for sketch in sketches(board) {
                assert!(
                    syn::parse_file(&sketch.source).is_ok(),
                    "{}: {} is not Rust that can be read",
                    board.id,
                    sketch.name
                );
                assert!(!sketch.source.contains("@@") && !sketch.source.contains("{{PIN"), "{}", sketch.name);
                assert_eq!(sketch.wrong.is_some(), sketch.name.starts_with("note-"));
                built.extend(sketch.notes);
            }
        }
        for around in all() {
            let is_built = !matches!(around.with, With::Text | With::Pc);
            assert_eq!(built.contains(around.note.as_str()), is_built, "{}", around.note);
        }
    }
}
