//! Round 22: a dictionary of the words of Arduino and of the forms of Rust.
//!
//! "digitalWrite in Rust", "how do I split a string", "list comprehension in Rust": who comes from Arduino or from
//! another language asks for a word, and the answer is the same for everybody. Of 74 words of the Arduino IDE she knew
//! 25, of 121 forms of Rust 66, of 105 words of C++ 43, of 146 words of Python and MicroPython 8, and of 113 words of
//! the usual libraries 18. She had notes on most of them, and they are found by what a question means and not by a bare
//! word. `answers/syntax.toml` leads each word to its note or to the card of a part, or has the sentence and the lines
//! itself.
//!
//! Only a question that asks for the word and nothing else is answered here. "Why does my match need an underscore" goes
//! to the notes.

use super::wires::is_in;
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    word: Vec<Word>,
}

#[derive(Deserialize)]
struct Word {
    name: String,
    #[serde(default)]
    also: String,
    /// Only Arduino and C have it, so it needs no "in Rust" beside it.
    #[serde(default)]
    arduino: bool,
    /// The note that answers.
    #[serde(default)]
    note: String,
    /// The part whose card answers, for a word that belongs to its library: "dht.readTemperature".
    #[serde(default)]
    part: String,
    #[serde(default)]
    say: String,
    #[serde(default)]
    lines: String,
    #[serde(default)]
    see: Vec<String>,
}

impl Word {
    /// Whether it has its own sentence and lines, and leads nowhere else.
    fn answers_itself(&self) -> bool {
        self.note.is_empty() && self.part.is_empty()
    }
}

fn words() -> &'static [Word] {
    static READ: OnceLock<Vec<Word>> = OnceLock::new();
    READ.get_or_init(|| {
        let file: File = toml::from_str(include_str!("../../answers/syntax.toml")).unwrap_or_else(|problem| panic!("answers/syntax.toml: {problem}"));
        file.word
    })
}

/// The words of a name or a question, in small letters: figures and low lines belong to them, marks do not, and "a" and
/// "the" say nothing. "i++" is an i and two marks that mean something together.
pub(super) fn plain(said: &str) -> Vec<String> {
    let said = said.to_lowercase().replace(['\'', '\u{2019}'], "").replace("c++", " cpp ").replace("++", " plusplus ");
    said.split(|letter: char| !(letter.is_alphanumeric() || letter == '_'))
        .filter(|word| !word.is_empty() && !matches!(*word, "a" | "an" | "the" | "my" | "some"))
        .map(str::to_string)
        .collect()
}

/// Every way to write a word, the longest first.
fn names() -> &'static [(Vec<String>, usize)] {
    static READ: OnceLock<Vec<(Vec<String>, usize)>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut names: Vec<(Vec<String>, usize)> = words()
            .iter()
            .enumerate()
            .flat_map(|(at, word)| std::iter::once(word.name.as_str()).chain(word.also.split('|')).map(move |way| (plain(way), at)))
            .filter(|(words, _)| !words.is_empty())
            .collect();
        names.sort_by_key(|(words, _)| std::cmp::Reverse((words.len(), words.iter().map(String::len).sum::<usize>())));
        names
    })
}

/// What stands beside a word when somebody asks how it is written.
const ASKS: &str = "how do i we you to can could should would use using used write writing written make making create creating declare declaring define \
    defining do does work works working syntax example examples sample code form whats what is are in on for of with this that rust embedded liyab arduino \
    c cpp python micropython circuitpython javascript java like equivalent equivalents version instead replace replacement translate alternative same as please show me tell give explain help let know \
    want need learn simple basic way correct right proper get function functions keyword statement command operator expression there any have has exist \
    exists sketch program ide value values and it be done";
/// Signs that the language is meant, and no thing on the table.
const OF_THE_LANGUAGE: &str = "rust syntax arduino cpp python micropython circuitpython javascript java equivalent equivalents";
/// Single words of everyday that mean something else on most days: they need such a sign beside them.
const EVERYDAY: &str = "map random tone delay abs pow min max switch class classes byte float floats long int double array arrays string strings slice slices \
    const constant constants static mod module modules use pub public crate crates macro macros derive async await range ranges for while loop if elif \
    break continue return function functions parameters borrow borrowing reference references move moving copy clone unsafe attribute attributes feature \
    features test tests comment comments char character characters bool boolean booleans variable variables let sort sorting interrupt interrupts print \
    format formatting swap drop round rounding floor ceil sum contains includes dyn where define include pointer pointers free setup high low objects \
    match trait traits generic generics lifetime lifetimes iterator iterators iter option result struct structs enum enums tuple tuples impl closure \
    closures shadowing modulo remainder division recursion assembly asm extern exception exceptions throw grid matrix dictionary dict concat split \
    uppercase lowercase reverse rev destructor truncate rc arc box vec vector vectors cell mut mutable from into cast casting xor hex binary cfg ownership \
    entry visibility default sin cos tan exponent decrement ternary increment str method methods cargo clippy volatile isr todo assert expect mutex mutexes \
    enumerate constrain define module global text template templates interface interfaces virtual override overloading none self push pop insert append list \
    length strip trim replace bytes filter zip exit quit halt abort equals thread threads package packages math power squared cubed upper lower join catch \
    finally raise except auto final duty sorted union protected private friend generator generators annotation annotations decorator decorators new delete \
    indent brackets braces parentheses quotient puts gets library libraries queue queues preferences";

