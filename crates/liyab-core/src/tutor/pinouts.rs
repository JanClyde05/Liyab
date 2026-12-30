//! Which pin does what, for boards and chips that Liyab has no map of: "arduino uno pinout", "555 timer pinout", "pins of a 2N2222".
//!
//! Round 28, 30 December 2026. "Pinout" is typed more than any other word: 553 of 12,821 questions out of search boxes have it. A board
//! that Liyab builds for has its map, and a part has its wires. The Uno, the board of most classes, had neither, and nor had the
//! chips with legs that lie in every kit. Their tables stand in `answers/pinouts.toml`.

use super::wires::{is_in, is_it, plain};
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    pinout: Vec<Pinout>,
}

#[derive(Deserialize)]
struct Pinout {
    names: String,
    title: String,
    pins: Vec<String>,
    /// Its name alone asks for this table: "esp32 cyd".
    #[serde(default)]
    alone: bool,
    #[serde(default)]
    also: String,
    #[serde(default)]
    see: Vec<String>,
}

impl Pinout {
    fn rows(&self) -> Vec<facts::Row> {
        self.pins.iter().filter_map(|pin| pin.split_once(" | ")).map(|(name, what)| facts::Row::plain(name, what)).collect()
    }
}

fn pinouts() -> &'static [Pinout] {
    static READ: OnceLock<Vec<Pinout>> = OnceLock::new();
    READ.get_or_init(|| {
        let File { pinout } = toml::from_str(include_str!("../../answers/pinouts.toml")).unwrap_or_else(|problem| panic!("answers/pinouts.toml: {problem}"));
        pinout
    })
}

/// Every name as its words, the longest first: "arduino nano" before "arduino".
fn names() -> &'static [(Vec<String>, usize)] {
    static READ: OnceLock<Vec<(Vec<String>, usize)>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut names: Vec<_> = pinouts().iter().enumerate().flat_map(|(at, one)| one.names.split('|').map(move |name| (plain(name), at))).collect();
        names.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
        names
    })
}

/// Words that ask for the pins, and those that may stand beside them.
const PINS: &str = "pinout pinouts pin pins leg legs gpio gpios terminals";
const BESIDE: &str = "the a an of are is there what whats which how many much does do have has all list name names me about explain explained explanation describe description give show tell map maps chart \
    diagram diagrams layout configuration configurations configure config function functions out number numbers numbering total picture image images pdf label labels labeled labelled drawing schematic symbol \
    digital analog analogue pwm i2c spi uart serial interrupt interrupts sda scl tx rx adc power ground use used uses usage for in on and with to my its i can use r2 r3 r4 rev3 v2 v3 board boards chip ic module \
    transistor mosfet timer regulator driver op amp smd dip to92 to220 name guide reference details full complete please usb c type diode ic module equivalent";
/// These ask for one pin, and what a pin can do, and no table says that best: "which pin is the led on", "can pin 2 drive a motor".
const ASKS_MORE: &str = "led light connect wire code program drive drives current amps volts voltage free safe not why blink read set toggle interrupt attachinterrupt change busy between difference vs or";

/// "Stepper motor pinout 4 wire", "6 pin": how many there are says which kind it is, and asks for nothing.
fn without_a_count(mut words: Vec<String>) -> Vec<String> {
    let is_a_count = |pair: &[String]| matches!(pair[0].as_str(), "4" | "5" | "6" | "8") && is_in(&pair[1], "wire wires pin pins lead leads leg legs");
    if let Some(at) = words.windows(2).position(is_a_count).filter(|_| words.len() > 3) {
        words.drain(at..at + 2);
    }
    words
}

/// The table that a question asks for.
fn asked(question: &str) -> Option<&'static Pinout> {
    let words = without_a_count(plain(question));
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    if words.len() > 14 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    if !says(PINS) {
        // Round 28: "esp32 cyd", "how to use the cheap yellow display".
        const WITH_IT: &str = "how to do i use program programming code example examples tutorial guide setup getting started what is the a my with in arduino esp32 board rust";
        let (_, at) = names().iter().find(|(name, at)| {
            pinouts()[*at].alone && words.windows(name.len()).any(|window| window == name.as_slice()) && words.iter().all(|word| name.contains(word) || is_in(word, WITH_IT))
        })?;
        return Some(&pinouts()[*at]);
    }
    if says(ASKS_MORE) {
        return None;
    }
    // "MOSFET pinout SOT23" says a name in two pieces.
    let words: Vec<String> = words.iter().filter(|word| !matches!(word.as_str(), "pinout" | "pinouts")).cloned().collect();
    names().iter().find_map(|(name, at)| {
        let from = words.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| is_it(said, word)))?;
        // "An Arduino Nano" is no Arduino, and a "Raspberry Pi Pico" is no Raspberry Pi: what stands behind a name has to be known.
        let mut rest = words[..from].iter().chain(&words[from + name.len()..]);
        // "7 segment display pinout 5161as" has two of its names.
        let is_its_name = |word: &String| names().iter().any(|(other, place)| place == at && matches!(other.as_slice(), [only] if only == word));
        // "Arduino pins 0 and 1".
        let is_a_pin = |word: &String| word.len() <= 2 && word.bytes().all(|letter| letter.is_ascii_digit());
        rest.all(|word| is_in(word, PINS) || is_in(word, BESIDE) || is_its_name(word) || is_a_pin(word)).then(|| &pinouts()[*at])
    })
}

