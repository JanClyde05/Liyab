//! A subject that is named and nothing more: "esp32 uart code", "how to use i2c on esp32", "what is pwm in arduino".
//!
//! Round 26, 29 December 2026. People do not write sentences into a search box, and a class does not write them to Lia. Of 755 such
//! questions she asked back at 397, and very many of those only named a subject. A part that is named alone gets its card since
//! Round 22 (`wires.rs`). A subject has a note, and which one that is stands in `answers/subjects.toml`: one that says what it is,
//! one that shows how it is used, and one for each of the usual words beside it, "pins", "not working", "range".

use super::wires::{is_in, plain};
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    subject: Vec<Subject>,
}

/// Every name but `names` is the id of a note or of a row of the usual next questions.
#[derive(Deserialize)]
struct Subject {
    names: String,
    is: String,
    #[serde(default, rename = "use")]
    used: String,
    #[serde(default)]
    fails: String,
    #[serde(default)]
    pins: String,
    #[serde(default)]
    range: String,
    #[serde(default)]
    speed: String,
    #[serde(default)]
    power: String,
    #[serde(default)]
    bits: String,
    #[serde(default)]
    library: String,
    /// How it is joined to the board, where that is another note than the one on its use.
    #[serde(default)]
    wires: String,
    /// Where it is another one on a board with an RP2040 or an STM32.
    #[serde(default)]
    elsewhere: String,
}

fn subjects() -> &'static [Subject] {
    static READ: OnceLock<Vec<Subject>> = OnceLock::new();
    READ.get_or_init(|| {
        let File { subject } = toml::from_str(include_str!("../../answers/subjects.toml")).unwrap_or_else(|problem| panic!("answers/subjects.toml: {problem}"));
        subject
    })
}

/// Every name with its words, the longest first, so that "timer interrupt" is found before "timer".
fn names() -> &'static [(Vec<&'static str>, &'static Subject)] {
    static READ: OnceLock<Vec<(Vec<&'static str>, &'static Subject)>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut names: Vec<_> = subjects().iter().flat_map(|one| one.names.split('|').map(move |name| (name.split(' ').collect::<Vec<_>>(), one))).collect();
        names.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
        names
    })
}

/// The boards, and what may stand beside a subject and ask nothing more.
const BESIDE: &str = "how do i we you can could should would shall to a an the my this that it its is are be in on onto into of for from with at by up as \
    please me us show tell give need want know what whats does did will way ways simply easy easiest easily quick quickly first new one \
    single together board boards module modules chip device mcu microcontroller microcontrollers controller rust embedded liyab step steps instructions via now \
    just let lets add provide initialize init run running control read reading try write make get set start do ide arduino uno nano mega esp esp32 c3 s3 c6 s2 \
    devkit devkitc devkitm v1 v2 wroom wroom32 supermini super mini zero pico w 2 rp2040 rp2350 raspberry pi blue black pill bluepill blackpill stm32 stm32f103 \
    stm32f411 f103 f411 esp8266 nodemcu wemos d1 enable configure configuration implement implementation create build simple sample complete minimal install installing project \
    projects demo c cpp language beginner beginners feature features work works working connecting";
/// Who writes one of these wants to do it.
const TO_USE: &str = "how use uses used using code codes coding sketch sketches program programs programming example examples snippet lines connect connection setup \
    tutorial tutorials guide library libraries crate crates";
/// And who writes one of these wants to know what it is.
const TO_KNOW: &str = "what whats mean means meaning definition define purpose introduction explained explain explanation basic basics about understand \
    understanding learn";
/// The usual words that ask for one side of a subject.
const FAILS: &str = "not fail fails failed failing error errors problem problems issue issues doesnt dont wont cant isnt troubleshooting stuck stops stopped lost \
    losing found detected detecting responding respond recognized showing available";
const PINS: &str = "pin pins pinout pinouts";
const RANGE: &str = "range far distance reach reaches";
const SPEED: &str = "speed rate frequency khz mhz hz fast slow";
const POWER: &str = "power consumption current draw draws drain battery";
const BITS: &str = "resolution bit bits";
const LIBRARY: &str = "library libraries crate crates";
const WIRES: &str = "connect connecting connection";
/// Boards without the radio and the makers of the ESP32.
const ELSEWHERE: &str = "pico rp2040 rp2350 stm32 stm32f103 stm32f411 bluepill blackpill uno nano mega";

/// The note or the row that a subject has for the words beside it. Nothing where they ask for more than the subject.
fn meant(question: &str) -> Option<&'static str> {
    let words = plain(question);
    if words.len() > 12 || question.contains(['`', '{', '(', '=', ';']) {
        return None;
    }
    let place_of = |name: &[&str]| words.windows(name.len()).position(|at| at.iter().zip(name).all(|(word, part)| word == part));
    names().iter().find_map(|(name, subject)| place_of(name).and_then(|from| of_the_subject(&words, from, name.len(), subject)))
}

