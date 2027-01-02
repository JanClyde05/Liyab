//! Round 22: which wire goes where, on the board that is chosen.
//!
//! "How do I connect an HC-SR04?" is the question of everybody with a new part in his hand. No note can answer it whole:
//! a note is the same for every board, and the pins are not. `answers/wires.toml` has the legs of a hundred and twenty
//! parts and what each leg needs. Here that becomes "TRIG to GPIO5" for the board at the top of the window, with the
//! pins that every example and every lesson uses, and the lines of the Liyab library below it. "Code for an HC-SR04"
//! gets the same card.

use super::*;
use crate::boards::{Pin, PinKind};
use crate::project::KIT_LIBRARIES;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    part: Vec<Part>,
    #[serde(default)]
    project: Vec<Part>,
}

/// One part as it is sold, or one project that is made of several.
#[derive(Deserialize)]
pub(super) struct Part {
    pub(super) name: String,
    #[serde(default)]
    also: String,
    /// What is read from it, in the words of a wish: "get the angle from the gyroscope".
    #[serde(default)]
    gives: String,
    #[serde(default)]
    pub(super) legs: Vec<String>,
    say: String,
    #[serde(default)]
    kit: String,
    /// A whole loop that uses it, for inside `main`.
    #[serde(default)]
    lines: String,
    /// A library on crates.io that was made for it, and that Liyab has not tried.
    #[serde(default, rename = "crate")]
    elsewhere: String,
    /// The program in the Examples list that is about it.
    #[serde(default)]
    example: String,
    /// It works without a line of code.
    #[serde(default)]
    no_code: bool,
    #[serde(default)]
    pub(super) lesson: Option<String>,
    #[serde(default)]
    pub(super) see: Vec<String>,
    /// For a project: the parts it is made of, by their names.
    #[serde(default)]
    parts: Vec<String>,
}

impl Part {
    /// The question that brings its card.
    pub(super) fn asked_for(&self) -> String {
        format!("how do I {} {} {}", if self.lines.is_empty() { "connect" } else { "use" }, self.article(), self.name)
    }

    /// "An LED", since it is spelled, and "a MOSFET", which is said as a word.
    pub(super) fn article(&self) -> &'static str {
        let name = self.name.as_str();
        let mut letters = name.chars();
        let (first, second) = (letters.next().unwrap_or('x'), letters.next().unwrap_or('x'));
        let is_a_word = ["MAX", "SIM", "MOSFET"].iter().any(|word| name.starts_with(word));
        let is_spelled = first.is_ascii_uppercase() && (second.is_ascii_uppercase() || second.is_ascii_digit()) && !is_a_word;
        let is_soft = if is_spelled { "AEFHILMNORSX".contains(first) } else { "aeioAEIO".contains(first) || name.starts_with("18") || name.starts_with("nRF") };
        if is_soft { "an" } else { "a" }
    }

    /// Every way to write its name.
    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.name.as_str()).chain(self.also.split('|')).filter(|way| !way.is_empty())
    }

    /// Whether a project has one of these parts in it, and of how many it is made.
    pub(super) fn is_made_with(&self, names: &[&str]) -> Option<usize> {
        self.parts.iter().any(|part| names.contains(&part.as_str())).then_some(self.parts.len())
    }

    /// Whether there is a whole loop that uses it.
    pub(super) fn has_lines(&self) -> bool {
        !self.lines.is_empty()
    }

    /// Whether its lines are those of this Liyab library.
    pub(super) fn is_of_the_library(&self, word: &str) -> bool {
        !self.kit.is_empty() && self.kit == word
    }
}

/// What a wire carries: the window colors it so, as people do on the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Carries {
    Plus,
    Ground,
    Signal,
    /// It goes from one part to another and not to the board.
    Elsewhere,
    /// The leg stays open.
    Nothing,
}

impl Carries {
    pub fn word(self) -> &'static str {
        match self {
            Carries::Plus => "plus",
            Carries::Ground => "ground",
            Carries::Signal => "signal",
            Carries::Elsewhere => "elsewhere",
            Carries::Nothing => "free",
        }
    }
}

/// One wire: a leg of the part, where it goes, and what to know beside it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wire {
    pub leg: String,
    pub to: String,
    pub beside: String,
    pub carries: Carries,
}

/// A file of cards, with every way to write their names.
pub(super) struct Table {
    pub(super) cards: Vec<Part>,
    /// Each name as words, with its place among the cards. Those with a figure in them come first, for a "TCS3200" says
    /// more than a "color sensor", and then the longest.
    names: Vec<(Vec<String>, usize)>,
}

impl Table {
    pub(super) fn read(file: &str, body: &str) -> Self {
        let File { part, project } = toml::from_str(body).unwrap_or_else(|problem| panic!("answers/{file}: {problem}"));
        let cards = if part.is_empty() { project } else { part };
        let mut names: Vec<(Vec<String>, usize)> = cards
            .iter()
            .enumerate()
            .flat_map(|(at, card)| std::iter::once(card.name.as_str()).chain(card.also.split('|')).map(move |way| (plain(way), at)))
            .filter(|(words, _)| !words.is_empty())
            .collect();
        names.sort_by_key(|(words, _)| {
            let letters: usize = words.iter().map(String::len).sum();
            std::cmp::Reverse((has_a_figure(words), words.len(), letters))
        });
        Self { cards, names }
    }

