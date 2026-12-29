//! Two things side by side: "BME280 vs DHT22", "what is the difference between a relay and a MOSFET", "should I take a servo or a
//! stepper".
//!
//! Round 27, 29 December 2026. Of 8,500 questions that people type into a search box 446 set two things against each other, and she
//! had an answer to one in six. No note can hold the pairs that a thousand things make, and none has to: `answers/beside.toml` says
//! of each what it is and when to take it, and the two that are named stand under each other.
//!
//! Where a note was written for a pair, that note answers. Where she knows one of the two, she says so, and says that the other is
//! not on her list.

use super::wires::{is_in, is_it, plain};
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    thing: Vec<Thing>,
}

#[derive(Deserialize)]
struct Thing {
    /// How people write it, with "|" between.
    names: String,
    /// How she writes it.
    name: String,
    /// What it is or does: goes on from the name.
    what: String,
    /// When to take it: goes on from "Take it when". Nothing for a word that is asked for and never chosen: "coulomb".
    #[serde(default)]
    take: String,
    /// A word of a program: "Rc", "slice", "u16". Many of them are everyday words, so they are read only by [`of_code`].
    #[serde(default)]
    code: bool,
}

impl Thing {
    /// The name where a row or a title begins with it: "Relay", "Slice". What Rust writes small stays small: "f32", "match".
    fn shown(&self) -> String {
        const WRITTEN_SMALL: &str = "static const let heapless alloc char usize isize bool unwrap expect map filter find position any all fold reduce for struct enum trait impl \
            dyn derive mut as into parse mod use crate if match switch while loop break continue return async join select";
        let is_of_rust = |word: &str| word.bytes().any(|letter| !letter.is_ascii_alphabetic()) || is_in(word, WRITTEN_SMALL);
        // "if let" is, and "use after free" is not.
        if self.code && self.name.split(' ').all(is_of_rust) {
            self.name.clone()
        } else {
            first_large(&self.name)
        }
    }
}

fn things() -> &'static [Thing] {
    static READ: OnceLock<Vec<Thing>> = OnceLock::new();
    READ.get_or_init(|| {
        let File { thing } = toml::from_str(include_str!("../../answers/beside.toml")).unwrap_or_else(|problem| panic!("answers/beside.toml: {problem}"));
        thing
    })
}

/// The words of a name or a question. "C++" and "C#" are words here, and not a C.
fn words_of_it(said: &str) -> Vec<String> {
    plain(&said.to_lowercase().replace("c++", " cpp ").replace("c#", " csharp ").replace("c sharp", " csharp "))
}

/// Every name as its words, the longest first, so that "esp32 cam" is not an ESP32. The words of a program are a list of their own.
fn names(of_code: bool) -> &'static [(Vec<String>, usize)] {
    static READ: OnceLock<[Vec<(Vec<String>, usize)>; 2]> = OnceLock::new();
    let both = READ.get_or_init(|| {
        [false, true].map(|code| {
            let mut names: Vec<(Vec<String>, usize)> = Vec::new();
            for (at, thing) in things().iter().enumerate().filter(|(_, thing)| thing.code == code) {
                for name in thing.names.split('|') {
                    let words = words_of_it(name);
                    if !names.iter().any(|(known, _)| *known == words) {
                        names.push((words, at));
                    }
                }
            }
            names.sort_by_key(|(words, _)| std::cmp::Reverse((words.len(), words.iter().map(String::len).sum::<usize>())));
            names
        })
    });
    &both[usize::from(of_code)]
}

/// What kind of thing it is, which may stand beside its name: "LiPo battery", "stepper motor".
const KINDS_OF_THINGS: &str = "sensor sensors module modules motor motors driver drivers display displays screen screens battery batteries cell cells chip chips ic board boards \
    switch switches converter regulator meter radio card reader amplifier microcontroller microcontrollers wire";
/// Words that may stand round the name of a thing and make no other thing of it.
const ROUND_A_THING: &str = "a an the my this that type types technology for with in arduino esp32 esp8266 \
    raspberry pi pico stm32 project projects iot robot robotics electronics circuit pinout specs price better best which one is are difference differences between the of and pros cons \
    accuracy performance comparison compare compared explained should i use take choose buy when to what whats how do does it can good same faster speed language programming embedded systems \
    examples benchmark syntax reddit easier harder safer beginners beginner learn learning you we someone there any why need advantage advantages disadvantage disadvantages benefits \
    cheaper more less accurate reliable power consumption cost range quality life";
/// And what may stand beside a word of a program.
const BESIDE_CODE: &str = "embassy tokio std function functions method methods keyword keywords macro macros value values";
/// What sets one side off from the other.
const BETWEEN: &str = "vs versus or and";

/// Whether a word names nothing of its own.
fn is_round(word: &str) -> bool {
    is_in(word, KINDS_OF_THINGS) || is_in(word, ROUND_A_THING)
}

