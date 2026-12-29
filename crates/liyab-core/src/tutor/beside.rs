//! Two things side by side: "BME280 vs DHT22", "what is the difference between a relay and a MOSFET", "should I take a servo or a
//! stepper".
//!
//! Round 27, 29 December 2026. Of 8,500 questions that people type into a search box 446 set two things against each other, and she
//! had an answer to one in six. No note can hold the 26,000 pairs that 229 things make, and none has to: `answers/beside.toml` says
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
    /// When to take it: goes on from "Take it when".
    take: String,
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

/// Every name as its words, the longest first, so that "esp32 cam" is not an ESP32.
fn names() -> &'static [(Vec<String>, usize)] {
    static READ: OnceLock<Vec<(Vec<String>, usize)>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut names: Vec<(Vec<String>, usize)> = Vec::new();
        for (at, thing) in things().iter().enumerate() {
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
}

/// Words that may stand round the name of a thing and make no other thing of it.
const ROUND_A_THING: &str = "a an the my this that sensor sensors module modules motor motors driver drivers display displays screen screens battery batteries cell cells chip chips \
    ic board boards switch switches type types converter regulator meter radio card reader amplifier microcontroller microcontrollers technology wire for with in arduino esp32 esp8266 \
    raspberry pi pico stm32 project projects iot robot robotics electronics circuit pinout specs price better best which one is are difference differences between the of and pros cons \
    accuracy performance comparison compare compared explained should i use take choose buy when to what whats how do does it can good same faster speed language programming embedded systems \
    examples benchmark syntax reddit easier harder safer beginners beginner learn learning you we someone";
/// What sets one side off from the other.
const BETWEEN: &str = "vs versus or and";

/// How a question sets two things against each other.
fn sides(words: &[String]) -> Option<(Vec<&[String]>, bool)> {
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    let is_plain = says("vs versus");
    let compares = is_plain || says("difference differences differ compare compared comparison better same like over") || words.windows(2).any(|pair| pair[0] == "instead" && pair[1] == "of");
    // "IR receiver or photodiode" is a whole question for who types into a box.
    let is_bare = says("or") && words.len() <= 7 && !says("not on off high low yes no if how can does do");
    let chooses = is_bare || says("or") && says("should which use take choose buy better best need");
    if !(compares || chooses) || words.len() > 18 {
        return None;
    }
    let is_between = |word: &String| if is_plain { is_in(word, "vs versus") } else { is_in(word, BETWEEN) || is_in(word, "than from to with like over as instead") };
    let sides: Vec<&[String]> = words.split(is_between).filter(|side| !side.is_empty()).collect();
    (sides.len() >= 2).then_some((sides, is_plain))
}

/// The thing a side names. "C++ for STM32" is C++, and the board it is for stands behind it. "The Arduino IDE on the same computer"
/// asks for no choice.
fn named(side: &[String]) -> Option<&'static Thing> {
    let is_a_board = |ends: &usize| side[ends + 1..].iter().all(|word| is_in(word, ROUND_A_THING));
    let ends = side.iter().position(|word| is_in(word, "for in on")).filter(|ends| *ends > 0).filter(is_a_board);
    ends.and_then(|ends| named_whole(&side[..ends])).or_else(|| named_whole(side))
}

/// The thing these words name, when they name one and nothing else, or one of its kinds: "PZEM-004T v3".
fn named_whole(side: &[String]) -> Option<&'static Thing> {
    // "PCA9685PW" and "LM35DZ" are the chip with the letters of its case behind it.
    let is_in_a_case = |said: &str, name: &str| {
        let letters = said.strip_prefix(name).unwrap_or("");
        name.bytes().any(|letter| letter.is_ascii_digit()) && (1..=2).contains(&letters.len()) && letters.bytes().all(|letter| letter.is_ascii_lowercase())
    };
    let one_of = |said: &str, name: &str| is_it(said, name) || is_in_a_case(said, name);
    // "Arduino Rust" is Rust with the board it is written for, so a name that leaves too much beside it is passed over.
    names().iter().find_map(|(name, at)| {
        let from = side.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| one_of(said, word)))?;
        let is_beside = |place: usize, word: &String| !(from..from + name.len()).contains(&place) && !is_in(word, ROUND_A_THING);
        let rest: Vec<String> = side.iter().enumerate().filter(|(place, word)| is_beside(*place, word)).map(|(_, word)| word.clone()).collect();
        is_a_kind(&rest).then(|| &things()[*at])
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
    side.iter().all(|word| is_in(word, KINDS) || is_a_figure(word) || is_in(word, ROUND_A_THING))
}

/// Whether a side is a name she has never heard, as "VL6181" and "vactrol" are: one word, with a figure in it or of no English that she
/// knows. "Active vs passive buzzer" sets two kinds of one thing against each other, and neither is a name.
fn is_a_name(side: &[String]) -> bool {
    let left: Vec<&String> = side.iter().filter(|word| !is_in(word, ROUND_A_THING)).collect();
    left.len() == 1 && left[0].len() >= 3 && (left[0].bytes().any(|letter| letter.is_ascii_digit()) || !is_english(left[0]))
}