    /// The card a question names, the words that are left without it, and whether the name has a figure in it.
    pub(super) fn named_in(&self, words: &[String]) -> Option<(&Part, Vec<String>, bool)> {
        let one_of = is_it;
        let place = |words: &[String], name: &[String]| {
            words.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| one_of(said, word)))
        };
        let (from, name, at) = self.names.iter().find_map(|(name, at)| Some((place(words, name)?, name, *at)))?;
        let mut rest = words.to_vec();
        rest.drain(from..from + name.len());
        // "The HC-SR04 ultrasonic sensor" names it twice.
        while let Some((from, length)) =
            self.names.iter().filter(|(_, other)| *other == at).find_map(|(name, _)| Some((place(&rest, name)?, name.len())))
        {
            rest.drain(from..from + length);
        }
        Some((&self.cards[at], rest, has_a_figure(name)))
    }

    /// The word that stands right behind the name of a card in a question.
    pub(super) fn word_behind<'a>(&self, words: &'a [String], card: &Part) -> Option<&'a str> {
        let at = self.cards.iter().position(|other| std::ptr::eq(other, card))?;
        let one_of = is_it;
        let ends = |name: &[String]| {
            let from = words.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| one_of(said, word)))?;
            Some(from + name.len())
        };
        let end = self.names.iter().filter(|(_, other)| *other == at).find_map(|(name, _)| ends(name))?;
        words.get(end).map(String::as_str)
    }

    pub(super) fn find(&self, name: &str) -> Option<&Part> {
        self.cards.iter().find(|card| card.name == name)
    }

    /// The note that goes on from a card: what "it does not work" leans on.
    pub(super) fn note_behind(&self, recording: &str) -> Option<&'static Note> {
        let card = self.cards.iter().find(|card| voice_of(card).strip_prefix("ask/") == Some(recording))?;
        card.see.iter().find_map(|id| answers::find(id))
    }

    /// Everything she says of the cards, for the recorder: the name of each recording and its words.
    pub(super) fn spoken(&self) -> impl Iterator<Item = (String, String)> + '_ {
        self.cards.iter().map(|card| (voice_of(card), card.say.clone()))
    }

    /// The lines of every card that has some, for whoever builds them: its name, and what stands in main.
    pub(super) fn programs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.cards.iter().filter(|card| !card.lines.is_empty()).map(|card| (card.name.as_str(), card.lines.trim_matches('\n')))
    }
}

fn has_a_figure(words: &[String]) -> bool {
    words.iter().any(|word| word.bytes().any(|byte| byte.is_ascii_digit()))
}

/// The parts of the usual kits.
pub(super) fn parts() -> &'static Table {
    static READ: OnceLock<Table> = OnceLock::new();
    READ.get_or_init(|| Table::read("wires.toml", include_str!("../../answers/wires.toml")))
}

/// Whether a word stands in the name of a part: "ssr", "fsr", "atomizer". No list of English words has those.
pub(super) fn is_of_a_name(word: &str) -> bool {
    parts().names.iter().any(|(name, _)| name.iter().any(|part| part == word))
}

/// The words of a name or a question: small letters and figures, and everything else a gap.
pub(super) fn plain(said: &str) -> Vec<String> {
    said.to_lowercase()
        .replace(['\'', '\u{2019}'], "")
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Whether a word of a question is this word of a name, or more than one of it: "sensors", "switches", "batteries".
pub(super) fn is_it(said: &str, name: &str) -> bool {
    let of_many = |ending: &str| said.strip_suffix(ending) == Some(name);
    said == name || of_many("s") || of_many("es") || said.strip_suffix("ies").is_some_and(|stem| name.strip_suffix('y') == Some(stem))
}

/// Words that ask for the wires.
const CONNECTS: &str = "connect connects connecting connected connection connections wire wires wiring wired hook hooking hooked hookup plug \
    plugging plugged attach attaching attached join joining install installs installing installed mount mounting mounted circuit schematic diagram ikonekta";
/// Words that ask for the legs of a part. "Which pin is the LED on" asks for a pin of the board instead, and "can I
/// drive a motor from a pin" for what a pin can give.
const LEGS: &str = "pinout pinouts pins";
const A_LEG: &str = "pin goes";
/// Words that ask for a program.
const CODE: &str = "code codes coding sketch sketches program programs programming example examples lines snippet";
/// Words that may stand beside the part, and ask nothing more than that.
const BESIDE: &str = "how do i we you can could should would shall to a an the my this that it its is are be in on onto into of for from with and or at by up as so \
    please help me us show tell give need want know what whats which where wheres when go does did will correct correctly right proper properly safe safely \
    best way ways simple simply easy easiest easily quick quickly quickest first new one single together put board boards module modules sensor \
    sensors breakout part parts chip component components device unit breadboard jumper jumpers cable cables terminal terminals leg legs order color colors \
    mcu microcontroller microcontrollers controller rust liyab guide tutorial steps step instructions layout table list \
    over via now too just also let lets add provide initialize init \
    esp esp32 c3 s3 c6 s2 devkit devkitc devkitm v1 v2 wroom wroom32 supermini super mini zero pico rp2040 raspberry pi blue black pill bluepill blackpill \
    stm32 stm32f103 stm32f411 f103 f411 arduino uno nano mega esp8266 nodemcu wemos red brown orange yellow white green \
    v3 v4 gy interface interfacing interfaced integrate 12v 9v 6v 24v 3.3v 3v3 w ic \
    5v shield demo analog grove keyes elegoo sunfounder adafruit sparkfun dfrobot seeed seeedstudio keyestudio hiletgo diymore waveshare pololu tinkercad wokwi proteus ang ng sa ko mo ba paano naman";
/// Round 28: "l298n pinout explained", "hx711 dip pinout", "bme280 3.3 v pinout". Beside "pinout" these ask nothing more.
const BESIDE_PINOUT: &str = "explain explained explanation description describe equivalent type types dip dip8 smd sot23 to92 to220 3.3 3 v number numbers full name names";
/// Words for what is done with a part. They ask nothing by themselves.
const DEEDS: &str = "use uses used using read reads reading control controls controlling drive drives driving run runs running test tests testing try \
    write make get gets getting set setup start turn move spin play detect measure value values data output basic sample full complete working minimal \
    embedded ide library work working";

pub(super) fn is_in(word: &str, list: &str) -> bool {
    list.split_ascii_whitespace().any(|known| known == word)
}

/// The jobs of a board that a leg can go to, by the names of `Wires`.
const POWER: [&str; 3] = ["5V", "3V3", "GND"];

/// The name that is printed on the board beside a supply: a Pico has VBUS where others have 5V.
fn printed(board: &Board, job: &str) -> &'static str {
    let pins = || board.left.iter().chain(board.right);
    let named = |names: &[&str]| pins().find(|pin: &&Pin| names.contains(&pin.name)).map(|pin| pin.name);
    match job {
        "5V" => named(&["5V", "VBUS", "VIN"]).unwrap_or("5V"),
        "3V3" => named(&["3V3", "3.3V", "3V3(OUT)"]).unwrap_or("3V3"),
        _ => pins().find(|pin| pin.kind == PinKind::Ground).map_or("GND", |pin| pin.name),
    }
}

