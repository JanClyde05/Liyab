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
    /// How it is said in other words, in the form of `wishes::is_said`, and the words that make another thing of it.
    #[serde(default)]
    when: String,
    #[serde(default)]
    unless: String,
    /// The note that answers.
    note: String,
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

/// The notes that something in the window leads to.
#[cfg(test)]
pub(super) fn notes() -> impl Iterator<Item = &'static str> {
    things().iter().map(|thing| thing.note.as_str())
}

/// The ways to ask for a thing that say enough by themselves, each with the note it leads to: three words and more.
pub(super) fn ways() -> impl Iterator<Item = (&'static str, &'static str)> {
    things().iter().flat_map(|thing| thing.also.split('|').filter(|way| way.split_whitespace().count() >= 3).map(|way| (thing.note.as_str(), way)))
}

/// The answer to a question for a thing in this window.
pub(super) fn answer(question: &str, in_a_lesson: bool, board: &Board) -> Option<Answer> {
    let thing = wanted(question).filter(|thing| !(thing.outside && in_a_lesson) && !belongs_to_another(question, &thing.note, &[]))?;
    shown(thing, question, board)
}

fn shown(thing: &Thing, question: &str, board: &Board) -> Option<Answer> {
    let note = answers::find(&thing.note)?;
    let mut answer = note_answer(note);
    answer.also = figures_shown(note, &words_of(question), board);
    Some(answer)
}

/// The answer to a question about Liyab itself that no list of ways has: "is Liyab just the Arduino IDE with Rust". It is
/// looked at only where no note is sure (`tutor.rs`).
///
/// Round 24, 28 December 2026. Nobody outside asks about Liyab, so no collection of questions holds such ones, and of 40
/// new ones she answered 16 at once. Whoever has just opened the program asks them first.
pub(super) fn about(question: &str, board: &Board) -> Option<Answer> {
    if question.len() > 120 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let words = super::wires::plain(&question.to_lowercase().replace("c++", " cpp ").replace("c#", " csharp "));
    if words.len() > 18 {
        return None;
    }
    let is_so = |thing: &&Thing| !thing.when.is_empty() && wishes::is_said(&thing.when, &words) && !words.iter().any(|word| is_in(word, &thing.unless));
    things().iter().find(is_so).and_then(|thing| shown(thing, question, board))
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

    fn about_voice(question: &str) -> Option<String> {
        let board = boards::find("esp32-c3-supermini").unwrap();
        about(question, board).and_then(|answer| answer.voice).map(|voice| voice.trim_start_matches("ask/").to_string())
    }

    #[test]
    fn a_question_about_liyab_finds_its_note_in_other_words_too() {
        for (question, id) in [
            ("tell me why i should switch from the arduino ide", Some("liyab-or-arduino")),
            ("what is better for beginners, arduino ide or this", Some("liyab-or-arduino")),
            ("if i use liyab will my esp32 still work in arduino ide", Some("back-to-arduino")),
            ("can I use Liyab and the Arduino IDE on the same computer", Some("back-to-arduino")),
            ("i want my old arduino uno program on the esp32 in rust", Some("how-from-arduino")),
            ("can i run my sketch on a raspberry pi 5", Some("raspberry-computer")),
            ("rust for raspberry pi zero 2 w gpio", Some("raspberry-computer")),
            ("do you support java", Some("only-rust")),
            ("i want to write c++ in this app", Some("only-rust")),
            ("all my code is green now", Some("code-colors")),
            ("do my school project please", Some("homework")),
            ("is using lia cheating", Some("homework")),
            ("make me a sketch from my description", Some("fix-it-for-me")),
            ("do you get smarter over time", Some("no-answer")),
            ("how big is the download of liyab", Some("what-computer")),
            ("where should a complete beginner start", Some("learn")),
            ("which one is easier to learn, rust or c++", Some("begin-rust")),
            ("is this harder than arduino", Some("begin-rust")),
            ("is liyab a replacement for arduino", Some("liyab-or-arduino")),
            ("what happens to my arduino bootloader", Some("back-to-arduino")),
            ("why is my variable name white", Some("code-colors")),
            ("why are you offline", Some("offline")),
            ("where can my friend get liyab", Some("window-where-to-get-liyab")),
            ("can i use liyab in class with 30 students", Some("window-liyab-in-class")),
            ("could you say this step once more", Some("window-hearing-step-again")),
            ("your voice is a bit slow", Some("window-how-fast-i-speak")),
            ("may i do a lesson twice", Some("window-doing-lesson-again")),
            ("how can i cancel an upload", Some("stop-program")),
            ("what does the small padlock mean next to the port", Some("choose-port")),
            ("why is the led green", None),
            ("why is my code underlined in yellow", None),
            ("connect a raspberry pi 4 to an esp32 with uart", None),
            ("which board is best for a beginner to start", None),
            ("why does my blue pill not start its program", None),
            ("how do I use an arduino library in this ide", None),
            ("print the text in blue on the display", None),
            ("java homework", None),
        ] {
            assert_eq!(about_voice(question).as_deref(), id, "{question}");
        }
    }

    /// What a note says it answers is that note's, and a thing gives way: a few such pairs are two good answers.
    #[test]
    fn a_thing_gives_way_to_a_note_that_declares_the_question() {
        let mut given_up = Vec::new();
        for (owner, question) in crate::tutor::declared_texts().into_iter().filter(|(owner, _)| !owner.contains('/')) {
            let Some(thing) = wanted(&question).filter(|thing| belongs_to_another(&question, &thing.note, &[])) else { continue };
            assert_eq!(voice(&question, false), None, "{question}");
            given_up.push(format!("{question}: {} and not {owner}", thing.name));
        }
        // Round 25 declared 3,800 questions more, and three more things give way.
        assert!(given_up.len() <= 55, "{} given up:\n{}", given_up.len(), given_up.join("\n"));
    }

    #[test]
    fn every_thing_is_whole() {
        let mut ways = BTreeSet::new();
        for thing in things() {
            let name = &thing.name;
            for way in std::iter::once(name.as_str()).chain(thing.also.split('|')).filter(|way| !way.is_empty()) {
                assert!(!plain(way).is_empty() && ways.insert(plain(way)), "{way} is said twice");
            }
            assert!(answers::find(&thing.note).is_some(), "{name}: {}", thing.note);
            assert!(thing.when.is_empty() || thing.when.split('|').all(|way| way.contains(" + ")), "{name}: one word alone says too little");
        }
        assert!(things().len() >= 70);
    }
}