/// How a question sets two things against each other.
fn sides(words: &[String]) -> Option<(Vec<&[String]>, bool)> {
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    let is_plain = says("vs versus");
    let compares = is_plain || says("difference differences differ compare compared comparison better same like over") || words.windows(2).any(|pair| pair[0] == "instead" && pair[1] == "of");
    // "IR receiver or photodiode" is a whole question for who types into a box.
    let is_bare = says("or") && words.len() <= 10 && !says("not on off high low yes no if how can does do");
    let chooses = is_bare || says("or") && says("should which use take choose buy better best need");
    if !(compares || chooses) || words.len() > 18 {
        return None;
    }
    let is_between = |word: &String| if is_plain { is_in(word, "vs versus") } else { is_in(word, BETWEEN) || is_in(word, "than from to with like over as instead") };
    let sides: Vec<&[String]> = words.split(is_between).filter(|side| !side.is_empty()).collect();
    (sides.len() >= 2).then_some((sides, is_plain))
}

/// The thing a side names, and whether what it is for stands behind it: "a complementary filter for my drone". "C++ for STM32" is C++, and
/// the board stands behind it. "The Arduino IDE on the same computer" asks for no choice.
fn named(side: &[String], of_code: bool, has_a_purpose: bool) -> Option<(&'static Thing, bool)> {
    let is_a_board = |at: usize| side[at + 1..].iter().all(|word| is_round(word));
    let ends = side.iter().position(|word| is_in(word, "for in on")).filter(|at| *at > 0);
    ends.filter(|at| is_a_board(*at) || has_a_purpose && side[*at] == "for")
        .and_then(|at| Some((named_whole(&side[..at], of_code)?, !is_a_board(at))))
        .or_else(|| named_whole(side, of_code).map(|thing| (thing, false)))
}

/// The thing these words name, when they name one and nothing else, or one of its kinds: "PZEM-004T v3".
fn named_whole(side: &[String], of_code: bool) -> Option<&'static Thing> {
    // "PCA9685PW" and "LM35DZ" are the chip with the letters of its case behind it.
    let is_in_a_case = |said: &str, name: &str| {
        let letters = said.strip_prefix(name).unwrap_or("");
        name.bytes().any(|letter| letter.is_ascii_digit()) && (1..=2).contains(&letters.len()) && letters.bytes().all(|letter| letter.is_ascii_lowercase())
    };
    let one_of = |said: &str, name: &str| is_it(said, name) || is_in_a_case(said, name);
    // "Arduino Rust" is Rust with the board it is written for, so a name that leaves too much beside it is passed over.
    names(of_code).iter().find_map(|(name, at)| {
        let from = side.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| one_of(said, word)))?;
        // "Debug the sensor or the display" names a sensor, and no word of a program.
        let is_beside_it = |word: &str| if of_code { is_in(word, ROUND_A_THING) || is_in(word, BESIDE_CODE) } else { is_round(word) };
        let is_left = |place: usize, word: &String| !(from..from + name.len()).contains(&place) && !is_beside_it(word);
        let rest: Vec<String> = side.iter().enumerate().filter(|(place, word)| is_left(*place, word)).map(|(_, word)| word.clone()).collect();
        (rest.is_empty() || !of_code && is_a_kind(&rest)).then(|| &things()[*at])
    })
}

/// "Analog vs digital servo" says its last word once for both, and "common anode vs cathode" its first one.
fn completed(side: &[String], others: &[&[String]], of_code: bool) -> Option<&'static Thing> {
    let own: Vec<&String> = side.iter().filter(|word| !is_round(word)).collect();
    if own.is_empty() || own.len() > 3 {
        return None;
    }
    let is_a_whole_name = |words: Vec<&String>| names(of_code).iter().find(|(name, _)| name.iter().eq(words.iter().copied())).map(|(_, at)| &things()[*at]);
    others.iter().find_map(|other| {
        (1..=other.len().min(2)).find_map(|count| {
            let behind = own.iter().copied().chain(&other[other.len() - count..]).collect();
            let before = other[..count].iter().chain(own.iter().copied()).collect();
            is_a_whole_name(behind).or_else(|| is_a_whole_name(before))
        })
    })
}

/// What tells two kinds of one thing apart, and names none: "PZEM-004T v3 vs v4", "28BYJ-48 5V vs 12V", "HX711 green vs purple".
fn is_a_kind(side: &[String]) -> bool {
    const KINDS: &str = "v vcc pa lna pro plus mini new old original clone version red green blue purple black white sn m n d small large big cheap";
    let is_a_figure = |word: &str| {
        let figures = word.trim_start_matches('v');
        let unit = figures.trim_start_matches(|letter: char| letter.is_ascii_digit());
        unit.len() < figures.len() && figures.len() - unit.len() <= 3 && is_in(unit, "v a mhz khz w mm k") || !figures.is_empty() && figures.len() <= 2 && unit.is_empty()
    };
    side.iter().all(|word| is_in(word, KINDS) || is_a_figure(word) || is_round(word))
}

/// Whether a side is a name she has never heard, as "VL6181" and "vactrol" are: one word, with a figure in it or of no English that she
/// knows. "Active vs passive buzzer" sets two kinds of one thing against each other, and neither is a name.
fn is_a_name(side: &[String]) -> bool {
    let left: Vec<&String> = side.iter().filter(|word| !is_round(word)).collect();
    left.len() == 1 && left[0].len() >= 3 && (left[0].bytes().any(|letter| letter.is_ascii_digit()) || !is_english(left[0]))
}