/// The word a question asks for, when it asks for nothing else.
fn wanted(question: &str) -> Option<&'static Word> {
    if question.len() > 100 {
        return None;
    }
    let said = plain(question);
    let of_the_language = said.iter().any(|word| is_in(word, OF_THE_LANGUAGE));
    // "How do I test Liyab" asks about this program, and "delay in Liyab" about its word for the one of Arduino.
    let of_arduino = question.contains("()") || said.iter().any(|word| word == "liyab");
    names().iter().find_map(|(name, at)| {
        let word = &words()[*at];
        let from = said.windows(name.len()).position(|window| window == name.as_slice())?;
        let mut rest = said[..from].iter().chain(&said[from + name.len()..]);
        let is_everyday = matches!(name.as_slice(), [one] if is_in(one, EVERYDAY));
        let is_meant = of_the_language || !is_everyday || (word.arduino && of_arduino);
        (is_meant && rest.all(|word| is_in(word, ASKS))).then_some(word)
    })
}

/// Whether a note says of itself that it answers this very question, and it is neither the one that a list leads to nor
/// one that goes on from there. The note was written for it.
pub(super) fn belongs_to_another(question: &str, note: &str, see: &[String]) -> bool {
    static OWNERS: OnceLock<BTreeMap<String, Vec<String>>> = OnceLock::new();
    let bare = |said: &str| said.trim().trim_end_matches(['?', '.', '!']).to_lowercase();
    let owners = OWNERS.get_or_init(|| {
        let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (owner, said) in declared_texts() {
            owners.entry(bare(&said)).or_default().push(owner);
        }
        owners
    });
    owners.get(&bare(question)).is_some_and(|owners| owners.iter().all(|owner| owner != note && !see.contains(owner)))
}

/// The name of the recording of what she says of a word.
fn voice_of(word: &Word) -> String {
    format!("ask/rust-{}", plain(&word.name).join("-").replace('_', "-"))
}

/// The answer to a question for a word: its note, the card of its part, or its own sentence and lines.
pub(super) fn answer(question: &str, board: &Board) -> Option<Answer> {
    let word = wanted(question).filter(|word| !belongs_to_another(question, &word.note, &word.see))?;
    if let Some(part) = wires::parts().find(&word.part) {
        return Some(wires::shown(part, question, board));
    }
    if let Some(note) = answers::find(&word.note) {
        let mut answer = note_answer(note);
        answer.also = figures_shown(note, &words_of(question), board);
        return Some(answer);
    }
    Some(Answer {
        more: word.lines.trim_matches('\n').to_string(),
        put: !word.lines.is_empty(),
        lesson: word.see.iter().find_map(|id| answers::find(id)?.lesson.as_deref()),
        related: word.see.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect(),
        ..Answer::new(format!("{} in Rust", word.name), &word.say).said_as(voice_of(word)).in_the_manner(Manner::Code)
    })
}

/// The note that goes on from a word that has none of its own.
pub(super) fn note_behind(recording: &str) -> Option<&'static Note> {
    let word = words().iter().find(|word| word.answers_itself() && voice_of(word).strip_prefix("ask/") == Some(recording))?;
    word.see.iter().find_map(|id| answers::find(id))
}

/// Everything she says here, for the recorder: the name of each recording and its words.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    words().iter().filter(|word| word.answers_itself()).map(|word| (voice_of(word), word.say.clone()))
}

