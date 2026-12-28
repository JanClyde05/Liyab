//! Round 20: a question that leans on the answer before it.
//!
//! "How do I use it?", "why?", "show me an example", "I don't get it". Alone, none of these says
//! what it is about, and she had no note on any of them. The answer before it says it. Only a note
//! is leant on: the coach keeps what belongs to its own programs (`coach::revise`).

use super::*;

/// What a question wants of the answer before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Leans {
    /// It asks something of the same thing: "how do I use it", "is it slow".
    OnTheThing,
    /// It wants the same thing at more length, or in other words: "I don't get it".
    ForMore,
    /// It wants lines of a program: "show me an example".
    ForLines,
}

/// Words that point at something said before.
const POINTING: &[&str] = &[
    "it", "its", "that", "this", "them", "they", "their", "those", "these", "one", "ones", "both", "same", "there", "else",
    "thats", "then", "instead",
];
/// Words that ask for more of the same, or say that it was not understood.
const MORE: &[&str] = &[
    "more", "again", "further", "detail", "details", "detailed", "simpler", "simple", "simply", "easier", "understand",
    "understood", "confused", "confusing", "lost", "elaborate", "deeper", "longer", "still", "huh", "words", "other",
    "another", "example",
];
/// How a person says that something was not understood.
const NOT_CLEAR: &[&str] = &[
    "dont get it", "do not get it", "dont get that", "didnt get", "dont follow", "what do you mean", "not clear", "makes no sense",
    "say that again", "too hard",
];
/// Words that ask for lines of a program.
const LINES: &[&str] = &["example", "examples", "sample", "samples", "code", "snippet", "lines", "line", "program", "sketch"];
/// A question of more words than this says itself what it is about.
const SHORT: usize = 10;

/// Words that hold a question together, beside those of the router.
const HOLDING: &[&str] = &[
    "if", "but", "not", "no", "yes", "ok", "okay", "um", "hmm", "lol", "for", "off", "out", "up", "if", "im", "dont", "cant",
    "doesnt", "isnt", "wont", "let", "see", "look", "like", "really", "actually", "even", "also", "too", "much", "many",
    "do", "don", "go", "got", "put", "still", "now", "here", "every", "each", "only", "where", "who", "why", "happens",
    "happen", "exactly", "sure", "one", "thanks", "thank", "good", "bad", "better", "best", "say", "tell", "said", "told",
];

/// Whether a question leans on what was said before it, and what it wants of that.
pub(super) fn leans(question: &str) -> Option<Leans> {
    let words = words_of(question);
    if words.is_empty() || words.len() > SHORT {
        return None;
    }
    let is_among = |word: &String, list: &[&str]| list.contains(&word.as_str());
    let holds = |word: &String| {
        word.len() < 2 || is_among(word, SMALL_WORDS) || is_among(word, ONLY_ASKING) || is_among(word, POINTING) || is_among(word, HOLDING)
    };
    let telling: Vec<&String> = words.iter().filter(|word| !holds(word)).collect();
    if telling.iter().any(|word| is_among(word, LINES)) && telling.iter().all(|word| is_among(word, LINES) || is_among(word, MORE)) {
        return Some(Leans::ForLines);
    }
    let plain = question.to_lowercase().replace(['\'', '\u{2019}'], "");
    let asks_for_more = words.iter().any(|word| is_among(word, MORE))
        || matches!(words.as_slice(), [one] if one == "what")
        || NOT_CLEAR.iter().any(|said| plain.contains(said));
    if asks_for_more && telling.iter().all(|word| is_among(word, MORE)) {
        return Some(Leans::ForMore);
    }
    let points = words.iter().any(|word| is_among(word, POINTING));
    match telling.len() {
        0 => Some(Leans::OnTheThing),
        1 | 2 if points => Some(Leans::OnTheThing),
        _ => None,
    }
}

/// The note an answer was, when it was one.
pub(super) fn note_of(answer: &Answer) -> Option<&'static Note> {
    let recording = answer.voice.as_deref()?.strip_prefix("ask/")?;
    answers::find(recording)
        .or_else(|| letters::note_behind(recording))
        .or_else(|| terms::note_behind(recording))
        .or_else(|| wires::parts().note_behind(recording))
        .or_else(|| projects::projects().note_behind(recording))
        .or_else(|| syntax::note_behind(recording))
}