/// The pins of a board or a chip, side by side with what each is for, where no note was written for this very question.
pub(super) fn answer(question: &str) -> Option<Answer> {
    let one = asked(question).filter(|_| !syntax::belongs_to_another(question, "", &[]))?;
    Some(Answer {
        rows: one.rows(),
        also: one.also.clone(),
        related: one.see.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect(),
        ..begun(&one.title, "part-pins").in_the_manner(Manner::Wire)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_without_a_map_and_a_chip_have_their_pins() {
        for (question, title, pin) in [
            ("arduino uno pinout", "The pins of an Arduino Uno", "A4 and A5"),
            ("arduino pins explained", "The pins of an Arduino Uno", "VIN"),
            ("arduino pins total", "The pins of an Arduino Uno", "2 to 13"),
            ("arduino pins 0 and 1", "The pins of an Arduino Uno", "0 and 1"),
            ("pins of the arduino nano", "The pins of an Arduino Nano", "A6 and A7"),
            ("nodemcu esp8266 pinout", "The pins of a NodeMCU and a D1 mini", "D1 and D2"),
            ("esp32 cam pinout", "The pins of an ESP32-CAM", "IO0"),
            ("which pins are pwm on arduino uno", "The pins of an Arduino Uno", "3, 5, 6, 9, 10, 11"),
            ("555 timer pinout", "The legs of a 555", "3, output"),
            ("2n2222 transistor pinout", "The legs of a 2N2222", "Middle"),
            ("7805 pin configuration", "The legs of a 7805", "Left"),
            ("irfz44n pinout", "The legs of an IRLZ44N", "Left"),
            ("how many pins does an arduino mega have", "The pins of an Arduino Mega", "0 to 53"),
            ("raspberry pi 4 pinout", "The 40 pins of a Raspberry Pi", "3 and 5"),
            ("usb pinout", "The four wires of USB", "1, red"),
            ("1n4007 diode pinout", "The two ends of a diode", "The end with the ring"),
            ("mosfet pinout sot23", "The legs of a tiny MOSFET, SOT-23", "3, alone above"),
            ("stepper motor pinout 4 wire", "The wires of a stepper motor", "First coil"),
            ("stepper motor pinout 6 pin", "The wires of a stepper motor", "6 wires"),
            ("7 segment display pinout 5161as", "The legs of a 7 segment display", "3 and 8"),
            ("esp32 camera pinout", "The pins of an ESP32-CAM", "IO0"),
            ("3.5mm audio jack pinout", "The contacts of an audio plug", "Tip"),
            ("esp32 cyd", "The pins of the Cheap Yellow Display", "34"),
            ("esp32 display 2.8 inch", "The pins of the Cheap Yellow Display", "26"),
            ("how to program the cheap yellow display", "The pins of the Cheap Yellow Display", "21"),
        ] {
            let told = answer(question).unwrap_or_else(|| panic!("nothing for: {question}"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.rows.iter().any(|row| row.name == pin), "{question}: no {pin}");
        }
        for question in [
            "raspberry pi pico pinout",
            "esp32 pinout",
            "which pin is the led on the arduino uno",
            "arduino uno",
            "how do i connect a servo to pin 9 of an arduino",
            "pin 13 of the arduino is not working",
            "arduino push button pinout",
            "what is a pin",
            "diode",
            "how to use a stepper motor",
            "7 segment display code",
        ] {
            assert!(answer(question).is_none(), "{question}: {:?}", answer(question).map(|told| told.title));
        }
    }

    #[test]
    fn every_table_is_whole() {
        let mut seen = BTreeSet::new();
        for one in pinouts() {
            for name in one.names.split('|') {
                assert!(seen.insert(plain(name)), "{name} stands twice");
            }
            assert!((3..=12).contains(&one.pins.len()) && one.rows().len() == one.pins.len(), "{}", one.names);
            assert!(one.title.len() <= 44, "{}", one.title);
            for row in one.rows() {
                assert!((1..=44).contains(&row.name.len()) && (4..=140).contains(&row.value.len()) && row.value.ends_with('.'), "{}: {} {}", one.names, row.name, row.value);
            }
            for note in &one.see {
                assert!(answers::find(note).is_some(), "{}: {note}", one.names);
            }
            assert!(one.also.is_empty() || one.also.ends_with('.'), "{}", one.names);
        }
        // What has a map or a card of its own is not told a second time.
        for board in boards::all().iter().filter(|board| board.wires().is_some()) {
            assert!(!seen.contains(&plain(board.name)), "{}", board.name);
        }
    }
}
