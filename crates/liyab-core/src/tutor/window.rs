//! Round 22: everything that stands in this window, by the words somebody would ask for it.
//!
//! "Keyboard shortcuts", "full screen", "how do I close this": of 170 questions about her own window she knew 77. The
//! notes had most of it, and two plain words about a button say too little for a search by meaning. What stands in the
//! window is a list, so `answers/window.toml` is one: the menus, the buttons and the keys, each with the ways to ask for
//! it, and a note or a sentence of its own.
//!
//! Only a question that asks for the thing and nothing else is answered here. "Upload fails" goes to the notes.

use super::syntax::{belongs_to_another, plain};
use super::wires::is_in;
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    thing: Vec<Thing>,
}

#[derive(Deserialize)]
struct Thing {
    /// What stands over an answer of its own, and the first way to ask for it.
    name: String,
    #[serde(default)]
    also: String,
    /// The note that answers.
    #[serde(default)]
    note: String,
    #[serde(default)]
    say: String,
    #[serde(default)]
    see: Vec<String>,
    #[serde(default)]
    lesson: Option<String>,
    /// While a lesson is open, that answers in its own way.
    #[serde(default)]
    outside: bool,
}

fn things() -> &'static [Thing] {
    static READ: OnceLock<Vec<Thing>> = OnceLock::new();
    READ.get_or_init(|| {
        let file: File = toml::from_str(include_str!("../../answers/window.toml")).unwrap_or_else(|problem| panic!("answers/window.toml: {problem}"));
        file.thing
    })
}

/// Every way to ask for a thing, the longest first.
fn names() -> &'static [(Vec<String>, usize)] {
    static READ: OnceLock<Vec<(Vec<String>, usize)>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut names: Vec<(Vec<String>, usize)> = things()
            .iter()
            .enumerate()
            .flat_map(|(at, thing)| std::iter::once(thing.name.as_str()).chain(thing.also.split('|')).map(move |way| (plain(way), at)))
            .filter(|(words, _)| !words.is_empty())
            .collect();
        names.sort_by_key(|(words, _)| std::cmp::Reverse((words.len(), words.iter().map(String::len).sum::<usize>())));
        names
    })
}

/// What stands beside the name of a thing when somebody asks where it is, what it does or how it is done, and that says
/// nothing by itself. "Why" and "help" are not among them: "why does it start over" and "help, upload" speak of trouble.
const ASKS: &str = "how do i we you can could to should would where is are what whats does did which when it its this that in on at of for with from here \
    there please tell show see find open get use using press click button key keys menu menus line liyab lia app application program ide window want need let \
    us me your possible way able have has be so just really now again dont know";

/// The thing a question asks for, when it asks for nothing else.
fn wanted(question: &str) -> Option<&'static Thing> {
    if question.len() > 100 {
        return None;
    }
    let said = plain(question);
    names().iter().find_map(|(name, at)| {
        let from = said.windows(name.len()).position(|window| window == name.as_slice())?;
        let mut rest = said[..from].iter().chain(&said[from + name.len()..]);
        rest.all(|word| is_in(word, ASKS)).then_some(&things()[*at])
    })
}

/// The name of the recording of what she says of a thing.
fn voice_of(thing: &Thing) -> String {
    format!("ask/window-{}", plain(&thing.name).join("-"))
}

/// The answer to a question for a thing in this window: its note, or its own sentence.
pub(super) fn answer(question: &str, in_a_lesson: bool, board: &Board) -> Option<Answer> {
    let thing = wanted(question).filter(|thing| !(thing.outside && in_a_lesson) && !belongs_to_another(question, &thing.note, &thing.see))?;
    if let Some(note) = answers::find(&thing.note) {
        let mut answer = note_answer(note);
        answer.also = figures_shown(note, &words_of(question), board);
        return Some(answer);
    }
    Some(Answer {
        lesson: thing.lesson.as_deref(),
        related: thing.see.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect(),
        ..Answer::new(thing.name.clone(), &thing.say).said_as(voice_of(thing)).in_the_manner(Manner::Tool)
    })
}

/// The note that goes on from a thing that has none of its own.
pub(super) fn note_behind(recording: &str) -> Option<&'static Note> {
    let thing = things().iter().find(|thing| thing.note.is_empty() && voice_of(thing).strip_prefix("ask/") == Some(recording))?;
    thing.see.iter().find_map(|id| answers::find(id))
}