/// The lines of every word that has some, for whoever builds them: its name, and what stands in main.
pub(super) fn programs() -> impl Iterator<Item = (&'static str, &'static str)> {
    words().iter().filter(|word| !word.lines.is_empty()).map(|word| (word.name.as_str(), word.lines.trim_matches('\n')))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(question: &str) -> Option<String> {
        let board = boards::find("esp32-c3-supermini").unwrap();
        answer(question, board).and_then(|answer| answer.voice).map(|voice| voice.trim_start_matches("ask/").to_string())
    }

    #[test]
    fn a_word_of_arduino_is_known_in_rust() {
        for (question, wanted) in [
            ("digitalWrite in rust", "rust-digitalwrite"),
            ("what is the rust equivalent of analogRead?", "rust-analogread"),
            ("digitalWrite()", "rust-digitalwrite"),
            ("how do i use Serial.println", "rust-serial-print"),
            ("millis", "rust-millis"),
            ("map function in rust", "rust-map"),
            ("delay in rust", "rust-delay"),
            ("i++ in rust", "rust-plusplus"),
            ("#define in rust", "rust-define"),
            ("switch case in rust", "rust-switch-case"),
            ("ternary operator rust", "rust-ternary-operator"),
            ("PROGMEM", "rust-progmem"),
        ] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
    }

    #[test]
    fn a_word_of_another_language_or_library_is_known_too() {
        for (question, wanted) in [
            ("python list in rust", "rust-growing-list"),
            ("list comprehension in rust", "rust-map-over-array"),
            ("len() in rust", "rust-length-of-array"),
            ("python print in rust", "format"),
            ("time.sleep in rust", "rust-delay"),
            ("micropython machine.Pin in rust", "rust-pinmode"),
            ("std::vector in rust", "vec"),
            ("namespace in rust", "modules"),
            ("size_t in rust", "rust-usize"),
            ("lambda in rust", "closures"),
            ("f32 to i32", "rust-float-to-int"),
            ("dht.readTemperature in rust", "wire-dht22"),
            ("LiquidCrystal_I2C", "wire-lcd-1602"),
            ("HAL_GPIO_WritePin in rust", "rust-digitalwrite"),
            ("delay in liyab", "rust-delay"),
        ] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
        for question in [
            "how do i test liyab",
            "how do i use the liyab interface",
            "show me a short program in rust",
            "is there any way to do this in rust",
            "python vs rust",
            "how do i open a file",
            "how do i wire the strip",
            "how do i filter the noise",
            "the program is doing nothing",
            "is this a pointer",
            "error code help",
            "list",
            "exit",
        ] {
            assert_eq!(voice(question), None, "{question}");
        }
    }

    #[test]
    fn a_form_of_rust_is_told_with_its_lines_or_by_its_note() {
        for (question, wanted) in [
            ("how do i use match in rust", "match"),
            ("match syntax", "match"),
            ("how do i write a for loop in rust", "for"),
            ("how to split a string", "rust-split-string"),
            ("2d array in rust", "rust-2d-array"),
            ("how do i reverse an array", "rust-reverse-array"),
            ("what is a struct in rust", "structs"),
            ("how do i convert an int to a string", "rust-sprintf"),
            ("hashmap", "rust-hashmap"),
            ("how to return two values from a function in rust", "rust-multiple-return-values"),
            ("let else", "rust-let-else"),
        ] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
        for question in [
            "why does my match need an underscore",
            "match",
            "map",
            "random",
            "how do i use a switch",
            "delay",
            "how do i copy my code",
            "is rust fast",
            "what is the difference between a struct and an enum in rust",
            "how do i print the temperature in rust",
            "when should i use a struct in rust",
            "test my board",
            "how do i move the servo",
            "low",
            "",
        ] {
            assert_eq!(voice(question), None, "{question}");
        }
    }

    /// What a note says it answers is that note's, and a word gives way. A few such pairs are two good answers to one
    /// question. Many of them would be words that lead to the wrong note, as "free" did for "is Liyab free".
    #[test]
    fn a_word_gives_way_to_a_note_that_declares_the_question() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let mut given_up = Vec::new();
        for (owner, question) in crate::tutor::declared_texts().into_iter().filter(|(owner, _)| !owner.contains('/')) {
            let Some(word) = wanted(&question).filter(|word| belongs_to_another(&question, &word.note, &word.see)) else { continue };
            assert!(answer(&question, board).is_none(), "{question}");
            given_up.push(format!("{question}: {} and not {owner}", word.name));
        }
        // One in four until Round 24, in which seven notes more came to say how something is done.
        assert!(given_up.len() * 3 <= words().len(), "{} given up:\n{}", given_up.len(), given_up.join("\n"));
    }

    /// "The Liyab libraries have no word for it yet" still stood with analogWrite when they had got one. Whoever adds a
    /// word to them finds here which sentences have to be read again.
    #[test]
    fn what_the_libraries_lack_is_read_again_when_they_grow() {
        let lacking: Vec<&str> = words().iter().filter(|word| word.say.contains("have no word")).map(|word| word.name.as_str()).collect();
        assert_eq!(lacking, ["attachInterrupt"]);
    }

    #[test]
    fn every_word_is_whole() {
        let mut ways = BTreeSet::new();
        let mut voices = BTreeSet::new();
        for word in words() {
            let name = &word.name;
            for way in std::iter::once(name.as_str()).chain(word.also.split('|')).filter(|way| !way.is_empty()) {
                assert!(!plain(way).is_empty() && ways.insert(plain(way)), "{way} is said of two words");
            }
            assert!(voices.insert(voice_of(word)), "{name}");
            if !word.answers_itself() {
                let leads = [answers::find(&word.note).is_some(), wires::parts().find(&word.part).is_some()];
                assert!(leads[0] != leads[1] && word.say.is_empty() && word.lines.is_empty(), "{name}: {}{}", word.note, word.part);
                assert!(word.see.iter().all(|id| answers::find(id).is_some()), "{name}: {:?}", word.see);
                continue;
            }
            assert!(word.say.len() < 340 && word.say.ends_with('.') && !word.say.contains([';', '\u{2014}', '(', '{', '`']), "{name}: {}", word.say);
            assert!(!word.lines.is_empty() && !word.lines.contains(['\t', '\u{2014}']), "{name}");
            assert!(!word.see.is_empty() && word.see.iter().all(|id| answers::find(id).is_some()), "{name}: {:?}", word.see);
        }
        assert!(words().len() >= 240);
    }
}