/// One leg of `wires.toml` for a board, or for one that she has no map of.
pub(super) fn wire(leg: &str, board: Option<&Board>) -> Wire {
    let (leg, target) = leg.split_once(": ").unwrap_or((leg, ""));
    let (first, beside) = target.split_once(", ").unwrap_or((target, ""));
    let jobs = board.and_then(Board::wires).map(|wires| wires.list());
    // "#14" is a pin that somebody named by its number.
    let number = first.strip_prefix('#').and_then(|number| number.parse::<u8>().ok());
    let (to, name, carries) = if let Some(number) = number {
        (board.map_or_else(|| format!("pin {number}"), |board| pins::named(board, number)), "", Carries::Signal)
    } else if POWER.contains(&first) {
        let to = board.map_or(first, |board| printed(board, first));
        (to.to_string(), "", if first == "GND" { Carries::Ground } else { Carries::Plus })
    } else if first == "free" {
        ("stays free".to_string(), "", Carries::Nothing)
    } else if let Some((job, pin)) = jobs.into_iter().flatten().find(|(job, _)| *job == first) {
        (pin.to_string(), job, Carries::Signal)
    } else if first.chars().all(|letter| letter.is_ascii_uppercase() || letter == '_') {
        // A board without a map: its own pin of that name, and any free one for PIN_A.
        let to = match first {
            "PIN_A" | "PIN_B" | "PIN_C" | "PIN_D" => "a free pin".to_string(),
            "ANALOG" | "ANALOG_B" => "a pin that can measure".to_string(),
            job => format!("{job} of your board"),
        };
        (to, "", Carries::Signal)
    } else {
        let carries = if first.starts_with("to the plus") {
            Carries::Plus
        } else if first.starts_with("to the minus") {
            Carries::Ground
        } else {
            Carries::Elsewhere
        };
        return Wire { leg: leg.to_string(), to: target.to_string(), beside: String::new(), carries };
    };
    let beside = [name, beside].into_iter().filter(|said| !said.is_empty()).collect::<Vec<_>>().join(", ");
    Wire { leg: leg.to_string(), to, beside, carries }
}

/// The name of the recording of what she says of a part or a project.
fn voice_of(part: &Part) -> String {
    let kind = if part.parts.is_empty() { "wire" } else { "project" };
    format!("ask/{kind}-{}", plain(&part.name).join("-"))
}

/// The boards that stand before another part: "stepper motor code a4988" wants the card of the driver, which has the motor on it.
const DRIVES: [(&str, &str); 8] = [
    ("A4988", "stepper motor"),
    ("L298N", "DC motor"),
    ("DRV8833", "DC motor"),
    ("TB6612", "DC motor"),
    ("BTS7960", "DC motor"),
    ("MAX98357", "speaker"),
    ("PCA9685", "servo"),
    ("TP4056", "18650 battery"),
];

/// Of two parts that belong together, the one that drives the other, and the words beside both.
fn with_what_drives_it((part, rest, has_a_figure): (&'static Part, Vec<String>, bool)) -> (&'static Part, Vec<String>, bool) {
    let Some((other, beside_both, other_has_one)) = parts().named_in(&rest) else {
        return (part, rest, has_a_figure);
    };
    let drives = |one: &Part, two: &Part| DRIVES.iter().any(|(driver, driven)| *driver == one.name && *driven == two.name);
    if drives(other, part) {
        (other, beside_both, other_has_one)
    } else if drives(part, other) {
        (part, beside_both, has_a_figure)
    } else {
        (part, rest, has_a_figure)
    }
}

/// Round 27: "v1.2" is a version, and its 2 counts nothing.
fn without_a_version(mut words: Vec<String>) -> Vec<String> {
    let is_a_version = |word: &str| matches!(word, "v1" | "v2" | "v3" | "v4" | "ver" | "version" | "rev");
    let is_a_figure = |word: &str| word.len() == 1 && word.bytes().all(|letter| letter.is_ascii_digit());
    while let Some(at) = words.windows(2).position(|pair| is_a_version(&pair[0]) && is_a_figure(&pair[1])) {
        words.remove(at + 1);
    }
    words
}

/// The part of a question that asks for its wires or its code, and for nothing else.
fn wanted(question: &str) -> Option<&'static Part> {
    if question.len() > 140 || question.contains(['`', '{', '(', '=', ';']) {
        return None;
    }
    let words = without_a_version(plain(question));
    let (part, rest, has_a_figure) = with_what_drives_it(parts().named_in(&words)?);
    let says = |list: &str| rest.iter().any(|word| is_in(word, list));
    let of_the_board = rest.windows(2).any(|pair| matches!(pair[0].as_str(), "which" | "what") && matches!(pair[1].as_str(), "pin" | "pins"));
    let is_a_simple_one = ["LED", "button", "buzzer"].contains(&part.name.as_str());
    let asks_for_legs = (says(LEGS) && !of_the_board && !is_a_simple_one) || ((says(LEGS) || says(A_LEG)) && has_a_figure);
    // "Is my servo code right" wants to be told what is wrong with it, and "where do I write the code for the LED" where.
    // And "start the program with a button" wants the button to do something.
    let starts_one = says("start starts begin stop stops pause restart") && says("program programs code sketch");
    let asks_for_code = says(CODE) && !starts_one && !says("where") && !words.first().is_some_and(|word| is_in(word, "is are was does did will"));
    // The color of a light is no color of a wire. And "which pin is connected to the LED" asks about the light of the board.
    let is_a_light = part.name.contains("LED") || part.name.contains("WS2812");
    // "How do I use the LED that is on the board" is asked of the one the board has. And "which button runs the code" of one in
    // the window.
    let line = format!(" {} ", words.join(" "));
    let has_the_board = [" on the board ", " on my board ", " on board ", " of the board ", " onboard ", " builtin ", " built in "].iter().any(|said| line.contains(said));
    // "What is a potentiometer used for in a circuit" wants no wires.
    if line.contains(" used for ") && says("what whats") {
        return None;
    }
    let is_on_the_board = part.name == "LED" && has_the_board;
    let is_in_the_window = part.name == "button" && line.starts_with(" which button ") && says("runs run sends send uploads upload checks verifies builds saves opens starts press click");
    if is_on_the_board || is_in_the_window {
        return None;
    }
    // "Is it safe to plug in the fan now" wants a yes or a no.
    let asks_whether = words.first().is_some_and(|word| is_in(word, "is are")) && says("safe safely");
    if (is_a_light && says("color colors")) || (is_a_simple_one && of_the_board && says("connected")) || asks_whether || is_in_the_chip(part, &words) {
        return None;
    }
    // "Where does the red wire go" asks by a word of its own, and "the pins of my motor are bent" does not ask for wires.
    // Round 25: "how do I use a servo" is asked by who has one in his hand, and wants to know where its wires go and what to
    // write. The words of its library are for who asks for the library.
    // Round 28: to install a sensor is to join it, and to install a library is something else.
    let asks_for_the_library = says("library libraries") && (says("install installing") || !says(CONNECTS));
    // "How do I use the value of a knob" is past that.
    // Round 30: and "how can I make a PIR sensor work" is the same question.
    let makes_it_work = says("make get") && says("work working");
    let asks_how_to_use = (says("use using") || makes_it_work) && says("how") && !part.lines.is_empty() && !says("value values reading readings number output");
    let asks = (says(CONNECTS) || asks_for_legs || asks_for_code || asks_how_to_use) && !asks_for_the_library;
    let is_known = |word: &String| may_stand_beside(word, part) || asks_for_legs && is_in(word, BESIDE_PINOUT);
    (asks && rest.iter().all(is_known)).then_some(part)
}