fn rows_of(thing: &Thing) -> Vec<facts::Row> {
    let mut rows = vec![facts::Row::plain(thing.shown(), format!("{}.", first_large(&thing.what)))];
    if !thing.take.is_empty() {
        // The window puts a tick before it, so that the two lines that help to choose are seen first.
        rows.push(facts::Row { name: "Take it when".to_string(), value: format!("{}.", first_large(&thing.take)), sign: facts::Sign::Yes });
    }
    rows
}

/// "Relay", for a row or a title that begins with it. A name with a large letter in it stays as its maker writes it.
fn first_large(name: &str) -> String {
    let first_word = name.split(' ').next().unwrap_or(name);
    if first_word.chars().any(char::is_uppercase) {
        return name.to_string();
    }
    let mut letters = name.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// What the sides of a question name.
#[derive(Default)]
struct Sides {
    known: Vec<&'static Thing>,
    unknown: Vec<String>,
    /// One side says only what kind of thing it is: "capacitor vs battery module". It is no second name of the other.
    has_a_kind: bool,
}

impl Sides {
    /// `None` where a side names something that is on no list and is no name either.
    fn of(words: &[String], of_code: bool) -> Option<(Self, bool)> {
        let (sides, is_plain) = sides(words)?;
        let has_a_purpose = words.iter().any(|word| is_in(word, "vs versus or difference differences better best compare compared comparison"));
        let mut read = Self::default();
        // "Active vs passive buzzer" would be the same buzzer twice, and asks for its two kinds.
        let is_on_another_side = |thing: &'static Thing| sides.iter().any(|side| named(side, of_code, has_a_purpose).is_some_and(|(other, _)| std::ptr::eq(other, thing)));
        for side in &sides {
            let borrowed = || completed(side, &sides, of_code).filter(|thing| !is_on_another_side(thing));
            match named(side, of_code, has_a_purpose).or_else(|| Some((borrowed()?, false))) {
                Some((thing, is_for_something)) => {
                    if !read.known.iter().any(|other| std::ptr::eq(*other, thing)) {
                        read.known.push(thing);
                    }
                    // "A relay or a MOSFET for a pump or a fan": what it is for may name things as well.
                    if is_for_something && read.known.len() >= 2 {
                        break;
                    }
                }
                // "Which is better" and "for a robot" are no sides.
                None if side.iter().all(|word| is_round(word)) => read.has_a_kind |= side.iter().any(|word| is_in(word, KINDS_OF_THINGS)),
                None if is_plain && !of_code && is_a_kind(side) => {}
                None if !of_code && is_a_name(side) => read.unknown.push(side.iter().filter(|word| !is_round(word)).cloned().collect::<Vec<_>>().join(" ")),
                None => return None,
            }
        }
        Some((read, is_plain))
    }

    /// "LDR vs photoresistor", "MAX7219 vs MAX7221": two names of one thing, or two of one family, which its line tells. "New vs old
    /// battery" names a kind of thing and asks something else.
    fn is_one_thing(&self) -> bool {
        self.known.len() == 1 && self.unknown.is_empty() && !self.has_a_kind && !self.known[0].names.split('|').any(|name| is_in(name, KINDS_OF_THINGS))
    }

    fn title(&self) -> String {
        let first = self.known.first().map(|thing| thing.shown());
        let names: Vec<String> = first.into_iter().chain(self.known.iter().skip(1).map(|thing| thing.name.clone())).collect();
        match names.last() {
            None | Some(_) if names.len() < 2 => names.concat(),
            // "print! or println!?" has one sign too many.
            Some(last) if last.ends_with('!') => names.join(" and "),
            _ => format!("{}?", names.join(" or ")),
        }
    }

    fn rows(&self) -> Vec<facts::Row> {
        self.known.iter().flat_map(|thing| rows_of(thing)).collect()
    }
}

/// Two things side by side, or one of them and that the other is not known. `None` where the question sets nothing against anything
/// that is on the list, or where a note was written for the pair.
pub(super) fn answer(question: &str) -> Option<Answer> {
    let mut words = words_of_it(question);
    // "Rust vs Arduino" sets a language against the one that Arduino is written in, and no board against anything.
    // "Arduino Rust vs C++" has two languages without it.
    let languages = words.iter().filter(|word| is_in(word, "rust cpp c python micropython java csharp idf espidf hal rtos freertos zephyr embassy")).collect::<BTreeSet<_>>().len();
    if languages == 1 && !words.iter().any(|word| is_in(word, "esp32 uno board pico")) {
        if let Some(at) = words.iter().position(|word| word == "arduino").filter(|at| !words.get(at + 1).is_some_and(|next| is_in(next, "ide language code programming cpp"))) {
            words.insert(at + 1, "language".to_string());
        }
    }
    let (read, is_plain) = Sides::of(&words, false)?;
    // "Rust vs MicroPython" stands among the questions of the note on why Rust, and that note speaks of C alone.
    let not_of_c = if words.iter().any(|word| is_in(word, "python micropython")) { "why-rust" } else { "" };
    if syntax::belongs_to_another(question, not_of_c, &[]) {
        return None;
    }
    // "Rust cell vs RefCell" is no question about Rust and a part that she has never heard of.
    if !read.unknown.is_empty() && of_code(question).is_some() {
        return None;
    }
    let (title, name) = match (read.known.len(), read.unknown.len()) {
        (2.., 0) => (read.title(), "side-by-side"),
        (1, 0) if is_plain && read.is_one_thing() => (read.title(), "one-and-the-same"),
        (1.., 1..) if is_plain => (format!("{}, and one I do not know", read.title().trim_end_matches('?')), "one-of-the-two"),
        _ => return None,
    };
    let mut answer = begun(title, name);
    answer.rows = read.rows();
    if !read.unknown.is_empty() {
        answer.also = format!("Not on my list: {}. Look in its datasheet for the same things: what it measures or does, how it talks, and which voltage it wants.", read.unknown.join(", "));
    }
    answer.related = read.known.iter().filter_map(|thing| wires::parts().find(&thing.name)).take(3).map(|part| (wires::title_of(part), part.asked_for())).collect();
    Some(answer.in_the_manner(Manner::Look))
}

/// Words that ask what a thing is.
const ASKS: &str = "what whats meaning mean means define definition explain explained purpose";

/// The thing a question is about, when it names one and asks for nothing more: "what is an IGBT", "varistor", "what is a contactor used for",
/// "what is a RefCell".
fn one_thing(question: &str) -> Option<&'static Thing> {
    // Not "it" and "that": they point at the question before.
    const ROUND_ONE_THING: &str = "is are was a an the does do for in of to on i you we one can when should would use used uses using usage take why need me \
        tell about point where electronics electronic circuit circuits technology exactly really simple simply word words short basic basics arduino esp32 rust programming \
        microcontroller microcontrollers iot embedded system systems sensor sensors module modules chip chips ic device component part parts";
    let words = words_of_it(question);
    if words.len() > 10 || sides(&words).is_some() {
        return None;
    }
    let says_rust = words.iter().any(|word| word == "rust");
    let asks = words.iter().any(|word| is_in(word, ASKS));
    let may_stand_there = |word: &str| is_in(word, ASKS) || is_in(word, ROUND_ONE_THING);
    let named = |of_code: bool| {
        names(of_code).iter().find_map(|(name, at)| {
            let from = words.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| is_it(said, word)))?;
            let is_alone = words.iter().enumerate().all(|(place, word)| (from..from + name.len()).contains(&place) || may_stand_there(word));
            // "Box" and "match" are everyday words, and somebody who types one of them alone may mean anything.
            let is_meant = !of_code || says_rust || asks || !name.iter().all(|word| is_english(word));
            // And "what is the use of it" does not ask for the word `use`.
            let is_a_word_between = !says_rust && name.len() == 1 && is_in(&name[0], ROUND_ONE_THING);
            (is_alone && is_meant && !is_a_word_between).then(|| &things()[*at])
        })
    };
    if says_rust {
        named(true).or_else(|| named(false))
    } else {
        named(false).or_else(|| named(true))
    }
}

