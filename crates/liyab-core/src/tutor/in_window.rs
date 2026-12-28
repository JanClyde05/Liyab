//! Round 24: a question about Liyab itself, and the note of the window that answers it.
//!
//! "Our teacher wants to use this for forty students", "the animations are annoying": who has just opened the program asks
//! about the program. Nobody outside does, so the questions she learned from hold next to none of these, and the net and the
//! judge (`decide.rs`) were sure in one of five. The list of the window (`window.rs`) knows them by their words, and there
//! are always other words.
//!
//! So the notes of the window have a small judge of their own: for each of them one line through the numbers the encoder gives
//! for a question, and one line for "none of these" (`liyab_sense::Subjects`). It learned from 1,431 questions written for
//! it, 28 December 2026; `docs/research/round24/in_window.py` makes `answers/in-window.bin` and says how often it is right.

use super::decide::{Asked, Reply, Weighed};
use super::*;
use crate::sense;

/// From here on its note is said where the notes gave no sure answer: 91 of 100 were right.
const SURE: f32 = 0.45;
/// That much is enough when the notes put the same one first.
const OF_ONE_MIND: f32 = 0.3;
/// And from here on it takes the word from another note that was sure, but not from one that was surer than this.
const OVER_ANOTHER: f32 = 0.6;
const TOO_SURE: f32 = 0.88;
/// From here on it is offered beside the others.
const OFFERED: f32 = 0.12;

/// The note of the window that a question is most likely about, how likely that is, and how likely it is about something else.
fn likely(asked: &Asked) -> Option<(&'static Note, f32, f32)> {
    let subjects = sense::in_window()?;
    let chances = subjects.chances(asked.vector()?);
    let (none, of_notes) = chances.split_last()?;
    let (at, chance) = of_notes.iter().copied().enumerate().max_by(|one, other| one.1.total_cmp(&other.1))?;
    Some((answers::find(&subjects.names[at])?, chance, *none))
}

/// The notes that are offered, with this one among them: first where it is likely, and second where it only may be meant.
fn beside(near: Vec<&'static Note>, note: &'static Note, chance: f32) -> Vec<&'static Note> {
    if chance < OFFERED {
        return near;
    }
    let is_there = near.iter().any(|other| other.id == note.id);
    if is_there && chance < OF_ONE_MIND {
        return near;
    }
    let mut offered: Vec<_> = near.into_iter().filter(|other| other.id != note.id).collect();
    offered.insert(if chance >= OF_ONE_MIND { 0 } else { offered.len().min(1) }, note);
    offered.truncate(3);
    offered
}

/// "Which lesson teaches Wi-Fi": how lessons are looked for is no answer when she can name them.
const HOW_TO_FIND_ONE: &str = "window-finding-lesson";

/// "How do I print something" is asked of println. Only who speaks of paper, or of the sketch itself, wants it on paper.
const ON_PAPER: &str = "window-sketch-on-paper";

fn wants_paper(words: &[String]) -> bool {
    const SAID_OF_PAPER: &str = "paper printer page pages pdf sketch sketches code program lesson lessons file homework report hardcopy";
    words.iter().any(|word| SAID_OF_PAPER.split_ascii_whitespace().any(|known| known == word))
}

/// What she does with a question, once the window has been heard. `names_lessons` says that she has lessons to name for it.
pub(super) fn heard(asked: &Asked, weighed: &[Weighed], decided: Reply, names_lessons: bool) -> Reply {
    let may_be_it = |note: &Note| !(names_lessons && note.id == HOW_TO_FIND_ONE) && (note.id != ON_PAPER || wants_paper(&asked.words));
    let Some((note, chance, none)) = likely(asked).filter(|(note, ..)| may_be_it(note)) else {
        return decided;
    };
    let says = |least: f32| chance > none && chance >= least;
    let is_too_sure = weighed.first().is_some_and(|first| first.helps >= TOO_SURE);
    match decided {
        Reply::Say(said) if said.id == note.id || is_too_sure || !says(OVER_ANOTHER) => Reply::Say(said),
        Reply::Say(_) => Reply::Say(note),
        Reply::AskBack(near) | Reply::Stop(near)
            if says(SURE) || says(OF_ONE_MIND) && near.first().is_some_and(|first| first.id == note.id) =>
        {
            Reply::Say(note)
        }
        Reply::AskBack(near) => Reply::AskBack(beside(near, note, chance)),
        Reply::Stop(near) => Reply::Stop(beside(near, note, chance)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guess(question: &str) -> Option<(&'static str, f32)> {
        let board = boards::find("esp32-c3-supermini").unwrap();
        likely(&Asked::of(question, board)).filter(|(_, chance, none)| chance > none).map(|(note, chance, _)| (note.id.as_str(), chance))
    }

    /// None of these stands in the list of the window, among the questions it learned from, or in a note.
    #[test]
    fn a_question_about_liyab_is_known_and_one_about_the_board_is_not() {
        if sense::encoder().is_none() {
            return;
        }
        for (question, note) in [
            ("our teacher wants to use this for 40 students", "window-liyab-in-class"),
            ("the animations are annoying", "window-less-movement"),
            ("how do i skip the start video", "window-opening-of-liyab"),
            ("do i have to install something before using this", "window-what-is-installed-on-this-computer"),
            ("i deleted a sketch by accident", "window-sketch-that-is-gone"),
        ] {
            let (found, chance) = guess(question).expect("the file reads");
            assert!(found == note && chance >= SURE, "{question}: {found} {chance}");
        }
        for question in [
            "how do i connect a servo to my board",
            "what is the difference between i2c and spi",
            "my motor makes a noise and does not turn",
            "blink the led three times when the button is pressed",
            "how long does a battery of 2000 mah last",
            "why does the compiler say value used after move",
        ] {
            assert!(guess(question).is_none_or(|(_, chance)| chance < OF_ONE_MIND), "{question}: {:?}", guess(question));
        }
    }

    #[test]
    fn it_knows_every_note_that_the_window_leads_to() {
        let subjects = sense::in_window().expect("answers/in-window.bin reads and is of this encoder");
        let known: BTreeSet<&str> = subjects.names.iter().map(String::as_str).collect();
        let missing: Vec<&str> = window::notes().filter(|note| !known.contains(note)).collect();
        assert!(missing.is_empty(), "run docs/research/round24/in_window.py CHECKER --write: {missing:?}");
        assert!(subjects.names.iter().all(|note| answers::find(note).is_some()));
    }
}