/// "How to read and write EEPROM in ESP8266" is about a place inside the chip, and no module on two wires is meant.
fn is_in_the_chip(part: &Part, words: &[String]) -> bool {
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    const OF_A_CHIP: &str = "in inside internal builtin emulated esp32 esp8266 pico rp2040 stm32 arduino uno nano mega attiny85";
    part.name == "EEPROM module" && says(OF_A_CHIP) && !says("module external i2c at24c32 at24c256 24c32 24c256 24lc256 chip wire wires connect")
}

/// Whether a word asks for nothing more than the part it stands beside: a word of asking, its bus, or what it gives.
pub(super) fn may_stand_beside(word: &str, part: &Part) -> bool {
    let has_leg = |name: &str| part.legs.iter().any(|leg| leg.split(": ").nth(1).is_some_and(|target| target.starts_with(name)));
    let is_the_bus = (word == "i2c" && has_leg("SDA")) || (word == "spi" && has_leg("SCK")) || (word == "uart" && has_leg("RX"));
    // "A WS2812B strip": the strip is in its name already.
    let is_of_its_name = word.len() > 3 && part.name.split(' ').any(|own| own.eq_ignore_ascii_case(word));
    is_the_bus || is_of_its_name || is_in(word, &part.gives) || [CONNECTS, LEGS, A_LEG, CODE, BESIDE, DEEDS].iter().any(|list| is_in(word, list))
}

/// The card of a part, its wires and its code, when a question asks for one of the two and for nothing else.
pub(super) fn answer(question: &str, chosen: &Board) -> Option<Answer> {
    wanted(question).map(|part| shown(part, question, chosen))
}

/// Round 30: a question with the name of a part that somebody wrote in two pieces, "gy 521", under the name that is one.
pub(super) fn in_one_piece(question: &str) -> String {
    let tokens: Vec<&str> = question.split_whitespace().collect();
    let (mut said, mut at) = (Vec::with_capacity(tokens.len()), 0);
    while at < tokens.len() {
        let pair = tokens.get(at..at + 2).map(|pair| plain(&pair.join(" "))).filter(|words| {
            let is_a_number = |word: &String| word.bytes().all(|sign| sign.is_ascii_digit());
            words.len() == 2 && is_a_number(&words[1]) && !is_a_number(&words[0])
        });
        let card = pair.and_then(|words| parts().named_in(&words).filter(|(card, rest, _)| rest.is_empty() && !card.name.contains(' ')).map(|(card, ..)| card.name.clone()));
        at += if card.is_some() { 2 } else { 1 };
        said.push(card.unwrap_or_else(|| tokens[at - 1].to_string()));
    }
    said.join(" ")
}

/// Round 30: the card of the one part that is named where something shall be done with it, and nothing is asked about it: "rotating a motor
/// with an L293D", "activating a relay". An answer in words alone gets its lines from there, where it is about that part: "controlling an LED
/// from a web server" is told of the server, and the lines of a lone LED would be half of it.
pub(super) fn beside_words(question: &str, title: &str, chosen: &Board) -> Option<Answer> {
    const ASKS: &str = "what whats which why when where who whose is are was does did will should vs versus or difference best better library libraries error errors not no wont dont doesnt cant isnt wrong problem \
        voltage current resistor price buy weak burn burnt hot noise wire wiring connect connecting wires pin pins pinout datasheet power powering supply issue issues trouble itself weird strange random randomly garbage jumping unstable \
        noisy flicker flickering fail fails failing stuck broken stops stopped";
    const DOES: &str = "control controlling controls turn turning rotate rotating drive driving activate activating run running use using move moving switch switching operate operating play playing program programming code make \
        making read reading display displaying print printing blink blinking spin spinning set setting trigger triggering";
    let words = plain(question);
    let is_a_request = words.iter().any(|word| is_in(word, DOES)) && !words.iter().any(|word| is_in(word, ASKS));
    if question.len() > 140 || question.contains(['`', '{', '(', '=', ';']) || !is_a_request {
        return None;
    }
    let (part, rest, _) = parts().named_in(&words).map(with_what_drives_it)?;
    // Two parts want a program for both, and the lines of one of them would be half of it. So do two of one part: "blink a second led".
    const SEVERAL: &str = "both multiple several many another other second two three four five six";
    const COUNTED: &str = "seconds secs minutes mins hours days times steps degrees turns volts pin pins wire wires digit digits segment segments channel channels";
    let is_more_than_one = |word: &str| word.parse::<u32>().is_ok_and(|many| (2..=12).contains(&many));
    let is_of_its_name = |word: &str| plain(&part.name).iter().any(|name| is_it(word, name));
    let is_counted = |pair: &[String]| is_more_than_one(&pair[0]) && (pair[1].ends_with('s') || is_of_its_name(&pair[1])) && !is_in(&pair[1], COUNTED);
    // And with a word between: "4 LED strips".
    let is_counted_further_on = |three: &[String]| is_more_than_one(&three[0]) && !is_in(&three[1], COUNTED) && three[2].ends_with('s') && is_of_its_name(&three[2]);
    let are_several = words.iter().any(|word| is_in(word, SEVERAL)) || words.windows(2).any(is_counted) || words.windows(3).any(is_counted_further_on);
    let is_alone = !are_several && parts().named_in(&rest).is_none();
    let is_told_of = parts().named_in(&plain(title)).map(with_what_drives_it).is_some_and(|(told, ..)| told.name == part.name) || words.iter().any(|word| is_in(word, "code program sketch example"));
    (is_alone && is_told_of && part.has_lines() && !is_in_the_chip(part, &words)).then(|| shown(part, question, chosen))
}