/// Whether a question asks what one thing is, by its name and with nothing else in it: "what is an actuator". "The actuator" is one that
/// was spoken of.
pub(super) fn asks_what_it_is(question: &str) -> bool {
    let words = words_of_it(question);
    let asks = words.iter().any(|word| is_in(word, ASKS)) && !words.iter().any(|word| word == "the");
    asks && one_thing(question).is_some_and(|thing| !thing.take.is_empty())
}

/// "What is the accuracy", "what is the torque": a word of the trade that every part has a value for, and it is asked for with "the".
pub(super) fn is_a_property(question: &str) -> bool {
    words_of_it(question).iter().any(|word| word == "the") && one_thing(question).is_some_and(|thing| thing.take.is_empty())
}

/// One thing and nothing beside it. What it is and when to take it is an answer. This is asked where no note is sure and there is no card
/// of the part.
pub(super) fn alone(question: &str) -> Option<Answer> {
    let thing = one_thing(question)?;
    let mut answer = begun(thing.shown(), "in-short");
    answer.rows = rows_of(thing);
    Some(answer.in_the_manner(Manner::Look))
}

/// What is said in place of an answer that speaks of another thing. "What is a MAX31865" came to the light matrix with a MAX7219, and "what
/// is a BMP280" to the BME280, which measures more. What she would have said stands below it, when it can be asked for.
pub(super) fn in_place_of(answer: &Answer, question: &str) -> Option<Answer> {
    let asks = words_of_it(question).iter().any(|word| is_in(word, ASKS));
    let thing = one_thing(question).filter(|_| asks)?;
    let of_the_rows = answer.rows.iter().map(|row| format!("{} {}", row.name, row.value)).collect::<Vec<_>>().join(" ");
    let said = words_of_it(&format!("{} {} {} {of_the_rows}", answer.title, answer.text, answer.also));
    let stands_in = |said: &[String]| {
        thing.names.split('|').chain([thing.name.as_str()]).any(|name| {
            let words = words_of_it(name);
            said.windows(words.len()).any(|window| window.iter().zip(&words).all(|(said, word)| is_it(said, word)))
        })
    };
    // "What is recursion" is among the questions of the note on a function that calls itself, which does not use the word.
    let note = answers::all().iter().find(|note| note.title == answer.title);
    let is_asked_of_it = note.is_some_and(|note| note.ask.split('|').chain(note.points.iter().map(String::as_str)).any(|way| stands_in(&words_of_it(way))));
    if stands_in(&said) || is_asked_of_it {
        return None;
    }
    let mut instead = alone(question)?;
    if note.is_some() || wires::parts().find(&answer.title).is_some() {
        instead.related = vec![(answer.title.clone(), answer.title.clone())];
    }
    Some(instead)
}

