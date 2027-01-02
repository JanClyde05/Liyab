//! Lia's notes: what she knows by heart, and answers in Ask.
//!
//! A note is a few sentences on one thing a student asks about: what `mut` is, why an LED
//! wants a resistor, what a broker does. The notes are files of words and no code of the
//! application, as the lessons are: `answers/*.toml`. There is one file for the language,
//! one for the chip and what is wired to it, one for networks, one for Liyab itself, one
//! for programming in general, one of recipes: how a thing is done, with lines that can be
//! put into a sketch as they stand, one that goes deeper into what students ask next, one
//! of what is asked often and had no note, and one of what people ask who are no students.
//!
//! Each note is written to be said aloud, because she says it: her voice is recorded from
//! these words (`tools/make_lia.py`), so a note holds sentences and nothing that cannot be
//! spoken. Lines of a program go in `more`, which is shown under her words and not said.
//!
//! Nothing here is made up as the program runs. A question is matched to a note
//! (`tutor.rs`), and where no note fits she says so and offers the nearest ones. The owner
//! asked on 14 December 2026 that she answer every programming question and that her
//! answers be spoken; a recorded voice can only say what was written beforehand, so what
//! that comes to is many notes, each of them true.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// How she holds herself while she says a thing. The window has a few movements for each,
/// so that an answer about a radio does not look like an answer about a mistake.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Manner {
    /// An idea, said plainly.
    #[default]
    Idea,
    /// A word of the language, with lines that show it.
    Code,
    /// What is inside the chip.
    Chip,
    /// What is wired to it.
    Wire,
    /// Anything that goes through the air.
    Radio,
    /// The window and its tools.
    Tool,
    /// Something that went wrong, and how to mend it.
    Fix,
    /// Numbers and bits.
    Count,
    /// Waiting, and how long things take.
    Time,
    /// Something to take care with.
    Warn,
    /// A library.
    Crate,
    /// She has looked at the student's own sketch.
    Look,
    /// She asks which of a few things is meant.
    Choose,
    /// She has no note on it.
    Unknown,
    /// Round 20: a hello, and all that is said between two people and not about a board.
    Hello,
    /// Something to be glad about: a thank you, a light that blinks.
    Glad,
    /// Somebody is tired, afraid or sad, or needs a hand.
    Care,
    /// A joke.
    Play,
}

impl Manner {
    /// Every manner, for whoever needs one of each.
    pub const ALL: [Manner; 18] = [
        Manner::Idea,
        Manner::Code,
        Manner::Chip,
        Manner::Wire,
        Manner::Radio,
        Manner::Tool,
        Manner::Fix,
        Manner::Count,
        Manner::Time,
        Manner::Warn,
        Manner::Crate,
        Manner::Look,
        Manner::Choose,
        Manner::Unknown,
        Manner::Hello,
        Manner::Glad,
        Manner::Care,
        Manner::Play,
    ];
}

#[derive(Clone, Debug, Deserialize)]
pub struct Note {
    /// Its name: small letters and hyphens. The recording of it is `ask/` and this.
    pub id: String,
    /// What it is about, in a few words, over the answer.
    pub title: String,
    /// The ways the question is put, with a bar between them.
    pub ask: String,
    /// Round 19: ways the note is found by and does not claim to answer, with a bar between
    /// them. "sd card" finds the note on SPI, which says only that SD cards use that bus. The
    /// router reads them as it reads `ask`. They are not among the questions the note declares,
    /// so a question that means one of them is offered the note and not told it.
    #[serde(default)]
    pub find: String,
    /// Round 14: the questions the note answers, each written from its own words and never
    /// from a question somebody asked. She answers with the note only when a question means
    /// nearly what one of these, one of its ways of being asked or its title means
    /// (`sense.rs`).
    #[serde(default)]
    pub points: Vec<String>,
    /// What she says.
    pub say: String,
    /// Lines of a program shown under it, and not said.
    #[serde(default)]
    pub more: String,
    /// The lesson that goes further, by its id.
    #[serde(default)]
    pub lesson: Option<String>,
    /// Round 30: the whole program for it in the Examples list, by its id, where the lines are too many for a note.
    #[serde(default)]
    pub example: String,
    #[serde(default)]
    pub manner: Manner,
    /// The notes beside this one, by their ids.
    #[serde(default)]
    pub see: Vec<String>,
    /// Whether the lines under it are whole: they can be put into a sketch as they
    /// stand, inside main after the board is started. A check builds every such note.
    #[serde(default)]
    pub put: bool,
    /// Round 11: for a note about one named thing (a relay, a MAC address), the words of
    /// which a question must contain one before this note may answer it. A word met in
    /// another sense ("AC" for a relay, "ID" for an address) is not the thing. Empty for
    /// most notes.
    #[serde(default)]
    pub subject: Vec<String>,
    /// Round 12: numbers from a datasheet or a standard, shown under what she says and not
    /// said, since no recording has them. Each holds for one chip, or for none in particular,
    /// and names where it comes from.
    #[serde(default)]
    pub figures: Vec<Figure>,
}

