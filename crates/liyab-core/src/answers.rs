//! Lia's notes: what she knows by heart, and answers in Ask.
//!
//! A note is a few sentences on one thing a student asks about: what `mut` is, why an LED
//! wants a resistor, what a broker does. The notes are files of words and no code of the
//! application, as the lessons are: `answers/*.toml`. There is one file for the language,
//! one for the chip and what is wired to it, one for networks, one for Liyab itself and
//! one for programming in general.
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

use serde::Deserialize;
use std::sync::OnceLock;

/// How she holds herself while she says a thing. The window has a few movements for each,
/// so that an answer about a radio does not look like an answer about a mistake.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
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
    /// She has no note on it.
    Unknown,
}

impl Manner {
    /// Every manner, for whoever needs one of each.
    pub const ALL: [Manner; 13] = [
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
        Manner::Unknown,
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
    /// What she says.
    pub say: String,
    /// Lines of a program shown under it, and not said.
    #[serde(default)]
    pub more: String,
    /// The lesson that goes further, by its id.
    #[serde(default)]
    pub lesson: Option<String>,
    #[serde(default)]
    pub manner: Manner,
    /// The notes beside this one, by their ids.
    #[serde(default)]
    pub see: Vec<String>,
}

impl Note {
    /// The name of the recording of this note in her bank.
    pub fn voice(&self) -> String {
        format!("ask/{}", self.id)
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
            for text in [&note.say, &note.title, &note.more, &note.ask] {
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
            let worked_out = matches!(manner, Manner::Look | Manner::Unknown);
            assert!(used != worked_out, "{manner:?}");
        }
    }
}