/// What she knows of the things that a question names, where she has no answer to it: "tb6600 wiring" is told what a TB6600 is. Boards and
/// languages stand in half of all questions, and a single everyday word ("source", "fan") may mean anything. Both are passed over.
pub(super) fn in_passing(question: &str) -> Vec<facts::Row> {
    const EVERYWHERE: &str = "arduino esp32 esp8266 esp raspberry pi pico stm32 rp2040 uno nano mega rust c cpp python java microcontroller microcontrollers sensor board led ide code";
    let words = words_of_it(question);
    let mut is_taken = vec![false; words.len()];
    let mut told: Vec<&'static Thing> = Vec::new();
    for (name, at) in names(false) {
        let is_everyday = name.len() == 1 && is_english(&name[0]);
        if is_everyday || name.iter().all(|word| is_in(word, EVERYWHERE)) {
            continue;
        }
        let place = words.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| is_it(said, word)));
        let Some(place) = place.map(|from| from..from + name.len()).filter(|place| !is_taken[place.clone()].contains(&true)) else { continue };
        is_taken[place].fill(true);
        if !told.iter().any(|thing| std::ptr::eq(*thing, &things()[*at])) {
            told.push(&things()[*at]);
        }
    }
    told.iter().take(2).flat_map(|thing| rows_of(thing)).collect()
}

/// The words of a program that a question sets against each other, and whether it says "vs".
fn read_of_code(question: &str) -> Option<(Sides, bool)> {
    let words: Vec<String> = words_of_it(question).into_iter().filter(|word| word != "rust").collect();
    let (read, is_plain) = Sides::of(&words, true)?;
    (read.known.len() >= 2 || read.known.len() == 1 && is_plain && !read.has_a_kind).then_some((read, is_plain))
}

/// Two words of a program side by side: "Rc vs Arc", "is a slice better than an array", "some vs ok in rust". "Box", "some" and "match"
/// are everyday words as well. So all that is named has to be such a word, and this is asked only where no note speaks of both.
pub(super) fn of_code(question: &str) -> Option<Answer> {
    let (read, _) = read_of_code(question)?;
    let mut answer = begun(read.title(), if read.known.len() > 1 { "side-by-side" } else { "one-and-the-same" });
    answer.rows = read.rows();
    Some(answer.in_the_manner(Manner::Look))
}