/// Round 12: a number for a note, with its source. "How much current can a pin give" is
/// answered by the note on what a pin can drive together with what the datasheet of the
/// chip in front of the student says, not by "a few milliamps" alone.
#[derive(Clone, Debug, Deserialize)]
pub struct Figure {
    /// The chip it holds for, as the boards name it or the start of that name
    /// ("ESP32-C3", "RP2040", "STM32F103"), or empty for a fact of no chip in particular.
    #[serde(default)]
    pub chip: String,
    /// A sentence or two, shown as it stands.
    pub text: String,
    /// Where the numbers come from, shown after them.
    pub source: String,
}

impl Figure {
    /// The figure as it is shown: its words and then where they come from.
    pub fn shown(&self) -> String {
        format!("{} Source: {}.", self.text, self.source)
    }
}

impl Note {
    /// The name of the recording of this note in her bank.
    pub fn voice(&self) -> String {
        format!("ask/{}", self.id)
    }

    /// Round 15: what the note checker reads of this note: its title and what she says, as
    /// the checker was trained on them (`note_text` in `docs/research/round15/train_checker.py`).
    pub fn checked_text(&self) -> String {
        format!("{}. {}", self.title, self.say)
    }
}

#[derive(Deserialize)]
struct File {
    note: Vec<Note>,
}

/// Every file of notes. A new file is one more line here.
const FILES: &[&str] = &[
    include_str!("../answers/rust.toml"),
    include_str!("../answers/embedded.toml"),
    include_str!("../answers/network.toml"),
    include_str!("../answers/liyab.toml"),
    include_str!("../answers/programming.toml"),
    include_str!("../answers/recipes.toml"),
    include_str!("../answers/deeper.toml"),
    include_str!("../answers/often.toml"),
    include_str!("../answers/people.toml"),
];

/// Every note, in the order of the files.
pub fn all() -> &'static [Note] {
    static PARSED: OnceLock<Vec<Note>> = OnceLock::new();
    PARSED.get_or_init(|| {
        let mut notes = Vec::new();
        for (index, text) in FILES.iter().enumerate() {
            let file: File = toml::from_str(text)
                .unwrap_or_else(|problem| panic!("the file of notes number {}: {problem}", index + 1));
            for mut note in file.note {
                // A block of lines is written with a break after its opening quotes and
                // before its closing ones, and neither belongs to the lines.
                note.more = note.more.trim_matches('\n').to_string();
                notes.push(note);
            }
        }
        notes
    })
}

pub fn find(id: &str) -> Option<&'static Note> {
    all().iter().find(|note| note.id == id)
}