/// The answer to a question that leans on the one before. Nothing when it stands on its own.
pub(super) fn answer(question: &str, cx: &Context<'_>, previous: Option<&Answer>) -> Option<Answer> {
    let note = note_of(previous?)?;
    match leans(question)? {
        Leans::ForLines => Some(its_lines(note)),
        Leans::ForMore => Some(more_on(note, "go-further")),
        Leans::OnTheThing => {
            // One that says itself what it is about is answered as any other.
            let alone = decide::weighed(&decide::Asked::of(question, cx.board));
            if alone.is_empty() || matches!(decide::reply(&alone), decide::Reply::Say(_)) {
                return None;
            }
            let whole = format!("{question} {}", note.title);
            let mut found = decide::weighed(&decide::Asked::of(&whole, cx.board));
            found.retain(|one| one.note.id != note.id);
            Some(match decide::reply(&found) {
                decide::Reply::Say(other) => note_answer(other),
                decide::Reply::AskBack(notes) => Answer {
                    lesson: note.lesson.as_deref(),
                    related: notes.iter().map(|note| (note.title.clone(), note.title.clone())).collect(),
                    ..begun("Which of these do you mean?", "which-one").in_the_manner(Manner::Choose)
                },
                decide::Reply::Stop(_) => more_on(note, "not-said"),
            })
        }
    }
}

/// The lines a note shows, or those of a recipe that stands beside it.
fn its_lines(note: &'static Note) -> Answer {
    let has_lines = |note: &&'static Note| !note.more.is_empty();
    let beside = || note.see.iter().filter_map(|id| answers::find(id));
    let with_lines = Some(note).filter(has_lines).or_else(|| beside().find(|other| other.put)).or_else(|| beside().find(has_lines));
    match with_lines {
        Some(found) => Answer {
            more: found.more.clone(),
            put: found.put,
            lesson: found.lesson.as_deref().or(note.lesson.as_deref()),
            related: super::beside(note),
            ..begun(found.title.clone(), "its-lines").in_the_manner(Manner::Code)
        },
        None => more_on(note, "go-further"),
    }
}

/// Where a note goes on: its lesson, and the notes beside it.
fn more_on(note: &'static Note, name: &str) -> Answer {
    let name = if note.lesson.is_none() { "beside-it" } else { name };
    Answer {
        lesson: note.lesson.as_deref(),
        related: super::beside(note),
        ..begun(note.title.clone(), name).in_the_manner(Manner::Tool)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_that_leans_is_told_from_one_that_stands() {
        for (question, wants) in [
            ("how do I use it?", Leans::OnTheThing),
            ("why?", Leans::OnTheThing),
            ("is it slow", Leans::OnTheThing),
            ("what if it gets hot", Leans::OnTheThing),
            ("and can I put that on the pico", Leans::OnTheThing),
            ("I don't get it", Leans::ForMore),
            ("explain more", Leans::ForMore),
            ("can you say that in simpler words?", Leans::ForMore),
            ("show me an example", Leans::ForLines),
            ("give me the code", Leans::ForLines),
        ] {
            assert_eq!(leans(question), Some(wants), "{question}");
        }
        for question in [
            "how do I blink an LED",
            "what is a pull-up resistor",
            "why is my servo twitching when it starts",
            "show me the code for a relay",
            "E0382",
            "explain borrowing again",
            "hello",
        ] {
            assert_eq!(leans(question), None, "{question}");
        }
    }

    #[test]
    fn it_is_what_was_spoken_of() {
        if crate::sense::taught().is_none() {
            return;
        }
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        let cx = || Context { board, source: "", help: None, problem: None, lesson: None };
        let pwm = ask("what is PWM?", cx());
        assert_eq!(pwm.voice.as_deref(), Some("ask/pwm"));
        let more = ask_next("I don't get it", cx(), Some(&pwm));
        assert_eq!((more.voice.as_deref(), more.lesson.is_some()), (Some("ask/go-further"), true));
        let lines = ask_next("show me an example", cx(), Some(&pwm));
        assert!(!lines.more.is_empty() && lines.voice.as_deref() == Some("ask/its-lines"));
        // It is another note, or a choice of others: never the same one again.
        let use_it = ask_next("how do I use it to fade a light?", cx(), Some(&pwm));
        assert_ne!(use_it.voice, pwm.voice);
        // "This" is the sketch that is open when the question asks what only a look at it tells.
        let name = ask("what is a variable?", cx());
        let timing = ask_next("how can I change the timing of this", cx(), Some(&name));
        assert_eq!(timing.title, "The timing of your sketch");
        // With nothing said before, there is nothing to lean on.
        let alone = ask("how do I use it?", cx());
        assert!(matches!(alone.manner, Manner::Unknown | Manner::Choose), "{}", alone.title);
    }
}