/// The same for one subject, whose name stands at `from` and is `length` words long.
fn of_the_subject(words: &[String], from: usize, length: usize, subject: &'static Subject) -> Option<&'static str> {
    let beside: Vec<&String> = words[..from].iter().chain(&words[from + length..]).collect();
    let says = |list: &str| beside.iter().any(|word| is_in(word, list));
    let sides = [
        (FAILS, subject.fails.as_str()),
        (PINS, subject.pins.as_str()),
        (RANGE, subject.range.as_str()),
        (SPEED, subject.speed.as_str()),
        (POWER, subject.power.as_str()),
        (BITS, subject.bits.as_str()),
    ];
    let is_known = |word: &String| [BESIDE, TO_USE, TO_KNOW].iter().chain(sides.iter().map(|(list, _)| list)).any(|list| is_in(word, list));
    if !beside.iter().all(|word| is_known(word)) {
        return None;
    }
    let mut asked = sides.iter().filter(|(list, _)| says(list)).map(|(_, id)| *id);
    if let Some(side) = asked.next() {
        // "Wifi range and power" asks two things, and "why is the timer not exact" one that has no note.
        return Some(side).filter(|side| !side.is_empty() && asked.next().is_none());
    }
    // "Which timer", "can I use wifi" and "is it a timer" ask more than what it is.
    if words.first().is_some_and(|word| is_in(word, "why when where which who can could is are should do does did will")) {
        return None;
    }
    if says(ELSEWHERE) && !subject.elsewhere.is_empty() {
        return Some(&subject.elsewhere);
    }
    if says(LIBRARY) && says("add install include import") {
        return Some("add-library");
    }
    if says(LIBRARY) && !subject.library.is_empty() {
        return Some(&subject.library);
    }
    if says(WIRES) && !subject.wires.is_empty() {
        return Some(&subject.wires);
    }
    let asks_what_it_is = says(TO_KNOW) || words.windows(2).any(|pair| pair[0] == "how" && pair[1] == "does");
    Some(if says(TO_USE) && !asks_what_it_is && !subject.used.is_empty() { &subject.used } else { &subject.is })
}

/// The note of a subject, for a question that names it and asks nothing more. A note that says of itself that it answers this very
/// question goes first.
pub(super) fn answer(question: &str, board: &Board) -> Option<Answer> {
    let id = meant(question).filter(|id| !syntax::belongs_to_another(question, id, &[]))?;
    if let Some(note) = answers::find(id) {
        let mut answer = note_answer(note);
        answer.also = figures_shown(note, &words_of(question), board);
        return Some(answer);
    }
    next::by_id(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_subject_has_its_notes() {
        let mut seen = BTreeSet::new();
        for one in subjects() {
            for name in one.names.split('|') {
                assert!(seen.insert(name) && plain(name).join(" ") == name, "{name}");
                // The place in the chip has the name of a part, and the radio that of its module: a wire or a program asks for those.
                assert!(wires::parts().find(name).is_none() || ["eeprom", "lora"].contains(&name), "{name} is a part, and has a card");
            }
            for id in [&one.is, &one.used, &one.fails, &one.pins, &one.range, &one.speed, &one.power, &one.bits, &one.library, &one.wires, &one.elsewhere] {
                assert!(id.is_empty() || answers::find(id).is_some() || next::by_id(id).is_some(), "{}: {id}", one.names);
            }
            assert!(!one.is.is_empty(), "{}", one.names);
        }
        assert!(subjects().len() > 80);
    }

    #[test]
    fn a_subject_alone_has_its_note() {
        for (question, wanted) in [
            ("esp32 uart code", "how-serial-module"),
            ("how to use i2c on esp32", "i2c-wiring"),
            ("what is i2c communication in arduino", "i2c"),
            ("raspberry pi pico timer", "timers"),
            ("esp32 web server tutorial", "web-server"),
            ("esp32 c3 wifi not working", "wifi-fails"),
            ("raspberry pi pico interrupt pins", "interrupt-pins"),
            ("esp32 pwm resolution", "pwm-wrap"),
            ("esp32 timer interrupt example", "timer-interrupt"),
            ("how does deep sleep work", "sleep"),
            ("esp32 mqtt library", "mqtt-crate"),
            ("esp32 rtc memory", "kept-in-sleep"),
            ("raspberry pi pico w esp now", "now-other-boards"),
            ("embedded rust raspberry pi pico", "pico-first"),
            ("esp32 rust wifi", "wifi"),
            ("esp32 wifi range", "wifi-reach"),
            ("how to connect the sensor", "wire-a-sensor"),
            ("how to add a library for the display", "add-library"),
        ] {
            assert_eq!(meant(question), Some(wanted), "{question}");
        }
        for question in [
            "can i use wifi and bluetooth together",
            "how many timers does an esp32 have",
            "which timer do i take",
            "how do i stop the timer after ten seconds",
            "is the timer exact",
            "how do i wake the board from deep sleep with a button",
            "how long does the battery last in deep sleep",
            "spi or i2c",
            "esp32 wifi range and power",
            "help with i2c error",
            "flash memory full",
            "how to test a state machine",
        ] {
            assert_eq!(meant(question), None, "{question}");
        }
    }
}