/// Every recipe as one sketch: the lines of each note that says they can be put in, in a
/// function of their own that is handed the board, as main would have it. The compiler
/// then reads every one of them for a board: `liyab-check recipes` builds it. Gives the
/// sketch, and how many recipes are in it. Round 22: the lines of the parts in
/// `answers/wires.toml`, of the projects in `answers/projects.toml` and of the words in
/// `answers/syntax.toml` are among them. Round 28: and every word that is offered after the
/// dot of a text, a list or a number.
pub fn recipes_sketch() -> (String, usize) {
    let after_a_dot = crate::plain::lines_to_build();
    let words = after_a_dot.iter().map(|(kind, lines)| ("a word after a dot", kind.as_str(), lines.as_str()));
    let recipes = all().iter().filter(|note| note.put).map(|note| (note.id.as_str(), note.title.as_str(), note.more.as_str()));
    let of_the_cards = crate::tutor::card_programs().map(|(id, title, lines)| (id, title, lines));
    sketch_of(recipes.chain(of_the_cards).chain(words))
}

/// Programs that stand in main as one sketch, each in a function of its own: where it is from, its name, and its lines.
pub fn sketch_of<'a>(programs: impl Iterator<Item = (&'a str, &'a str, &'a str)>) -> (String, usize) {
    let mut sketch = String::from(
        "//! Every recipe of Lia's notes, each in a function of its own, to be built and not run.\n\n#![no_std]\n#![no_main]\n#![allow(unused, unreachable_code)]\n\nuse liyab::prelude::*;\n\n",
    );
    let mut count = 0;
    for (id, title, lines) in programs {
        sketch.push_str(&format!("// {id}: {title}\nfn recipe_{count}(mut board: Board) {{\n"));
        for line in lines.lines() {
            if !line.trim().is_empty() {
                sketch.push_str("    ");
                sketch.push_str(line);
            }
            sketch.push('\n');
        }
        sketch.push_str("}\n\n");
        count += 1;
    }
    sketch.push_str("#[entry]\nfn main() -> ! {\n    let _board = Board::start();\n    loop {}\n}\n");
    (sketch, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lessons;

    #[test]
    fn there_are_many_notes_and_no_two_share_a_name() {
        let notes = all();
        assert!(notes.len() >= 200, "only {} notes", notes.len());
        for (index, note) in notes.iter().enumerate() {
            assert!(
                !notes[..index].iter().any(|other| other.id == note.id),
                "{} is there twice",
                note.id
            );
            assert!(
                note.id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'),
                "{}: a name is small letters, figures and hyphens",
                note.id
            );
            assert!(find(&note.id).is_some());
        }
    }

    #[test]
    fn a_note_is_sentences_that_can_be_said() {
        for note in all() {
            let which = &note.id;
            // As long as a step of a lesson may be: it is said in one breath of the voice.
            let letters = note.say.chars().count();
            assert!((60..=460).contains(&letters), "{which}: {letters} letters");
            assert!(!note.say.contains('\n'), "{which}: what she says is one paragraph");
            assert!(note.say.ends_with('.'), "{which}: it ends in a full stop");
            assert!(!note.title.ends_with('.') && note.title.chars().count() <= 44, "{which}: {}", note.title);
            for text in [&note.say, &note.title, &note.more, &note.ask, &note.find] {
                assert!(!text.contains('\u{2014}') && !text.contains('\u{2013}'), "{which}: a long dash");
                assert!(!text.contains('\t'), "{which}: a tab");
            }
            // Lines of a program are in `more`, not in what she says.
            for mark in ["{", "}", ";", "=>", "()"] {
                assert!(!note.say.contains(mark), "{which}: `{mark}` cannot be said");
            }
            assert!(!note.ask.trim().is_empty() && !note.ask.contains("||"), "{which}: how it is asked");
            assert!(note.ask.split('|').count() >= 4, "{which}: it is asked in more ways than that");
        }
    }

    #[test]
    fn round14_every_note_declares_two_to_six_points_it_answers() {
        for note in all() {
            let which = &note.id;
            assert!((2..=6).contains(&note.points.len()), "{which}: {} points", note.points.len());
            for (index, point) in note.points.iter().enumerate() {
                assert!(point.ends_with('?') && point.chars().count() <= 90, "{which}: {point}");
                assert!(point.chars().next().is_some_and(char::is_uppercase), "{which}: {point}");
                assert!(!point.contains('\u{2014}') && !point.contains('\u{2013}'), "{which}: a long dash");
                assert!(
                    !note.points[..index].iter().any(|other| other.eq_ignore_ascii_case(point)),
                    "{which}: {point} twice"
                );
            }
        }
    }

    #[test]
    fn the_recipes_are_lines_of_a_program_that_can_be_read() {
        let (sketch, count) = recipes_sketch();
        assert!(count >= 30, "only {count} recipes");
        // Each is a piece of Rust as it is written: the whole of them reads as a file.
        let read = syn::parse_file(&sketch).unwrap_or_else(|problem| panic!("the recipes do not read as Rust: {problem}"));
        let functions = read.items.iter().filter(|item| matches!(item, syn::Item::Fn(_))).count();
        assert_eq!(functions, count + 1, "each recipe is a function, and main is one more");
        for note in all().iter().filter(|note| note.put) {
            assert!(!note.more.trim().is_empty(), "{} has no lines to put in", note.id);
            // A recipe is found by a question that says what is wanted, not by a word: it goes by such a name, or
            // it declares such a question.
            let wanted = note.id.starts_with("how-") || note.points.iter().any(|point| point.starts_with("How do I "));
            assert!(wanted, "{}", note.id);
            // What is put into main does not bring its own main, or the lines at the top.
            assert!(!note.more.contains("fn main") && !note.more.contains("#![no_std]"), "{}", note.id);
        }
    }

    #[test]
    fn what_a_note_points_to_is_there() {
        for note in all() {
            if let Some(lesson) = &note.lesson {
                assert!(lessons::find(lesson).is_some(), "{} points to the lesson {lesson}", note.id);
            }
            for other in &note.see {
                assert!(find(other).is_some(), "{} names the note {other}", note.id);
                assert_ne!(other, &note.id, "{} names itself", note.id);
            }
        }
    }

    #[test]
    fn every_manner_is_used_or_is_for_what_she_works_out() {
        for manner in Manner::ALL {
            let used = all().iter().any(|note| note.manner == manner);
            let small_talk = matches!(manner, Manner::Hello | Manner::Glad | Manner::Care | Manner::Play);
            let worked_out = small_talk || matches!(manner, Manner::Look | Manner::Choose | Manner::Unknown);
            assert!(used != worked_out, "{manner:?}");
        }
    }

    #[test]
    fn round12_every_figure_is_a_number_with_its_source_for_a_chip_liyab_builds_for() {
        let chips: Vec<&str> = crate::boards::all()
            .iter()
            .filter(|board| board.can_build())
            .map(|board| board.chip)
            .collect();
        let mut count = 0;
        for note in all() {
            let which = &note.id;
            for (index, figure) in note.figures.iter().enumerate() {
                count += 1;
                assert!(
                    figure.chip.is_empty() || chips.iter().any(|chip| chip.starts_with(figure.chip.as_str())),
                    "{which}: {} is not a chip Liyab builds for",
                    figure.chip
                );
                // One figure for each chip, and one for no chip in particular.
                assert!(
                    !note.figures[..index].iter().any(|other| other.chip == figure.chip),
                    "{which}: two figures for {:?}",
                    figure.chip
                );
                assert!(figure.text.chars().any(|letter| letter.is_ascii_digit()), "{which}: a figure gives a number");
                assert!(figure.text.ends_with('.') && !figure.text.contains('\n'), "{which}: one paragraph");
                assert!((40..=320).contains(&figure.text.chars().count()), "{which}: {}", figure.text);
                assert!(!figure.source.trim().is_empty() && !figure.source.ends_with('.'), "{which}: its source");
                for text in [&figure.text, &figure.source] {
                    assert!(!text.contains('\u{2014}') && !text.contains('\u{2013}'), "{which}: a long dash");
                }
                // A chip of its own is named in its words, so that what is shown says which
                // chip it is about.
                assert!(figure.chip.is_empty() || figure.text.contains(figure.chip.as_str()), "{which}: {}", figure.text);
            }
        }
        assert!(count >= 12, "only {count} figures");
    }
}