/// Whether a note that would be said leaves out one of the two words. "HashMap vs BTreeMap" came to the note on HashMap, and "mod vs use"
/// to the one on modules and crates. A question that the note names as its own is left to it.
pub(super) fn leaves_one_out(question: &str, note: &Note) -> bool {
    /// They stand in many a sentence and mean nothing by it, so for these the title counts.
    const IN_ANY_SENTENCE: &str = "use as some any all find map filter let for if box move copy join select position get set ok";
    let Some((read, _)) = read_of_code(question) else { return false };
    let title = words_of_it(&note.title);
    let told = words_of_it(&format!("{} {}", note.title, note.say));
    let speaks_of = |thing: &Thing| {
        thing.names.split('|').any(|name| {
            let words = words_of_it(name);
            let there = if words.iter().all(|word| is_in(word, IN_ANY_SENTENCE)) { &title } else { &told };
            there.windows(words.len()).any(|window| window.iter().zip(&words).all(|(said, word)| is_it(said, word)))
        })
    };
    read.known.iter().any(|thing| !speaks_of(thing)) && !syntax::belongs_to_another(question, "", &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heads_of(answer: Option<Answer>) -> Vec<String> {
        answer.map(|answer| answer.rows.iter().filter(|row| row.name != "Take it when").map(|row| row.name.clone()).collect()).unwrap_or_default()
    }

    fn heads(question: &str) -> Vec<String> {
        heads_of(answer(question))
    }

    #[test]
    fn two_things_stand_side_by_side() {
        for (question, wanted) in [
            ("bme280 vs dht22", vec!["BME280", "DHT22"]),
            ("a4988 vs drv8825 vs tmc2208", vec!["A4988", "DRV8825", "TMC2208 and TMC2209"]),
            ("what is the difference between a relay and a mosfet", vec!["Relay", "MOSFET"]),
            ("servo or stepper motor which is better", vec!["Servo", "Stepper motor"]),
            ("should i use a buck converter or a voltage regulator", vec!["Buck converter", "Voltage regulator"]),
            ("lm35 vs ds18b20", vec!["LM35", "DS18B20"]),
            ("esp32 cam vs raspberry pi camera", vec!["ESP32-CAM", "Raspberry Pi Camera"]),
            ("nrf24l01 vs esp now", vec!["nRF24L01", "ESP-NOW"]),
            ("e ink display vs oled", vec!["E-paper", "OLED"]),
            ("tft display vs amoled which is better", vec!["TFT", "AMOLED"]),
            ("18650 battery vs aa", vec!["18650 cell", "AA cell"]),
            ("rust vs c++ embedded", vec!["Rust", "C++"]),
            ("should i learn rust or arduino", vec!["Rust", "Arduino"]),
            ("is esp32 better than arduino", vec!["ESP32", "Arduino Uno"]),
            ("when to use fpga over microcontroller", vec!["FPGA", "Microcontroller"]),
            ("can i use esp32 instead of arduino", vec!["ESP32", "Arduino Uno"]),
            ("is sensor and transducer same", vec!["Sensor", "Transducer"]),
            ("should i use arduino ide or vscode", vec!["Arduino IDE", "VS Code"]),
            ("ir receiver or photodiode", vec!["IR receiver", "Photodiode"]),
            ("ads1115 vs esp32 adc", vec!["ADS1115", "The ADC in the chip"]),
            ("max30101 vs max30102 vs max30105", vec!["MAX30101", "MAX30102", "MAX30105"]),
            ("arduino rust vs c++", vec!["Rust", "C++"]),
            ("rust vs c++ arduino", vec!["Rust", "C++"]),
            ("should i use c or c++ for stm32", vec!["C", "C++"]),
            ("i2s vs i2c", vec!["I2S", "I2C"]),
            ("st7735 vs ili9341", vec!["ST7735", "ILI9341"]),
            ("mq135 vs mq8", vec!["MQ-135", "MQ-8"]),
            ("max31855 or max6675", vec!["MAX31855", "MAX6675"]),
            ("esp idf vs arduino", vec!["ESP-IDF", "Arduino"]),
            ("neo 6m vs neo m8n", vec!["NEO-6M", "NEO-M8N"]),
            ("mqtt vs coap", vec!["MQTT", "CoAP"]),
            ("can bus vs rs485", vec!["CAN bus", "RS485"]),
            ("mpu6050 vs mpu9250", vec!["MPU6050", "MPU9250"]),
            ("ttl vs rs232", vec!["TTL serial", "RS-232"]),
            ("rs485 vs rs232", vec!["RS485", "RS-232"]),
            ("ceramic vs electrolytic capacitor", vec!["Ceramic capacitor", "Electrolytic capacitor"]),
            ("n channel vs p channel mosfet", vec!["N-channel MOSFET", "P-channel MOSFET"]),
            ("common anode vs common cathode", vec!["Common anode", "Common cathode"]),
            ("breadboard vs perfboard", vec!["Breadboard", "Perfboard"]),
            ("multimeter or oscilloscope", vec!["Multimeter", "Oscilloscope"]),
            ("spiffs vs littlefs", vec!["SPIFFS", "LittleFS"]),
            ("websocket vs webserver", vec!["WebSocket", "Web server"]),
            ("esp32 wroom vs wrover", vec!["ESP32-WROOM", "ESP32-WROVER"]),
            ("capacitor vs battery", vec!["Capacitor", "Battery"]),
            ("power supply or battery for my robot", vec!["Power supply", "Battery"]),
            ("rust vs micropython", vec!["Rust", "MicroPython"]),
            ("cortex m0 vs m4", vec!["Cortex-M0+", "Cortex-M4"]),
            ("difference between gpio and pwm pin", vec!["GPIO", "PWM"]),
            ("gps vs gsm", vec!["GPS", "GSM"]),
            ("rfid vs nfc", vec!["RFID", "NFC"]),
            ("resistor vs resistance", vec!["Resistor", "Resistance"]),
            ("soldering vs breadboard", vec!["Soldering", "Breadboard"]),
            ("low pass vs high pass filter", vec!["Low-pass filter", "High-pass filter"]),
            ("360 servo vs 180 servo", vec!["Continuous servo", "Servo of 180 degrees"]),
            ("what is better json or csv for logging sensor data", vec!["JSON", "CSV"]),
            ("kalman filter or complementary filter for mpu6050", vec!["Kalman filter", "Complementary filter"]),
            ("median filter vs moving average for hc-sr04", vec!["Median filter", "Moving average"]),
            ("do i need a multimeter or an oscilloscope", vec!["Multimeter", "Oscilloscope"]),
            ("gps or gsm module for tracking a car", vec!["GPS", "GSM"]),
            ("relay or mosfet for a pump or a fan", vec!["Relay", "MOSFET"]),
            ("lipo for a drone vs 18650 for a drone", vec!["LiPo", "18650 cell"]),
            ("cell vs battery", vec!["Cell", "Battery"]),
            ("lipo cell vs aa cell", vec!["LiPo", "AA cell"]),
            ("why use esp32 instead of arduino", vec!["ESP32", "Arduino Uno"]),
            ("esp32 vs esp8266 power consumption", vec!["ESP32", "ESP8266"]),
            ("mpu6050 vs mpu9250 accuracy", vec!["MPU6050", "MPU9250"]),
            ("flip flop vs latch", vec!["Flip-flop", "Latch"]),
            ("encryption vs hashing", vec!["Encryption", "Hashing"]),
            ("mealy vs moore machine", vec!["Mealy machine", "Moore machine"]),
            ("is there a difference between ttl and rs232", vec!["TTL serial", "RS-232"]),
            ("analog vs digital servo", vec!["Analog servo", "Digital servo"]),
            ("common anode vs cathode", vec!["Common anode", "Common cathode"]),
            ("should i use an analog or a digital servo", vec!["Analog servo", "Digital servo"]),
        ] {
            assert_eq!(heads(question), wanted, "{question}");
        }
    }

    /// Words of a program are read only among themselves: a cell beside a battery is no `Cell`.
    #[test]
    fn two_words_of_a_program_stand_side_by_side() {
        for (question, wanted) in [
            ("rc vs arc", vec!["Rc", "Arc"]),
            ("box vs rc in rust", vec!["Box", "Rc"]),
            ("rust cell vs refcell", vec!["Cell", "RefCell"]),
            ("arc vs mutex", vec!["Arc", "Mutex"]),
            ("f32 vs f64", vec!["f32", "f64"]),
            ("string vs char", vec!["String", "char"]),
            ("some vs ok", vec!["Some", "Ok"]),
            ("rust mod vs use", vec!["mod", "use"]),
            ("println vs print", vec!["println!", "print!"]),
            ("what is the difference between rc and arc in rust", vec!["Rc", "Arc"]),
            ("when should i use a box instead of an rc", vec!["Box", "Rc"]),
            ("dyn vs impl", vec!["dyn", "impl"]),
            ("difference between a slice and an array in rust", vec!["Slice", "Array"]),
            ("should i use a vec or a heapless vec", vec!["Vec", "heapless"]),
            ("semaphore vs mutex", vec!["Semaphore", "Mutex"]),
            ("milsec vs wait_ms", vec!["milsec()", "wait_ms"]),
            ("mutex vs channel embassy", vec!["Mutex", "Channel"]),
            ("map function vs filter function", vec!["map", "filter"]),
            ("digitalWrite vs analogWrite", vec!["digitalWrite", "analogWrite"]),
            ("unwrap_or vs unwrap_or_else", vec!["unwrap_or", "unwrap_or_else"]),
            ("compile time vs run time", vec!["Build time", "Run time"]),
            ("big endian vs little endian", vec!["Big endian", "Little endian"]),
            ("uint8_t vs int", vec!["u8", "Integer"]),
            ("const vs define", vec!["const", "#define"]),
            ("serial.print vs serial.write", vec!["print!", "Write"]),
            ("concurrency vs parallelism", vec!["Concurrency", "Parallelism"]),
        ] {
            assert_eq!(heads_of(of_code(question)), wanted, "{question}");
            assert!(heads(question).is_empty(), "{question}");
        }
        assert_eq!(heads_of(of_code("trait vs interface")), vec!["trait"]);
        assert_eq!(of_code("print vs println").unwrap().title, "print! and println!");
        assert_eq!(of_code("rc vs arc").unwrap().title, "Rc or Arc?");
        for question in ["cell vs battery", "box vs bag", "copy or move the files", "is it ok or not", "heap vs apple", "match the color or the size", "rust vs c", "debug the sensor or the display"] {
            assert!(of_code(question).is_none(), "{question}");
        }
    }

    #[test]
    fn one_thing_alone_is_told_what_it_is() {
        for (question, wanted) in [
            ("what is an igbt", "IGBT"),
            ("varistor", "Varistor"),
            ("what is a contactor used for", "Contactor"),
            ("what is the purpose of a varistor in a circuit", "Varistor"),
            ("what is a refcell in rust", "RefCell"),
            ("refcell", "RefCell"),
            ("what is a slice in rust", "Slice"),
            ("what is a cell in rust", "Cell"),
            ("what is a cell", "Cell"),
            ("explain low pass filter", "Low-pass filter"),
            ("what is a coulomb", "Coulomb"),
            ("what is a program counter", "Program counter"),
            ("aliasing meaning", "Aliasing"),
            ("what is torque", "Torque"),
            ("what is a system on chip", "System on a chip"),
            ("what is robotics", "Robotics"),
            ("what is a dip switch", "DIP switch"),
            ("what is an ina3221 module", "INA3221"),
            ("what is an rc circuit", "RC circuit"),
            ("what is use after free in rust", "Use after free"),
        ] {
            assert_eq!(alone(question).unwrap_or_else(|| panic!("{question}")).title, wanted, "{question}");
        }
        assert_ne!(alone("what is a cell").unwrap().rows[0].value, alone("what is a cell in rust").unwrap().rows[0].value);
        for question in ["box", "what resistors for it", "what is that relay for", "rotary encoder and display", "max7219 display code", "what is the use of it", "what is it used for", "igbt price", "best igbt", "how does an igbt work", "igbt vs mosfet", "what is the match today", "what is wrong with my relay", "connect an igbt to pin 5"] {
            assert!(alone(question).is_none(), "{question}");
        }
    }

    /// An answer that names another thing than the one that was asked for gives way, and stays within reach.
    #[test]
    fn an_answer_about_something_else_gives_way() {
        let of_a_note = |title: &str, text: &str| Answer::new(title, text);
        let instead = in_place_of(&of_a_note("A light matrix with a MAX7219", "The MAX7219 drives 64 lights."), "what is a max31865").unwrap();
        assert_eq!(instead.title, "MAX31865");
        assert!(in_place_of(&of_a_note("Relay", "A coil pulls a contact."), "what is a relay").is_none());
        assert!(in_place_of(&of_a_note("Text: &str and String", "Text between quotes is a str."), "what is a string in rust").is_none());
        assert!(in_place_of(&of_a_note("A light matrix with a MAX7219", "It drives lights."), "max31865 wiring").is_none());
        // Its own questions name it, though its words do not.
        assert!(in_place_of(&of_a_note("A function that calls itself", "It breaks a job into smaller ones."), "what is recursion in rust").is_none());
    }

    #[test]
    fn what_she_knows_of_a_part_stands_below_a_refusal() {
        let told = |question: &str| in_passing(question).iter().filter(|row| row.name != "Take it when").map(|row| row.name.clone()).collect::<Vec<_>>();
        assert_eq!(told("tb6600 wiring with arduino"), vec!["TB6600"]);
        assert_eq!(told("igbt driver circuit for esp32"), vec!["IGBT"]);
        assert!(told("arduino struct tm timeinfo").is_empty());
        assert!(told("the source of my problem").is_empty());
        assert!(told("esp32 alarm board").is_empty());
        assert!(in_passing("tb6600 bme280 dht22 l298n").len() <= 4);
    }

    /// A note that was found by one of the two words says nothing of the other.
    #[test]
    fn a_note_on_one_of_two_words_gives_way() {
        let note = |id: &str| answers::find(id).unwrap_or_else(|| panic!("{id}"));
        assert!(leaves_one_out("mod vs use", note("module-or-crate")));
        assert!(leaves_one_out("hashmap vs linked list", note("module-or-crate")));
        assert!(!leaves_one_out("module vs crate", note("module-or-crate")));
        assert!(!leaves_one_out("what is a module", note("module-or-crate")));
    }

    #[test]
    fn one_thing_with_two_names_is_told_once() {
        for question in ["photoresistor vs ldr", "e paper vs e ink", "max7219 vs max7221", "74hc595 vs sn74hc595n", "optocoupler vs optoisolator", "pzem 004t v3 vs v4", "28byj 48 5v vs 12v", "pca9685 vs pca9685pw", "raspberry pi 4 vs 5"] {
            let answer = answer(question).unwrap_or_else(|| panic!("{question}"));
            assert_eq!(answer.rows.len(), 2, "{question}");
        }
    }

    #[test]
    fn what_she_does_not_know_she_names() {
        let answer = answer("vl53l0x vs xyz1234").unwrap();
        assert!(answer.also.starts_with("Not on my list: xyz1234."), "{}", answer.also);
        assert_eq!(answer.rows.len(), 2);
        // Nothing is known, or it is no matter of hers.
        for question in ["mig 35 vs su 27", "dust 1 vs dust 2", "how do i connect a relay or a mosfet to pin 5", "read the button and the potentiometer", "capacitor vs react native", "Active vs Passive Buzzer", "can I use Liyab and the Arduino IDE on the same computer", "new vs old battery", "motor controller vs flight controller"] {
            assert!(super::answer(question).is_none(), "{question}");
        }
    }

    /// Every line of the table goes on from what stands before it, and no name leads to two things.
    #[test]
    fn the_table_reads_as_it_is_shown() {
        let mut seen: BTreeMap<(bool, Vec<String>), &str> = BTreeMap::new();
        for thing in things() {
            assert!((20..=290).contains(&thing.what.chars().count()) && (thing.take.is_empty() || (10..=110).contains(&thing.take.chars().count())), "{}", thing.name);
            assert!(!thing.what.ends_with('.') && !thing.take.ends_with('.'), "{}: a full stop is put behind it", thing.name);
            assert!(!format!("{}{}", thing.what, thing.take).contains(['{', '}', '\u{2013}', '\u{2014}', ';']), "{}", thing.name);
            for name in thing.names.split('|') {
                let words = words_of_it(name);
                assert!(!words.is_empty(), "{}", thing.name);
                if let Some(other) = seen.insert((thing.code, words), &thing.name) {
                    assert_eq!(other, thing.name, "{name} leads to two things");
                }
            }
        }
        assert!(things().len() >= 1170);
    }
}