/// The card of a part where no note is sure: "TDS sensor", "how do I use a DRV8833". What asks why, when or which is
/// not answered by wires.
pub(super) fn of_the_part(question: &str, chosen: &Board) -> Option<Answer> {
    const ASKS_FOR_MORE: &str = "what whats which why when where who whose is are was does did will vs versus or";
    let words = plain(question);
    if question.len() > 140 || question.contains(['`', '{', '(', '=', ';']) || words.iter().any(|word| is_in(word, ASKS_FOR_MORE)) {
        return None;
    }
    // "The servo library" is asked for by its words, and has a card of its own.
    let asks_for_the_library = |part: &Part| !part.kit.is_empty() && words.iter().any(|word| is_in(word, "library libraries"));
    let (part, rest, _) = parts().named_in(&words).map(with_what_drives_it).filter(|(part, ..)| !is_in_the_chip(part, &words) && !asks_for_the_library(part))?;
    rest.iter().all(|word| may_stand_beside(word, part)).then(|| shown(part, question, chosen))
}

/// Round 27: "optical rotary encoder arduino code", "esp32 pzem 004t 3 phase wiring": a part that is named, its wires or its code asked
/// for, and a word or two more that she has nothing on. The card of the part is her best guess, and no more than that.
pub(super) fn near_by(question: &str, chosen: &Board) -> Option<Answer> {
    const ASKS_FOR_MORE: &str = "what whats which why when where who whose is are was does did will vs versus or not cant doesnt dont isnt wont without instead error errors problem problems fail fails \
        failed print printed 3d case stl enclosure price cost buy cheap best datasheet calibrate calibration calibrating accuracy accurate range interrupt interrupts library libraries crate linux python \
        react angular javascript php sql excel matlab simulation";
    let words = without_a_version(plain(question));
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    let asks = [CONNECTS, LEGS, CODE].iter().any(|list| says(list)) || says("use using control interface driver receiver transmitter sender module esp32 esp8266 arduino pico stm32 rp2040");
    if !(3..=9).contains(&words.len()) || !asks || says(ASKS_FOR_MORE) || question.contains(['`', '{', '(', '=', ';']) {
        return None;
    }
    let (part, rest, _) = parts().named_in(&words).map(with_what_drives_it).filter(|(part, ..)| !is_in_the_chip(part, &words))?;
    let unknown = rest.iter().filter(|word| !may_stand_beside(word, part)).count();
    ((1..=2).contains(&unknown) && parts().named_in(&rest).is_none()).then(|| Answer { guess: true, ..shown(part, question, chosen) })
}

/// "Which pins for the RFID": the pins of the usual parts are known by the board, and what has more wires than two has its card.
pub(super) fn legs_of(question: &str, chosen: &Board) -> Option<Answer> {
    let words = plain(question);
    // Round 27: "how many wires does a hall effect sensor have".
    let counts = words.windows(3).any(|three| three[0] == "how" && three[1] == "many" && is_in(&three[2], "wire wires pin pins leg legs connection connections"));
    let asks = counts || words.windows(2).any(|pair| matches!(pair[0].as_str(), "which" | "what") && matches!(pair[1].as_str(), "pin" | "pins"));
    if !asks || question.len() > 140 {
        return None;
    }
    let (part, rest, _) = parts().named_in(&words)?;
    let signals = part.legs.iter().filter(|leg| wire(leg, Some(chosen)).carries == Carries::Signal).count();
    let fits = |word: &String| may_stand_beside(word, part) || counts && is_in(word, "many have has");
    ((signals > 1 || counts) && rest.iter().all(fits)).then(|| shown(part, question, chosen))
}

/// "Which library do I need for the RC522", "is there a crate for a stepper": the Liyab library that has it. A part without one
/// has its own card, which names what there is on crates.io.
pub(super) fn library_for(question: &str, chosen: &Board) -> Option<Answer> {
    const LIBRARY: &str = "library libraries crate crates";
    const AROUND: &str = "which what whats do does i we you need needs have to use for a an the my is are there any best good right should can could will with install add import include want get \
        one some liyab rust special it work make run sensor module part please";
    const A_BOARD: &str = "esp esp32 c3 s3 c6 s2 esp8266 arduino uno nano mega ide pico w 2 rp2040 raspberry pi stm32 on in the";
    let words = plain(question);
    if question.len() > 140 || !words.iter().any(|word| is_in(word, LIBRARY)) || words.iter().any(|word| is_in(word, "without")) {
        return None;
    }
    let (part, rest, _) = parts().named_in(&words)?;
    let asks = rest.iter().any(|word| is_in(word, "for need needs which what there best use")) && rest.iter().all(|word| is_in(word, LIBRARY) || is_in(word, AROUND));
    // Round 26: and as it is typed into a search box, "esp32 ds18b20 library".
    let asks = asks || rest.iter().any(|word| is_in(word, "esp32 arduino pico esp8266 stm32")) && rest.iter().all(|word| is_in(word, LIBRARY) || is_in(word, A_BOARD));
    let kit = KIT_LIBRARIES.iter().position(|library| !part.kit.is_empty() && library.word == part.kit);
    asks.then(|| kit.map_or_else(|| shown(part, question, chosen), part_answer))
}