fn rows_of(thing: &Thing) -> [facts::Row; 2] {
    [
        facts::Row::plain(first_large(&thing.name), format!("{}.", first_large(&thing.what))),
        // The window puts a tick before it, so that the two lines that help to choose are seen first.
        facts::Row { name: "Take it when".to_string(), value: format!("{}.", first_large(&thing.take)), sign: facts::Sign::Yes },
    ]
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

/// Two things side by side, or one of them and that the other is not known. `None` where the question sets nothing against anything
/// that is on the list, or where a note was written for the pair.
pub(super) fn answer(question: &str) -> Option<Answer> {
    let mut words = words_of_it(question);
    // "Rust vs Arduino" sets a language against the one that Arduino is written in, and no board against anything.
    // "Arduino Rust vs C++" has two languages without it.
    let languages = words.iter().filter(|word| is_in(word, "rust cpp c python micropython java csharp")).collect::<BTreeSet<_>>().len();
    if languages == 1 && !words.iter().any(|word| is_in(word, "esp32 uno board pico")) {
        if let Some(at) = words.iter().position(|word| word == "arduino").filter(|at| !words.get(at + 1).is_some_and(|next| is_in(next, "ide language code programming cpp"))) {
            words.insert(at + 1, "language".to_string());
        }
    }
    let (sides, is_plain) = sides(&words)?;
    if syntax::belongs_to_another(question, "", &[]) {
        return None;
    }
    let mut known: Vec<&'static Thing> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    for side in sides {
        match named(side) {
            Some(thing) if known.iter().any(|other| std::ptr::eq(*other, thing)) => {}
            Some(thing) => known.push(thing),
            // "Which is better" and "for a robot" are no sides.
            None if side.iter().all(|word| is_in(word, ROUND_A_THING)) => {}
            None if is_plain && is_a_kind(side) => {}
            None if is_a_name(side) => unknown.push(side.iter().filter(|word| !is_in(word, ROUND_A_THING)).cloned().collect::<Vec<_>>().join(" ")),
            None => return None,
        }
    }
    let rows = |things: &[&'static Thing]| things.iter().flat_map(|thing| rows_of(thing)).collect::<Vec<_>>();
    let title = first_large(&known.iter().map(|thing| thing.name.as_str()).collect::<Vec<_>>().join(" or "));
    let (title, name) = match (known.len(), unknown.len()) {
        (2.., 0) => (format!("{title}?"), "side-by-side"),
        // "LDR vs photoresistor", "MAX7219 vs MAX7221": two names of one thing, or two of one family, which its line tells.
        (1, 0) if is_plain => (title, "one-and-the-same"),
        (1.., 1..) if is_plain => (format!("{title}, and one I do not know"), "one-of-the-two"),
        _ => return None,
    };
    let mut answer = begun(title, name);
    answer.rows = rows(&known);
    if !unknown.is_empty() {
        answer.also = format!("Not on my list: {}. Look in its datasheet for the same things: what it measures or does, how it talks, and which voltage it wants.", unknown.join(", "));
    }
    answer.related = known.iter().filter_map(|thing| wires::parts().find(&thing.name)).take(3).map(|part| (wires::title_of(part), part.asked_for())).collect();
    Some(answer.in_the_manner(Manner::Look))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heads(question: &str) -> Vec<String> {
        answer(question).map(|answer| answer.rows.iter().filter(|row| row.name != "Take it when").map(|row| row.name.clone()).collect()).unwrap_or_default()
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
            ("can bus vs rs485", vec!["CAN bus", "RS485"]),
        ] {
            assert_eq!(heads(question), wanted, "{question}");
        }
    }

    #[test]
    fn one_thing_with_two_names_is_told_once() {
        for question in ["photoresistor vs ldr", "e paper vs e ink", "max7219 vs max7221", "74hc595 vs sn74hc595n", "optocoupler vs optoisolator", "pzem 004t v3 vs v4", "28byj 48 5v vs 12v", "pca9685 vs pca9685pw"] {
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
        for question in ["mig 35 vs su 27", "dust 1 vs dust 2", "how do i connect a relay or a mosfet to pin 5", "read the button and the potentiometer", "capacitor vs react native", "Active vs Passive Buzzer", "resistor vs resistance", "can I use Liyab and the Arduino IDE on the same computer"] {
            assert!(super::answer(question).is_none(), "{question}");
        }
    }

    /// Every line of the table goes on from what stands before it, and no name leads to two things.
    #[test]
    fn the_table_reads_as_it_is_shown() {
        let mut seen: BTreeMap<Vec<String>, &str> = BTreeMap::new();
        for thing in things() {
            assert!((20..=290).contains(&thing.what.chars().count()) && (10..=110).contains(&thing.take.chars().count()), "{}", thing.name);
            assert!(!thing.what.ends_with('.') && !thing.take.ends_with('.'), "{}: a full stop is put behind it", thing.name);
            assert!(!format!("{}{}", thing.what, thing.take).contains(['{', '}', '\u{2013}', '\u{2014}', ';']), "{}", thing.name);
            for name in thing.names.split('|') {
                let words = words_of_it(name);
                assert!(!words.is_empty(), "{}", thing.name);
                if let Some(other) = seen.insert(words, &thing.name) {
                    assert_eq!(other, thing.name, "{name} leads to two things");
                }
            }
        }
        assert!(things().len() >= 220);
    }
}