/// Everything she says here, for the recorder: the name of each recording and its words.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    things().iter().filter(|thing| thing.note.is_empty()).map(|thing| (voice_of(thing), thing.say.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(question: &str, in_a_lesson: bool) -> Option<String> {
        let board = boards::find("esp32-c3-supermini").unwrap();
        answer(question, in_a_lesson, board).and_then(|answer| answer.voice).map(|voice| voice.trim_start_matches("ask/").to_string())
    }

    #[test]
    fn what_stands_in_the_window_is_known() {
        for (question, wanted) in [
            ("keyboard shortcuts", "shortcuts"),
            ("what are the keyboard shortcuts?", "shortcuts"),
            ("full screen", "window-whole-screen-or-window"),
            ("how do i make it full screen", "window-whole-screen-or-window"),
            ("how do i close liyab", "window-closing-liyab"),
            ("how do i quit the app", "window-closing-liyab"),
            ("where are the settings", "window-settings-of-liyab"),
            ("how do i zoom in", "window-size-of-text"),
            ("the text is too small", "window-size-of-text"),
            ("how do i copy", "window-copy-and-paste"),
            ("what is the sketchbook", "save-sketch"),
            ("how do i open a sketch", "save-sketch"),
            ("does it save by itself", "unsaved-changes"),
            ("i closed it without saving", "window-sketch-that-is-gone"),
            ("skip the intro", "window-opening-of-liyab"),
            ("how do i build", "upload"),
            ("what does the arrow button do", "upload"),
            ("lock the port", "choose-port"),
            ("how do i undo a mistake", "undo-redo"),
            ("dark mode", "look-of-liyab"),
            ("how do i exit the lesson", "leave-lesson"),
            ("i dont know how to save my sketch", "save-sketch"),
            ("give me a hint", "window-hint"),
        ] {
            assert_eq!(voice(question, false).unwrap_or_default(), wanted, "{question}");
        }
        assert_eq!(voice("give me a hint", true), None);
        for question in [
            "what can i build",
            "how do i use buttons",
            "upload fails",
            "the serial monitor stays empty",
            "how do i copy an array",
            "how do i copy a string in rust",
            "how do i open the door with a servo",
            "how do i close the gate",
            "how do i find the address of a sensor",
            "how do i print the temperature",
            "how do i save a value",
            "how do i save power",
            "how do i replace the sensor",
            "how do i make a menu on the oled",
            "how do i run two motors",
            "why does it start over",
            "help, my upload",
            "how do i find the right version",
            "how do i use select",
            "can i change the colors",
            "what does the arrow do",
            "where is the code",
            "",
        ] {
            assert_eq!(voice(question, false), None, "{question}");
        }
    }

    /// What a note says it answers is that note's, and a thing gives way: a few such pairs are two good answers.
    #[test]
    fn a_thing_gives_way_to_a_note_that_declares_the_question() {
        let mut given_up = Vec::new();
        for (owner, question) in crate::tutor::declared_texts().into_iter().filter(|(owner, _)| !owner.contains('/')) {
            let Some(thing) = wanted(&question).filter(|thing| belongs_to_another(&question, &thing.note, &thing.see)) else { continue };
            assert_eq!(voice(&question, false), None, "{question}");
            given_up.push(format!("{question}: {} and not {owner}", thing.name));
        }
        assert!(given_up.len() <= 50, "{} given up:\n{}", given_up.len(), given_up.join("\n"));
    }

    #[test]
    fn every_thing_is_whole() {
        let mut ways = BTreeSet::new();
        let mut voices = BTreeSet::new();
        for thing in things() {
            let name = &thing.name;
            for way in std::iter::once(name.as_str()).chain(thing.also.split('|')).filter(|way| !way.is_empty()) {
                assert!(!plain(way).is_empty() && ways.insert(plain(way)), "{way} is said twice");
            }
            assert!(voices.insert(voice_of(thing)), "{name}");
            assert!(thing.see.iter().all(|id| answers::find(id).is_some()), "{name}: {:?}", thing.see);
            assert!(thing.lesson.as_deref().is_none_or(|id| crate::lessons::find(id).is_some()), "{name}: {:?}", thing.lesson);
            if !thing.note.is_empty() {
                assert!(answers::find(&thing.note).is_some() && thing.say.is_empty(), "{name}: {}", thing.note);
                continue;
            }
            assert!(thing.say.len() < 340 && thing.say.ends_with('.') && !thing.say.contains([';', '\u{2014}', '(', '{', '`']), "{name}: {}", thing.say);
            assert!(!thing.see.is_empty() && thing.lesson.is_some(), "{name}");
        }
        assert!(things().len() >= 70);
    }
}