/// The board whose pins are meant: the one a question names, or the one that is chosen. Nothing for one without a map.
fn board_of<'a>(question: &str, chosen: &'a Board) -> Option<&'a Board> {
    match pins::named_board(question, chosen) {
        pins::Named::Known(board) => Some(board),
        pins::Named::Unknown => None,
        pins::Named::Nothing => Some(chosen),
    }
    .filter(|board| board.wires().is_some())
}

/// The name of a part at the beginning of a line: "Servo", and "nRF24L01" as it is written.
pub(super) fn name_of(part: &Part) -> String {
    let is_a_plain_word = part.name.split([' ', '-']).next().is_some_and(|word| word.bytes().all(|byte| byte.is_ascii_lowercase()));
    let mut letters = part.name.chars();
    match letters.next().filter(|_| is_a_plain_word) {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => part.name.clone(),
    }
}

/// The name over a card: "Servo: wires and code".
pub(super) fn title_of(part: &Part) -> String {
    let name = name_of(part);
    if !part.parts.is_empty() {
        format!("A project: {}", part.name)
    } else if part.lines.is_empty() {
        format!("Wiring: {name}")
    } else {
        format!("{name}: wires and code")
    }
}

/// Where the code comes from, where it does not come from the Liyab libraries alone.
fn beside_the_code(part: &Part, family: crate::boards::Family) -> Vec<String> {
    let mut beside = Vec::new();
    if let Some(example) = crate::examples::find(family, &part.example) {
        beside.push(format!("\u{201C}{}\u{201D} in the Examples list is a whole program for it.", example.title));
    }
    if !part.elsewhere.is_empty() {
        let does = if part.lines.is_empty() { "was made for it" } else { "does more with it" };
        beside.push(format!("The library {} on crates.io {does}. Liyab has not tried it.", part.elsewhere));
    }
    if part.no_code {
        beside.push("It works without a line of code.".to_string());
    }
    beside
}

/// The card: what she says, the wires on the board that is meant, the lines, and what goes on from there.
pub(super) fn shown(part: &'static Part, question: &str, chosen: &Board) -> Answer {
    let board = board_of(question, chosen);
    let wires: Vec<Wire> = part.legs.iter().map(|leg| wire(leg, board)).collect();
    let manner = if part.parts.is_empty() { Manner::Wire } else { Manner::Idea };
    let mut answer = Answer::new(title_of(part), &part.say).said_as(voice_of(part)).in_the_manner(manner);
    let mut also = Vec::new();
    if let Some(board) = board.filter(|_| wires.iter().any(|wire| wire.carries == Carries::Signal)) {
        also.push(format!("The pins are those of the {}, as every example here uses them.", board.name));
        if board.id != chosen.id {
            also.push(format!("The board that is chosen at the top is the {}.", chosen.name));
        }
    }
    also.extend(beside_the_code(part, chosen.family));
    answer.also = also.join(" ");
    if let Some(board) = board.filter(|board| board.id == chosen.id) {
        let to: Vec<&str> = wires.iter().map(|wire| wire.to.as_str()).collect();
        answer.pins = board.left.iter().chain(board.right).map(|pin| pin.name).filter(|name| to.contains(name)).collect::<BTreeSet<_>>().into_iter().collect();
        answer.show_board = !answer.pins.is_empty();
    }
    answer.wires = wires;
    answer.kit = KIT_LIBRARIES.iter().position(|library| !part.kit.is_empty() && library.word == part.kit);
    answer.more = part.lines.trim_matches('\n').to_string();
    // The lines of its card let a rainbow run along the strip.
    answer.on_a_strip = (part.kit == "Strip").then(|| wishes::strips::show_of("rainbow")).flatten();
    answer.put = !answer.more.is_empty();
    answer.example = crate::examples::find(chosen.family, &part.example).map(|example| example.id);
    // Round 30: and all of it as a sketch of its own, for whoever has nothing open that it could go into.
    answer.practice = Some(chosen).filter(|board| board.can_build() && crate::project::has_kit(board) && part.has_lines()).and_then(|board| coach::whole_sketch(&part.lines, board, false));
    answer.lesson = part.lesson.as_deref();
    let its_parts = part.parts.iter().filter_map(|name| parts().find(name)).map(|part| (title_of(part), format!("how do I connect a {}", part.name)));
    let notes = part.see.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone()));
    answer.related = its_parts.chain(notes).collect();
    // Round 25: what is asked next about it, where there is room.
    const ROWS: usize = 4;
    let room = ROWS.saturating_sub(answer.related.len());
    answer.related.extend(next::rows_of(&part.name, room.min(2)));
    answer
}

#[cfg(test)]
impl Table {
    /// What holds for every card of a file: its names are its own, what it leads to is there, its legs go to pins that
    /// every board has and no two of them to the same one, and its lines use the pins that are wired and no others.
    pub(super) fn check(&self) {
        let mut ways = BTreeSet::new();
        let mut voices = BTreeSet::new();
        for card in &self.cards {
            let name = &card.name;
            for way in std::iter::once(name.as_str()).chain(card.also.split('|')).filter(|way| !way.is_empty()) {
                assert!(ways.insert(plain(way)), "{way} is said of two cards");
            }
            assert!(voices.insert(voice_of(card)), "{name}");
            assert!(card.say.len() < 340 && card.say.ends_with('.') && !card.say.contains([';', '\u{2014}', '(', '{']), "{name}: {}", card.say);
            assert!(card.kit.is_empty() || KIT_LIBRARIES.iter().any(|library| library.word == card.kit), "{name}: {}", card.kit);
            assert!(card.kit.is_empty() || card.lines.contains(&format!("{}::", card.kit)) || card.kit == "Analog", "{name} does not use its library");
            assert!(card.lesson.as_deref().is_none_or(|id| crate::lessons::find(id).is_some()), "{name}: {:?}", card.lesson);
            assert!(!card.see.is_empty() && card.see.iter().all(|id| answers::find(id).is_some()), "{name}: {:?}", card.see);
            assert!(card.parts.iter().all(|part| parts().find(part).is_some()), "{name}: {:?}", card.parts);
            assert!(card.example.is_empty() || crate::examples::find(crate::boards::Family::EspRiscv, &card.example).is_some(), "{name}: {}", card.example);
            // Every card has its code, or says where it is, or that it needs none.
            let somewhere = [&card.kit, &card.lines, &card.example, &card.elsewhere].iter().any(|there| !there.is_empty());
            assert!(somewhere != card.no_code || card.lesson.is_some(), "{name} has no code");
            for board in boards::all().iter().filter(|board| board.wires().is_some()) {
                let mut taken: BTreeMap<String, String> = BTreeMap::new();
                for leg in &card.legs {
                    let wire = wire(leg, Some(board));
                    assert!(!wire.to.is_empty(), "{name}: {leg}");
                    let is_a_job = leg.split_once(": ").is_some_and(|(_, target)| target.starts_with(|letter: char| letter.is_ascii_uppercase() || letter.is_ascii_digit()));
                    assert!(!is_a_job || matches!(wire.carries, Carries::Plus | Carries::Ground | Carries::Signal), "{name}: {leg}");
                    if wire.carries == Carries::Signal {
                        if let Some(other) = taken.insert(wire.to.clone(), leg.clone()) {
                            panic!("{name} on the {}: {other} and {leg}", board.name);
                        }
                    }
                }
            }
            if card.lines.is_empty() {
                continue;
            }
            let said = |job: &str| card.lines.split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_')).any(|word| word == job);
            for job in ["PIN_A", "PIN_B", "PIN_C", "PIN_D", "SDA", "SCL", "ANALOG", "ANALOG_B", "SCK", "MOSI", "MISO", "CS"] {
                let on_a_leg = card.legs.iter().any(|leg| leg.split_once(": ").is_some_and(|(_, target)| target.split(", ").next() == Some(job)));
                assert_eq!(said(job), on_a_leg, "{name}: {job}");
            }
            assert!(!card.lines.contains("fn main") && !card.lines.contains(['\u{2014}', '\t']), "{name}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(board: &str, question: &str) -> Option<Answer> {
        answer(question, boards::find(board).unwrap())
    }

    fn to<'a>(answer: &'a Answer, leg: &str) -> &'a str {
        &answer.wires.iter().find(|wire| wire.leg == leg).unwrap_or_else(|| panic!("{leg}: {answer:?}")).to
    }

    #[test]
    fn a_part_is_wired_to_the_board_that_is_chosen() {
        let sonar = on("esp32-c3-supermini", "How do I connect an HC-SR04?").unwrap();
        assert_eq!((to(&sonar, "TRIG"), to(&sonar, "ECHO"), to(&sonar, "VCC"), to(&sonar, "GND")), ("GPIO5", "GPIO10", "5V", "GND"));
        assert_eq!(sonar.wires[2].beside, "PIN_B, through the divider");
        assert!(sonar.put && sonar.more.contains("Ultrasonic::new") && sonar.pins.contains(&"GPIO5") && sonar.show_board, "{sonar:?}");
        let sonar = on("pico", "hc-sr04 wiring").unwrap();
        assert_eq!((to(&sonar, "TRIG"), to(&sonar, "VCC")), ("GP2", "VBUS"));
        // The board that is named and not the one that is chosen, and then its map is not lit.
        let screen = on("esp32-c3-supermini", "connect oled to pico").unwrap();
        assert_eq!((to(&screen, "SDA"), to(&screen, "SCL")), ("GP4", "GP5"));
        assert!(screen.pins.is_empty() && screen.also.contains("Raspberry Pi Pico") && screen.also.contains("Super Mini"), "{}", screen.also);
        // A board she has no map of: the names of the pins and no numbers.
        let screen = on("esp32-c3-supermini", "how to connect an oled to arduino uno").unwrap();
        assert_eq!(to(&screen, "SDA"), "SDA of your board");
    }

    fn named(name: &str) -> Option<String> {
        Some(voice_of(parts().cards.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("{name}"))))
    }

    #[test]
    fn who_asks_how_to_use_a_part_gets_its_wires_and_not_its_library() {
        for (question, part) in [("how do i use a servo", "servo"), ("how to use dht22", "DHT22"), ("how to use an oled display with my esp32", "OLED display")] {
            assert_eq!(wanted(question).map(|found| found.name.as_str()), Some(part), "{question}");
        }
        assert!(wanted("how do i use the servo library").is_none(), "the words of Arduino know that one");
        assert!(wanted("how do i install the dht library").is_none(), "a library is added, and has no wires");
    }

    #[test]
    fn the_words_people_use_find_the_part() {
        for (question, name) in [
            ("how do i wire a servo", "servo"),
            ("sg90 connection", "servo"),
            ("where does the red wire of my servo go", "servo"),
            ("DHT11 pinout", "DHT22"),
            ("arduino stepper motor code a4988", "A4988"),
            ("how to use l298n motor driver with dc motor", "L298N"),
            ("how to connect the HC-SR04 ultrasonic sensor to esp32", "HC-SR04"),
            ("l298n wiring diagram", "L298N"),
            ("How to connect relays", "relay module"),
            ("connect lcd 16x2 i2c", "LCD 1602"),
            ("rc522 pins", "RC522"),
            ("what pins does the hc-sr04 use", "HC-SR04"),
            ("how can I hook up a potentiometer?", "potentiometer"),
            ("how do i connect a tcs3200 color sensor", "TCS3200"),
            ("how do i connect a color sensor", "TCS34725"),
            ("paano ikonekta ang relay sa esp32", "relay module"),
            ("how do i connect an eeprom module to my esp32", "EEPROM module"),
        ] {
            let told = on("esp32-c3-supermini", question).unwrap_or_else(|| panic!("{question}"));
            assert_eq!(told.voice, named(name), "{question}");
        }
        for question in [
            "why is my servo wiring hot",
            "how do i connect two servos",
            "connect a relay to a pump",
            "how do i connect my phone",
            "connect to wifi",
            "How to read and write EEPROM in ESP8266",
            "how do i wire a servo with an external battery",
            "is my relay wired wrong",
            "my oled does not work how do i connect it",
            "what is a relay",
            "servo",
            "which pin is the led on",
            "how do i know which pin is connected to the led",
            "do i need to solder the pins on the oled",
            "what pin should i use for a button",
            "is it safe to plug in the relay now",
        ] {
            assert!(on("esp32-c3-supermini", question).is_none(), "{question}");
        }
    }

    /// Round 27: the card of a part shows each of its wires.
    #[test]
    fn how_many_wires_a_part_has_stands_on_its_card() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        for (question, name) in [("how many wires does a hall effect sensor have", "hall sensor"), ("how many pins does a servo have", "servo")] {
            assert_eq!(legs_of(question, board).and_then(|answer| answer.voice), named(name), "{question}");
        }
        for question in ["how many pins does the esp32 have", "how many servos can i connect", "how many wires does my house have"] {
            assert!(legs_of(question, board).is_none(), "{question}");
        }
    }

    /// Round 22: of 112 questions for the code of a part she answered 30.
    #[test]
    fn who_asks_for_the_code_of_a_part_gets_its_wires_and_its_code() {
        for (question, name) in [
            ("code for servo", "servo"),
            ("servo code", "servo"),
            ("give me the code for an HC-SR04", "HC-SR04"),
            ("example code for dht22 esp32", "DHT22"),
            ("how to program a relay", "relay module"),
            ("rfid rc522 code", "RC522"),
            ("tds sensor code", "TDS sensor"),
            ("sample program to read an ldr", "LDR"),
            ("arduino code for l298n", "L298N"),
            ("what is the code for a soil moisture sensor", "soil moisture sensor"),
            ("write a program to read a clock module via i2c", "DS3231"),
            ("write code to read the rc522 card reader", "RC522"),
        ] {
            let told = on("esp32-c3-supermini", question).unwrap_or_else(|| panic!("{question}"));
            assert_eq!(told.voice, named(name), "{question}");
        }
        for question in [
            "convert my servo code to rust",
            "why does my servo code not work",
            "is my relay code right",
            "code for a robot with a servo and a sonar",
            "code lock with a keypad",
            "how many lines does an lcd have",
            "where do i write the code for the led",
            "set color led code",
            "where is the button to run the code",
            "morse code with a buzzer",
            "code",
        ] {
            assert!(on("esp32-c3-supermini", question).is_none(), "{question}");
        }
        // The word of the Liyab libraries where there is one, and lines for the pins where there is none.
        let servo = on("esp32-c3-supermini", "code for servo").unwrap();
        assert_eq!(servo.title, "Servo: wires and code");
        assert!(servo.put && servo.kit.is_some() && servo.more.contains("Servo::new"), "{servo:?}");
        let relay = on("esp32-c3-supermini", "code for relay").unwrap();
        assert!(relay.put && relay.kit.is_none() && relay.more.contains("board.output(PIN_A)"), "{relay:?}");
        let gps = on("esp32-c3-supermini", "neo-6m code").unwrap();
        assert_eq!(gps.title, "GPS module: wires and code");
        assert!(gps.put && gps.kit.is_some() && gps.more.contains("Gps::new(board.serial(RX, TX, 9600))"), "{gps:?}");
        let radio = on("esp32-c3-supermini", "hc-05 code").unwrap();
        assert!(radio.put && radio.more.contains("board.serial(RX, TX, 9600)"), "{radio:?}");
        // Where there is neither, she says where the code is.
        let reader = on("esp32-c3-supermini", "rc522 code").unwrap();
        assert_eq!(reader.title, "Wiring: RC522");
        assert!(!reader.put && reader.also.contains("An RFID reader") && reader.also.contains("mfrc522"), "{reader:?}");
        assert!(!on("pico", "rc522 code").unwrap().also.contains("Examples list"));
        assert!(on("pico", "power bank connection").unwrap().also.ends_with("without a line of code."));
    }

    #[test]
    fn a_part_alone_is_enough_where_no_note_is_sure() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        for (question, name) in [
            ("tds sensor", "TDS sensor"),
            ("how do i use a DRV8833", "DRV8833"),
            ("control a relay module", "relay module"),
            ("test my mpu6050", "MPU6050"),
            // What it gives may be said beside its name.
            ("get the angle from the gyroscope", "MPU6050"),
            ("get the gyro data over i2c", "MPU6050"),
            ("set the port expander pins to high output", "PCF8574"),
            ("read the rfid tag", "RC522"),
        ] {
            let told = of_the_part(question, board).unwrap_or_else(|| panic!("{question}"));
            assert_eq!(told.voice, named(name), "{question}");
        }
        for question in ["what is a drv8833", "why is my relay hot", "servo or stepper", "when does a pir reset", "which relay for a pump", "relay for 10 amps", "unlock the door with an rfid card", "rotate the relay"] {
            assert!(of_the_part(question, board).is_none(), "{question}");
        }
    }

    /// What a note says it answers is that note's. A card may take such a question only where it goes on to that note.
    #[test]
    fn no_card_takes_what_a_note_answers() {
        let taken: Vec<String> = crate::tutor::declared_texts()
            .into_iter()
            .filter(|(owner, _)| !owner.contains('/'))
            .filter_map(|(owner, question)| {
                let part = wanted(&question)?;
                (!part.see.contains(&owner)).then(|| format!("{question}: {} and not {owner}", part.name))
            })
            .collect();
        assert!(taken.is_empty(), "{} taken:\n{}", taken.len(), taken.join("\n"));
    }

    #[test]
    fn every_part_has_legs_that_a_board_knows_and_goes_on_to_what_there_is() {
        parts().check();
        assert!(parts().cards.len() >= 120);
    }

    #[test]
    fn the_wires_agree_with_the_library_of_the_part() {
        for part in parts().cards.iter().filter(|part| !part.kit.is_empty()) {
            let library = KIT_LIBRARIES.iter().find(|library| library.word == part.kit).unwrap();
            let said = |text: &str, job: &str| text.split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_')).any(|word| word == job);
            for job in ["PIN_A", "PIN_B", "PIN_C", "PIN_D", "SDA", "SCL", "ANALOG", "SCK", "MOSI", "MISO", "CS"] {
                let in_the_lines = said(library.sample, job);
                let on_a_leg = part.legs.iter().any(|leg| leg.split_once(": ").is_some_and(|(_, target)| said(target, job)));
                // The button of an encoder is a wire more than its library reads.
                assert!(in_the_lines == on_a_leg || (part.name == "rotary encoder" && job == "PIN_C"), "{}: {job}", part.name);
            }
        }
    }
}
