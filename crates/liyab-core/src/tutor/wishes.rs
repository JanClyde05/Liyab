//! Round 23: when this happens, do that (docs/research/34-when-this-happens-do-that.md).
//!
//! Somebody who is new tells what the thing shall do: "beep when somebody comes near", "turn on the pump for 10 seconds when
//! the soil is dry", "show the temperature on the oled". Of 155 such wishes of a first week she answered 61, and asked back
//! for most of the others: no note can be written for every pair of a sensor and a thing to be switched. So the pieces stand
//! in `answers/wishes.toml`, each once, and here a wish is taken apart and its program put together, with the wires for the
//! board that is chosen.
//!
//! She does it only where every word of the wish is known. One word more, and it is another wish: then the notes that come
//! near are shown as before. What was not said and has to be something ("is dark" is which number?) stands under the program.

mod both;
mod by_hand;
mod colors;
mod commands;
mod counts;
mod fades;
mod follows;
mod halves;
mod heard;
mod hours;
mod in_order;
mod matrix;
mod more_ways;
mod motors;
mod no_wish;
pub(super) mod noted;
pub(crate) mod pieces;
mod pinned;
pub(super) mod read_again;
mod reworded;
mod screens;
mod several;
mod shown_too;
mod sleeps;
mod slips;
mod steppers;
pub(crate) mod strips;
mod trials;
mod turns;
mod two_keys;
mod typed;
mod waits;

pub(super) use halves::half_known;

use super::wires::{is_in, title_of, wire, Carries};
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Pieces {
    cause: Vec<Cause>,
    reading: Vec<Reading>,
    place: Vec<Place>,
    input: Vec<follows::Input>,
    output: Vec<follows::Output>,
    color: Vec<follows::Color>,
}

/// How long it is so. Each wants another loop, and people who write such rules read them in different ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    /// It happens and is over: a press.
    Moment,
    /// It is so for a while: the door is open.
    State,
    /// A number passes a limit: it is dark.
    Level,
}

/// What can set something off.
#[derive(Deserialize)]
struct Cause {
    name: String,
    said: String,
    kind: Kind,
    ways: String,
    #[serde(default)]
    beside: String,
    #[serde(default)]
    part: String,
    #[serde(default)]
    short: String,
    /// The legs that are used, where the part has more of them.
    #[serde(default)]
    legs: Vec<String>,
    #[serde(default)]
    bus: bool,
    #[serde(default)]
    setup: String,
    #[serde(default)]
    read: String,
    test: String,
    /// The same with two limits, "between 20 and 30", where there is a number to compare.
    #[serde(default)]
    within: String,
    #[serde(default)]
    said_within: String,
    #[serde(default)]
    over: String,
    #[serde(default)]
    limit: i32,
    #[serde(default)]
    gap: i32,
    #[serde(default)]
    units: String,
    look: u32,
    #[serde(default)]
    after: String,
    #[serde(default)]
    told: String,
    /// A word or two for a display that says that it is so.
    #[serde(default)]
    sign: String,
    /// What a display beside it shows: the number that it looks at, and how it is written.
    #[serde(default)]
    shown: String,
    #[serde(default)]
    value: String,
    /// The same test with its number in a name, where the usual one keeps it to itself.
    #[serde(default)]
    read_shown: String,
    #[serde(default)]
    test_shown: String,
    lesson: String,
}

/// What can be read and shown.
#[derive(Deserialize)]
struct Reading {
    name: String,
    ways: String,
    #[serde(default)]
    beside: String,
    sensors: String,
    /// Only where the wish has one of these names: nobody has an AHT20 by chance.
    #[serde(default)]
    by_name: bool,
    #[serde(default)]
    part: String,
    #[serde(default)]
    short: String,
    /// The legs that are used, where the part has more of them.
    #[serde(default)]
    legs: Vec<String>,
    #[serde(default)]
    bus: bool,
    #[serde(default)]
    setup: String,
    #[serde(default)]
    read: String,
    text: String,
    /// The same for the plotter: a name, an equals sign and the number.
    #[serde(default)]
    plot: String,
    /// Nothing, where the text is all there is.
    #[serde(default)]
    value: String,
    #[serde(default)]
    digits: String,
    #[serde(default)]
    on_digits: String,
    /// The lines for an LCD, where one of its lines is too short for all of it.
    #[serde(default)]
    on_lcd: String,
    look: u32,
    #[serde(default)]
    told: String,
    lesson: String,
}

/// Where it is shown.
#[derive(Deserialize)]
struct Place {
    name: String,
    ways: String,
    #[serde(default)]
    beside: String,
    #[serde(default)]
    part: String,
    #[serde(default)]
    short: String,
    #[serde(default)]
    bus: bool,
    #[serde(default)]
    setup: String,
    write: String,
    /// The same in large letters, where there are any.
    #[serde(default)]
    write_big: String,
    #[serde(default)]
    told: String,
}

fn pieces() -> &'static Pieces {
    static READ: OnceLock<Pieces> = OnceLock::new();
    READ.get_or_init(|| toml::from_str(include_str!("../../answers/wishes.toml")).unwrap_or_else(|problem| panic!("answers/wishes.toml: {problem}")))
}

const ABOVE: &str = "above over more greater higher high exceeds exceed exceeding reaches reach bigger larger rises";
const BELOW: &str = "below under less lower low falls drops beneath smaller within";
const SECONDS: &str = "s sec secs second seconds";
const MINUTES: &str = "min mins minute minutes";
const HOURS: &str = "h hr hrs hour hours";
const MILLISECONDS: &str = "ms msec milsec millisecond milliseconds millis milli";
/// Units that are written against their number: "20cm" is two words, and "dht22" is one.
const GLUED: &str = "s sec secs min mins h hr hrs ms msec cm c degrees x v mv am pm hz";

/// Words of a request that ask for nothing by themselves.
const ASK: &str = "how do can could would should shall i we you it its is be to want wants wanna need needs like make makes making let lets have get gets the a an \
    my our your this that them me us please pls help show give tell code codes coding program programs programming sketch sketches write create build example \
    simple small little basic for in with using use used and also then just only automatically automatic immediately by itself possible way so new that add check checking \
    esp32 esp c3 s3 s2 c6 pico rp2040 stm32 arduino uno nano mega esp8266 nodemcu microbit digispark board rust liyab embedded project my own out up there works working \
    now today always kindly hi hey sir maam thanks thank gonna gotta trying try set setup exactly sharp precisely successfully im ill am";
/// Words that may stand in what sets it off.
const SMALL: &str = "it its is are be been gets get got becomes become turns there the a an my our your this that these some any at in of to too very really by i we \
    you he she they someone somebody detects detected detect detecting detection senses sense sensed sensing sees see seen hears hear heard sensor sensors \
    module goes go going has have than then only just actually again from when now start starts signal triggered triggers trigger activated found finds \
    present happens reads shows says feels feel was were with using by exactly currently active fires fired suddenly unexpectedly slightly \
    am im pin module trips tripped goes";
/// With one of these it is no plain wish: something is wrong, something is left out, or a thing is asked about.
const REFUSED: &str = "not dont doesnt wont cant cannot didnt isnt arent wasnt couldnt wouldnt shouldnt hasnt havent aint never no why what whats which where who whose does did until till unless except but without or \
    instead wrong error errors problem problems broken stuck still keeps keep fails either neither while-not remove delete stopped";

fn has(list: &str, words: &[String]) -> bool {
    words.iter().any(|word| is_in(word, list))
}

/// Where a text stands that is to be shown, and the text itself: between two quotes, or behind "saying".
fn quoted_in(question: &str) -> Option<(std::ops::Range<usize>, &str)> {
    between_quotes(question).or_else(|| behind_saying(question))
}

/// "A sign that says open when it is light", "large letters saying room temp": the text goes on until the wish does.
fn behind_saying(question: &str) -> Option<(std::ops::Range<usize>, &str)> {
    const SAYS: [&str; 4] = [" that says ", " which says ", " saying ", " that reads "];
    const GOES_ON: [&str; 17] = [
        " on the ", " on my ", " on an ", " on a ", " to the ", " when ", " if ", " while ", " every ", " whenever ", " in large ", " in big ", " at ", " with ", " for ", " then ", " in the ",
    ];
    let said = question.to_ascii_lowercase();
    let is_shown = ["oled", "lcd", "screen", "display", "sign", "letters"].iter().any(|word| said.contains(word));
    let start = SAYS.iter().find_map(|says| said.find(says).map(|at| at + says.len())).filter(|_| is_shown)?;
    let end = GOES_ON.iter().filter_map(|word| said[start..].find(word)).min().map_or(question.trim_end().len(), |at| start + at);
    let text = question.get(start..end)?.trim_end_matches(['.', '?', '!', ' ']);
    let is_plain = (1..=40).contains(&text.len()) && text.chars().all(|sign| sign.is_ascii_alphanumeric() || " .,:!?-+".contains(sign));
    is_plain.then_some((start..start + text.len(), text))
}

/// Where a text stands between two quotes: a few plain signs, as one writes them on a display.
fn between_quotes(question: &str) -> Option<(std::ops::Range<usize>, &str)> {
    let pairs = [('"', '"'), ('\u{201c}', '\u{201d}'), ('\u{2018}', '\u{2019}'), ('\'', '\'')];
    pairs.into_iter().find_map(|(open, close)| {
        // The stroke in "don't" opens nothing.
        let from = question.match_indices(open).map(|(at, _)| at).find(|at| *at == 0 || question[..*at].ends_with(' '))?;
        let start = from + open.len_utf8();
        let end = start + question[start..].find(close)?;
        let behind = question[end + close.len_utf8()..].chars().next();
        let text = &question[start..end];
        let is_plain = (1..=40).contains(&text.chars().count()) && text.chars().all(|sign| (sign.is_ascii_graphic() || sign == ' ') && !matches!(sign, '"' | '\\' | '{' | '}'));
        (is_plain && behind.is_none_or(|sign| !sign.is_alphanumeric())).then_some((from..end + close.len_utf8(), text))
    })
}

/// The text that is to be written: what stands between quotes or behind "saying", "hello world", or "the number 42".
fn text_in(question: &str) -> Option<String> {
    if let Some((_, text)) = quoted_in(question) {
        return Some(text.trim().to_string()).filter(|text| !text.is_empty());
    }
    let said = question.to_lowercase();
    if ["hello world", "hello, world"].iter().any(|hello| said.contains(hello)) {
        return Some("Hello, world!".to_string());
    }
    let words: Vec<String> = said.split(|letter: char| !(letter.is_alphanumeric() || letter == '.')).filter(|word| !word.is_empty()).map(str::to_string).collect();
    // "Print hello when the button is pressed": without quotes it is the text all the same. On a display it begins with a large letter, and
    // `screens.rs` sees to that.
    const WRITES: &str = "print prints write writes say says send sends text word message";
    const A_DISPLAY: &str = "oled lcd display screen ssd1306 tm1637 segment matrix";
    let is_shown = words.iter().any(|word| is_in(word, A_DISPLAY));
    if let Some(pair) = words.windows(2).find(|pair| !is_shown && is_in(&pair[0], WRITES) && matches!(pair[1].as_str(), "hello" | "hi")) {
        return Some(pair[1].clone());
    }
    let words = with_numbers(&words);
    let at = words.iter().position(|word| word == "number")?;
    words.get(at + 1).and_then(|word| number(word)).map(|value| value.to_string())
}

/// The words of a wish, with every number apart from its unit. What is quoted is one text, whatever words are in it.
fn words_in(question: &str) -> Vec<String> {
    let question = match quoted_in(question) {
        Some((place, _)) => format!("{} hello {}", &question[..place.start], &question[place.end..]),
        None => question.to_string(),
    };
    let spaced = question
        .to_lowercase()
        .replace(['\'', '\u{2019}'], "")
        .replace('%', " percent ")
        .replace(['\u{b0}', '\u{ba}'], " degrees ")
        .replace(['&', '+'], " and ");
    let cut = |word: &str| -> Vec<String> {
        let end = word.find(|letter: char| !(letter.is_ascii_digit() || letter == '.')).unwrap_or(word.len());
        let (number, unit) = word.split_at(end);
        if !number.is_empty() && is_in(unit, GLUED) {
            vec![number.to_string(), unit.to_string()]
        } else {
            vec![word.to_string()]
        }
    };
    let words: Vec<String> = spaced
        .split(|letter: char| !(letter.is_alphanumeric() || letter == '.'))
        .map(|word| word.trim_matches('.'))
        .filter(|word| !word.is_empty())
        .flat_map(cut)
        .collect();
    // What stands for "when" in several words is one word from here on.
    let mut said = format!(" {} ", with_numbers(&words).join(" "));
    for (long, short) in [
        (" tell the board to ", " "),
        (" tell the program to ", " "),
        (" tell it to ", " "),
        (" real time ", " live "),
        (" light sensor ", " ldr "),
        (" light sensors ", " ldr "),
        (" a current sensor ", " a ina219 "),
        (" my current sensor ", " my ina219 "),
        (" am2302 ", " dht22 "),
        (" dht20 ", " aht20 "),
        // The name of a chip, and no number. And a service for data, and no fire.
        (" 595 ", " 74hc595 "),
        (" fire base ", " firebase "),
        (" gy 521 ", " mpu6050 "),
        (" gy521 ", " mpu6050 "),
        // A remote has buttons, and one of them is no button on a pin.
        (" button on the remote ", " key of the remote "),
        (" button on my remote ", " key of the remote "),
        (" button on a remote ", " key of the remote "),
        (" button of my remote ", " key of the remote "),
        (" buttons on the remote ", " keys of the remote "),
        (" key on the remote ", " key of the remote "),
        (" key on my remote ", " key of the remote "),
        (" light blue ", " lightblue "),
        (" when to water ", " when dry "),
        (" right now ", " "),
        (" right away ", " "),
        // An alarm that goes off is one that rings, a sensor that goes off has found something, and a light that goes off is dark.
        (" sensor goes off ", " sensor triggers "),
        (" sensor go off ", " sensor triggers "),
        (" detector goes off ", " detector triggers "),
        (" once a second ", " every second "),
        (" every sec ", " every second "),
        (" each sec ", " every second "),
        (" for second ", " for 1 second "),
        (" fish tank ", " tank "),
        (" trash can ", " bin "),
        (" garbage can ", " bin "),
        (" trashcan ", " bin "),
        (" dustbin ", " bin "),
        (" heat lamp ", " lamp "),
        (" once per second ", " every second "),
        (" once a minute ", " every minute "),
        (" once per minute ", " every minute "),
        (" once an hour ", " every hour "),
        (" once per hour ", " every hour "),
        (" send a signal to the ", " trigger the "),
        (" very ", " "),
        (" really ", " "),
        // "Each press of the button changes the color": the button does it.
        (" each press of the button ", " button "),
        (" every press of the button ", " button "),
        (" each button press ", " button "),
        (" every button press ", " button "),
        (" one quick press ", " a press "),
        (" one press ", " a press "),
        (" one click ", " a click "),
        (" one button press ", " a button press "),
        (" one by one ", " one after another "),
        (" make sure that ", " "),
        (" make sure ", " "),
        (" set up ", " setup "),
        (" at night time ", " when night "),
        (" at the end ", " "),
        (" serial monitor screen ", " serial "),
        (" serial screen ", " serial "),
        // On the bus there are many, and a BME280 is what most people have.
        (" i2c sensor ", " bme280 "),
        (" i2c temperature sensor ", " bme280 "),
        // "Turn off the motor after it moves three seconds."
        (" after it moves ", " after "),
        (" after it runs ", " after "),
        (" after running for ", " after "),
        (" front door button ", " button "),
        (" door button ", " button "),
        (" shop button ", " button "),
        (" doorbell button ", " button "),
        (" bell button ", " button "),
        (" alarm go off ", " alarm sounds "),
        (" alarm goes off ", " alarm sounds "),
        (" alarm to go off ", " alarm sounds "),
        (" siren go off ", " siren sounds "),
        (" siren goes off ", " siren sounds "),
        (" set off ", " start "),
        (" goes off ", " off "),
        (" or else ", " else "),
        (" otherwise ", " else "),
        (" on startup ", " startup "),
        (" at startup ", " startup "),
        (" on start up ", " startup "),
        (" at start up ", " startup "),
        (" on boot ", " startup "),
        (" at boot ", " startup "),
        (" on power up ", " startup "),
        (" at the start ", " startup "),
        (" at the beginning ", " startup "),
        (" when the board starts ", " startup "),
        (" when the program starts ", " startup "),
        (" when it starts up ", " startup "),
        (" when it boots ", " startup "),
        (" when the board boots ", " startup "),
        (" when i plug it in ", " startup "),
        (" when powered ", " startup "),
        (" when it is powered ", " startup "),
        (" when it gets power ", " startup "),
        (" when power turns on ", " startup "),
        (" when the power turns on ", " startup "),
        (" when the power comes back ", " startup "),
        (" when it powers up ", " startup "),
        (" when the board turns on ", " startup "),
        (" every single ", " every "),
        (" every day ", " every 24 hours "),
        (" once a day ", " every 24 hours "),
        // "Three times a day" is every eight hours, and not three times in a row.
        (" twice a day ", " every 12 hours "),
        (" twice daily ", " every 12 hours "),
        (" 2 times a day ", " every 12 hours "),
        (" 2 times daily ", " every 12 hours "),
        (" 3 times a day ", " every 8 hours "),
        (" 3 times daily ", " every 8 hours "),
        (" 4 times a day ", " every 6 hours "),
        (" 4 times daily ", " every 6 hours "),
        (" two times a day ", " every 12 hours "),
        (" two times daily ", " every 12 hours "),
        (" three times a day ", " every 8 hours "),
        (" three times daily ", " every 8 hours "),
        (" four times a day ", " every 6 hours "),
        (" four times daily ", " every 6 hours "),
        (" daily ", " every 24 hours "),
        (" hourly ", " every hour "),
        (" wait for ", " wait "),
        (" as soon as ", " when "),
        (" every time ", " when "),
        (" each time ", " when "),
        (" whenever ", " when "),
        (" in case ", " when "),
        (" if ", " when "),
        (" as long as ", " while "),
        (" laptop screen ", " laptop "),
        (" computer screen ", " computer "),
        (" pc screen ", " pc "),
        (" all night ", " when night "),
        (" at night ", " when night "),
        (" in the dark ", " when dark "),
        (" at sunset ", " when sunset "),
        (" at dusk ", " when dusk "),
        (" at dawn ", " when dawn "),
        (" at sunrise ", " when sunrise "),
        (" during the day ", " when day "),
        (" once i ", " when i "),
        (" once it ", " when it "),
        (" once the ", " when the "),
        (" turned on ", " on "),
        (" turned off ", " off "),
        (" is it possible ", " can i "),
    ] {
        said = said.replace(long, short);
    }
    // "When the door bell rings": somebody has pressed its button.
    for bell in ["doorbell", "door bell", "shop bell", "bell"] {
        for rings in ["rings", "is rung", "is ringing", "is pressed"] {
            said = said.replace(&format!(" when the {bell} {rings} "), " when the button is pressed ");
        }
    }
    let mut words: Vec<String> = said.split_ascii_whitespace().map(str::to_string).collect();
    // "Keep the light on while i hold the button" is an order. "It keeps turning" is a complaint, and stays one.
    if let Some(first) = words.iter().position(|word| !is_in(word, ASK)).filter(|at| words[*at] == "keep") {
        let is_a_relay = has("relay", &words) && has("closed", &words);
        if (has("on off running lit spinning", &words) || is_a_relay) && !has("track count log value number", &words) {
            words[first] = "turn".into();
        }
    }
    let mut words = pinned::with_marks(&words);
    without_the_wires(&mut words);
    without_the_board(&mut words);
    words
}

/// "On my esp32-c3", "using rust", "with a pico": where it shall run changes nothing about the wish. Which board is meant is
/// read from the question itself.
fn without_the_board(words: &mut Vec<String>) {
    const SURE: &str = "esp32 esp pico rp2040 supermini devkit stm32 bluepill blackpill arduino board microcontroller rust liyab esp8266 nodemcu wemos \
        microbit digispark attiny85 attiny pic pic32 pic32mx pic16f877a pic16f84a pic18f4550 uno nano";
    const WITH_IT: &str = "c3 s3 s2 c6 zero super mini v1 blue black pill mega embedded ide kit raspberry pi r3 micro bit";
    let mut at = 0;
    while at < words.len() {
        let from = at + 1 + usize::from(words.get(at + 1).is_some_and(|word| is_in(word, "my the a an our this")));
        let length = words.iter().skip(from).take_while(|word| is_in(word, SURE) || is_in(word, WITH_IT)).count();
        let is_named = is_in(&words[at], "on with using for in of") && words.iter().skip(from).take(length).any(|word| is_in(word, SURE));
        // "Turn on the board light" names a light.
        let is_beside = words.get(from + length).is_some_and(|word| is_in(word, LIGHT) || is_in(word, "button buttons key pin"));
        if is_named && !is_beside {
            words.drain(at..from + length);
        } else {
            at += 1;
        }
    }
}

/// Words with a second meaning, where that one is meant. "Flash" is also a memory, and what one does with a program; a
/// "ring" is also a circle of lights; and "by 2 degrees" is a change and no limit.
fn means_another_thing(words: &[String]) -> bool {
    const LOADED: &str = "board chip code sketch sketches program programs firmware memory esp32 esp pico rp2040 stm32 arduino controller microcontroller";
    let is_of_a_memory = |at: usize| {
        let is_written = at >= 2 && words[at - 1] == "to" && is_in(&words[at - 2], "write writes log logs");
        let behind = words[at + 1..].iter().find(|word| !is_in(word, "the a an my your this that new it"));
        let is_loaded = behind.is_some_and(|word| is_in(word, LOADED)) && !has(LIGHT, words);
        is_written || is_loaded || has("save saves saved store stores stored storing erase upload uploads", words)
    };
    let is_a_circle = |at: usize| at > 0 && is_in(&words[at - 1], "the a an led light rgb pixel pixels neopixel");
    words.iter().enumerate().any(|(at, word)| match word.as_str() {
        "flash" => is_of_a_memory(at),
        "ring" => is_a_circle(at),
        "by" => words.get(at + 1).is_some_and(|next| number(next).is_some()),
        _ => false,
    })
}

/// "And give me the wiring diagram", "and tell me how to wire it": the wires come with every program, so nothing more is
/// asked for.
fn without_the_wires(words: &mut Vec<String>) {
    const WIRES: &str = "wire wiring wires wired pinout pins connections connection connect plug diagram schematic circuit";
    const AROUND: &str = "map show give tell me us the a how to it where do does i in up hook hookup with full please which everything this details detail \
        instructions instruction on use uses used for what goes needed together pin";
    let is_the_rest = |at: &usize| {
        let rest = &words[at + 1..];
        rest.iter().all(|word| is_in(word, WIRES) || is_in(word, AROUND)) && has(WIRES, rest)
    };
    let cut = (2..words.len()).filter(|at| is_in(&words[*at], "and with plus including")).find(is_the_rest);
    if let Some(at) = cut {
        words.truncate(at);
    }
}

/// "Forty five" is 45 and "a hundred" is 100. From one to ten a word may be more than a number, so those stay.
fn with_numbers(words: &[String]) -> Vec<String> {
    const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    const TEENS: [&str; 9] = ["eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    let ones = |word: Option<&String>| word.and_then(|word| number(word)).filter(|value| (1.0..10.0).contains(value) && value.fract() == 0.0).map(|value| value as usize);
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    // "Two hundred fifty five": what stands behind the hundreds belongs to them.
    let mut hundreds: Option<usize> = None;
    while at < words.len() {
        let word = words[at].as_str();
        let next = words.get(at + 1);
        let is_spelled = |word: &str| TENS.contains(&word) || TEENS.contains(&word) || (number(word).is_some() && word.starts_with(|letter: char| letter.is_alphabetic()));
        let goes_on = hundreds.take().filter(|_| is_spelled(word));
        if let Some(tens) = TENS.iter().position(|tens| *tens == word) {
            let one = ones(next).filter(|_| next.is_some_and(|next| next.starts_with(|letter: char| letter.is_alphabetic())));
            out.push(((tens + 2) * 10 + one.unwrap_or(0)).to_string());
            at += usize::from(one.is_some());
        } else if let Some(teen) = TEENS.iter().position(|teen| *teen == word) {
            out.push((teen + 11).to_string());
        } else if word == "hundred" {
            let many = ones(out.last());
            if many.is_some() || out.last().is_some_and(|last| last == "a") {
                out.pop();
            }
            out.push((many.unwrap_or(1) * 100).to_string());
            hundreds = Some(many.unwrap_or(1) * 100);
        } else {
            out.push(word.to_string());
        }
        if let (Some(hundreds), Some(rest)) = (goes_on, out.last().and_then(|last| number(last))) {
            out.truncate(out.len() - 2);
            out.push((hundreds + rest as usize).to_string());
        }
        at += 1;
    }
    out
}

fn number(word: &str) -> Option<f64> {
    Some(match word {
        "zero" => 0.0,
        "one" => 1.0,
        "two" => 2.0,
        "three" => 3.0,
        "four" => 4.0,
        "five" => 5.0,
        "six" => 6.0,
        "seven" => 7.0,
        "eight" => 8.0,
        "nine" => 9.0,
        "ten" => 10.0,
        _ if word.starts_with(|letter: char| letter.is_ascii_digit()) => word.parse().ok()?,
        _ => return None,
    })
}

/// How long a unit of time is, in milliseconds. "S", "h" and "min" are units only behind a number.
fn unit_of_time(word: &str, behind_a_number: bool) -> Option<f64> {
    let is_a_letter = matches!(word, "s" | "h" | "min" | "hr" | "ms");
    if is_a_letter && !behind_a_number {
        return None;
    }
    [(MILLISECONDS, 1.0), (SECONDS, 1000.0), (MINUTES, 60_000.0), (HOURS, 3_600_000.0)].into_iter().find(|(list, _)| is_in(word, list)).map(|(_, length)| length)
}

/// The times and the counts of a wish, in milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Times {
    every: Option<u32>,
    lasts: Option<u32>,
    after: Option<u32>,
    count: Option<u32>,
    /// Round 30: "for more than 10 seconds", "for at least a minute": so long it has to be so before anything is done.
    at_least: bool,
    /// "Beep 3 times and wait 10 seconds": the length was said with a wait, at the end.
    is_a_rest: bool,
}

/// Takes the times out of the words. Nothing, where one of them is said twice, or is longer than a wait can be.
fn take_times(words: &mut Vec<String>) -> Option<Times> {
    let mut times = Times::default();
    let put = |place: &mut Option<u32>, value: f64| -> Option<()> {
        ((1.0..=86_400_000.0).contains(&value) && place.is_none()).then(|| *place = Some(value.round() as u32))
    };
    let mut at = 0;
    while at < words.len() {
        let before = at.checked_sub(1).map_or("", |at| words[at].as_str());
        let is_a_number = number(before).is_some();
        if let Some(length) = unit_of_time(&words[at], is_a_number) {
            let (mut start, value) = match (before, at.checked_sub(2).map(|at| words[at].as_str())) {
                ("a" | "an", Some("half")) => (at - 2, 0.5),
                ("half", _) => (at - 1, 0.5),
                ("a" | "an", _) => (at - 1, 1.0),
                (before, _) if is_a_number => (at - 1, number(before)?),
                ("every" | "each" | "per", _) => (at, 1.0),
                // "The seconds" are no length of time.
                _ => {
                    at += 1;
                    continue;
                }
            };
            // "A second led" counts lights, and no time.
            const GOES_ON: &str = "when while then and with on if to for by at every after delay pause using in from turn switch blink beep countdown timer automatically automatic continuously repeatedly forever";
            if words[at] == "second" && before != "one" && words.get(at + 1).is_some_and(|next| !is_in(next, GOES_ON)) {
                return None;
            }
            // Round 30: "if the door is open for more than a minute", "longer than 5 seconds".
            const AT_LEAST: [&[&str]; 8] = [&["for", "more", "than"], &["for", "longer", "than"], &["for", "at", "least"], &["for", "over"], &["more", "than"], &["longer", "than"], &["at", "least"], &["for", "about"]];
            let stands_before = |way: &&&[&str]| start >= way.len() && words[start - way.len()..start].iter().zip(way.iter()).all(|(word, way)| word == way);
            let long = AT_LEAST.iter().find(stands_before).map_or(0, |way| way.len());
            start -= long;
            times.at_least |= long > 0 && words[start + long - 1] != "about";
            let leads = if long > 0 { "for" } else { start.checked_sub(1).map_or("", |at| words[at].as_str()) };
            let place = match leads {
                "every" | "each" | "per" => &mut times.every,
                "after" | "in" => &mut times.after,
                // Round 30: "5 seconds after the button is pressed" is a wait as well, and "for 5 seconds after" lasts.
                leads if leads != "for" && words.get(at + 1).is_some_and(|next| next == "after") => &mut times.after,
                // "Wait 5 seconds, then beep": it begins with the wait.
                // Round 30: and "press the pad, wait 5 seconds, turn on the light" has it in the middle, before what is done.
                "wait" | "waits" if words[..start - 1].iter().all(|word| is_in(word, ASK)) || words.len() > at + 2 => &mut times.after,
                "wait" | "waits" => {
                    times.is_a_rest = true;
                    &mut times.lasts
                }
                _ => &mut times.lasts,
            };
            put(place, value * length)?;
            if long == 0 && matches!(leads, "every" | "each" | "per" | "after" | "in" | "for" | "wait" | "waits" | "about") {
                start -= 1;
            }
            words.drain(start..=at);
            if words.get(start).is_some_and(|word| matches!(word.as_str(), "pass" | "passes" | "passed" | "only" | "later" | "total")) {
                words.remove(start);
            }
            at = start;
            continue;
        }
        // "Once every 5 seconds", "once a day": the once counts nothing.
        if words[at] == "once" && words.get(at + 1).is_some_and(|next| is_in(next, "every each per a")) {
            words.remove(at);
            continue;
        }
        // "Three beeps when the water is low": the number counts, and the beep stays.
        if is_a_number && is_in(&words[at], "beeps blinks flashes chirps rings buzzes") {
            put(&mut times.count, number(before)?)?;
            words.remove(at - 1);
            continue;
        }
        let counted = match words[at].as_str() {
            "twice" => Some((at, 2.0)),
            "thrice" => Some((at, 3.0)),
            "once" => Some((at, 1.0)),
            "times" | "time" | "x" if is_a_number => Some((at - 1, number(before)?)),
            _ => None,
        };
        if let Some((start, value)) = counted {
            if value.fract() != 0.0 || value > 1000.0 {
                return None;
            }
            put(&mut times.count, value)?;
            words.drain(start..=at);
            at = start;
            continue;
        }
        at += 1;
    }
    // "For 5 seconds, then off" and "and then stops": the end was said with the time.
    const ENDS: &str = "then and it the turn turns switch switches off stop stops again go goes out dark close closes shut shuts back return returns";
    // "Turn the pump on for 5 seconds, then turn the pump off": the same thing named again.
    const NAMED: &str = "led light lamp relay pump fan motor buzzer servo valve";
    if times.lasts.is_some() || times.after.is_some() {
        if let Some(from) = words.iter().rposition(|word| matches!(word.as_str(), "then" | "and")) {
            let rest = &words[from..];
            let is_the_end = |word: &String| is_in(word, ENDS) || (is_in(word, NAMED) && words[..from].contains(word));
            // Round 30: "open the servo and close it after 3 seconds" is open for so long. It had waited so long, and opened then.
            let before = &words[..from];
            let ends_so = has("off stop stops out dark", rest) || (has("close closes shut shuts", rest) && has("open opens", before)) || (has("back return returns", rest) && has("servo", before));
            if rest.iter().all(is_the_end) && ends_so {
                words.truncate(from);
                if words.last().is_some_and(|word| word == "and") {
                    words.pop();
                }
                if times.lasts.is_none() {
                    times.lasts = times.after.take();
                }
            }
        }
        // And with more behind it: "open the servo and close it after 3 seconds and print a message".
        let ends_in_between = |from: usize| {
            let to = (from + 1..words.len()).find(|&at| words[at] == "and")?;
            let (before, rest) = (&words[..from], &words[from..to]);
            let ends_so = has("off", rest) || (has("close closes shut shuts", rest) && has("open opens", before)) || (has("back return returns", rest) && has("servo", before));
            (words[from] == "and" && ends_so && rest.iter().all(|word| is_in(word, ENDS))).then_some((from, to))
        };
        if let Some((from, to)) = Some(()).filter(|()| times.lasts.is_none() && times.after.is_some()).and_then(|()| (1..words.len()).find_map(ends_in_between)) {
            words.drain(from..to);
            times.lasts = times.after.take();
        }
        // Where it is still not taken apart ("and close it slowly after 3 seconds"), a wait in front of it would be the wrong way round.
        let shuts_later = words.windows(2).any(|pair| is_in(&pair[0], "and then") && is_in(&pair[1], "close closes shut shuts"));
        if shuts_later && times.after.is_some() && has("open opens", words) {
            return None;
        }
    }
    Some(times)
}

/// One way to say a thing: groups of words that must all be there.
pub(super) fn is_said(ways: &str, words: &[String]) -> bool {
    ways.split('|').any(|way| {
        way.split(" + ").all(|group| match group.trim() {
            ">" => has(ABOVE, words),
            "<" => has(BELOW, words),
            group => has(group, words),
        })
    })
}

/// Whether a word belongs to one of the ways, or may stand beside them.
fn belongs(word: &str, ways: &str, beside: &str) -> bool {
    let knows = |list: &str| {
        list.split(|sign: char| sign.is_whitespace() || sign == '|' || sign == '+').any(|known| match known {
            "" => false,
            ">" => is_in(word, ABOVE),
            "<" => is_in(word, BELOW),
            known => known == word,
        })
    };
    knows(ways) || knows(beside)
}

/// A cause with the number of the wish.
#[derive(Clone)]
struct Caused {
    cause: &'static Cause,
    limit: Option<i32>,
    /// Where it ends, when the wish says that as well: "off when it is below 30".
    back: Option<i32>,
    /// The upper one of two limits: "between 20 and 30".
    upper: Option<i32>,
    /// What is opened: "the fridge is open".
    thing: String,
    /// For how long it has to be so before anything is done: "open for 10 seconds", in milliseconds.
    held_for: Option<u32>,
    /// The pin that the wish names for its sensor.
    pin: Option<u8>,
    /// "When the door opens" is over at once, and "when the door is open" lasts.
    is_a_moment: bool,
}

/// How a cause is read: with a pin of its own, a button is another one than that of the board.
struct Seen {
    setup: String,
    test: String,
    part: String,
    short: String,
}

impl Caused {
    fn seen(&self) -> Seen {
        let Cause { setup, test, part, short, .. } = self.cause;
        if self.pin.is_some() && test.contains("board.button") {
            let test = test.replace("board.button", "button");
            return Seen { setup: "let mut button = Button::at({1});".into(), test, part: "button".into(), short: "button".into() };
        }
        Seen { setup: setup.clone(), test: test.clone(), part: part.clone(), short: short.clone() }
    }
}

/// What sets it off, where every word of it is known.
fn cause_in(words: &[String]) -> Option<Caused> {
    let (words, pin) = pinned::apart(words)?;
    let caused = Caused { pin, ..cause_of(&words)? };
    (pin.is_none() || pinned::has_room_for_one(&caused.seen().setup)).then_some(caused)
}

fn cause_of(words: &[String]) -> Option<Caused> {
    // "When the moisture is zero": no sensor falls below that, and what is meant is that there is hardly any.
    let mut words = words.to_vec();
    if let Some(at) = words.windows(2).position(|pair| is_in(&pair[0], "is are reads reach reaches hits") && matches!(pair[1].as_str(), "zero" | "0")) {
        words[at + 1] = "low".into();
    }
    // Round 30: "when the potentiometer is above half".
    let half = words.iter().position(|word| word == "half").filter(|at| *at > 0 && is_in(&words[at - 1], "above over past than below under") && !words.get(at + 1).is_some_and(|next| is_in(next, "a an")));
    if let Some(at) = half {
        words.splice(at..=at, ["50".to_string(), "percent".to_string()]);
    }
    let words = words.as_slice();
    let numbers: Vec<usize> = (0..words.len()).filter(|at| number(&words[*at]).is_some()).collect();
    // "Between 20 and 30" is one number to look at, with two limits. For the ways of a cause it counts as "above".
    let between = words.iter().position(|word| word == "between").filter(|at| numbers.len() == 2 && numbers[0] == at + 1 && numbers[1] <= at + 4);
    if words.is_empty() || (between.is_none() && (numbers.len() > 1 || has("between", words))) {
        return None;
    }
    let plain: Vec<String> = words.iter().map(|word| if between.is_some() && word == "between" { "above".to_string() } else { word.clone() }).collect();
    let words = plain.as_slice();
    pieces().cause.iter().find_map(|cause| {
        if !is_said(&cause.ways, words) || (between.is_some() && cause.within.is_empty()) {
            return None;
        }
        // A switch that closes is a door only where it is one with a magnet.
        if cause.name == "shut" && has("switch", words) && !has("reed magnetic door window lid gate", words) {
            return None;
        }
        // "While it is moving": the thing itself moves, and no motion sensor sees that.
        if cause.name == "motion" && has("it its moving moved", words) && !has("motion movement pir someone somebody person people human anyone something see sees seen sense senses sensed detect detects detected i we walk walks", words) {
            return None;
        }
        let mut limits = Vec::new();
        let mut units_at = Vec::new();
        for at in &numbers {
            // "Pin 14" is a place, and no limit.
            let is_a_place = at.checked_sub(1).is_some_and(|before| is_in(&words[before], "pin pins gpio number sensor channel"));
            if cause.units.is_empty() || is_a_place {
                return None;
            }
            // Round 30: "above 50 percent" of a knob, and the lines count from 0 to 1000. They had said 50, which is a twentieth of it.
            let is_a_share = words.get(at + 1).is_some_and(|word| word == "percent") && !is_in("percent", &cause.units) && cause.read.contains(".kilo()");
            limits.push((number(&words[*at])? * if is_a_share { 10.0 } else { 1.0 }).round() as i32);
            if is_a_share || words.get(at + 1).is_some_and(|word| is_in(word, &cause.units)) {
                units_at.push(at + 1);
            }
        }
        limits.sort_unstable();
        let (limit, upper) = (limits.first().copied(), limits.get(1).copied());
        let is_known = |(at, word): (usize, &String)| {
            numbers.contains(&at)
                || units_at.contains(&at)
                || (between.is_some_and(|between| at > between && at < numbers[1]) && is_in(word, "and to"))
                || is_in(word, SMALL)
                || belongs(word, &cause.ways, &cause.beside)
        };
        // "It is hot" may stand alone, and "it" alone is nothing.
        let thing = words.iter().find(|word| is_in(word, "door window fridge refrigerator freezer drawer gate cabinet cupboard box mailbox lid safe shed garage cage"));
        let is_a_moment = has("opens closes shuts", words) && !has("is are stays stay left remains", words);
        words.iter().enumerate().all(is_known).then(|| Caused {
            cause,
            limit,
            back: None,
            upper,
            thing: thing.cloned().unwrap_or_else(|| if has("reed", words) { "reed switch" } else { "door" }.to_string()),
            held_for: None,
            pin: None,
            is_a_moment,
        })
    })
}

/// What is to be done with a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    On,
    Off,
    /// On and off in turn.
    Both,
    /// From the one to the other, once each time.
    Toggle,
    /// Something short that is over by itself: a beep, a flash, a line to the computer.
    Once,
}

/// How quickly a light blinks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    Quick,
    Usual,
    Slow,
}

impl Pace {
    /// How long a flash is lit, in milliseconds.
    fn half(self) -> u32 {
        match self {
            Pace::Quick => 80,
            Pace::Usual => 200,
            Pace::Slow => 800,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Thing {
    /// The light of the board, or one of a color on a pin.
    Light { is_own: bool },
    Blink { is_own: bool, pace: Pace },
    Buzzer,
    Tune,
    /// What a relay switches, by its name.
    Switched(String),
    /// A servo, or what it opens.
    Servo { opens: String, angle: u32 },
    /// A stepper, by so many degrees each time.
    Stepper { angle: u32 },
    /// "Toggle pin 6": the pin and nothing else. An output has one, also where nobody says which.
    Pin { is_output: bool },
    /// "If the sensor is high turn on": what, nobody says, and the light of the board stands in for it.
    Unnamed,
    /// A light that comes and goes slowly.
    Fade { is_own: bool },
    /// "The light turns red": by its place among the colors.
    Color { at: usize },
    /// "Change the color when i press the button": the next one in a row of them, or any.
    NextColor { is_random: bool, is_of_a_strip: bool },
    /// A strip of colored lights in one color, by its place among the colors, or one that blinks.
    Strip { color: usize, blinks: Option<Pace> },
    /// "Spin the motor slowly when it is bright": a driver gives the speed, and a relay cannot.
    Speed { is_a_fan: bool, percent: i32 },
    /// "Log the time when the gate opens".
    Stamp,
    /// "Dim the light when the room gets bright": less of it, or more.
    Dim { is_own: bool, is_more: bool, percent: Option<u32> },
    /// A text on a display, by its place among the places.
    Shown { place: usize },
    Print,
    Restart,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Deed {
    thing: Thing,
    act: Act,
    /// The pin that the wish names for it.
    pin: Option<u8>,
}

impl Deed {
    fn of(thing: Thing, act: Act) -> Self {
        Self { thing, act, pin: None }
    }
}

const LIGHT: &str = "led leds light lights lamp lightbulb";
/// What a light of the board may stand for.
const A_LIGHT: &str = "external own onboard on-board status warning indicator internal single simple little main signal built built-in sign one";
const FADES: &str = "fade fades fading";
/// How it fades, which way, and with what.
const HOW_IT_FADES: &str = "in out up down on off slowly slow gently smoothly softly brightness bright brighter dim gradually away using pwm";
/// Lights of a house: those hang on a relay.
const IN_A_HOUSE: &str = "garden porch kitchen room bedroom bathroom house home garage hallway corridor street stairs stair staircase ceiling closet living yard \
    balcony outdoor outside entrance bedside aquarium desk table floor shop reading night";
const COLOR: &str = "red green blue yellow white orange";
const BLINK: &str = "blink blinks blinking flash flashes flashing strobe strobes strobing pulse pulses pulsing";
/// "Faster" is not among them: faster than before wants a program that knows how fast it was.
const QUICK: &str = "fast quick quickly rapidly rapid hurry strobe strobes strobing";
const SLOW: &str = "slow slowly";
const SOUNDS: &str = "click clicks clicking buzzer speaker beeper alarm siren bell doorbell horn piezo beep beeps beeping sound sounds ring rings buzz buzzes noise chirp chirps chime chimes tone warn warns \
    warning alert alerts loud loudly";
const HOW_IT_SOUNDS: &str = "short loud little small quick quickly fast pulse pulses pulsing high pitch pitched quiet soft gentle nice click clicks clicking send sends \
    effect effects";
const TUNE: &str = "tune melody song music jingle birthday";
const SWITCHED: &str = "relay pump fan motor heater heating valve solenoid lock bulb sprinkler humidifier machine appliance vacuum collector cooler ventilator vent \
    outlet socket magnet electromagnet fogger radio maker kettle oven aircon wheel wheels propeller \
    pumps fans motors relays heaters valves";
const WATERS: &str = "water waters watering irrigate irrigates";
const PLANTS: &str = "plant plants garden flower flowers soil pot pots seedlings vegetables tomatoes lawn grass bed";
const OF_A_MACHINE: &str = "all every coffee air water dust exhaust cooling dc ac electric mini submersible 5v 12v 220v module channel 1 supply desk small big little ceiling table \
    garden kitchen room door gate greenhouse";
const SWINGS: &str = "door gate lid barrier flap curtain curtains blinds window hatch cover bin trapdoor";
const RESTARTS: &str = "restart reboot reset";
const ON: &str = "on turn turns turning switch switches start starts run runs running activate activates enable enables light lights lit glow glows power trigger triggers \
    engage go goes come comes play plays open opens opening move moves spin spins spinning begin begins fire fires \
    flip flips stay stays blow blows";
const OFF: &str = "off stop stops disable deactivate shut close closes turn turns switch switches go goes";
const BOTH: &str = "toggle toggles control controls controlled controlling switch";
const PRINTS: &str = "print prints say says tell tells write writes log logs send sends show shows message notify inform push text email";
const PRINTED: &str = "message messages text line word words warning warnings alert alerts alarm notification something hello world greeting computer serial port monitor to pc laptop console terminal \
    sms email mail phone my";
/// To a phone it goes over Wi-Fi, and through a service that stands in between.
const TO_A_PHONE: &str = "send sends message notify push text email sms mail phone";
/// What is sent when nobody says what: any number will do to begin with.
const ANY_DATA: &str = "data anything stuff number numbers value values";

/// What is to be done, where every word of it is known.
fn deed_in(words: &[String], may_be_a_name: bool) -> Option<Deed> {
    let (mut words, pin) = pinned::apart(words)?;
    // "Blink the bulb": here it is a light like any other, and nothing that hangs on a relay.
    if has(BLINK, &words) {
        words.iter_mut().filter(|word| *word == "bulb").for_each(|word| *word = "light".into());
    }
    pinned::of_a_deed(deed_of(&words, may_be_a_name)?, pin)
}

fn deed_of(words: &[String], may_be_a_name: bool) -> Option<Deed> {
    let said = |list: &str| has(list, words);
    // "The blue and green light" are two, and each wants a pin.
    if words.iter().filter(|word| is_in(word, COLOR)).collect::<BTreeSet<_>>().len() > 1 {
        return None;
    }
    let named = |list: &str| words.iter().find(|word| is_in(word, list)).cloned();
    let knows = |lists: &[&str]| words.iter().all(|word| is_in(word, ASK) || lists.iter().any(|list| is_in(word, list)));
    // "Log the time when the gate opens."
    const NOTES_DOWN: &str = "log logs print prints record records note notes write writes save saves store stores mark send sends";
    if said("time timestamp") && said(NOTES_DOWN) {
        return knows(&[NOTES_DOWN, "time timestamp stamp current exact date down computer serial console"]).then_some(Deed::of(Thing::Stamp, Act::Once));
    }
    // "Change the color when i press the button": the next one of some, or any.
    const CHANGES: &str = "change changes changing cycle cycles cycling switch switches next another different step steps";
    let is_random = said("random randomly");
    let of_colors = [CHANGES, LIGHT, A_LIGHT, "color colors through other new all turn turns show shine glow go goes random randomly rgb strip neopixel of to"];
    if said("color colors") && !said(COLOR) && (is_random || said(CHANGES)) && knows(&of_colors) {
        return Some(Deed::of(Thing::NextColor { is_random, is_of_a_strip: strips::is_named_in(words) }, Act::Once));
    }
    // "Light the strip up in red when the door opens."
    if let Some(deed) = strips::deed_of(words) {
        return Some(deed);
    }
    // "Show a warning on the screen when it rains."
    // "Send a signal when it gets warm": a pin goes high.
    if said("signal signals") && said("send sends give gives output") && knows(&["signal signals send sends give gives output out high low digital", "warning"]) {
        return Some(Deed::of(Thing::Pin { is_output: true }, if said("low") { Act::Off } else { Act::On }));
    }
    const WRITES: &str = "show shows display displays write writes print prints put puts say says";
    let place = pieces().place.iter().position(|place| matches!(place.name.as_str(), "on the LCD" | "on the OLED") && is_said(&place.ways, words));
    if let Some(at) = place.filter(|_| said(WRITES)) {
        let place = &pieces().place[at];
        let is_known = |word: &String| is_in(word, ASK) || is_in(word, WRITES) || is_in(word, PRINTED) || word == "on" || belongs(word, &place.ways, &place.beside);
        return words.iter().all(is_known).then(|| Deed::of(Thing::Shown { place: at }, Act::On));
    }
    // "Fade the light when it gets dark": it comes slowly, and goes slowly when that is over.
    if said(FADES) {
        // The lamps of a house hang on a relay, and that knows only on and off.
        let is_known = said(LIGHT) && (!said(IN_A_HOUSE) || said("led leds")) && knows(&[FADES, LIGHT, COLOR, A_LIGHT, HOW_IT_FADES, IN_A_HOUSE]);
        let act = if said("out down off away") && !said("in up on") { Act::Off } else { Act::On };
        return is_known.then(|| Deed::of(Thing::Fade { is_own: said(COLOR) || said("external own") || said(IN_A_HOUSE) }, act));
    }
    // "Dim the light when the room gets bright". The lamps of a house hang on a relay, and that knows only on and off.
    // "Brighter when my hand comes closer" follows the hand, and stands in `follows.rs`.
    const DIMS: &str = "dim dims dimmed darken darkens brighten brightens";
    let share = words.windows(2).find(|pair| pair[1] == "percent").and_then(|pair| number(&pair[0])).filter(|share| (1.0..=100.0).contains(share)).map(|share| share as u32);
    if said(DIMS) && said(LIGHT) && share.is_none() {
        let is_known = (!said(IN_A_HOUSE) || said("led leds")) && knows(&[DIMS, LIGHT, COLOR, A_LIGHT, IN_A_HOUSE, "turn turns down up slightly bit little"]);
        let is_own = said(COLOR) || said("external own") || said(IN_A_HOUSE);
        return is_known.then_some(Deed::of(Thing::Dim { is_own, is_more: said("brighten brightens"), percent: None }, Act::On));
    }
    // Round 30: "the LED at 30 percent when it is dark", "the motor at 50 percent when the button is pressed".
    let knows_with_its_share = |lists: &[&str]| words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || lists.iter().any(|list| is_in(word, list)));
    let has_one_number = words.iter().filter(|word| number(word).is_some()).count() == 1;
    if let Some(percent) = share.filter(|_| said(LIGHT) && has_one_number && !said("off heater lamp bulb relay")) {
        const AT_A_SHARE: &str = "percent brightness bright set sets put puts to at turn turns go goes shine shines glow glows with of power dim dims";
        let is_own = said(COLOR) || said("external own");
        return knows_with_its_share(&[LIGHT, COLOR, A_LIGHT, ON, AT_A_SHARE]).then_some(Deed::of(Thing::Dim { is_own, is_more: false, percent: Some(percent) }, Act::On));
    }
    // Round 30: "turn the stepper when somebody comes near": a quarter, or as much as is said. It had been left to the student, for a
    // stepper takes all four spare pins.
    const STEPS: &str = "stepper steppers 28byj uln2003";
    if said(STEPS) {
        const TURNED: &str = "turn turns move moves spin spins rotate rotates run runs start starts activate step steps motor motors degrees degree quarter half full round \
            rotation rotations revolution revolutions turned clockwise forward by on 48";
        // "One revolution", "two full turns": so many times round, and no degrees. How many steps are wanted `steppers.rs` knows.
        const ROUNDS: &str = "revolution revolutions rotation rotations round rounds turn turns";
        let in_degrees = |(at, word): (usize, &String)| {
            let many = number(word)?;
            let counts_rounds = words[at + 1..].iter().find(|word| !is_in(word, "full complete whole")).is_some_and(|word| is_in(word, ROUNDS));
            Some(if counts_rounds { many * 360.0 } else { many })
        };
        let angles: Vec<f64> = words.iter().enumerate().filter(|(_, word)| *word != "48").filter_map(in_degrees).collect();
        let counts_steps = words.windows(2).any(|pair| number(&pair[0]).is_some() && is_in(&pair[1], "step steps"));
        let is_known = !counts_steps && words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || is_in(word, STEPS) || is_in(word, TURNED) || is_in(word, "complete whole one"));
        let usual = if said("half") { 180.0 } else if said("full round rotation revolution") { 360.0 } else { 90.0 };
        let angle = angles.first().copied().filter(|angle| (1.0..=3600.0).contains(angle)).unwrap_or(usual) as u32;
        return (is_known && angles.len() <= 1).then_some(Deed::of(Thing::Stepper { angle }, Act::Once));
    }
    let is_a_relay = said("relay") && !said(SWINGS);
    // The contact of a relay is closed while it is on. "Open the relay" is said for both.
    if is_a_relay && said("open opens opened") {
        return None;
    }
    let is_off = said("off stop stops disable deactivate shut") || (!is_a_relay && said("close closes"));
    let is_on = (is_a_relay && said("close closes closed")) || (said("pin output") && said("high pulse pulses")) || (said(SWITCHED) && said("pulse pulses")) || said("shine shines on start starts run runs activate activates enable enables lit glow glows power engage open opens spin spins begin begins blow blows")
        || (!is_off && said("turn turns switch switches trigger triggers light lights move moves go goes play plays raise raises lift lifts swing swings"))
        || (said("servo servos") && said("set sets put puts") && words.iter().any(|word| number(word).is_some()))
        || (share.is_some() && said("motor motors fan fans wheel wheels propeller") && !is_off);
    // "Restart the board", and not "reset the counter". "The board restarts" tells of a fault.
    if let Some(at) = words.iter().position(|word| is_in(word, RESTARTS)) {
        if has("board system chip controller microcontroller esp32 pico it", &words[..at]) && !has("make let have get", &words[..at]) {
            return None;
        }
        return knows(&[RESTARTS, "system chip controller microcontroller everything"]).then_some(Deed::of(Thing::Restart, Act::Once));
    }
    // "Pump water when the soil is dry": here it is a verb.
    let is_a_verb = words.iter().find(|word| !is_in(word, ASK)).is_some_and(|first| first == "pump") && knows(&["pump water some more"]);
    if is_a_verb && !is_off {
        return Some(Deed::of(Thing::Switched("pump".into()), Act::On));
    }
    if said(WATERS) && said(PLANTS) && !is_off {
        return knows(&[WATERS, PLANTS, "bit little"]).then(|| Deed::of(Thing::Switched("pump".into()), Act::On));
    }
    // "The light goes with the music" is about the light.
    if said(TUNE) && said(LIGHT) {
        return None;
    }
    // "Click twice to switch": here a finger clicks, and nothing sounds.
    const CLICKS: &str = "click clicks clicking";
    if said(CLICKS) && said("switch button mouse double") && !words.iter().any(|word| is_in(word, SOUNDS) && !is_in(word, CLICKS)) {
        return None;
    }
    if said(TUNE) && !is_off {
        return knows(&[TUNE, SOUNDS, ON, "short happy nice small"]).then_some(Deed::of(Thing::Tune, Act::Once));
    }
    let act = if said("toggle toggles") {
        Act::Toggle
    } else if said("control controls controlled controlling") || (is_on && is_off) {
        Act::Both
    } else if is_off {
        Act::Off
    } else if is_on || may_be_a_name {
        Act::On
    } else {
        return deed_without_a_switch(words);
    };
    // "Toggle pin 6", and not the bare name of a second pin behind an "and".
    let has_a_verb = words.iter().filter(|word| !is_in(word, ASK)).count() > 1;
    if said("pin output") && has_a_verb && knows(&["pin output signal level high low digital", ON, OFF, BOTH, BLINK]) {
        let act = if said("low") { Act::Off } else { act };
        return Some(Deed::of(Thing::Pin { is_output: said("output") }, act));
    }
    // "Move the arm when i press the button": an arm hangs on a servo.
    let an_arm = named("arm").filter(|_| said("move moves raise raises lift lifts swing swings turn turns")).map(|_| "servo".to_string());
    if let Some(servo) = named("servo servos").or(an_arm) {
        let turned = "servo servos motor degrees degree angle rotate rotates back 0 left right sg90 sweep arm raise raises lift lifts swing swings up down set sets put puts position to at";
        let angles: Vec<f64> = words.iter().filter_map(|word| number(word)).collect();
        let is_known = words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || [ON, OFF, BOTH, SWINGS, turned].iter().any(|list| is_in(word, list)));
        let angle = angles.first().copied().filter(|angle| (1.0..=180.0).contains(angle)).unwrap_or(90.0) as u32;
        // "Close the curtain with a servo": what it moves is the better name.
        let opens = named(SWINGS).filter(|_| said("open opens close closes shut shuts")).unwrap_or(servo);
        return (is_known && angles.len() <= 1 && !said("sweep left right")).then_some(Deed::of(Thing::Servo { opens, angle }, act));
    }
    // "Spin the motor slowly when it is bright": that takes a driver, for a relay knows only on and off.
    const TURNING: &str = "motor motors fan fans wheel wheels propeller";
    if said(TURNING) && (said(SLOW) || said("full half") || share.is_some_and(|_| has_one_number)) && !is_off && !is_a_relay {
        let percent = if let Some(share) = share { share as i32 } else if said(SLOW) { 35 } else if said("half") { 50 } else { 100 };
        let is_known = knows_with_its_share(&[TURNING, ON, SLOW, "full half speed max maximum dc small little cooling robot car at percent power set sets to with of its"]) && (share.is_some() || knows(&[TURNING, ON, SLOW, "full half speed max maximum dc small little cooling robot car at"]));
        return is_known.then_some(Deed::of(Thing::Speed { is_a_fan: said("fan fans"), percent }, Act::On));
    }
    // "Turn on the fan with a relay" is about the fan, for every machine here hangs on one.
    let machines: BTreeSet<&String> = words.iter().filter(|word| is_in(word, SWITCHED) && !(is_in(word, "relay") && words.iter().any(|other| other != *word && is_in(other, SWITCHED)))).collect();
    if let Some(name) = machines.first().map(|name| name.to_string()) {
        let is_known = knows(&[SWITCHED, OF_A_MACHINE, ON, OFF, BOTH, COLOR, "pulse pulses", if is_a_relay { "closed switch contact" } else { "" }]);
        // "Lock the door" is the opposite of what the current does, and two machines are two wishes.
        let is_plain = name != "lock" || said("open opens unlock on off");
        let one = machines.len() == 1;
        // In the program it has a plain name: a coffee maker is a machine.
        let name = match name.as_str() {
            "heating" => "heater".to_string(),
            "maker" | "kettle" | "oven" | "aircon" | "appliance" => "machine".to_string(),
            "wheel" | "wheels" | "propeller" => "motor".to_string(),
            "pumps" | "fans" | "motors" | "relays" | "heaters" | "valves" => name.trim_end_matches('s').to_string(),
            _ => name,
        };
        return (is_known && is_plain && one).then_some(Deed::of(Thing::Switched(name), act));
    }
    // "Flash the warning light": a warning sounds, and this one shines.
    if said(BLINK) && named(LIGHT).is_some() && !is_off && knows(&[BLINK, LIGHT, COLOR, A_LIGHT, QUICK, SLOW, ON]) {
        return Some(blink_of(words));
    }
    // "Send an alert if the door opens", "print a warning": those are words, and nothing sounds.
    if said("send sends print prints message notify text push show shows write writes") && said("alert alerts warning alarm") && !said("buzzer speaker siren beep") {
        return deed_without_a_switch(words);
    }
    if said(SOUNDS) {
        // "Turn the buzzer off after 10 seconds": until then it sounds, and `wish_in` makes that of it.
        let is_ended = is_off && said("off stop stops");
        let is_known = knows(&[SOUNDS, ON, HOW_IT_SOUNDS, "effect effects", if is_ended { "off stop stops" } else { "" }]);
        return (is_known && is_off == is_ended).then_some(Deed::of(Thing::Buzzer, if is_ended { Act::Off } else { Act::Once }));
    }
    if said(BLINK) {
        return (knows(&[BLINK, LIGHT, COLOR, A_LIGHT, QUICK, SLOW, ON]) && !is_off).then(|| blink_of(words));
    }
    if named(LIGHT).is_some() {
        // "Turn the light red" is what it shall become, and "the red light" is one that is red.
        let last_light = words.iter().rposition(|word| is_in(word, LIGHT));
        let first_color = words.iter().position(|word| is_in(word, COLOR));
        if first_color > last_light && !is_off {
            const TURNS: &str = "turn turns go goes change changes switch become becomes shine shines glow glows light lights color colors";
            let at = pieces().color.iter().position(|color| is_said(&color.ways, words))?;
            let is_known = knows(&[LIGHT, COLOR, A_LIGHT, IN_A_HOUSE, TURNS, "all"]);
            return is_known.then_some(Deed::of(Thing::Color { at }, Act::On));
        }
        if said(IN_A_HOUSE) {
            return knows(&[LIGHT, IN_A_HOUSE, ON, OFF, BOTH]).then_some(Deed::of(Thing::Switched("lamp".into()), act));
        }
        let is_own = said(COLOR) || said("external own");
        return knows(&[LIGHT, COLOR, A_LIGHT, ON, OFF, BOTH]).then_some(Deed::of(Thing::Light { is_own }, act));
    }
    if let Some(opens) = named(SWINGS).filter(|_| said("open opens close closes shut shuts")) {
        return knows(&[SWINGS, "open opens close closes shut shuts"]).then_some(Deed::of(Thing::Servo { opens, angle: 90 }, act));
    }
    // "Then glow" is said of a light. And who says "turn on" and not what gets the light of the board.
    if said("glow glows shine shines") {
        return knows(&["glow glows shine shines up", ON]).then_some(Deed::of(Thing::Light { is_own: false }, act));
    }
    let names_nothing = knows(&["turn turns turning switch switches on off light lights lit up"]) && said("turn turns switch switches light lights lit") && said("on off up");
    names_nothing.then_some(Deed::of(Thing::Unnamed, act))
}

fn blink_of(words: &[String]) -> Deed {
    let pace = if has(QUICK, words) && has(SLOW, words) {
        Pace::Usual
    } else if has(QUICK, words) {
        Pace::Quick
    } else if has(SLOW, words) {
        Pace::Slow
    } else {
        Pace::Usual
    };
    Deed::of(Thing::Blink { is_own: has(COLOR, words) || has("external own", words), pace }, Act::Once)
}

/// "Beep", "blink" and "print a message": there is nothing to be switched in them.
fn deed_without_a_switch(words: &[String]) -> Option<Deed> {
    let knows = |lists: &[&str]| words.iter().all(|word| is_in(word, ASK) || lists.iter().any(|list| is_in(word, list)));
    let once = |thing: Thing| Deed::of(thing, Act::Once);
    let is_said_in_words = has("send sends print prints message notify text push show shows write writes", words)
        && has("alert alerts warning warnings alarm", words)
        && !has("buzzer speaker siren beep", words);
    if has(SOUNDS, words) && !is_said_in_words {
        return knows(&[SOUNDS, HOW_IT_SOUNDS]).then(|| once(Thing::Buzzer));
    }
    if has(BLINK, words) {
        return knows(&[BLINK, LIGHT, COLOR, A_LIGHT, QUICK, SLOW]).then(|| blink_of(words));
    }
    // "Send data to the serial port every second": what data, nobody says, and any will do to begin with.
    let is_any_data = has(ANY_DATA, words) && has("serial port computer console terminal pc laptop", words) && has("send sends write writes log logs", words);
    // "To my phone": how a message gets there has a note of its own.
    (has(PRINTS, words) && !has("phone", words) && knows(&[PRINTS, PRINTED, if is_any_data { ANY_DATA } else { "" }])).then(|| once(Thing::Print))
}

/// Round 30: "the relay and the pump" are two things, and "the relay of the pump" is one. Before, the relay was left out.
fn a_relay_and_another(words: &[String]) -> bool {
    const OTHERS: &str = "pump fan motor valve heater solenoid lamp bulb lock light led buzzer siren alarm";
    words.iter().enumerate().filter(|(_, word)| *word == "and").any(|(at, _)| {
        let (before, after) = (&words[..at], &words[at + 1..]);
        let is_the_relay = |side: &[String]| has("relay relays", side) && !has(OTHERS, side);
        let is_another = |side: &[String]| has(OTHERS, side) && !has("relay relays", side);
        (is_the_relay(before) && is_another(after)) || (is_another(before) && is_the_relay(after))
    })
}

/// One thing to be done, or two that are joined by an "and".
fn deeds_in(words: &[String], may_be_a_name: bool) -> Option<Vec<Deed>> {
    // "And the light is off, turn it on": one more condition, and nothing to be done.
    let is_a_condition = words.first().is_some_and(|first| first == "and") && words.windows(2).any(|pair| pair[0] == "is" && is_in(&pair[1], "on off"));
    if is_a_condition {
        return None;
    }
    if let Some(deed) = deed_in(words, may_be_a_name).filter(|_| !a_relay_and_another(words)) {
        return Some(vec![deed]);
    }
    let at = words.iter().position(|word| word == "and")?;
    let two = || {
        let (first, second) = (deed_in(&words[..at], may_be_a_name)?, deed_in(&words[at + 1..], true).or_else(|| deed_without_a_switch(&words[at + 1..]))?);
        (first.thing != second.thing).then(|| vec![first, second])
    };
    two().or_else(|| three_deeds_in(words, may_be_a_name))
}

/// Round 30: "turn the servo to 90 degrees, turn on the led and sound the buzzer". The commas are gone by now, so a deed begins behind an
/// "and" or with a word for doing.
fn three_deeds_in(words: &[String], may_be_a_name: bool) -> Option<Vec<Deed>> {
    const BEGINS: &str = "turn switch sound start stop blink flash light open close beep play print show ring run move the";
    if words.len() > 24 {
        return None;
    }
    let cuts: Vec<usize> = (1..words.len()).filter(|at| words[*at] == "and" || is_in(&words[*at], BEGINS)).collect();
    let between = |from: usize, to: usize| {
        let piece = &words[from..to];
        let piece = piece.strip_prefix(&["and".to_string()]).unwrap_or(piece);
        (!piece.is_empty()).then(|| deed_in(piece, may_be_a_name || from > 0).or_else(|| (from > 0).then(|| deed_without_a_switch(piece)).flatten())).flatten()
    };
    for (place, first) in cuts.iter().enumerate() {
        let Some(one) = between(0, *first) else { continue };
        for second in &cuts[place + 1..] {
            let (Some(other), Some(third)) = (between(*first, *second), between(*second, words.len())) else { continue };
            if one.thing != other.thing && one.thing != third.thing && other.thing != third.thing {
                return Some(vec![one, other, third]);
            }
        }
    }
    None
}

/// A wish, taken apart.
#[derive(Default)]
struct Wish {
    caused: Option<Caused>,
    deeds: Vec<Deed>,
    times: Times,
    /// "At startup": once, before anything else.
    at_the_start: bool,
    /// "Turn on the red led": it is done once, and stays.
    is_to_stay: bool,
    /// An alarm rings as long as the door is open, and a bell once when it opens.
    is_an_alarm: bool,
    /// "Flash a status light": how often, nobody says.
    is_a_blink: bool,
}

/// The other way round of a test. `!degrees > 30` would be another sum: one comparison is turned round, and more than one stands between brackets.
fn not(test: &str) -> String {
    let mut depth = 0;
    let mut signs: Vec<(usize, &str)> = Vec::new();
    for (at, sign) in test.char_indices() {
        match sign {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        let found = [" > ", " < ", " >= ", " <= ", " == ", " != ", " && ", " || "].into_iter().find(|way| depth == 0 && test[at..].starts_with(way));
        signs.extend(found.map(|way| (at, way)));
    }
    match signs.as_slice() {
        [] => format!("!{test}"),
        [(at, " > ")] => format!("{} <= {}", &test[..*at], &test[at + 3..]),
        [(at, " < ")] => format!("{} >= {}", &test[..*at], &test[at + 3..]),
        _ => format!("!({test})"),
    }
}

/// Leaves out what is only the other half of a wish: "else turn it off".
fn without_else(words: &mut Vec<String>) {
    if let Some(at) = words.iter().position(|word| word == "else") {
        if words[at + 1..].iter().all(|word| is_in(word, "it the turn turns switch off stop stops led light lamp relay pump fan motor stays stay")) {
            words.truncate(at);
        }
    }
}

fn wish_in(question: &str) -> Option<Wish> {
    if question.len() > 180 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut words = words_in(question);
    without_else(&mut words);
    // "Blink three times and stop": when they are over it stops by itself.
    let is_ended = matches!(words.as_slice(), [.., before, last] if is_in(last, "stop stops") && is_in(before, "and then"));
    if is_ended && words.iter().any(|word| number(word).is_some()) {
        words.truncate(words.len() - 2);
    }
    if words.len() > 32 || has(REFUSED, &words) || means_another_thing(&words) || words.first().is_some_and(|first| is_in(first, "is are will was has my")) {
        return None;
    }
    // "The servo only turns when i touch the wire" tells of a fault, and "only light the lamp when" is a wish.
    if words.first().is_some_and(|first| is_in(first, "the it led servo motor relay buzzer")) && words.windows(2).any(|pair| pair[0] == "only" && pair[1].ends_with('s')) {
        return None;
    }
    // "The red light is blinking fast when it is too hot" tells what happens, and wishes for nothing.
    let tells_of_it = |pair: &[String]| is_in(&pair[0], "is are was were") && is_in(&pair[1], "blinking flashing beeping pulsing glowing ringing buzzing");
    if words.windows(2).any(tells_of_it) {
        return None;
    }
    // "How is it", "how much": a thing is asked about.
    if words.first().is_some_and(|first| first == "how") && words.get(1).is_some_and(|second| is_in(second, "is are much many long far fast often big come will")) {
        return None;
    }
    // "Beep three times at startup": what stands in front of the loop runs once anyway.
    let at_the_start = words.iter().any(|word| word == "startup");
    words.retain(|word| word != "startup");
    let is_filler = |words: &[String]| words.iter().all(|word| is_in(word, ASK));
    let held = |mut caused: Caused, is_while: bool| {
        // "While I press the button" is the button held.
        if is_while && caused.cause.name == "press" {
            caused.cause = pieces().cause.iter().find(|cause| cause.name == "held").expect("a button can be held");
        }
        caused
    };
    if let Some(at) = words.iter().position(|word| matches!(word.as_str(), "when" | "while")) {
        if at_the_start {
            return None;
        }
        let is_while = words[at] == "while";
        // "Tell me when the door opens" and "check if the temperature is over 30" name nothing to be done but that.
        const TELLS: &str = "check tell know detect notice say print see find notify inform";
        let before = &words[..at];
        let is_told = has(TELLS, before) && before.iter().all(|word| is_in(word, ASK) || is_in(word, TELLS));
        if !is_told && !is_filler(before) {
            return wish_of_halves(before, &words[at + 1..], false, |caused| held(caused, is_while));
        }
        // "When it is dark turn on the light": where the second half begins, nothing says but the words themselves.
        // Round 30: what begins with a "for" is how long it has to be so, and nothing that is done.
        // Nor does it begin with the number of the limit: "when the temperature is above 30 degrees open the servo" had opened it to 30 degrees.
        let begins_a_deed = |cut: &usize| {
            let is_counted = words.get(cut + 1).is_some_and(|next| is_in(next, "beeps blinks flashes chirps rings short long quick times"));
            words[*cut] != "for" && !is_in(&words[*cut], "degrees degree percent cm c celsius") && (number(&words[*cut]).is_none() || is_counted)
        };
        let both = (at + 2..words.len()).filter(begins_a_deed).find_map(|cut| wish_of_halves(&words[cut..], &words[at + 1..cut], true, |caused| held(caused, is_while)));
        // "Check if my pin is high" asks how a pin is read, and a note tells that. With its number it is a wish.
        let is_a_pin = has("pin", &words[at + 1..]) && has("high low", &words[at + 1..]) && pinned::all_in(&words).is_empty();
        if both.is_some() || !is_told || is_a_pin {
            return both;
        }
        return wish_with(vec![Deed::of(Thing::Print, Act::Once)], &words[at + 1..], false, |caused| held(caused, is_while));
    }
    let mut times = take_times(&mut words)?;
    // "Set an alarm for ten minutes": it rings when they are over, and not all the while.
    if has("set add", &words) && has("alarm timer", &words) && times.lasts.is_some() && times.after.is_none() {
        times.after = times.lasts.take();
    }
    let whole = |caused: Option<Caused>, deeds: Vec<Deed>, times: Times| Some(Wish { caused, deeds, times, ..Wish::default() });
    if !at_the_start {
        // "Switch the relay with a button", "beep from a motion sensor".
        for (at, _) in words.iter().enumerate().filter(|(at, word)| *at > 0 && is_in(word, "with by using via from on after")) {
            if let (Some(deeds), Some(caused)) = (deeds_in(&words[..at], true), cause_in(&words[at + 1..])) {
                return whole(Some(caused), deeds, times);
            }
        }
        // "The motion sensor turns on the relay".
        for (at, _) in words.iter().enumerate().filter(|(at, word)| *at > 0 && is_in(word, "controls control turns turn switches switch triggers trigger activates starts opens makes toggles toggle changes change blinks flashes beeps lights plays to then and")) {
            // "Can you put a button to sound the alarm": what leads to the button says nothing of it.
            const LEADS: &str = "how do i can we you would will could to use using make set setup code for a an the please put add have want need give me help build create write program \
                that which some this my connect with take";
            let from = words[..at].iter().take_while(|word| is_in(word, LEADS)).count();
            // "And" joins two things to be done as well. Only a sensor that is named, or something that is found, stands before it.
            let is_joined = words[at] == "and" || words[at] == "then";
            // "Read the sensor every second and blink": the time belongs to the reading, and two of them are two jobs.
            if is_joined && (times.every.is_some() || !has("detect detects sense senses check find read measure hear listen see", &words[..at])) {
                continue;
            }
            let first = if is_joined { without_a_look(&words[from..at]) } else { words[from..at].to_vec() };
            let second = if is_joined { &words[at + 1..] } else { &words[at..] };
            if let (Some(mut caused), Some(deeds)) = (cause_in(&first), deeds_in(second, false)) {
                // "Hold the button for 3 seconds to restart": the time belongs to the hand.
                if caused.cause.name == "held" {
                    caused.held_for = times.lasts.take();
                }
                // "Read the light sensor and print it" shows a number, and waits for nothing.
                if is_joined && deeds.iter().any(|deed| deed.thing == Thing::Print) {
                    continue;
                }
                // "I want the distance to show on the oled": it is what is to be seen there.
                if deeds.iter().any(|deed| matches!(deed.thing, Thing::Shown { .. })) && text_in(question).is_none() {
                    continue;
                }
                return whole(Some(caused), deeds, times);
            }
        }
        // "PIR and buzzer": a sensor by its name, and a thing that has nothing but its name.
        const SENSORS: &str = "sensor sensors detector detect detects motion pir ldr photoresistor ultrasonic sonar sr04 hcsr04 dht dht11 dht22 button remote reed";
        if let Some(at) = words.iter().position(|word| word == "and").filter(|_| has(SENSORS, &words) && times.every.is_none()) {
            let from = words[..at].iter().take_while(|word| is_in(word, "how do i can we to use using make code for a an the connect interface")).count();
            let pair = |sensor: &[String], thing: &[String]| Some((cause_in(sensor).filter(|_| has(SENSORS, sensor))?, deeds_in(thing, true)?));
            if let Some((caused, deeds)) = pair(&words[from..at], &words[at + 1..]).or_else(|| pair(&words[at + 1..], &words[from..at])) {
                return whole(Some(caused), deeds, times);
            }
        }
        // "Door alarm", "code for a motion sensor light": what sets it off stands right in front of what it does.
        if times == Times::default() {
            if let Some((caused, deeds)) = in_two_nouns(&words) {
                return whole(Some(caused), deeds, times);
            }
        }
        // "Detect motion", "detect a clap": to find it is all that is asked, so the computer is told of it.
        if let Some(caused) = looked_at(&words).filter(|_| times == Times::default()) {
            return whole(Some(caused), vec![Deed::of(Thing::Print, Act::Once)], times);
        }
    }
    let deeds = deeds_in(&words, false)?;
    // "Print the time every second" is a clock, and stands among the readings.
    if deeds.iter().any(|deed| deed.thing == Thing::Stamp) {
        return None;
    }
    // "The relay turns on three times" tells of a fault, and "turn the relay on three times" is a wish.
    let is_a_switch = deeds.iter().any(|deed| deed.act != Act::Once) && (!deeds.iter().all(runs_in_rounds) || words.first().is_some_and(|first| is_in(first, "the it")));
    // "Turn the led off after 10 seconds": it is on until then.
    if let (Some(after), true) = (times.after, deeds.iter().all(|deed| deed.act == Act::Off)) {
        times.lasts = times.lasts.or(Some(after));
        times.after = None;
        let on = |deed: &Deed| if deed.thing == Thing::Buzzer { Act::Once } else { Act::On };
        let deeds = deeds.into_iter().map(|deed| Deed { act: on(&deed), ..deed }).collect();
        return whole(None, deeds, times);
    }
    let has_a_time = times.every.is_some() || times.lasts.is_some() || times.after.is_some() || (times.count.is_some() && !is_a_switch);
    // "Turn on the red led", "switch on the heater": done once, and so it stays. "The relay turns on" tells of something, "how do
    // i turn on a relay" asks for more than its line, and the light of the board has a note of its own.
    const SWITCHES: &str = "turn switch start run activate enable power light make set put keep";
    let begins_so = !words.first().is_some_and(|first| is_in(first, "the it how can could should would will do does")) || has("you", &words);
    // "A lock that opens with a code" is a whole project.
    let by_other_means = has("that this by", &words) || (has("with", &words) && !has("relay", &words));
    let is_an_order = begins_so && has(SWITCHES, &words) && !by_other_means;
    // "The red light" is a lamp that is red, and "turn the light red" wants a color.
    let is_a_lamp = has("external own", &words) || words.windows(2).any(|pair| is_in(&pair[0], COLOR) && is_in(&pair[1], LIGHT));
    let stays = |deed: &Deed| match deed.thing {
        Thing::Light { is_own } => is_own && (is_a_lamp || deed.pin.is_some()) && deed.act == Act::On,
        Thing::Switched(_) => deed.act == Act::On,
        _ => false,
    };
    let is_bare = !has_a_time && !at_the_start && times == Times::default();
    let is_to_stay = is_bare && is_an_order && deeds.iter().all(stays);
    // "Make a beep with the buzzer", "flash a status light": nobody says when, and the shortest program is meant.
    let is_one = |is_it: fn(&Thing) -> bool| is_bare && begins_so && matches!(deeds.as_slice(), [deed] if is_it(&deed.thing) && deed.act == Act::Once);
    // "Noise" and "speaker" alone name something and want nothing yet. An alarm and a door bell are set off by something, and
    // nobody has said by what.
    let is_only_a_name = matches!(words.iter().filter(|word| !is_in(word, ASK)).collect::<Vec<_>>().as_slice(), [name] if is_in(name, NAMES_A_SOUND));
    let wants_a_cause = has("alarm alarms doorbell", &words) && !has("sound sounds noise beep beeps ring rings buzz siren loud tone play buzzer speaker", &words);
    let is_quieter = has("quiet quieter silent", &words);
    let is_a_sound = is_one(|thing| matches!(thing, Thing::Buzzer | Thing::Tune | Thing::NextColor { is_random: true, .. }))
        && !is_only_a_name
        && !wants_a_cause
        && !is_quieter;
    // "Pulse the light" is a light that breathes, unless somebody says that it flashes.
    let breathes = has("pulse pulses pulsing", &words) && !has("blink blinks blinking flash flashes flashing", &words) && !has(QUICK, &words);
    // "Flash" alone may be the memory.
    let is_a_blink = is_one(|thing| matches!(thing, Thing::Blink { .. })) && !breathes && has(LIGHT, &words);
    // "Short beeps" are more than one.
    if is_a_sound && has("beeps", &words) {
        times.count = Some(3);
    }
    if is_a_blink {
        times.every = Some(1000);
    }
    let is_whole = has_a_time || at_the_start || is_to_stay || is_a_sound || is_a_blink;
    is_whole.then_some(Wish { deeds, times, at_the_start: at_the_start || is_a_sound, is_to_stay, is_a_blink, ..Wish::default() })
}

const NAMES_A_SOUND: &str = "noise warning warnings warn clicking click speaker speakers buzzer buzzers bell horn alert alerts chime chimes piezo beeper alarm";

/// "Detect motion", "monitor the door with a reed switch", "read the button on pin 4", "log every visitor to a file": what is looked
/// at, where it is so or not. What has a number is read and shown.
fn looked_at(words: &[String]) -> Option<Caused> {
    const FINDS: &str = "detect sense notice";
    const LOOKS: &str = "read check monitor watch listen log record track";
    // "Read serial data from a sensor": that is a part with a port of its own.
    if has("serial", words) && has("sensor sensors module device gps bluetooth hc05 modem", words) {
        return None;
    }
    // "Get the text from the serial port": what is typed there comes to the board.
    if comes_from_the_computer(words) && has("get receive read hear take", words) {
        let rest: Vec<String> = words.iter().filter(|word| !is_in(word, "get receive read hear take") && !is_in(word, ASK)).cloned().collect();
        return cause_in(&rest).filter(|caused| caused.cause.name == "typed");
    }
    let from = words.iter().take_while(|word| is_in(word, ASK) && !is_in(word, "check")).count();
    let first = words.get(from)?;
    if words[..from].iter().any(|word| is_in(word, "how the it that")) {
        return None;
    }
    // "To a file": what came is written there from the Serial tab. And "to the serial monitor" is where it goes anyway.
    const THERE: &str = "file serial computer console terminal pc laptop monitor";
    let goes_there = |at: &usize| is_in(&words[*at], "to into in on") && words[at + 1..].iter().all(|word| is_in(word, "the a my") || is_in(word, THERE)) && has(THERE, &words[at + 1..]);
    let end = (from + 1..words.len()).find(goes_there).unwrap_or(words.len());
    let rest: Vec<String> = words.get(from + 1..end)?.iter().filter(|word| !is_in(word, "for every each event events")).cloned().collect();
    let is_so_or_not = |caused: &Caused| {
        const LOOKED_AT: &str = "door shut motion touch press remote shake tilt flame magnet magnet-gone switch switch-open typed pin-high";
        is_in(&caused.cause.name, LOOKED_AT)
    };
    if is_in(first, FINDS) {
        cause_in(&rest)
    } else if is_in(first, LOOKS) && has(LOOKS, words) {
        cause_in(&rest).filter(is_so_or_not)
    } else {
        None
    }
}

/// "From the serial monitor", "from my laptop".
fn comes_from_the_computer(words: &[String]) -> bool {
    let from_there = words.iter().position(|word| word == "from").and_then(|at| words[at + 1..].iter().find(|word| !is_in(word, "the my a")));
    from_there.is_some_and(|word| is_in(word, "serial computer console terminal pc laptop monitor"))
}

/// A thing that is named by what sets it off: "fire alarm", "clap light". What is sold by such a name, a water pump or a
/// heat lamp, is no wish.
fn in_two_nouns(words: &[String]) -> Option<(Caused, Vec<Deed>)> {
    const RINGS: &str = "alarm siren buzzer";
    const SHINES: &str = "light lamp led";
    let words = &words[words.iter().take_while(|word| is_in(word, ASK)).count()..];
    let (doer, before) = words.split_last()?;
    let is_known = is_in(doer, RINGS) || (is_in(doer, SHINES) && has("sensor motion clap touch night dark door sound pir", before));
    // "A sound with the buzzer" is no such name.
    let is_joined = has("with the a an of to for on and in from by is it my your", before);
    if before.is_empty() || before.len() > 4 || !is_known || is_joined {
        return None;
    }
    // What the bare name leaves out: a door alarm rings when it opens, and a temperature alarm when it is hot.
    let left_out = match before[before.len() - 1].as_str() {
        "door" | "window" | "fridge" | "refrigerator" | "gate" | "drawer" | "mailbox" => "open",
        "temperature" | "temp" | "humidity" | "level" => "high",
        "soil" | "plant" | "moisture" => "dry",
        _ => "",
    };
    let said: Vec<String> = before.iter().cloned().chain((!left_out.is_empty()).then(|| left_out.to_string())).collect();
    Some((cause_in(&said)?, deeds_in(std::slice::from_ref(doer), true)?))
}

/// "Check the distance", "wait for a press": the word of looking is no part of what is found.
fn without_a_look(words: &[String]) -> Vec<String> {
    let from = words.iter().take_while(|word| is_in(word, "detect detects sense senses check find read wait for measure hear listen to see the a")).count();
    words[from..].to_vec()
}

/// What is to be done stands in one half of a sentence, and what sets it off in the other. Each has times of its own.
fn wish_of_halves(deed_words: &[String], cause_words: &[String], cause_is_first: bool, held: impl Fn(Caused) -> Caused) -> Option<Wish> {
    let mut deed_words = deed_words.to_vec();
    let times = take_times(&mut deed_words)?;
    let deeds = deeds_in(&deed_words, false)?;
    let mut wish = wish_with(deeds, cause_words, cause_is_first, held)?;
    // "When it is held for 3 seconds" says how long it has to be so. A lamp that somebody sets off burns for that time.
    let lasts = wish.times.lasts.or(times.lasts);
    if times.lasts.is_some() && wish.times.lasts.is_some() {
        return None;
    }
    wish.times = Times { lasts, ..times };
    Some(wish)
}

/// Round 30: a time behind the cause says how long it has to be so where the cause stands first ("when it moves for 10 seconds, ring"), where
/// it is "more than" that, and where a hand is on the button. Of all others it may as well say how long the lamp burns.
fn wish_with(deeds: Vec<Deed>, cause_words: &[String], cause_is_first: bool, held: impl Fn(Caused) -> Caused) -> Option<Wish> {
    let mut cause_words = cause_words.to_vec();
    let mut times = take_times(&mut cause_words)?;
    if times.every.is_some() || times.after.is_some() || times.count.is_some_and(|count| count != 1) {
        return None;
    }
    times.count = None;
    let mut caused = held(cause_in(&cause_words)?);
    let acts_only = deeds.iter().all(|deed| deed.act == Act::Once);
    let is_a_press = caused.cause.name == "press";
    let is_its_own = cause_is_first || times.at_least || is_a_press;
    if times.lasts.is_some() && (is_its_own || acts_only || is_in(&caused.cause.name, "held door shut touch near")) {
        // A press is over at once, and a button that is pressed for so long is held.
        if is_a_press {
            caused.cause = pieces().cause.iter().find(|cause| cause.name == "held").expect("a button can be held");
        }
        if caused.cause.kind == Kind::Moment {
            return None;
        }
        caused.held_for = times.lasts.take();
    }
    times.at_least = false;
    Some(Wish { caused: Some(caused), deeds, times, ..Wish::default() })
}

/// A program that is being put together: its lines, its pins, its wires, and what there is to say of it.
#[derive(Default)]
struct Draft {
    setup: Vec<String>,
    legs: Vec<String>,
    parts: Vec<String>,
    told: Vec<String>,
    pins: usize,
    /// Where no pin is left that could take the next wire, such a program is not given.
    is_crowded: bool,
    has_a_bus: bool,
    /// Round 30: that something behind this one hangs on the two wires of the bus, so that nothing else takes them.
    wants_a_bus: bool,
    /// And that it writes to a serial port, which has its two pins as well.
    wants_a_port: bool,
    /// The pins that were given out beyond the four spare ones, as the board names them.
    more: Vec<&'static str>,
    /// The board the wish is for, and the pins that the wish names. Without a board no pin is named.
    board: Option<Board>,
    named: Vec<u8>,
    /// What is to be written, where the wish says it.
    text: Option<String>,
    /// "Send data to the serial port": what data, nobody has said.
    is_any_data: bool,
    /// "Send me a text when the door opens": that goes farther than the cable.
    is_for_a_phone: bool,
    /// "Log every visitor to a file".
    is_into_a_file: bool,
    /// A siren goes up and down, and a high tone is another one than the usual beep.
    is_a_siren: bool,
    is_high: bool,
    /// What sets it off is a line from the computer, and that can be said back.
    hears_lines: bool,
    /// The notes that say the rest of it, as rows below the answer.
    notes: Vec<&'static str>,
    /// What a strip of colored lights will look like.
    on_a_strip: Option<strips::Show>,
    /// Round 30: the display that shows what is read, by its place among the places.
    shows: Option<usize>,
    /// Something else is done beside the text on the display.
    is_beside: bool,
    /// What the display says where the wish does not.
    sign: &'static str,
    /// "Play happy birthday."
    is_a_birthday: bool,
}

/// What stands in the place of a pin where there is none. Nobody is given such a program.
const NO_PIN_LEFT: &str = "NO_PIN_LEFT";

impl Draft {
    /// A new one for a board, or for none in particular.
    fn on(board: Option<Board>) -> Self {
        Self { board, ..Self::default() }
    }

    /// Gives a piece its pins, takes its setup and its wires in, and hands its lines back with the pins put in.
    fn take(&mut self, setup: &str, part: &str, short: &str, bus: bool) {
        self.take_with(setup, part, short, bus, &[]);
    }

    /// The same, with only some of the legs of the part.
    fn take_with(&mut self, setup: &str, part: &str, short: &str, bus: bool, legs: &[String]) {
        self.take_at(setup, part, short, bus, legs, None);
    }

    /// The next of the four spare pins that the wish does not speak of.
    fn next_free(&mut self) -> String {
        const FREE: [&str; 4] = ["PIN_A", "PIN_B", "PIN_C", "PIN_D"];
        while self.pins < 3 && self.is_named(FREE[self.pins]) {
            self.pins += 1;
        }
        self.pins += 1;
        match FREE.get(self.pins - 1) {
            Some(job) => job.to_string(),
            None => self.one_more().unwrap_or_else(|| {
                self.is_crowded = true;
                NO_PIN_LEFT.to_string()
            }),
        }
    }

    /// Round 30: a stepper has four wires and a keypad has eight, and a second part wants one as well. Behind the four spare pins come those
    /// that other parts use, if none of them is there, and then any pin that nothing hangs on. On a small board two jobs may share a pin, so
    /// what counts is the pin and not its job.
    fn one_more(&mut self) -> Option<String> {
        const MORE: [&str; 7] = ["CS", "MISO", "SCK", "MOSI", "ANALOG", "SDA", "SCL"];
        let has_the_bus = self.has_a_bus || self.wants_a_bus;
        let Some((board, wires)) = self.board.and_then(|board| Some((board, board.wires()?))) else {
            // For no board in particular: the jobs by their names, which every board has.
            let job = MORE.into_iter().find(|job| !self.more.contains(job) && !(has_the_bus && matches!(*job, "SDA" | "SCL" | "SCK" | "MOSI")))?;
            self.more.push(job);
            return Some(job.to_string());
        };
        let pin_of = |job: &str| wires.list().into_iter().find(|(name, _)| *name == job).map(|(_, pin)| pin);
        let mut taken: Vec<&'static str> = ["PIN_A", "PIN_B", "PIN_C", "PIN_D"].into_iter().filter_map(pin_of).collect();
        taken.extend(&self.more);
        if has_the_bus {
            taken.extend(["SDA", "SCL"].into_iter().filter_map(pin_of));
        }
        if self.wants_a_port {
            taken.extend(["RX", "TX"].into_iter().filter_map(pin_of));
        }
        // And what a line above this one names by its job: "board.analog(ANALOG)", "board.serial(RX, TX, 9600)".
        let lines = self.setup.iter().flat_map(|line| line.lines()).map(|line| line.split("//").next().unwrap_or_default());
        let names: BTreeSet<&str> = lines.flat_map(|line| line.split(|sign: char| !sign.is_ascii_alphanumeric() && sign != '_')).collect();
        taken.extend(["ANALOG", "ANALOG_B", "SDA", "SCL", "CS", "MISO", "SCK", "MOSI", "RX", "TX"].into_iter().filter(|job| names.contains(job)).filter_map(pin_of));
        // It has to give a voltage as well as read one, and nothing is to be known of it first.
        let is_plain = |pin: &str| {
            let number = crate::boards::pin_number(pin);
            !taken.contains(&pin) && number.is_some_and(|number| !self.named.contains(&number) && pins::for_a_named_part(number, &board, true, false).is_ok_and(|note| note.is_empty()))
        };
        // The pins of an STM32 have a letter, and are only known by their jobs.
        let is_lettered = board.family == crate::boards::Family::Stm32;
        let by_job = MORE.into_iter().filter_map(|job| Some((job.to_string(), pin_of(job)?))).find(|(_, pin)| if is_lettered { !taken.contains(pin) } else { is_plain(pin) });
        let by_number = || {
            let all = board.left.iter().chain(board.right).filter(|_| !is_lettered);
            all.map(|pin| pin.name).find(|pin| is_plain(pin)).and_then(|pin| Some((crate::boards::pin_number(pin)?.to_string(), pin)))
        };
        let (written, pin) = by_job.or_else(by_number)?;
        self.more.push(pin);
        Some(written)
    }

    /// Whether the wish names the pin that has this job on the board.
    fn is_named(&self, job: &str) -> bool {
        let wires = self.board.as_ref().and_then(Board::wires);
        let pin = wires.and_then(|wires| wires.list().into_iter().find(|(name, _)| *name == job)).and_then(|(_, pin)| crate::boards::pin_number(pin));
        pin.is_some_and(|pin| self.named.contains(&pin))
    }

    /// The pin that the wish names, as a sketch writes it, if the board can do that with it. If not, she says why.
    fn allowed(&mut self, pin: u8, setup: &str) -> Option<String> {
        let board = self.board?;
        let measures = setup.contains("(ANALOG)");
        let only_reads = measures || setup.contains("board.input(") || setup.contains("IrRemote");
        match pins::for_a_named_part(pin, &board, !only_reads, measures) {
            Ok(note) => {
                self.say(&note);
                Some(pin.to_string())
            }
            Err(why) => {
                self.say(&format!("{why} So the pin of the examples stands here."));
                None
            }
        }
    }

    /// The same, at the pin that the wish names for it.
    fn take_at(&mut self, setup: &str, part: &str, short: &str, bus: bool, legs: &[String], pin: Option<u8>) {
        let written = pin.and_then(|pin| self.allowed(pin, setup));
        let mut lines = setup.to_string();
        let mut mine: Vec<String> = Vec::new();
        for at in (1..=8).filter(|at| setup.contains(&format!("{{{at}}}"))) {
            let pin = written.clone().filter(|_| at == 1).unwrap_or_else(|| self.next_free());
            lines = lines.replace(&format!("{{{at}}}"), &pin);
            mine.push(pin);
        }
        let analog = written.filter(|_| setup.contains("(ANALOG)")).unwrap_or_else(|| if self.is_named("ANALOG") { "ANALOG_B" } else { "ANALOG" }.into());
        if !setup.contains("ANALOG_B") {
            lines = lines.replace("(ANALOG)", &format!("({analog})"));
        }
        // In the table of the wires a number has a mark, or it would be no pin there.
        let as_a_leg = |pin: &str| if pin.starts_with(|sign: char| sign.is_ascii_digit()) { format!("#{pin}") } else { pin.to_string() };
        let mine: Vec<String> = mine.iter().map(|pin| as_a_leg(pin)).collect();
        if bus && !self.has_a_bus {
            self.has_a_bus = true;
            self.setup.push("let bus = board.i2c(SDA, SCL);".into());
        }
        if !lines.is_empty() {
            self.setup.push(lines);
        }
        if let Some(card) = wires::parts().find(part) {
            self.parts.push(part.to_string());
            // In the table of the parts every part begins with PIN_A.
            let place = |leg: &String| {
                // And the four rows of a keypad are followed by its columns, which are the pins of SPI there.
                const IN_ITS_TABLE: [&str; 8] = ["PIN_A", "PIN_B", "PIN_C", "PIN_D", "SCK", "MOSI", "MISO", "CS"];
                let target = leg.split_once(": ").and_then(|(_, goes)| goes.split(',').next()).unwrap_or_default();
                let goes_to = IN_ITS_TABLE.iter().position(|job| *job == target).and_then(|at| mine.get(at).map(|pin| (at, pin)));
                let marked = goes_to.map_or_else(|| leg.clone(), |(at, pin)| leg.replace(IN_ITS_TABLE[at], pin));
                let marked = if marked.contains("ANALOG_B") { marked } else { marked.replace("ANALOG", &as_a_leg(&analog)) };
                let has_its_name = marked.starts_with(short) || short.is_empty();
                if has_its_name { marked } else { format!("{short} {marked}") }
            };
            self.legs.extend(if legs.is_empty() { &card.legs[..] } else { legs }.iter().map(place));
        }
    }

    fn say(&mut self, sentence: &str) {
        if !sentence.is_empty() && !self.told.iter().any(|said| said == sentence) {
            self.told.push(sentence.to_string());
        }
    }
}

/// The lines of a deed: what makes it on, what ends it, and what does it once.
struct Lines {
    on: String,
    off: String,
    toggle: String,
    said: String,
    /// It takes its time, so it is done when something begins and when it ends, and not in every round.
    is_slow: bool,
}

/// A number of milliseconds as somebody writes it who wants it to be read: "2 * 60_000" are two minutes.
fn counted_out(milliseconds: u32) -> String {
    let counted = |many: u32, unit: &str| if many == 1 { unit.to_string() } else { format!("{many} * {unit}") };
    match milliseconds {
        length if length >= 3_600_000 && length % 3_600_000 == 0 => counted(length / 3_600_000, "60 * 60_000"),
        length if length >= 60_000 && length % 60_000 == 0 => counted(length / 60_000, "60_000"),
        length if length >= 1_000_000 => format!("{}_{:03}_{:03}", length / 1_000_000, length / 1000 % 1000, length % 1000),
        length if length >= 10_000 => format!("{}_{:03}", length / 1000, length % 1000),
        length => length.to_string(),
    }
}

fn wait(milliseconds: u32) -> String {
    if milliseconds == 0 { String::new() } else { format!("wait_ms({});", counted_out(milliseconds)) }
}

/// A time as she says it: "5 seconds", "2 minutes", "250 ms".
fn as_said(milliseconds: u32) -> String {
    let counted = |many: u32, unit: &str| if many == 1 { format!("1 {unit}") } else { format!("{many} {unit}s") };
    match milliseconds {
        length if length >= 3_600_000 && length % 3_600_000 == 0 => counted(length / 3_600_000, "hour"),
        length if length >= 60_000 && length % 60_000 == 0 => counted(length / 60_000, "minute"),
        length if length >= 1000 && length % 1000 == 0 => counted(length / 1000, "second"),
        length => format!("{length} ms"),
    }
}

/// Lines moved in by so many steps.
fn moved_in(lines: &str, steps: usize) -> String {
    lines.lines().map(|line| if line.is_empty() { "\n".to_string() } else { format!("{}{line}\n", "    ".repeat(steps)) }).collect()
}

fn joined(lines: &[String]) -> String {
    lines.iter().filter(|line| !line.is_empty()).cloned().collect::<Vec<_>>().join("\n")
}

/// The colors that a press goes through, one after another.
const ROW_OF_COLORS: &str = "const COLORS: [(u8, u8, u8); 4] = [(255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 200, 0)];  // red, green, blue, yellow\nlet mut next = 0;";

/// How long a flash is lit, and dark: 200 ms, or as much as fits into the time from one to the next. Four flashes do not
/// fit into 100 ms.
fn half_of(pace: Pace, times: &Times) -> Option<u32> {
    let count = times.count.unwrap_or(1);
    let Some(every) = times.every else { return Some(pace.half()) };
    let fits = |half: &u32| 2 * half * count <= every;
    [pace.half(), 200, 80].into_iter().filter(|half| *half <= pace.half()).find(fits).or_else(|| (count == 1 && every >= 20).then_some(every / 2))
}

fn lines_of(deed: &Deed, times: &Times, what_it_was: &str, draft: &mut Draft) -> Lines {
    let count = times.count;
    let switch = |name: &str, on: &str, off: &str, said: &str| Lines {
        on: format!("{name}.{on}();"),
        off: format!("{name}.{off}();"),
        toggle: format!("{name}.toggle();"),
        said: said.to_string(),
        is_slow: false,
    };
    let once = |line: String, said: &str| Lines { on: line, off: String::new(), toggle: String::new(), said: said.to_string(), is_slow: false };
    let repeated = |body: &str, times: u32| if times == 1 { body.to_string() } else { format!("for _ in 0..{times} {{\n{}}}", moved_in(body, 1)) };
    let is_off = deed.act == Act::Off;
    match &deed.thing {
        Thing::Light { is_own: false } => {
            draft.say("The light is the one on the board.");
            switch("board.led", "on", "off", if is_off { "the light goes off" } else { "the light goes on" })
        }
        Thing::Light { is_own: true } => {
            draft.take_at("let mut lamp = Light::at({1});", "LED", "LED", false, &[], deed.pin);
            switch("lamp", "on", "off", if is_off { "the LED goes off" } else { "the LED goes on" })
        }
        Thing::Blink { is_own, pace } => {
            let light = if *is_own {
                draft.take_at("let mut lamp = Light::at({1});", "LED", "LED", false, &[], deed.pin);
                "lamp"
            } else {
                draft.say("The light is the one on the board.");
                "board.led"
            };
            let half = half_of(*pace, times).unwrap_or(200);
            let flash = format!("{light}.on();\nwait_ms({half});\n{light}.off();\nwait_ms({half});");
            // "Blink for 5 seconds" is as many flashes as go into them.
            let flashes = count.or(times.lasts.map(|lasts| (lasts / (2 * half)).max(1))).unwrap_or(1);
            once(repeated(&flash, flashes), if *is_own { "the LED blinks" } else { "the light blinks" })
        }
        Thing::Buzzer => {
            draft.take_at("let mut buzzer = Buzzer::new({1});", "buzzer", "buzzer", false, &[], deed.pin);
            if draft.is_a_siren {
                const SIREN: &str = "for hertz in (600..1400).step_by(20).chain((600..1400).rev().step_by(20)) {\n    buzzer.tone(hertz, 10);  // up, and down again\n}";
                let times_round = count.or(times.lasts.map(|lasts| (lasts / 800).max(1))).unwrap_or(1);
                return once(repeated(SIREN, times_round), "the siren sounds");
            }
            if draft.is_high && count.unwrap_or(1) == 1 && times.lasts.is_none() {
                return once("buzzer.tone(4000, 500);  // how high in hertz, and for how many milliseconds".into(), "it beeps");
            }
            let beep = match (count.unwrap_or(1), times.lasts) {
                (1, Some(lasts)) => format!("buzzer.tone(2000, {lasts});  // how high, and for how many milliseconds"),
                (1, None) => "buzzer.beep();".to_string(),
                (many, _) => repeated("buzzer.beep();\nwait_ms(150);", many),
            };
            once(beep, "it beeps")
        }
        Thing::Tune => {
            draft.take_at("let mut buzzer = Buzzer::new({1});", "buzzer", "buzzer", false, &[], deed.pin);
            const TUNE: &str = "for (hertz, length) in [(523, 200), (659, 200), (784, 200), (1047, 400)] {\n    buzzer.tone(hertz, length);  // c, e, g and the next c\n}";
            const BIRTHDAY: &str = "// Each note of the song, and how many milliseconds it lasts.\nlet song = [\n    (392, 300), (392, 100), (440, 400), (392, 400), (523, 400), (494, 800),\n    (392, 300), (392, 100), (440, 400), (392, 400), (587, 400), (523, 800),\n    (392, 300), (392, 100), (784, 400), (659, 400), (523, 400), (494, 400), (440, 800),\n    (698, 300), (698, 100), (659, 400), (523, 400), (587, 400), (523, 800),\n];\nfor (hertz, length) in song {\n    buzzer.tone(hertz, length);\n    wait_ms(40);  // a short gap, so that two of the same are heard as two\n}";
            let (tune, said) = if draft.is_a_birthday { (BIRTHDAY, "it plays Happy Birthday") } else { (TUNE, "it plays a tune") };
            once(repeated(tune, count.unwrap_or(1)), said)
        }
        Thing::Switched(name) => {
            draft.take_at(&format!("let mut {name} = board.output({{1}});"), "relay module", "relay", false, &[], deed.pin);
            let supply = if name == "relay" { String::new() } else { format!("The {name} hangs on a relay module, and has a supply of its own. ") };
            draft.say(&format!("{supply}Many relay modules switch on when IN is low: if yours does, swap high and low."));
            let runs = if is_in(name, "relay bulb lamp heater lock magnet electromagnet radio outlet socket") { ("goes on", "goes off") } else { ("runs", "stops") };
            switch(name, "high", "low", &format!("the {name} {}", if is_off { runs.1 } else { runs.0 }))
        }
        Thing::Color { at } => {
            let color = &pieces().color[*at];
            draft.say("The light is the one on the board. Where it has no colors, it only goes on.");
            Lines {
                on: format!("board.led.color({}, {}, {});  // red, green, blue", color.red, color.green, color.blue),
                off: "board.led.off();".into(),
                toggle: String::new(),
                said: if is_off { "the light goes off".into() } else { format!("the light turns {}", color.name) },
                is_slow: false,
            }
        }
        Thing::Strip { color, blinks } => {
            let half = blinks.map(|pace| half_of(pace, times).unwrap_or(200));
            let as_long_as_that = half.and_then(|half| times.lasts.map(|lasts| (lasts / (2 * half)).max(1)));
            strips::lines_of(*color, half, count.or(as_long_as_that).unwrap_or(1), is_off, deed.pin, draft)
        }
        Thing::NextColor { is_random, is_of_a_strip: true } => strips::next_color(*is_random, deed.pin, draft),
        Thing::NextColor { is_random, .. } => {
            draft.say("The light is the one on the board. Where it has no colors, it only goes on.");
            if *is_random {
                let any = "board.led.color(random(256) as u8, random(256) as u8, random(256) as u8);  // red, green, blue, each from 0 to 255";
                return once(any.into(), "the light takes any color");
            }
            draft.setup.push(ROW_OF_COLORS.into());
            once("let (red, green, blue) = COLORS[next];\nboard.led.color(red, green, blue);\nnext = (next + 1) % COLORS.len();  // behind the last comes the first".into(), "the light takes its next color")
        }
        Thing::Speed { is_a_fan, percent } => {
            let name = if *is_a_fan { "fan" } else { "motor" };
            draft.take(&format!("let mut {name} = Motor::new({{1}}, {{2}});"), "L298N", "driver", false);
            draft.say("Below 30 or so a small motor often only hums. If it turns the wrong way, swap its two wires.");
            let how = match percent {
                35 => "slowly".to_string(),
                50 => "at half speed".to_string(),
                100 => "at full speed".to_string(),
                percent => format!("at {percent} percent"),
            };
            Lines {
                on: format!("{name}.speed({percent});  // from -100 to 100"),
                off: format!("{name}.stop();"),
                // Round 30: the title said that a press starts it and the next one stops it, and the lines let it run for a second.
                toggle: format!("is_on = !is_on;\n{name}.speed(if is_on {{ {percent} }} else {{ 0 }});  // from -100 to 100"),
                said: format!("the {name} runs {how}"),
                is_slow: false,
            }
        }
        Thing::Stamp => {
            draft.say("The time is counted from the start of the board. For the time of day it needs a clock: a DS3231, or the network.");
            let what = if what_it_was.is_empty() { "now" } else { what_it_was };
            once(format!("println!(\"{{}} s after the start: {what}\", milsec() / 1000);"), "it writes the time down")
        }
        Thing::Dim { is_own, is_more, percent } => {
            let light = if *is_own {
                draft.take_at("let mut lamp = Light::at({1});", "LED", "LED", false, &[], deed.pin);
                "lamp"
            } else {
                draft.say("The light is the one on the board.");
                "board.led"
            };
            let (now, else_so) = if *is_more { (100, 15) } else { (15, 100) };
            let name = if *is_own { "the LED" } else { "the light" };
            if let Some(percent) = percent {
                return Lines {
                    on: format!("{light}.brightness({percent});  // from 0 to 100"),
                    off: format!("{light}.off();"),
                    toggle: String::new(),
                    said: format!("{name} shines at {percent} percent"),
                    is_slow: false,
                };
            }
            Lines {
                on: format!("{light}.brightness({now});  // from 0 to 100"),
                off: format!("{light}.brightness({else_so});"),
                toggle: String::new(),
                said: format!("{name} is {}", if *is_more { "brighter" } else { "dimmer" }),
                is_slow: false,
            }
        }
        Thing::Unnamed => {
            draft.say("What is to go on you did not say, so the light of the board stands in for it.");
            switch("board.led", "on", "off", if is_off { "the light goes off" } else { "the light goes on" })
        }
        Thing::Pin { .. } => {
            draft.take_at("let mut output = board.output({1});", "", "", false, &[], deed.pin);
            draft.say("A pin gives 3.3 volts and a few milliamps: enough for an LED with its resistor, and too little for a motor or the coil of a relay.");
            switch("output", "high", "low", if is_off { "the pin goes low" } else { "the pin goes high" })
        }
        Thing::Servo { opens, angle } => {
            draft.take_at("let mut servo = Servo::new({1});", "servo", "servo", false, &[], deed.pin);
            draft.say(&if opens.starts_with("servo") {
                format!("The servo goes to {angle} degrees and back to 0: put in your own two angles.")
            } else {
                format!("A servo moves the {opens}: {angle} degrees is open here, and 0 is shut.")
            });
            let said = match (opens.starts_with("servo"), is_off) {
                // 90 degrees stand there where nobody names an angle.
                (true, _) if *angle != 90 => format!("the servo turns to {angle} degrees"),
                (true, _) => "the servo turns".to_string(),
                (false, is_shut) => {
                    let verb = if is_shut { "shut" } else { "open" };
                    format!("the {opens} {verb}{}", if opens.ends_with('s') { "" } else { "s" })
                }
            };
            Lines { on: format!("servo.turn_to({angle}, 500);"), off: "servo.turn_to(0, 500);".into(), toggle: String::new(), said, is_slow: false }
        }
        Thing::Stepper { angle } => {
            draft.take("let mut stepper = Stepper::new([{1}, {2}, {3}, {4}]);", "stepper motor", "stepper", false);
            draft.say(&format!("It turns {angle} degrees each time. A minus before the number turns it back."));
            let turn = format!("stepper.turn({angle});");
            let turns = if count.unwrap_or(1) > 1 { repeated(&format!("{turn}\nwait_ms(500);"), count.unwrap_or(1)) } else { turn };
            once(joined(&[turns.trim_end().into(), "stepper.release();  // off, so that it stays cool".into()]), "the stepper turns")
        }
        Thing::Restart => {
            draft.say("The program begins again at its first line, and what was in its variables is lost.");
            once("restart();".into(), "the board restarts")
        }
        Thing::Print if draft.is_any_data && draft.text.is_none() && what_it_was.is_empty() => {
            draft.say("What data you did not say: put your own value in the place of milsec, which counts the time since the start.");
            once("println!(\"{} ms since the start\", milsec());".into(), "it tells the computer")
        }
        Thing::Print if draft.hears_lines => once("println!(\"you typed {}\", line);".into(), "the board says it back"),
        Thing::Print => {
            if draft.is_for_a_phone {
                draft.say("This tells the computer. To reach a phone the board needs Wi-Fi and a service in between: the note below says how.");
                draft.notes.push("phone-message");
            }
            if draft.is_into_a_file {
                let file = pieces().place.iter().find(|place| place.name == "into a file");
                draft.say(file.map_or("", |place| place.told.as_str()));
            }
            let text = draft.text.clone().unwrap_or_else(|| if what_it_was.is_empty() { "hello".into() } else { what_it_was.into() });
            let line = format!("println!(\"{text}\");");
            // "Every 4 seconds 5 times" is five lines in all, and then it is over.
            let many = if times.every.is_some() { 1 } else { count.unwrap_or(1) };
            once(if many > 1 { repeated(&format!("{line}\nwait_ms(500);"), many) } else { line }, "it tells the computer")
        }
        Thing::Fade { is_own } => {
            let light = if *is_own {
                draft.take_at("let mut lamp = Light::at({1});", "LED", "LED", false, &[], deed.pin);
                "lamp"
            } else {
                draft.say("The light is the one on the board.");
                "board.led"
            };
            draft.say("A step every 15 ms makes one second and a half from dark to bright. A larger number is slower.");
            let steps = |range: &str, share: &str| format!("for step in {range} {{\n    {light}.brightness({share});\n    wait_ms(15);\n}}");
            let name = if *is_own { "the LED" } else { "the light" };
            Lines {
                on: steps("0..=100", "step"),
                off: steps("(0..=100).rev()", "step"),
                toggle: format!("is_on = !is_on;\n{}", steps("0..=100", "if is_on { step } else { 100 - step }")),
                said: format!("{name} fades {}", if is_off { "out" } else { "in" }),
                is_slow: true,
            }
        }
        Thing::Shown { place } => {
            let place = &pieces().place[*place];
            draft.take(&place.setup, &place.part, &place.short, place.bus);
            draft.say(&place.told);
            // A line of an LCD has 16 letters.
            let of_itself = if what_it_was.is_empty() { "Hello" } else if draft.sign.is_empty() { what_it_was } else { draft.sign };
            let text = draft.text.clone().unwrap_or_else(|| if of_itself.len() <= 16 { capital(of_itself) } else { "WARNING".into() });
            // Beside something that a press switches on and off, the text comes and goes with it.
            let toggle = if draft.is_beside { format!("is_on = !is_on;\nscreen.clear();\nif is_on {{\n    screen.print(\"{text}\");\n}}") } else { String::new() };
            Lines {
                on: format!("screen.go_to(0, 0);\nscreen.print(\"{text}\");"),
                off: "screen.clear();".into(),
                toggle,
                said: format!("it says so {}", place.name),
                is_slow: true,
            }
        }
    }
}

/// The number at which it has ended: the limit, moved by the gap. "Above 10" with a gap of 50 would end below -40, and no reading is
/// less than nothing, so for a small limit it is the half of it.
fn back_of(limit: i32, gap: i32) -> i32 {
    if gap < 0 && limit > 0 && limit + gap <= 0 { (limit / 2).max(1) } else { limit + gap }
}

/// Two waits in a row are one: what a flash waits at its end, and the rest until the next.
fn waits_joined(code: &str) -> String {
    let waited = |line: &str| line.trim_start().strip_prefix("wait_ms(")?.strip_suffix(");")?.replace('_', "").parse::<u32>().ok();
    let set_in = |line: &str| line.len() - line.trim_start().len();
    let mut lines: Vec<String> = Vec::new();
    for line in code.lines() {
        // A whole minute stays one: "60_200" helps nobody.
        let both = lines.last().filter(|last| set_in(last) == set_in(line)).and_then(|last| Some(waited(last)? + waited(line)?)).filter(|both| *both < 10_000);
        match both {
            Some(both) => {
                lines.pop();
                lines.push(format!("{}{}", " ".repeat(set_in(line)), wait(both)));
            }
            None => lines.push(line.to_string()),
        }
    }
    lines.join("\n")
}

/// The setup of a cause where nothing is put into its last value any more: what waits for a change, and then goes on.
fn as_it_stood(setup: &str) -> String {
    setup.replace("let mut last = ", "let last = ")
}

/// "If let Some(line) = heard()", where nobody looks at the line.
fn without_the_line(test: &str) -> String {
    test.replace("Some(line)", "Some(_)")
}

/// The two halves of a title: "When it is dark, the pump runs".
fn capital(said: &str) -> String {
    let mut letters = said.chars();
    letters.next().map(|first| first.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default()
}

/// The program of a wish, its title, and the line she says over it.
struct Made {
    title: String,
    voice: &'static str,
    code: String,
    lesson: &'static str,
}

/// What goes on and off, and so can do it several times.
fn runs_in_rounds(deed: &Deed) -> bool {
    let is_so = matches!(deed.thing, Thing::Switched(_) | Thing::Light { .. } | Thing::Servo { .. } | Thing::Pin { .. } | Thing::Speed { .. } | Thing::Color { .. } | Thing::Strip { .. });
    is_so && deed.act == Act::On
}

fn made(wish: &Wish, draft: &mut Draft) -> Option<Made> {
    let Wish { caused, deeds, times, at_the_start, is_to_stay, is_an_alarm, is_a_blink } = wish;
    let acts_only = deeds.iter().all(|deed| deed.act == Act::Once);
    // "Beep 3 times and wait 10 seconds": a rest behind it, and no length of the beep.
    let rest_behind = times.lasts.filter(|_| times.is_a_rest && acts_only);
    let times = &Times { lasts: times.lasts.filter(|_| rest_behind.is_none()), ..*times };
    let is_off = deeds.iter().any(|deed| deed.act == Act::Off);
    let is_mixed = !acts_only && deeds.iter().any(|deed| deed.act == Act::Once);
    // "Print for 5 seconds" means something else, and so does a fan that runs for a while and beeps. A stepper turns as far as it was told.
    let has_its_own_end = |deed: &Deed| matches!(deed.thing, Thing::Print | Thing::Tune | Thing::Restart | Thing::Stamp | Thing::NextColor { .. } | Thing::Stepper { .. });
    // But a line to the computer is told at once, beside whatever goes on for a while.
    let is_told_beside = is_mixed && deeds.iter().all(|deed| deed.act != Act::Once || deed.thing == Thing::Print);
    let is_timeless = !is_told_beside && (is_mixed || deeds.iter().any(has_its_own_end));
    // "Three times daily" says how often, and a fan that runs three times is no fan that runs.
    // "Pulse the relay three times": on and off again, as often as that.
    let rounds = times.count.filter(|count| caused.is_none() && times.after.is_none() && (2..=50).contains(count) && deeds.iter().all(runs_in_rounds) && deeds.len() == 1);
    let is_one_each = deeds.iter().any(|deed| matches!(deed.thing, Thing::Stamp | Thing::NextColor { .. }));
    let is_counted_in_vain = times.count.is_some() && (!acts_only || is_one_each) && rounds.is_none();
    // "Stop the buzzer when": it is over by itself, and there is nothing to be stopped.
    let is_silent = deeds.iter().any(|deed| deed.thing == Thing::Buzzer && deed.act == Act::Off)
        // "The trigger pin of a sonar": a pin without its number is one of the sensor.
        || (caused.is_some() && deeds.iter().any(|deed| deed.thing == Thing::Pin { is_output: false } && deed.pin.is_none()));
    // What the flashes take of the time from one to the next. In ten seconds it makes no difference any more.
    let pace = deeds.iter().find_map(|deed| match deed.thing {
        Thing::Blink { pace, .. } => Some(pace),
        Thing::Strip { blinks, .. } => blinks,
        _ => None,
    });
    let taken = match pace {
        Some(pace) => 2 * half_of(pace, times)? * times.count.unwrap_or(1),
        None => 0,
    };
    let rest = |every: u32| if every < 10_000 { every.saturating_sub(taken) } else { every };
    // "A strobe light" goes on and off without a rest.
    let is_a_strobe = *is_a_blink && taken < 300;
    if *is_a_blink && !is_a_strobe {
        draft.say("How often you did not say: once a second stands here.");
    }
    // "Seven times, 40 ms on" is half of a rhythm, and the coach asks for the other half.
    let is_half_a_rhythm = times.count.is_some() && times.lasts.is_some() && acts_only;
    // What takes its time has no rhythm beside it, and nothing else that is done meanwhile.
    let takes_time = deeds.iter().any(|deed| matches!(deed.thing, Thing::Fade { .. } | Thing::Shown { .. }));
    // Round 30: a text on a display is there at once, and stands beside whatever else is done.
    let has_a_fade = deeds.iter().any(|deed| matches!(deed.thing, Thing::Fade { .. }));
    let is_too_much = takes_time && (times.every.is_some() || times.count.is_some()) || has_a_fade && deeds.len() > 1;
    if (is_off && deeds.len() > 1) || (times.lasts.is_some() && is_timeless) || is_counted_in_vain || is_silent || is_half_a_rhythm || is_too_much {
        return None;
    }
    let numbers = caused.as_ref().map(|caused| {
        let limit = caused.limit.unwrap_or(caused.cause.limit);
        (limit, caused.back.unwrap_or(back_of(limit, caused.cause.gap)), caused.upper.unwrap_or_default())
    });
    // A reading is never less than nothing, only degrees are. "Above 0" is no limit for it.
    let is_no_limit = caused.as_ref().is_some_and(|caused| !caused.cause.units.contains("degrees")) && numbers.is_some_and(|(_, back, _)| back < 0);
    if is_no_limit {
        return None;
    }
    let filled = |piece: &str| {
        let (limit, back, high) = numbers.unwrap_or_default();
        let thing = caused.as_ref().map_or("", |caused| caused.thing.as_str());
        piece.replace("{limit}", &limit.to_string()).replace("{back}", &back.to_string()).replace("{high}", &high.to_string()).replace("{thing}", thing)
    };
    let said = |caused: &Caused| {
        let said = filled(if caused.upper.is_some() { &caused.cause.said_within } else { &caused.cause.said });
        caused.held_for.map_or(said.clone(), |length| format!("{said} for {}", as_said(length)))
    };
    let said_of_it = caused.as_ref().map(said).unwrap_or_default();
    // A bell rings once when the door opens. An alarm goes on as long as it is open, and so does whatever is said of an open door.
    let is_a_bell = deeds.iter().all(|deed| matches!(deed.thing, Thing::Buzzer | Thing::Tune)) && !is_an_alarm && times.every.is_none() && times.count.is_none();
    let rings_once = is_a_bell && caused.as_ref().is_some_and(|caused| caused.is_a_moment && caused.held_for.is_none());
    if let Some(caused) = caused {
        draft.hears_lines = caused.cause.name == "typed";
        let seen = caused.seen();
        draft.wants_a_bus = draft.shows.is_some() || deeds.iter().any(|deed| matches!(deed.thing, Thing::Shown { place } if pieces().place[place].bus));
        draft.is_beside = deeds.len() > 1;
        draft.sign = &caused.cause.sign;
        draft.take_at(&seen.setup, &seen.part, &seen.short, caused.cause.bus, &caused.cause.legs, caused.pin);
        if seen.test == caused.cause.test {
            draft.say(&filled(&caused.cause.told));
        }
    }
    let lines: Vec<Lines> = deeds.iter().map(|deed| lines_of(deed, times, &said_of_it, draft)).collect();
    let on = joined(&lines.iter().map(|line| line.on.clone()).collect::<Vec<_>>());
    let off = joined(&lines.iter().map(|line| line.off.clone()).collect::<Vec<_>>());
    // Round 30: "the light goes on 5 seconds after the press".
    let (on, waits) = match times.after.filter(|_| caused.is_some()) {
        Some(after) => (joined(&[wait(after), on]), format!(" after {}", as_said(after))),
        None => (on, String::new()),
    };
    let on = joined(&[on, rest_behind.map(wait).unwrap_or_default()]);
    let rested = rest_behind.map(|length| format!(", and then it waits {}", as_said(length))).unwrap_or_default();
    let all_said: Vec<&str> = lines.iter().map(|line| line.said.as_str()).collect();
    // Of three things only the last has an "and": "the servo turns, the light goes on, and it beeps".
    let does = match all_said.split_last() {
        Some((last, before)) if before.len() > 1 => format!("{}, and {last}", before.join(", ")),
        _ => all_said.join(", and "),
    };
    // What a press switches on, the next press switches off. And "toggle the relay when the pin is high" changes it once each time.
    // But dark comes and goes, and so does a switch: "toggle the relay when it is dark" is one that is on for as long as it is dark.
    let is_of_a_moment = caused.as_ref().is_some_and(|caused| caused.cause.kind == Kind::Moment);
    let comes_and_goes = caused.as_ref().is_some_and(|caused| caused.cause.kind == Kind::Level || caused.cause.name.starts_with("switch"));
    // A knob changes many times while a hand is on it, so it is no switch: what it sets off goes on for a second.
    let is_touched = caused.as_ref().is_some_and(|caused| caused.cause.name.ends_with("-changes") || caused.cause.name == "knob-moves");
    // "Toggle the relay for 5 seconds" is one that is on for so long.
    let is_a_change = caused.is_some() && !is_of_a_moment && !comes_and_goes && times.lasts.is_none() && deeds.iter().any(|deed| deed.act == Act::Toggle) && lines.iter().all(|line| !line.toggle.is_empty());
    // "Wait 5 seconds and then toggle it": the wait had stood in the title and not in the lines.
    let at_first = times.after.map(wait).unwrap_or_default();
    let is_a_toggle = is_a_change || (is_of_a_moment && times.lasts.is_none() && !is_off && !is_touched);
    let does = if is_a_toggle {
        does.replace(" goes on", " goes on or off").replace(" goes high", " changes").replace(" runs", " starts or stops").replace(" fades in", " fades in or out")
    } else {
        does
    };
    let is_slow = lines.iter().any(|line| line.is_slow);
    // What has no toggle of its own, as a motor with a speed, remembers whether it is on.
    let keeps_its_state = lines.iter().any(|line| line.toggle.contains("is_on = !is_on"));
    // Something that is over by itself has its length in its own lines.
    let then_off = |length: u32| if acts_only { on.clone() } else { joined(&[on.clone(), wait(length), off.clone()]) };
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    let setup = |more: &str, draft: &Draft| {
        let mut lines = draft.setup.clone();
        if !more.is_empty() {
            lines.push(more.to_string());
        }
        lines
    };
    let counted = times.count.filter(|_| acts_only).map(|count| format!(" {count} times").replace(" 1 times", " once")).unwrap_or_default();
    if is_a_strobe {
        let mut code = setup("", draft);
        code.push(looped(&on));
        return Some(Made { title: format!("{} fast", capital(&does)), voice: "wish-time", code: code.join("\n"), lesson: "time-and-printing" });
    }
    let Some(Caused { cause, upper, held_for, .. }) = caused else {
        // "The fan every 20 minutes" does not say for how long, and nobody means the half of the time.
        let is_a_run = deeds.iter().any(|deed| deed.act == Act::On);
        let lasts = times.lasts.or_else(|| times.every.filter(|_| is_a_run).map(|every| (every / 5).clamp(200, 5000)));
        if let (Some(lasts), None, Some(_)) = (lasts, times.lasts, times.every) {
            draft.say(&format!("For how long you did not say: {} stand here.", as_said(lasts)));
        }
        if is_off {
            return None;
        }
        if let Some(count) = rounds {
            let length = times.lasts.unwrap_or(1000);
            if times.lasts.is_none() {
                draft.say("For how long each time you did not say: 1 second stands here.");
            }
            let round = format!("for _ in 0..{count} {{\n{}}}", moved_in(&joined(&[on.clone(), wait(length), off.clone(), wait(length)]), 1));
            let (body, title) = match times.every {
                Some(every) => (looped(&joined(&[round, wait(every)])), format!("Every {}, {does} {count} times", as_said(every)).replace("Every 1 ", "Every ")),
                None => (round, format!("{} {count} times", capital(&does))),
            };
            let mut code = setup("", draft);
            code.push(body);
            return Some(Made { title, voice: "wish-time", code: code.join("\n"), lesson: "time-and-printing" });
        }
        // It begins again by itself behind each restart, so there is nothing to go round.
        if deeds.iter().any(|deed| deed.thing == Thing::Restart) {
            let length = times.every.or(times.after)?;
            let title = format!("{} {}, {does}", if times.every.is_some() { "Every" } else { "After" }, as_said(length)).replace("Every 1 ", "Every ");
            let mut code = setup("", draft);
            code.push(joined(&[wait(length), on]));
            return Some(Made { title, voice: "wish-time", code: code.join("\n"), lesson: "time-and-printing" });
        }
        let (body, title) = match (times.every, times.after, lasts) {
            (Some(every), None, Some(lasts)) if lasts < every => (looped(&joined(&[then_off(lasts), wait(every - lasts)])), format!("Every {}, {does} for {}", as_said(every), as_said(lasts))),
            (Some(every), None, None) if times.count.is_some() && deeds.iter().all(|deed| deed.thing == Thing::Print) => {
                let count = times.count.unwrap_or(1);
                let body = format!("for _ in 0..{count} {{\n{}}}", moved_in(&joined(&[on.clone(), wait(every)]), 1));
                (body, format!("Every {}, {does}, {count} times in all", as_said(every)))
            }
            (Some(every), None, None) if acts_only => (looped(&joined(&[on.clone(), wait(rest(every))])), format!("Every {}, {does}{counted}", as_said(every))),
            (Some(every), None, None) => {
                let mut title = format!("Every {}, {does} to and fro", as_said(every));
                for (long, short) in [("goes high to and", "changes"), ("goes on to and", "goes on or off"), ("runs to and", "runs or stops"), ("opens to and", "opens or shuts")] {
                    title = title.replace(&format!("{long} fro"), short);
                }
                (looped(&joined(&[on.clone(), wait(every), off.clone(), wait(every)])), title)
            }
            (None, None, Some(lasts)) => (then_off(lasts), format!("{} for {}", capital(&does), as_said(lasts))),
            (None, Some(after), Some(lasts)) => (joined(&[wait(after), then_off(lasts)]), format!("After {}, {does} for {}", as_said(after), as_said(lasts))),
            (None, Some(after), None) => (joined(&[wait(after), on.clone()]), format!("After {}, {does}{counted}", as_said(after))),
            (None, None, None) if *is_to_stay => (on.clone(), capital(&does)),
            (None, None, None) if *at_the_start => (on.clone(), format!("At the start, {does}{counted}")),
            (None, None, None) if times.count.is_some() => (on.clone(), format!("{}{counted}", capital(&does))),
            _ => return None,
        };
        let title = title.replace("Every 1 ", "Every ");
        let mut code = setup("", draft);
        code.push(body);
        let (voice, lesson) = if *is_to_stay { ("wish-set", "pins-by-number") } else { ("wish-time", "time-and-printing") };
        return Some(Made { title, voice, code: code.join("\n"), lesson });
    };
    // "Beep every 2 seconds while the door is open" is a rhythm. "Every hour when it is dark" is two wishes.
    let has_a_rhythm = times.every.is_some() && acts_only && cause.kind != Kind::Moment;
    // No sensor that takes two seconds for a number is read every 40 ms.
    let is_too_fast = times.every.is_some_and(|every| every.saturating_mul(4) < cause.look);
    if (times.every.is_some() && !has_a_rhythm) || is_too_fast || (times.after.is_some() && (is_off || times.every.is_some())) {
        return None;
    }
    // Between two limits it is so or it is not, like a door that is open.
    let kind = if upper.is_some() { Kind::State } else { cause.kind };
    let test_of_it = caused.as_ref().map(|caused| caused.seen().test).unwrap_or_default();
    let mut test = filled(if upper.is_some() { &cause.within } else { &test_of_it });
    if !deeds.iter().any(|deed| deed.thing == Thing::Print) {
        test = without_the_line(&test);
    }
    let (over, mut read) = (filled(&cause.over), cause.read.clone());
    // Round 30: the number that it looks at stands on a display as well.
    let mut there = String::new();
    if let Some(place) = draft.shows.map(|at| &pieces().place[at]) {
        if !cause.read_shown.is_empty() {
            if upper.is_some() || caused.as_ref().is_some_and(|caused| caused.pin.is_some()) {
                return None;
            }
            read = cause.read_shown.clone();
            test = filled(&cause.test_shown);
        }
        draft.setup.insert(0, "use core::fmt::Write;  // for write!, which puts a number into the text".into());
        draft.take(&place.setup, &place.part, &place.short, place.bus);
        draft.say(&place.told);
        read = joined(&[read, place.write.replace("{text}", &cause.shown).replace("{value}", &cause.value)]);
        there = format!(", with the number {}", place.name);
    }
    if let Some(back) = caused.as_ref().and_then(|caused| caused.back) {
        there = format!(", and off again {} {back}{there}", if cause.gap < 0 { "below" } else { "above" });
    }
    let mut before = String::new();
    if let Some(length) = held_for {
        before = "let mut since = milsec();".into();
        read = joined(&[read, format!("if {} {{\n    since = milsec();  // it is not so: the time begins anew\n}}", not(&test))]);
        test = format!("milsec() - since > {}", counted_out(*length));
    }
    // While it is so, a beep comes again and again. A line to the computer, or a beep that is counted, comes once.
    // Round 30: and so does a stepper. It had turned on and on for as long as it was dark.
    let is_told_once = rings_once || deeds.iter().any(|deed| matches!(deed.thing, Thing::Print | Thing::Restart | Thing::Stamp | Thing::NextColor { .. } | Thing::Stepper { .. } | Thing::Tune));
    let comes_again = has_a_rhythm || (acts_only && times.count.is_none() && !is_told_once);
    let choice = match kind {
        Kind::Moment => {
            let body = if let Some(lasts) = times.lasts {
                then_off(lasts)
            } else if acts_only {
                on.clone()
            } else if is_off {
                before = joined(&[before, on.clone()]);
                off.clone()
            } else if is_touched {
                draft.say("It goes on for a second each time: change the 1000 for another while.");
                then_off(1000)
            } else if deeds.iter().any(|deed| matches!(deed.thing, Thing::Color { .. } | Thing::Dim { .. })) {
                // It has turned red, and red it stays.
                on.clone()
            } else if lines.iter().any(|line| line.toggle.is_empty() && !line.off.is_empty()) {
                then_off(if takes_time { 3000 } else { 1000 })
            } else {
                if keeps_its_state {
                    before = joined(&[before, "let mut is_on = false;".into()]);
                }
                draft.say("The first time switches it on, and the next time off.");
                let changes = lines.iter().map(|line| if line.toggle.is_empty() { line.on.clone() } else { line.toggle.clone() });
                joined(&std::iter::once(at_first).chain(changes).collect::<Vec<_>>())
            };
            // Behind a restart nothing is done any more.
            let after = if deeds.iter().any(|deed| deed.thing == Thing::Restart) { String::new() } else { cause.after.clone() };
            format!("if {test} {{\n{}}}", moved_in(&joined(&[body, after]), 1))
        }
        Kind::State | Kind::Level if is_a_change => {
            let change = joined(&std::iter::once(at_first).chain(lines.iter().map(|line| line.toggle.clone())).collect::<Vec<_>>());
            before = joined(&[before, if keeps_its_state { "let mut is_on = false;".into() } else { String::new() }, "let mut was_so = false;".into()]);
            if kind == Kind::State {
                format!("let is_so = {test};\nif is_so && !was_so {{  // it has just begun\n{}}}\nwas_so = is_so;", moved_in(&change, 1))
            } else {
                format!("if {test} && !was_so {{  // it has just begun\n{}    was_so = true;\n}} else if {over} {{\n    was_so = false;\n}}", moved_in(&change, 1))
            }
        }
        Kind::State | Kind::Level if is_slow && times.lasts.is_none() => {
            let (so, else_so) = if is_off { (off.clone(), on.clone()) } else { (on.clone(), off.clone()) };
            // What goes out when it is so has to be there before.
            before = joined(&[before, if is_off { on.clone() } else { String::new() }, "let mut was_so = false;".into()]);
            if kind == Kind::State {
                format!(
                    "let is_so = {test};\nif is_so && !was_so {{\n{}}} else if !is_so && was_so {{\n{}}}\nwas_so = is_so;",
                    moved_in(&so, 1),
                    moved_in(&else_so, 1)
                )
            } else {
                format!(
                    "if {test} && !was_so {{\n{}    was_so = true;\n}} else if {over} && was_so {{\n{}    was_so = false;\n}}",
                    moved_in(&so, 1),
                    moved_in(&else_so, 1)
                )
            }
        }
        Kind::State | Kind::Level if acts_only && comes_again => format!("if {test} {{\n{}}}", moved_in(&on, 1)),
        Kind::State if acts_only => {
            before = joined(&[before, "let mut was_so = false;".into()]);
            format!("let is_so = {test};\nif is_so && !was_so {{  // it has just begun\n{}}}\nwas_so = is_so;", moved_in(&on, 1))
        }
        Kind::Level if acts_only => {
            before = joined(&[before, "let mut has_told = false;".into()]);
            format!("if {test} && !has_told {{\n{}    has_told = true;\n}} else if {over} {{\n    has_told = false;\n}}", moved_in(&on, 1))
        }
        // Round 30: "for a minute when the lid is shut": a lid stays shut, and the light goes on once, when it begins.
        Kind::State if times.lasts.is_some() && !is_off && is_in(&cause.name, "door shut switch switch-open magnet magnet-gone pin-high pin-low") => {
            before = joined(&[before, "let mut was_so = false;".into()]);
            let once = joined(&[on.clone(), times.lasts.map(wait).unwrap_or_default(), off.clone()]);
            format!("let is_so = {test};\nif is_so && !was_so {{  // it has just begun\n{}}}\nwas_so = is_so;", moved_in(&once, 1))
        }
        Kind::State => {
            let (so, else_so) = if is_off { (off.clone(), on.clone()) } else { (on.clone(), off.clone()) };
            let so = joined(&[so, times.lasts.map(wait).unwrap_or_default()]);
            format!("if {test} {{\n{}}} else {{\n{}}}", moved_in(&so, 1), moved_in(&else_so, 1))
        }
        Kind::Level => {
            let (so, else_so) = if is_off { (off.clone(), on.clone()) } else { (on.clone(), off.clone()) };
            match times.lasts {
                Some(lasts) => format!("if {test} {{\n{}}}", moved_in(&joined(&[so, wait(lasts), else_so]), 1)),
                None => format!("if {test} {{\n{}}} else if {over} {{\n{}}}", moved_in(&so, 1), moved_in(&else_so, 1)),
            }
        }
    };
    let look = match times.every {
        Some(every) if cause.look >= 2000 => {
            if every < cause.look {
                draft.say(&format!("The sensor has a new number every {} at most, so it goes by that.", as_said(cause.look)));
            }
            every.max(cause.look)
        }
        Some(every) => every,
        None if comes_again && kind != Kind::Moment => cause.look.max(300),
        None => cause.look,
    };
    // A sensor that did not answer is asked again behind the wait, so the wait comes first.
    let pause = wait(if has_a_rhythm { rest(look).max(10) } else { look });
    let body = if read.contains("continue") { joined(&[pause, read, choice]) } else { joined(&[read, choice, pause]) };
    let mut code = setup(&before, draft);
    code.push(looped(&body));
    let lasts = times.lasts.map(|lasts| format!(" for {}", as_said(lasts))).unwrap_or_default();
    let every = times.every.map(|_| format!(" every {}", as_said(look)).replace("every 1 ", "every ")).unwrap_or_default();
    // Only what is switched on and off again has two limits to speak of.
    let has_two_limits = kind == Kind::Level && !comes_again && times.lasts.is_none();
    let voice = match kind {
        Kind::Moment => "wish-moment",
        Kind::Level if has_two_limits => "wish-level",
        Kind::State | Kind::Level => "wish-state",
    };
    let said_of_it = if rings_once { said_of_it.replace(" is open", " opens").replace(" is shut", " shuts") } else { said_of_it };
    let tells_too = does.strip_suffix(", and it tells the computer").filter(|_| is_told_beside && !lasts.is_empty());
    let title = match tells_too {
        Some(does) => format!("When {said_of_it}, {does}{lasts}{waits}, and it tells the computer{there}"),
        None => format!("When {said_of_it}, {does}{lasts}{waits}{counted}{every}{rested}{there}"),
    };
    Some(Made { title, voice, code: code.join("\n"), lesson: &cause.lesson })
}

const SHOWS: &str = "show shows display displays print prints read reads reading sample samples sampling poll measure measures see put output log check readings send sends report reports \
    monitor plot plots draw draws watch update tell stream streams write writes sense senses";
const OF_A_READING: &str = "value values number numbers data sensor sensors live current on to screen of from as at with using over via letters digits pin pins module unit \
    input inputs both";
/// With one of these a part that is named by its own name is to be used: "setup a soil moisture sensor", "get the angle from the gyroscope".
const USES: &str = "get gets setup use uses using try test connect start work works";
const LARGE: &str = "big large huge bigger larger giant";

/// A reading, the place where it is shown, and how.
struct Shown {
    reading: &'static Reading,
    place: &'static Place,
    times: Times,
    is_large: bool,
    /// The pin that the wish names for the sensor.
    pin: Option<u8>,
    /// "Read the sensor once": it does not go round again.
    is_once: bool,
    /// "A random number between 1 and 6."
    range: Option<(u32, u32)>,
}

/// Takes "between 1 and 6", "from 1 to 6" out of the words.
fn bounds_in(words: &mut Vec<String>) -> Option<(u32, u32)> {
    let at = words.windows(3).position(|three| number(&three[0]).is_some() && is_in(&three[1], "and to") && number(&three[2]).is_some())?;
    let whole = |word: &str| number(word).filter(|value| value.fract() == 0.0 && (0.0..=1_000_000.0).contains(value)).map(|value| value as u32);
    let (low, high) = (whole(&words[at])?, whole(&words[at + 2])?);
    let from = at - usize::from(at > 0 && is_in(&words[at - 1], "between from"));
    words.drain(from..at + 3);
    (low < high).then_some((low, high))
}

/// Four digits show no text, and a plotter wants numbers. A GPS module has the serial port of the board for itself.
fn goes_there(reading: &Reading, place: &Place) -> bool {
    let has_a_form = !(place.write.contains("{digits}") && reading.digits.is_empty()) && !(place.write.contains("{plot}") && reading.plot.is_empty());
    has_a_form && !(reading.setup.contains("board.serial(") && place.setup.contains("board.serial("))
}

/// What is to be read and where it is to be shown, where every word of it is known.
fn reading_in(question: &str) -> Option<Shown> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut words = words_in(question);
    if words.len() > 24 || has(REFUSED, &words) || has("when while", &words) || words.first().is_some_and(|first| is_in(first, "is are will was has my")) {
        return None;
    }
    let times = take_times(&mut words)?;
    let is_once = times.count == Some(1);
    if times.lasts.is_some() || times.after.is_some() || (times.count.is_some() && !is_once) || (is_once && times.every.is_some()) {
        return None;
    }
    let range = if has("random randomly", &words) { bounds_in(&mut words) } else { None };
    let (words, pin) = pinned::apart(&words)?;
    let text = text_in(question);
    // "How far can I send" asks for a number, and "show how far the wall is" for a program.
    if words.first().is_some_and(|first| first == "how") && words.get(1).is_some_and(|second| is_in(second, "far long many often big fast come will")) {
        return None;
    }
    // "Tell it that the temperature is a number", "how to tell it is time": something is said of it, and it is not to be seen.
    if words.windows(2).any(|pair| pair[0] == "is" && is_in(&pair[1], "a an time")) {
        return None;
    }
    // "Set the time" is another wish than to see it. And "send infrared codes" wants a light that nobody sees, and no cable.
    let goes_through_the_air = has("send sends sending transmit", &words) && has("infrared ir", &words) && !has("serial monitor computer uart tab pc laptop", &words);
    if has("set", &words) || goes_through_the_air {
        return None;
    }
    let is_large = has(LARGE, &words);
    let place = pieces().place.iter().find(|place| is_said(&place.ways, &words) && (place.name != "in the Serial tab" || !has("oled lcd screen plotter plot graph chart curve file csv excel uart", &words)));
    // To save something is to keep it, and what stands in the Serial tab is gone with the window.
    const SAVES: &str = "save saves saved store stores record append";
    let is_a_file = place.is_some_and(|place| place.name == "into a file");
    if has(SAVES, &words) && !is_a_file {
        return None;
    }
    let names_one = |reading: &&Reading| has(&reading.sensors, &words);
    let is_half_of_it = |reading: &Reading| {
        let gives_both = reading.name == "the temperature and the humidity" && reading.part == "DHT22";
        gives_both && has("temperature temp heat", &words) != has("humidity hum", &words)
    };
    // "Get the text from the serial port": it comes from there.
    if comes_from_the_computer(&words) && place.is_some_and(|place| place.name == "in the Serial tab") {
        return None;
    }
    let fits = |reading: &&Reading| {
        is_said(&reading.ways, &words)
            && !is_half_of_it(reading)
            && words.iter().all(|word| {
                is_in(word, ASK)
                    || is_in(word, SHOWS)
                    || is_in(word, OF_A_READING)
                    || is_in(word, LARGE)
                    || belongs(word, &reading.ways, &reading.beside)
                    || is_in(word, &reading.sensors)
                    || place.is_some_and(|place| belongs(word, &place.ways, &place.beside) || (!place.part.is_empty() && is_in(word, "connect hook i2c")))
                    || (is_a_file && is_in(word, SAVES))
                    // "The number 42" is the text itself.
                    || (reading.name == "a text" && number(word).is_some() && text.is_some())
                    || (is_in(word, USES) && has(&reading.sensors, &words))
            })
    };
    let reading = pieces().reading.iter().filter(fits).find(names_one).or_else(|| pieces().reading.iter().filter(|reading| !reading.by_name).find(fits));
    // "Connect the display to the i2c pins", "turn on the screen": what it shall show nobody says, and a word on it proves the wires.
    let is_a_bare_display = || {
        const SETS_IT_UP: &str = "connect hook wire turn on start setup use pins i2c to the test try work works module display screen";
        let place = place.filter(|place| place.name == "on the OLED" || place.name == "on the LCD")?;
        let is_known = words.iter().all(|word| is_in(word, ASK) || is_in(word, SETS_IT_UP) || belongs(word, &place.ways, &place.beside));
        let is_a_start = has("connect hook turn start setup test try", &words) && !has("how off", &words);
        (is_known && is_a_start).then(|| pieces().reading.iter().find(|reading| reading.name == "a text")).flatten()
    };
    let reading = reading.or_else(is_a_bare_display)?;
    // "Print a number on the screen": which one, nobody says, and one that counts shows how it is done.
    let is_any_number = reading.name == "a text" && text.is_none() && has("number numbers", &words) && place.is_some_and(|place| !place.part.is_empty());
    let reading = if is_any_number { pieces().reading.iter().find(|reading| reading.name == "a count")? } else { reading };
    // "Connect the sensor", "show me the sensor pin": which sensor it is has to be said before it has wires.
    let wants_its_wires = has("connect connects connecting hook wire wires wiring", &words) && place.is_none();
    if reading.name == "the sensor" && wants_its_wires {
        return None;
    }
    // Who asks how a button is read gets the note about it, and "print the button state" is a wish.
    // "The number of button presses" wants them counted.
    if reading.name == "the button" && has("how number numbers count many times data", &words) {
        return None;
    }
    // "Temperature" alone is no wish yet. "DHT22 with an oled" is one.
    let is_a_curve = place.is_some_and(|place| place.write.contains("{plot}"));
    let has_a_display = place.is_some_and(|place| !place.part.is_empty());
    let counts_up = reading.name == "the seconds" || reading.name == "a count";
    let is_a_wish = has(SHOWS, &words) || is_a_curve || (has_a_display && (names_one(&reading) || reading.name == "a text")) || (has(USES, &words) && names_one(&reading))
        // "Count up by one every second."
        || (counts_up && has("count counting", &words));
    // "Print the value" may be the value of a variable. With a sensor, or a place where it goes, it is one that is measured.
    if reading.name == "the sensor" && !has("sensor sensors", &words) && place.is_none() {
        return None;
    }
    // "Show me a timer" asks for something else than a number that counts up on a display.
    if counts_up && place.is_none() && !has("up seconds", &words) {
        return None;
    }
    // "Output a voltage" is the other direction.
    if reading.name == "the voltage" && has("output outputs", &words) && !has("read reads measure value show print", &words) {
        return None;
    }
    // "Can I use I2C for the display" asks what goes together, and "can I use the display for the temperature" wants it.
    if has("i2c", &words) && has(USES, &words) && words.first().is_some_and(|first| is_in(first, "can could should must do does may")) {
        return None;
    }
    // "Can it see the sensor" asks whether it answers, and not for its numbers.
    if reading.name == "the sensor" && times.every.is_none() && !has("read reads reading readings print prints show shows display value values data number numbers output log plot graph chart curve send", &words) {
        return None;
    }
    let is_named = place.is_some();
    let place = place.or_else(|| pieces().place.first())?;
    // To print a text to the computer has a note of its own, and a curve is drawn in the window and on no display.
    let is_elsewhere = (reading.value.is_empty() && !is_named) || (place.write.contains("{plot}") && has("oled lcd tft", &words));
    if is_elsewhere {
        return None;
    }
    let fits_there = goes_there(reading, place);
    // "Make the text on the screen bigger" may be the text of this window.
    let is_of_the_window = is_large && reading.value.is_empty() && !has("oled lcd display", &words);
    if is_of_the_window {
        return None;
    }
    let is_too_large = is_large && (place.write_big.is_empty() || reading.value.contains(',') || (reading.value.is_empty() && reading.text.is_empty()));
    let has_its_pin = pin.is_none() || reading.name == "the button" || pinned::has_room_for_one(&reading.setup);
    (is_a_wish && fits_there && !is_too_large && has_its_pin).then_some(Shown { reading, place, times, is_large, pin, is_once, range })
}

fn shown_there(shown: &Shown, draft: &mut Draft) -> Made {
    let Shown { reading, place, times, is_large, pin, is_once, range } = shown;
    let write = if place.write.contains("{digits}") && !reading.on_digits.is_empty() {
        &reading.on_digits
    } else if place.name == "on the LCD" && !reading.on_lcd.is_empty() {
        &reading.on_lcd
    } else if *is_large {
        &place.write_big
    } else {
        &place.write
    };
    if write.contains("write!(") && !write.contains("println!(") {
        draft.setup.push("use core::fmt::Write;  // for write!, which puts a number into the text".into());
    }
    // A button at a pin that is named is another one than that of the board.
    let is_a_button = reading.name == "the button" && pin.is_some();
    draft.wants_a_bus = place.bus;
    draft.wants_a_port = place.setup.contains("(RX, TX");
    if is_a_button {
        draft.take_at("let mut button = Button::at({1});", "button", "button", false, &[], *pin);
    } else {
        draft.take_at(&reading.setup, &reading.part, &reading.short, reading.bus, &reading.legs, *pin);
        draft.say(&reading.told);
    }
    draft.take(&place.setup, &place.part, &place.short, place.bus);
    draft.say(&place.told);
    // A text that never changes is no value between two commas.
    let text = draft.text.clone().filter(|_| reading.value.is_empty()).unwrap_or_else(|| reading.text.clone());
    let write = if reading.value.is_empty() { write.replace(", {value}", "").replace("{value}", &format!("\"{text}\"")) } else { write.clone() };
    let write = write.replace("{text}", &text).replace("{plot}", &reading.plot).replace("{value}", &reading.value).replace("{digits}", &reading.digits);
    let is_plotted = place.name == "in the plotter";
    let pause = times.every.unwrap_or(if is_plotted { reading.look.min(100) } else { reading.look });
    // Some sensors want their time between two readings.
    let pause = if reading.look >= 2000 { pause.max(reading.look) } else { pause };
    if times.every.is_some_and(|every| every < pause) {
        draft.say(&format!("This sensor wants {} between two readings.", as_said(pause)));
    }
    let mut code = draft.setup.clone();
    if reading.value.is_empty() && !place.part.is_empty() {
        // It is written once, and stays.
        code.push(write);
    } else if reading.value.is_empty() {
        // Whoever opens the Serial tab a moment later sees it as well.
        code.push(format!("loop {{\n{}}}", moved_in(&joined(&[write, wait(times.every.unwrap_or(1000))]), 1)));
    } else {
        let (mut read, own_time) = (if is_a_button { reading.read.replace("board.button", "button") } else { reading.read.clone() }, reading.look);
        if let Some((low, high)) = range {
            read = format!("let number = {low} + random({});  // from {low} to {high}", high - low + 1);
        }
        // What counts the seconds counts one when it is over.
        let waits_first = read.contains("continue") || read.starts_with("count +=");
        let round = if *is_once {
            // A sensor that did not answer is asked again in its own time.
            let first = if read.contains("continue") { wait(own_time) } else { String::new() };
            [first, read, write, "break;  // once is enough".to_string()]
        } else if !waits_first {
            [String::new(), read, write, wait(pause)]
        } else if read.contains("continue") && (pause >= 10_000 || (own_time < 500 && pause > own_time)) {
            // One that did not answer is asked again in its own time, and not in an hour.
            [wait(own_time), read, write, wait(if pause < 600_000 { pause - own_time } else { pause })]
        } else {
            [wait(pause), read, write, String::new()]
        };
        code.push(format!("loop {{\n{}}}", moved_in(&joined(&round), 1)));
    }
    let every = times.every.map(|_| format!(", every {}", as_said(pause)).replace("every 1 ", "every ")).unwrap_or_default();
    let size = if *is_large { " in large letters" } else { "" };
    Made { title: format!("{} {}{size}{every}", capital(&reading.name), place.name), voice: if reading.value.is_empty() && !place.part.is_empty() { "wish-set" } else { "wish-reading" }, code: code.join("\n"), lesson: &reading.lesson }
}

/// Whether a note was written for this very wish: one of its own questions gets the same program, with the same numbers,
/// for they stand in the title, and its lines work with the same parts. Then the note is the answer, for it explains as well,
/// and what stands in it was looked at by itself. "Run the pump for 5 seconds" is a question of a note whose lines light a
/// lamp, and there the program is nearer. Where the program itself sends to the note, the note has the harder half.
pub(super) fn is_of_the_note(told: &Answer, note: &Note, board: &Board) -> bool {
    let is_sent_to = told.related.iter().any(|(title, _)| *title == note.title);
    let has_its_parts = || {
        let own = works_with(&note.more);
        works_with(&told.more).is_subset(&own)
    };
    (is_sent_to || has_its_parts()) && note.ask.split('|').any(|way| answer(way, board).is_some_and(|own| own.title == told.title))
}

/// What a program works with, by the words of the library: `Buzzer`, `output`, `heard`. The light of the board and one on a
/// pin are the same here, and so are the two kinds of a button and of an input.
fn works_with(code: &str) -> BTreeSet<&str> {
    const SAME: [(&str, &str); 4] = [("led", "Light"), ("button", "Button"), ("input_pullup", "input"), ("input_pulldown", "input")];
    let is_of_a_name = |letter: char| letter.is_alphanumeric() || letter == '_';
    let kinds = code.match_indices("::").map(|(at, _)| code[..at].rsplit(|letter| !is_of_a_name(letter)).next().unwrap_or(""));
    let kinds = kinds.filter(|name| name.starts_with(|letter: char| letter.is_ascii_uppercase()) && *name != "Every");
    let of_the_board = code.match_indices("board.").map(|(at, found)| code[at + found.len()..].split(|letter| !is_of_a_name(letter)).next().unwrap_or(""));
    let hears = code.contains("heard()").then_some("heard");
    let all = kinds.chain(of_the_board.filter(|name| *name != "pin")).chain(hears);
    all.map(|name| SAME.iter().find(|(one, _)| *one == name).map_or(name, |(_, same)| *same)).collect()
}

/// "Build a music box that plays a tune when i open the lid": what it does is the wish, and "a music box" only its name.
fn without_its_name(question: &str) -> Option<&str> {
    const TO_MAKE: &str = "make build create design code program write need want have get setup";
    const DOES: &str = "turns switches beeps blinks flashes lights glows fades opens closes shuts sends plays makes shows displays prints tells counts measures reads waters starts \
        stops rings sounds goes rotates moves runs detects logs saves warns alerts buzzes pumps toggles dims sweeps spins plots writes says triggers activates";
    // "A fan that turns on when it is hot": here the name says what turns on, and without it that would be lost.
    const IS_MORE_THAN_A_NAME: &str = "fan fans pump pumps motor motors servo servos relay relays heater valve buzzer siren countdown timer stopwatch clock";
    let said = question.to_ascii_lowercase();
    let (at, length) = [" that ", " which "].iter().find_map(|word| said.find(word).map(|at| (at, word.len())))?;
    let before: Vec<&str> = said[..at].split_ascii_whitespace().collect();
    if before.iter().any(|word| is_in(word, IS_MORE_THAN_A_NAME)) {
        return None;
    }
    let is_named = before.iter().any(|word| is_in(word, TO_MAKE)) && before.iter().any(|word| is_in(word, "a an my the")) && before.len() <= 10;
    let rest = question.get(at + length..)?;
    let does = rest.split_ascii_whitespace().next().is_some_and(|first| is_in(&first.to_ascii_lowercase(), DOES));
    // "A sign that says open": that is the text, and it is read where texts are.
    let is_a_text = said[at..].starts_with(" that says ") || said[at..].starts_with(" which says ");
    (is_named && does && !is_a_text && !before.iter().any(|word| is_in(word, "how why what when if"))).then_some(rest)
}

/// The board that is meant, where a program can be made for it.
fn meant<'a>(question: &str, chosen: &'a Board) -> Option<&'a Board> {
    Some(pins::meant(question, chosen)).filter(|board| board.can_build() && board.wires().is_some())
}

/// The program for a wish as a whole sketch as well, where it is for the board that is chosen.
pub(super) fn with_practice(question: &str, chosen: &Board) -> Option<Answer> {
    let mut answer = answer(question, chosen)?;
    if meant(question, chosen)?.id == chosen.id {
        answer.practice = coach::practice(&answer, chosen);
    }
    Some(answer)
}

/// The program for a wish, with its wires on the board that is meant.
pub(super) fn answer(question: &str, chosen: &Board) -> Option<Answer> {
    let question = &*pins::with_names_in_one(question);
    let put_right = reworded::as_it_is_meant(question);
    let question = put_right.as_deref().unwrap_or(question);
    if no_wish::is_none(question) {
        return None;
    }
    let board = meant(question, chosen)?;
    let understood = |question: &str| {
        as_it_stands(question, board, chosen)
            .or_else(|| as_it_stands(without_its_name(question)?, board, chosen))
            .or_else(|| as_it_stands(&reworded::in_known_words(question)?, board, chosen))
    };
    // "Turn on the ligt when the buton is pressed": the keys slipped, and only where nothing else is understood.
    let understood = |question: &str| {
        understood(question)
            .or_else(|| understood(&reworded::in_other_words(question)?))
            .or_else(|| understood(&screens::with_quotes(question)?))
    };
    let told = understood(question).or_else(|| pieces::answer(question)).or_else(|| {
        let mut found: Vec<Answer> = slips::put_right(question).iter().filter_map(|read| understood(read)).collect();
        found.dedup_by(|one, other| one.title == other.title);
        (found.len() == 1).then(|| found.remove(0))
    });
    told.map(|told| read_again::with_what_is_missing(question, with_the_blue_one(question, told)))
}

/// Whoever names the DHT11 gets its line, also where the sentence was put into other words that leave its name out.
fn with_the_blue_one(question: &str, mut told: Answer) -> Answer {
    if has("dht11", &words_in(question)) {
        told.more = told.more.replace("Dht::dht22(", "Dht::dht11(").replace("  // Dht::dht11 for the blue one", "");
    }
    told
}

/// Whether a question is a wish for a strip of lights, every word of it known.
pub(super) fn is_for_a_strip(question: &str, board: &Board) -> bool {
    strips::strip_in(question, board).is_some()
}

/// Round 30: what a servo, a display or a row of steps shall do with every detail that was said, and what is wanted of a display that is
/// named. Such a program goes before any note: a note tells of the part, and here it is known what shall be done with it.
pub(super) fn in_detail(question: &str, chosen: &Board) -> Option<Answer> {
    let question = &*pins::with_names_in_one(question);
    let put_right = reworded::as_it_is_meant(question);
    let question = put_right.as_deref().unwrap_or(question);
    // "DHT20 and OLED together": that they belong together goes without saying, and it is no text for the display.
    let question = if question.contains(" and ") { question.trim_end_matches(" together") } else { question };
    let board = meant(question, chosen)?;
    if no_wish::is_none(question) {
        return None;
    }
    let other = reworded::in_other_words(question);
    let names_a_display = |said: &str| has("oled ssd1306 lcd lcd1602 tm1637", &words_in(said));
    // "Automatic trash bin with a servo and an ultrasonic sensor": the project has its card, with more to it than its two parts.
    let is_a_project = projects::answer(question, chosen).is_some();
    let is_detailed = |said: &str| {
        let is_a_strip = || other.as_deref() == Some(said) && strips::strip_in(said, board).is_some();
        let is_in_detail = turns::turn_in(said).is_some_and(|(turn, pin)| !turn.is_plain() || pin.is_some()) || screens::screen_in(said).is_some() || in_order::order_in(said).is_some() || matrix::figure_in(said).is_some() || colors::row_in(said).is_some() || is_a_strip();
        let is_by_hand = || steppers::plan_in(said).is_some() || motors::goal_in(said).is_some() || by_hand::hand_in(said).is_some() || two_keys::pair_in(said).is_some() || typed::told_in(said).is_some() || more_ways::way_in(said).is_some();
        let is_on_a_display = || names_a_display(said) && (reading_in(said).is_some() || wish_in(said).is_some_and(|wish| wish.caused.is_some()) || shown_too::plan_in(said).is_some());
        is_in_detail || is_by_hand() || is_on_a_display() || (!is_a_project && shown_too::plan_in(said).is_some())
    };
    let quoted = screens::with_quotes(question);
    let said = [Some(question.to_string()), other.clone(), quoted].into_iter().flatten().find(|said| is_detailed(said))?;
    let mut answer = with_the_blue_one(question, as_it_stands(&said, board, chosen)?);
    // The sketch is made for the board that is chosen.
    if board.id == chosen.id {
        answer.practice = coach::practice(&answer, chosen);
    }
    Some(read_again::with_what_is_missing(question, answer))
}

/// Round 30: the program for a wish in everyday words, and how many things were said of it. A few of the words may be strange to her, and
/// she says which ones she left out.
pub(super) fn heard_in(question: &str, chosen: &Board) -> Option<(Answer, usize)> {
    let question = &*pins::with_names_in_one(question);
    let put_right = reworded::as_it_is_meant(question);
    let question = put_right.as_deref().unwrap_or(question);
    if no_wish::is_none(question) {
        return None;
    }
    let board = meant(question, chosen)?;
    let heard = heard::plainly(question)?;
    let mut answer = as_it_stands(&heard.said, board, chosen)?;
    if heard.has_no_time {
        answer.also.push_str(" For how long you did not say: 5 seconds stand here.");
    }
    if !heard.told.is_empty() {
        answer.also.push_str(&format!(" {}", heard.told));
    }
    if !heard.strange.is_empty() {
        answer.also.push_str(&format!(" What I left out of your words: {}.", heard.strange.join(", ")));
    }
    answer.also = answer.also.trim().to_string();
    if board.id == chosen.id {
        answer.practice = coach::practice(&answer, chosen);
    }
    Some((read_again::with_what_is_missing(question, with_the_blue_one(question, answer)), heard.details))
}

/// What a servo, a display or a row of steps shall do, where the sentence says it in detail.
fn made_in_detail(question: &str, draft: &mut Draft) -> Option<Made> {
    if let Some(plan) = steppers::plan_in(question) {
        return Some(steppers::plan_made(&plan, draft));
    }
    if let Some(goal) = motors::goal_in(question) {
        return Some(motors::goal_made(goal, draft));
    }
    if let Some((turn, pin)) = turns::turn_in(question) {
        return Some(turns::turn_made(&turn, pin, draft));
    }
    if let Some((at, screen)) = screens::screen_in(question) {
        return Some(screens::screen_made(at, &screen, draft));
    }
    if let Some(figure) = matrix::figure_in(question) {
        return Some(matrix::figure_made(figure, draft));
    }
    if let Some(row) = colors::row_in(question) {
        return Some(colors::row_made(&row, draft));
    }
    if let Some(order) = in_order::order_in(question) {
        return Some(in_order::order_made(&order, draft));
    }
    if let Some(hand) = by_hand::hand_in(question) {
        return by_hand::hand_made(&hand, draft);
    }
    if let Some(pair) = two_keys::pair_in(question) {
        return two_keys::pair_made(pair, draft);
    }
    if let Some(told) = typed::told_in(question) {
        return typed::told_made(told, draft);
    }
    more_ways::way_in(question).and_then(|way| more_ways::way_made(&way, draft))
}

/// The first of the kinds of wishes that understands the whole sentence, and its program.
fn put_together(question: &str, words: &[String], board: &Board, draft: &mut Draft) -> Option<Made> {
    if let Some(made) = made_in_detail(question, draft) {
        return Some(made);
    }
    // "Turn on the light when i type on": the word comes before the line that brings it.
    if let Some(made) = commands::command_in(question).and_then(|command| commands::command_made(&command, draft)) {
        return Some(made);
    }
    if let Some(asleep) = sleeps::sleep_in(question) {
        return Some(sleeps::sleep_made(&asleep, draft));
    }
    if let Some(wished) = strips::strip_in(question, board) {
        return Some(strips::strip_made(&wished, draft));
    }
    // "Fade it out in 5 seconds" is a light that goes, and none that comes for so long.
    let goes_slowly = fades::rises(words) || (has(FADES, words) && has("out away", words));
    if let Some(fade) = Some(question).filter(|_| goes_slowly).and_then(fades::fade_in) {
        return Some(fades::fade_made(&fade, draft));
    }
    if let Some(mut wish) = wish_in(question) {
        pinned::at_home(&mut wish, board);
        wish.is_an_alarm = has("alarm alarms siren", words);
        return made(&wish, draft);
    }
    if let Some(several) = several::several_in(question) {
        return Some(several::several_made(&several, draft));
    }
    if let Some(both) = both::both_in(question) {
        return both::both_made(&both, draft);
    }
    if let Some(shown) = reading_in(question) {
        return Some(shown_there(&shown, draft));
    }
    if let Some(daily) = hours::daily_in(question) {
        return hours::daily_made(&daily, draft);
    }
    if let Some(awaited) = waits::awaited_in(question) {
        return Some(waits::wait_made(&awaited, draft));
    }
    if let Some(lasting) = waits::lasting_in(question) {
        return Some(waits::lasting_made(&lasting, draft));
    }
    if let Some((input, output)) = follows::follows_in(question) {
        return Some(follows::follow_made(input, output, draft));
    }
    if let Some((fixed, pin)) = follows::fixed_in(question) {
        return Some(follows::fixed_made(fixed, pin, draft));
    }
    if let Some(fade) = fades::fade_in(question) {
        return Some(fades::fade_made(&fade, draft));
    }
    if let Some((caused, place)) = counts::counted_in(question) {
        return Some(counts::count_made(&caused, place, draft));
    }
    shown_too::plan_in(question).and_then(|plan| shown_too::plan_made(&plan, draft))
}

/// The same for the sentence as it stands, with every word of it understood.
fn as_it_stands(question: &str, board: &Board, chosen: &Board) -> Option<Answer> {
    // Round 30: "turn the rgb led red when somebody moves" is read as a wish for a light, and its colors go to the three pins of the LED.
    let as_a_light = || {
        let words = words_in(question);
        let is_a_strip = has("strip strips neopixel neopixels ws2812 ws2812b matrix", &words);
        if !has("rgb", &words) || is_a_strip {
            return None;
        }
        let said = format!(" {} ", question.to_lowercase()).replace(" rgb leds ", " light ").replace(" rgb led ", " light ").replace(" rgb light ", " light ").replace(" rgb ", " light ");
        word_for_word(said.trim(), board, chosen, true)
    };
    word_for_word(question, board, chosen, false).or_else(as_a_light)
}

/// An RGB LED of one's own has a pin for each color: what the light of the board would be told goes there.
fn with_three_pins(made: &mut Made, draft: &mut Draft) {
    const SETUP: &str = "let mut red = board.pwm({1});\nlet mut green = board.pwm({2});\nlet mut blue = board.pwm({3});\nlet mut color = |r: u8, g: u8, b: u8| {  // each from 0 to 255\n    red.percent(r as u32 * 100 / 255);\n    \
        green.percent(g as u32 * 100 / 255);\n    blue.percent(b as u32 * 100 / 255);\n};";
    draft.take(SETUP, "RGB LED", "", false);
    let Some(setup) = draft.setup.pop() else { return };
    let code = made.code.replace("board.led.color(", "color(").replace("board.led.off()", "color(0, 0, 0)");
    let first = code.lines().take_while(|line| line.starts_with("use ") || line.starts_with("const ")).count();
    let mut lines: Vec<&str> = code.lines().collect();
    lines.insert(first, &setup);
    made.code = lines.join("\n");
    draft.told.retain(|line| !line.starts_with("The light is the one on the board"));
    draft.say("On the kind called common anode the longest leg goes to 3.3 volts, and then it is the other way round: nothing is full, and 100 percent is dark.");
}

fn word_for_word(question: &str, board: &Board, chosen: &Board, is_an_rgb_led: bool) -> Option<Answer> {
    // "Connect the light sensor to pin 34" says nothing of what it shall do. It is tried out.
    let trial = trials::tried_out(question);
    let is_a_trial = trial.is_some();
    let question = trial.as_deref().unwrap_or(question);
    let words = words_in(question);
    let named = pinned::all_in(&words);
    const NEAR_BY: &str = "computer serial monitor pc laptop console terminal print prints show shows display oled lcd screen port uart";
    let mut draft = Draft {
        board: Some(*board),
        named: named.clone(),
        text: text_in(question).or_else(|| screens::place_in(&words).and_then(|_| screens::text_of(question))),
        is_any_data: has(ANY_DATA, &words),
        is_for_a_phone: has(TO_A_PHONE, &words) && !has(NEAR_BY, &words),
        is_into_a_file: has("file files", &words),
        is_a_siren: has("siren", &words),
        is_high: has("high", &words) && has("pitch pitched tone", &words),
        is_a_birthday: has("birthday", &words),
        ..Draft::default()
    };
    let mut made = put_together(question, &words, board, &mut draft)?;
    made.code = waits_joined(&made.code);
    let has_colors = made.code.contains("board.led.color(");
    if is_an_rgb_led && !has_colors {
        return None;
    }
    if has_colors && (is_an_rgb_led || (has("rgb", &words) && !has("onboard builtin built board strip neopixel ws2812", &words))) {
        with_three_pins(&mut made, &mut draft);
    }
    if draft.is_crowded {
        return None;
    }
    if is_a_trial {
        draft.say("It is a short program that shows whether the wires are right.");
    }
    let labels = pinned::labels_in(question);
    // "The knob to A0 and the light sensor to A1": which pins those are, nobody can tell.
    if labels.len() > 1 {
        return None;
    }
    if let Some(label) = labels.first() {
        let sentence = match (label.starts_with('A'), board.wires()) {
            (true, Some(wires)) => format!("{label} is how an Arduino calls its first analog pins. This board counts its pins by numbers: ANALOG is {} here.", wires.analog),
            _ => format!("{label} is a name from an Arduino, or printed on some boards. This board counts its pins by numbers: put the number in the place of PIN_A."),
        };
        draft.say(&sentence);
    }
    // Whoever names the blue one gets its line, and no word about the other.
    if has("dht11", &words) {
        made.code = made.code.replace("Dht::dht22(", "Dht::dht11(").replace("  // Dht::dht11 for the blue one", "");
    }
    let mut told = told(made, draft, board);
    told.also = pins::with_a_word_on_the_board(&told.also, question, chosen);
    // A pin that is named and that the bus needs as well: two wires on one pin are no answer.
    let is_taken_twice = |pin: &u8| {
        let is_there = |wire: &&wires::Wire| wire.carries == Carries::Signal && crate::boards::pin_number(&wire.to) == Some(*pin);
        told.wires.iter().filter(is_there).count() > 1
    };
    (!named.iter().any(is_taken_twice)).then_some(told)
}

fn told(made: Made, draft: Draft, board: &Board) -> Answer {
    let mut answer = begun(made.title, made.voice).in_the_manner(Manner::Code);
    let wires: Vec<_> = draft.legs.iter().map(|leg| wire(leg, Some(board))).collect();
    let mut also = Vec::new();
    if wires.iter().any(|wire| wire.carries == Carries::Signal) {
        also.push(format!("The pins are those of the {}, as every example here uses them.", board.name));
        let to: Vec<&str> = wires.iter().map(|wire| wire.to.as_str()).collect();
        answer.pins = board.left.iter().chain(board.right).map(|pin| pin.name).filter(|name| to.contains(name)).collect::<BTreeSet<_>>().into_iter().collect();
        answer.show_board = !answer.pins.is_empty();
    }
    also.extend(draft.told);
    answer.also = also.join(" ");
    answer.on_a_strip = draft.on_a_strip;
    answer.wires = wires;
    answer.more = made.code;
    answer.put = true;
    answer.lesson = Some(made.lesson);
    let cards = draft.parts.iter().filter_map(|name| wires::parts().find(name));
    let notes = draft.notes.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone()));
    answer.related = notes.chain(cards.map(|part| (title_of(part), format!("how do I connect a {}", part.name)))).collect();
    answer
}

/// One program of every kind, for whoever builds them: its name, and what stands in main.
pub(super) fn programs() -> impl Iterator<Item = (&'static str, &'static str)> {
    static MADE: OnceLock<Vec<(String, String)>> = OnceLock::new();
    MADE.get_or_init(|| every_kind(None)).iter().map(|(name, lines)| (name.as_str(), lines.as_str()))
}

/// The same with the pins that one board has for them, as whoever asks gets them.
#[cfg(test)]
pub(crate) fn programs_on(board: &Board) -> Vec<(String, String)> {
    every_kind(Some(*board))
}

fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let mut programs = Vec::new();
    let own = |thing: Thing, act: Act| Deed::of(thing, act);
    let some = |count: u32| Times { count: Some(count), ..Times::default() };
    let lasting = |lasts: u32| Times { lasts: Some(lasts), ..Times::default() };
    let blink = Thing::Blink { is_own: true, pace: Pace::Quick };
    let display = |name: &str| own(Thing::Shown { place: pieces().place.iter().position(|place| place.name == name).unwrap_or(0) }, Act::On);
    let kinds: [(&str, Vec<Deed>, Times); 28] = [
        ("light", vec![own(Thing::Light { is_own: false }, Act::On)], Times::default()),
        ("no light", vec![own(Thing::Light { is_own: true }, Act::Off)], Times::default()),
        ("pump for a while", vec![own(Thing::Switched("pump".into()), Act::On)], lasting(10_000)),
        ("servo", vec![own(Thing::Servo { opens: "servo".into(), angle: 90 }, Act::On)], Times::default()),
        ("beep", vec![own(Thing::Buzzer, Act::Once)], Times::default()),
        ("three beeps", vec![own(Thing::Buzzer, Act::Once)], some(3)),
        ("long beep", vec![own(Thing::Buzzer, Act::Once)], lasting(2000)),
        ("blink", vec![own(blink, Act::Once)], Times::default()),
        ("tune", vec![own(Thing::Tune, Act::Once)], Times::default()),
        ("print", vec![own(Thing::Print, Act::Once)], Times::default()),
        ("restart", vec![own(Thing::Restart, Act::Once)], Times::default()),
        ("fan and beep", vec![own(Thing::Switched("fan".into()), Act::On), own(Thing::Buzzer, Act::Once)], Times::default()),
        ("relay from one to the other", vec![own(Thing::Switched("relay".into()), Act::Toggle)], Times::default()),
        ("light that comes slowly", vec![own(Thing::Fade { is_own: true }, Act::On)], Times::default()),
        ("text on the OLED", vec![display("on the OLED")], Times::default()),
        ("text on the LCD", vec![display("on the LCD")], Times::default()),
        ("a color", vec![own(Thing::Color { at: 0 }, Act::On)], Times::default()),
        ("a dimmer light", vec![own(Thing::Dim { is_own: true, is_more: false, percent: None }, Act::On)], Times::default()),
        ("a light at 30 percent", vec![own(Thing::Dim { is_own: false, is_more: false, percent: Some(30) }, Act::On)], Times::default()),
        ("a signal", vec![own(Thing::Pin { is_output: true }, Act::On)], Times::default()),
        ("the next color", vec![own(Thing::NextColor { is_random: false, is_of_a_strip: false }, Act::Once)], Times::default()),
        ("the next color of a strip", vec![own(Thing::NextColor { is_random: false, is_of_a_strip: true }, Act::Once)], Times::default()),
        ("any color of a strip", vec![own(Thing::NextColor { is_random: true, is_of_a_strip: true }, Act::Once)], Times::default()),
        ("a strip", vec![own(Thing::Strip { color: 0, blinks: None }, Act::On)], Times::default()),
        ("a strip that blinks", vec![own(Thing::Strip { color: 1, blinks: Some(Pace::Usual) }, Act::Once)], some(3)),
        ("a slow motor", vec![own(Thing::Speed { is_a_fan: false, percent: 35 }, Act::On)], Times::default()),
        ("the time", vec![own(Thing::Stamp, Act::Once)], Times::default()),
        ("a stepper", vec![own(Thing::Stepper { angle: 90 }, Act::Once)], Times::default()),
    ];
    for cause in &pieces().cause {
        let caused = |upper: Option<i32>, held_for: Option<u32>| Some(Caused { cause, limit: None, back: None, upper, thing: "door".into(), held_for, pin: None, is_a_moment: false });
        let mut put = |name: String, caused: Option<Caused>, deeds: &[Deed], times: Times| {
            let mut draft = Draft::on(on);
            let made = made(&Wish { caused, deeds: deeds.to_vec(), times, ..Wish::default() }, &mut draft);
            // Where no pin is left she gives no program, and there is none to build.
            programs.extend(made.filter(|_| !draft.is_crowded).map(|made| (name, made.code)));
        };
        for (name, deeds, times) in &kinds {
            put(format!("{}: {name}", cause.name), caused(None, None), deeds, *times);
        }
        let (light, beep) = (&kinds[0].1, &kinds[4].1);
        if !cause.within.is_empty() {
            put(format!("{} within", cause.name), caused(Some(cause.limit + 5), None), light, Times::default());
        }
        if cause.kind != Kind::Moment {
            put(format!("{} for a while", cause.name), caused(None, Some(10_000)), beep, Times::default());
            put(format!("{} for a while, and a light", cause.name), caused(None, Some(60_000)), light, Times::default());
        }
        if cause.kind == Kind::State {
            put(format!("{} again and again", cause.name), caused(None, None), beep, Times { every: Some(2000), ..Times::default() });
            put(format!("{} at its beginning", cause.name), caused(None, None).map(|caused| Caused { is_a_moment: true, ..caused }), beep, Times::default());
        }
    }
    // A siren and a high tone are said of any buzzer, so one of each is enough.
    let rings = Wish { deeds: vec![own(Thing::Buzzer, Act::Once)], at_the_start: true, ..Wish::default() };
    for (name, mut draft) in [("a siren", Draft { is_a_siren: true, ..Draft::on(on) }), ("a high tone", Draft { is_high: true, ..Draft::on(on) })] {
        programs.extend(made(&rings, &mut draft).map(|made| (name.to_string(), made.code)));
    }
    for reading in &pieces().reading {
        for place in &pieces().place {
            if !goes_there(reading, place) {
                continue;
            }
            let name = format!("{} ({}) {}", reading.name, reading.part, place.name);
            // Where no pin is left she gives no program, and there is none to build.
            let shown = |is_large: bool| {
                let mut draft = Draft::on(on);
                let made = shown_there(&Shown { reading, place, times: Times::default(), is_large, pin: None, is_once: false, range: None }, &mut draft);
                (!draft.is_crowded).then_some(made.code)
            };
            programs.extend(shown(false).map(|code| (name.clone(), code)));
            if !place.write_big.is_empty() && !reading.value.contains(',') {
                programs.extend(shown(true).map(|code| (format!("{name} in large letters"), code)));
            }
        }
    }
    for wish in [
        "turn on a relay for 10 seconds",
        "beep when the reading is above 10",
        "tell me when the value is over 50",
        "turn on the pump every 6 hours for 10 seconds",
        "open and close a servo every 3 seconds",
        "beep every 5 seconds",
        "beep three times",
        "beep for 2 seconds",
        "flash the red led every second",
        "blink fast for 5 seconds",
        "play a tune at startup",
        "wait 5 seconds then turn on the light",
        "restart the board every hour",
        "turn the led off after 10 seconds",
        "turn on the red led",
        "toggle the relay every 5 seconds",
        "fade the red led every 10 seconds",
        "show hello on the oled every minute",
        "flash a status light",
        "read the dht22 once",
        "send hello world over serial",
        "turn on the fan with a relay for 5 seconds",
        "pulse the relay three times",
        "run the pump three times every hour for 2 seconds",
        "change to a random color every 2 seconds",
        "change the color of the light every second",
    ] {
        if let Some(made) = wish_in(wish).and_then(|wish| made(&wish, &mut Draft::on(on))) {
            programs.push((wish.to_string(), made.code));
        }
    }
    programs.extend(both::every_kind(on));
    programs.extend(follows::every_kind(on));
    programs.extend(counts::every_kind(on));
    programs.extend(fades::every_kind(on));
    programs.extend(waits::every_kind(on));
    programs.extend(hours::every_kind(on));
    programs.extend(several::every_kind(on));
    programs.extend(commands::every_kind(on));
    programs.extend(steppers::every_kind(on));
    programs.extend(motors::every_kind(on));
    programs.extend(by_hand::every_kind(on));
    programs.extend(two_keys::every_kind(on));
    programs.extend(typed::every_kind(on));
    programs.extend(more_ways::every_kind(on));
    programs.extend(sleeps::every_kind(on));
    programs.extend(strips::every_kind(on));
    programs.extend(pieces::every_kind());
    programs.extend(turns::every_kind(on));
    programs.extend(screens::every_kind(on));
    programs.extend(in_order::every_kind(on));
    programs.extend(matrix::every_kind(on));
    programs.extend(colors::every_kind(on));
    programs.extend(shown_too::every_kind(on));
    // Where no pin is left she gives no program, and there is none to build.
    programs.retain(|(_, code)| !code.contains(NO_PIN_LEFT));
    programs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_things_are_done_at_once() {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        let told = answer("when there is a flame the servo turns and the led goes on and the buzzer sounds", board).unwrap();
        assert_eq!(told.title, "When it sees a flame, the servo turns, the light goes on, and it beeps");
        for line in ["Servo::new(", "board.led.on()", "Buzzer::new("] {
            assert!(told.more.contains(line), "{line}: {}", told.more);
        }
    }

    #[test]
    fn an_rgb_led_has_three_pins_of_its_own() {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        for asked in ["turn the rgb led red when somebody moves", "when the button is pressed change the color of the rgb led", "control the color of the rgb led with the knob", "fade the rgb led from red to blue"] {
            let told = answer(asked, board).unwrap_or_else(|| panic!("{asked}: nothing"));
            assert!(told.more.contains("let mut color = |r: u8, g: u8, b: u8|") && !told.more.contains("board.led.color("), "{asked}: {}", told.more);
            assert!(told.wires.iter().filter(|wire| wire.carries == Carries::Signal).count() >= 3, "{asked}");
        }
        // And the light of the board keeps its own way.
        assert!(answer("turn the light red when somebody moves", board).unwrap().more.contains("board.led.color("));
    }

    const C3: &str = "esp32-c3-supermini";

    fn on(question: &str) -> Option<Answer> {
        answer(question, boards::find(C3).unwrap())
    }

    /// Round 30: what a request counts and measures is in the lines, and not only in the title. "Print hello 5 times" had printed it once.
    #[test]
    fn what_is_counted_or_measured_is_in_the_lines() {
        let board = boards::find(C3).unwrap();
        let on = |question: &str| in_detail(question, board).or_else(|| answer(question, board)).or_else(|| heard_in(question, board).map(|(answer, _)| answer));
        for (question, title, piece) in [
            ("print hello 5 times", "It tells the computer 5 times", "for _ in 0..5 {\n    println!(\"hello\");\n    wait_ms(500);\n}"),
            ("print hello every 4 seconds 5 times", "Every 4 seconds, it tells the computer, 5 times in all", "for _ in 0..5 {\n    println!(\"hello\");\n    wait_ms(4000);\n}"),
            ("print hello when the button is pressed", "When the button is pressed, it tells the computer", "println!(\"hello\");"),
            ("show hello on the lcd for 5 seconds", "It says so on the LCD for 5 seconds", "screen.print(\"Hello\");\nwait_ms(5000);"),
            ("turn the stepper one turn 3 times", "The stepper turns 3 times", "for _ in 0..3 {\n    stepper.turn(360);\n    wait_ms(500);\n}\nstepper.release();"),
            ("when motion is detected, wait 5 seconds and then toggle a relay", "When somebody moves, the relay goes on or off after 5 seconds", "wait_ms(5000);\n        relay.toggle();"),
            ("toggle a relay for 5 seconds when motion is detected", "When somebody moves, the relay goes on for 5 seconds", "relay.high();\n        wait_ms(5000);"),
            ("when a button is pressed, beep a buzzer 3 times and wait 10 seconds", "When the button is pressed, it beeps 3 times, and then it waits 10 seconds", "wait_ms(150);\n        }\n        wait_ms(10_000);"),
            ("print a message if it is hotter than 30 degrees for more than 20 seconds", "When it is hotter than 30 degrees for 20 seconds, it tells the computer", "let mut since = milsec();\nlet mut has_told = false;"),
            ("open a servo and close it after 3 seconds and print a message when a sound is detected", "When it hears a clap, the servo turns for 3 seconds, and it tells the computer", "servo.turn_to(90, 500);\n        println!(\"it hears a clap\");\n        wait_ms(3000);"),
            ("blink an LED 3 times when a button on the remote is pressed", "When a key of the remote is pressed, the light blinks 3 times", "for _ in 0..3 {"),
            ("turn the relay on and off 6 times", "The relay goes on 6 times", "for _ in 0..6 {"),
            ("move the servo between 10 and 45 degrees 5 times", "The servo sweeps from 10 to 45 degrees, 5 times", "for _ in 0..5 {"),
            ("move the servo between 10 and 45 degrees every 3 seconds", "The servo goes to 10 and 45 degrees, again and again", "servo.turn_to(10, 500);\n    wait_ms(3000);\n    servo.turn_to(45, 500);\n    wait_ms(3000);"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("no program: {question}"));
            assert_eq!(told.title, title, "{question}: {}", told.more);
            assert!(told.more.contains(piece) && !told.also.contains("Not in these lines"), "{question}: {} {}", told.more, told.also);
        }
        // What is missing is said.
        let told = on("count it on the OLED 3 times when the button is pressed").unwrap();
        assert!(told.also.starts_with("Not in these lines yet: 3 times. "), "{}", told.also);
        // And a wait on the wrong side is no program.
        assert!(on("open a servo and close it slowly after 3 seconds when it gets dark").is_none_or(|told| !told.more.contains("wait_ms(3000);\n        servo.turn_to(90")));
    }

    /// Round 30: what strangers asked for in the second sealed list, and what was wrong with it.
    #[test]
    fn a_time_behind_its_cause_says_how_long_it_has_to_be_so() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let on = |question: &str| in_detail(question, board).or_else(|| answer(question, board)).or_else(|| heard_in(question, board).map(|(answer, _)| answer));
        for (question, title, piece) in [
            ("if the door is open for more than 1 minute sound the buzzer", "When the door is open for 1 minute, it beeps", "if milsec() - since > 60_000 {"),
            ("when motion is detected for 10 seconds, turn on the buzzer", "When somebody moves for 10 seconds, it beeps", "if !motion.is_high() {\n        since = milsec();"),
            ("turn on the fan when the temperature is above 30 degrees for more than 5 minutes", "When it is hotter than 30 degrees for 5 minutes, the fan runs", "if degrees <= 30 {\n        since = milsec();"),
            ("turn on the light when it is dark for at least 10 seconds", "When it is dark for 10 seconds, the light goes on", "if bright >= 300 {\n        since = milsec();"),
            ("turn on the relay and the pump for 5 seconds", "The relay and the pump together for 5 seconds", "pump.low();\nrelay.low();"),
            ("When motion is detected, turn on the relay and the fan for 5 seconds", "When somebody moves: the relay and the fan together for 5 seconds", "relay.low();"),
            ("When the temperature is above 30 degrees, open the servo", "When it is hotter than 30 degrees, the servo turns", "servo.turn_to(90, 500);"),
            ("When the temperature is above 30 degrees for 20 seconds, open the servo", "When it is hotter than 30 degrees for 20 seconds, the servo turns", "since > 20_000"),
            ("open the servo and close it after 2 seconds when somebody moves", "When somebody moves, the servo turns for 2 seconds", "servo.turn_to(90, 500);\n        wait_ms(2000);"),
            ("open the valve and close it after 5 seconds when the button is pressed", "When the button is pressed, the valve runs for 5 seconds", "valve.high();\n        wait_ms(5000);\n        valve.low();"),
            ("play a melody when it gets dark", "When it is dark, it plays a tune", "!has_told {"),
            ("turn the stepper when somebody moves", "When somebody moves, the stepper turns", "if is_so && !was_so {  // it has just begun\n        stepper.turn(90);"),
            ("turn a stepper motor one revolution when it gets dark", "When it is dark, the stepper turns", "stepper.turn(360);"),
            ("turn the stepper two full turns when somebody moves", "When somebody moves, the stepper turns", "stepper.turn(720);"),
            ("set the servo to 45 degrees when the temperature is above 30", "When it is hotter than 30 degrees, the servo turns to 45 degrees", "servo.turn_to(45, 500);"),
            ("put the servo at 45 degrees when somebody moves", "When somebody moves, the servo turns to 45 degrees", "servo.turn_to(45, 500);"),
            ("run the motor at 60 percent when the button is pressed", "When the button is pressed, the motor starts or stops at 60 percent", "is_on = !is_on;\n        motor.speed(if is_on { 60 } else { 0 });"),
            ("run the motor at 60 percent when somebody moves", "When somebody moves, the motor runs at 60 percent", "motor.speed(60);"),
            ("set the motor speed to 40 percent when somebody moves", "When somebody moves, the motor runs at 40 percent", "motor.speed(40);"),
            ("dim the led to 30 percent when it is dark", "When it is dark, the light shines at 30 percent", "board.led.brightness(30);"),
            ("set the led brightness to 30 percent when it is dark", "When it is dark, the light shines at 30 percent", "board.led.brightness(30);"),
            ("turn on the pump for 10 seconds every 6 hours", "Every 6 hours, the pump runs for 10 seconds", "wait_ms(21_590_000);"),
            ("turn the stepper 45 degrees when somebody moves", "When somebody moves, the stepper turns", "stepper.turn(45);"),
            ("turn on the LED when the potentiometer is above half", "When the knob is above 500, the light goes on", "if turned > 500 {"),
            ("turn on the LED when the potentiometer is above 30 percent", "When the knob is above 300, the light goes on", "if turned > 300 {"),
            ("if the distance is less than 10 cm for 5 seconds, beep", "When something is nearer than 10 cm for 5 seconds, it beeps", "if !sonar.distance_cm().is_some_and(|distance| distance < 10) {"),
            ("if the button is held for more than 3 seconds turn on the LED", "When the button is held for 3 seconds, the light goes on", "if !board.button.is_pressed() {"),
            ("turn on the led when the button is pressed for 3 seconds", "When the button is held for 3 seconds, the light goes on", "since > 3000"),
            // The time of the deed stays with the deed.
            ("turn on the led for 3 seconds when the button is pressed", "When the button is pressed, the light goes on for 3 seconds", "wait_ms(3000);"),
            ("keep the led on for at least 5 seconds when motion is detected", "When somebody moves, the light goes on for 5 seconds", "wait_ms(5000);"),
            // Two things for the same time: both go off again.
            ("turn on the pump and the valve for 10 seconds", "The pump and the valve together for 10 seconds", "wait_ms(10_000);\nvalve.low();\npump.low();"),
            ("turn on relay and buzzer for 3 seconds when the button is pressed", "When the button is pressed: the relay and the buzzer together for 3 seconds", "buzzer.tone(2000, 3000);\n        relay.low();"),
            ("turn on the buzzer and the LED for 3 seconds", "The light and the buzzer together for 3 seconds", "board.led.on();\nbuzzer.tone(2000, 3000);\nboard.led.off();"),
            ("turn on the fan and the LED when the button is pressed, turn both off after 5 seconds", "When the button is pressed: the fan and the light together for 5 seconds", "fan.low();"),
            // A servo that presses a button is not set off by one.
            ("How to make a servo push a button with Arduino?", "The servo goes to 90 and 0 degrees", "servo.turn_to(90, 1000);\nservo.turn_to(0, 500);"),
            ("push the button with a servo when it gets dark", "When it is dark: the servo goes to 90 and 0 degrees", "servo.turn_to(0, 500);"),
            ("servo with push button", "When the button is pressed, the servo turns", "was_pressed()"),
            // The names that the parts have elsewhere.
            ("Control DC gear motor using a rotary encoder", "The encoder sets how fast the motor turns", "RotaryEncoder::new("),
            ("Accelstepper run stepper backward", "The stepper turns on and on", "stepper.step(-8, 1200);"),
            ("newping ultrasonic distance to lcd", "The distance on the LCD", "Ultrasonic::new("),
            ("How to turn motor counter-clockwise", "The motor at 70 percent backwards", "motor.speed(-70);"),
            ("Looking to blink entire led strip", "The whole strip blinks", "strip.fill("),
            ("Control motor and servo over serial (Arduino)", "You type an angle for the servo, or a speed for the motor", "line.number_after(\"motor\")"),
            ("Sending integers via serial port and printing to LCD", "What you type stands on the LCD", "screen.print(line.text());"),
            ("How can I blink a LED differently when I press a toggle button?", "Each press goes on to the next way to shine", "way = (way + 1) % 4;"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
        }
        // What sets it off is never left out. Before, this one got a light for a minute.
        let left_alone = [
            "when the gate is lifted by the crane for more than 1 minute turn on the light",
            "trying to blink an led but nothing happens",
            "When a sound is detected for 20 seconds, turn on the LED",
            "How to achieve smooth motion with a servo motor?",
            "Motor with sinusoidal motion",
            "Show a message on the LCD if the potentiometer is turned to the left for more than 20 seconds",
        ];
        for left in left_alone {
            assert!(on(left).is_none(), "{left}: {}", on(left).unwrap().title);
        }
    }

    #[test]
    fn a_test_is_turned_round() {
        for (test, other) in [
            ("motion.is_high()", "!motion.is_high()"),
            ("degrees > 30", "degrees <= 30"),
            ("knob.kilo() < 300", "knob.kilo() >= 300"),
            ("degrees > 20 && degrees < 30", "!(degrees > 20 && degrees < 30)"),
            ("sonar.distance_cm().is_some_and(|distance| distance < 10)", "!sonar.distance_cm().is_some_and(|distance| distance < 10)"),
        ] {
            assert_eq!(not(test), other);
        }
    }

    #[test]
    fn a_wish_of_the_first_week_gets_its_program() {
        for (question, title, pieces) in [
            ("send me a message when the door opens", "When the door is open, it tells the computer", &["println!(\"the door is open\");"][..]),
            ("turn on the light when the knob moves", "When the knob is turned, the light goes on", &["if now.abs_diff(last) > 30 {", "last = now;"][..]),
            ("activate the fan when switch toggles", "When the switch is moved, the fan starts or stops", &["if now != last {", "fan.toggle();"][..]),
            ("i want the lights to turn red when someone walks past the door", "When somebody moves, the light turns red", &["board.led.color(255, 0, 0);  // red, green, blue"][..]),
            ("dim the light when the room gets bright", "When it is bright, the light is dimmer", &["board.led.brightness(15);"][..]),
            ("if the sensor is high turn on", "When the reading is above 700, the light goes on", &["board.led.on();"][..]),
            ("can you put a button to sound alarm", "When the button is pressed, it beeps", &["board.button.was_pressed()"][..]),
            ("trigger a siren sound if the motion sensor trips", "When somebody moves, the siren sounds", &["for hertz in (600..1400).step_by(20)"][..]),
            ("read the text i type in console", "When a line comes from the computer, the board says it back", &["if let Some(line) = heard() {", "println!(\"you typed {}\", line);"][..]),
            ("blink an led when data arrives", "When a line comes from the computer, the light blinks", &["if let Some(_) = heard() {"][..]),
            ("send a text if the battery gets low", "When the battery is below 3400 mV, it tells the computer", &["battery < 3400"][..]),
            ("detect magnet and trigger digital output", "When a magnet is near, the pin goes high", &["output.high();"][..]),
            ("build a music box that plays a tune when i open the lid", "When the lid is open, it plays a tune", &["for (hertz, length) in"][..]),
            ("make a lamp that glows when it is dark", "When it is dark, the light goes on", &["board.led.on();"][..]),
            ("run the pump three times daily", "Every 8 hours, the pump runs for 5 seconds", &["pump.low();"][..]),
            ("turn the pump on three times", "The pump runs 3 times", &["for _ in 0..3 {\n    pump.high();\n    wait_ms(1000);\n    pump.low();\n    wait_ms(1000);\n}"][..]),
            ("pulse the relay three times", "The relay goes on 3 times", &["for _ in 0..3 {"][..]),
            ("log the time when the gate opens", "When the gate is open, it writes the time down", &["println!(\"{} s after the start: the gate is open\", milsec() / 1000);"][..]),
            ("log movement events to serial monitor", "When somebody moves, it tells the computer", &["println!(\"somebody moves\");"][..]),
            ("change the colors when i press the button", "When the button is pressed, the light takes its next color", &["next = (next + 1) % COLORS.len();"][..]),
            ("change to a random color every 2 seconds", "Every 2 seconds, the light takes any color", &["random(256) as u8"][..]),
            ("spin the motor slowly when it is bright", "When it is bright, the motor runs slowly", &["motor.speed(35);", "motor.stop();"][..]),
            ("blink the bulb if someone walks by", "When somebody moves, the light blinks", &["board.led.on();"][..]),
            ("add a sound effect when it moves", "When it is shaken, it beeps", &["buzzer.beep();"][..]),
            ("i need a fan that turns on when it gets hot in my room", "When it is hotter than 30 degrees, the fan runs", &["let mut fan = board.output(PIN_B);"][..]),
            ("send me an alert when the door is open", "When the door is open, it tells the computer", &["println!(\"the door is open\");"][..]),
            ("log every visitor to a file", "When somebody moves, it tells the computer", &["println!(\"somebody moves\");"][..]),
            ("write code for a relay to turn on a fan", "The fan runs", &["let mut fan = board.output(PIN_A);"][..]),
            ("show me the code to flash a status light", "Every second, the light blinks", &["board.led.on();"][..]),
            ("make the buzzer beep when i press the button", "When the button is pressed, it beeps", &["if board.button.was_pressed() {\n        buzzer.beep();"][..]),
            ("beep three times", "It beeps 3 times", &["for _ in 0..3 {\n    buzzer.beep();"][..]),
            ("beep when the temperature is too high", "When it is hotter than 30 degrees, it beeps", &["Dht::dht22(PIN_A)", "Buzzer::new(PIN_B)", "if degrees > 30 {\n        buzzer.beep();"][..]),
            ("beep every 5 seconds", "Every 5 seconds, it beeps", &["loop {\n    buzzer.beep();\n    wait_ms(5000);"][..]),
            ("turn on a relay for 10 seconds", "The relay goes on for 10 seconds", &["let mut relay = board.output(PIN_A);\nrelay.high();\nwait_ms(10_000);\nrelay.low();"][..]),
            ("switch the relay with a button", "When the button is pressed, the relay goes on or off", &["relay.toggle();"][..]),
            ("relay on when it is dark", "When it is dark, the relay goes on", &["if bright < 300 {\n        relay.high();\n    } else if bright > 400 {\n        relay.low();"][..]),
            ("turn the fan on when it is over 28 degrees", "When it is hotter than 28 degrees, the fan runs", &["if degrees > 28 {\n        fan.high();\n    } else if degrees < 26 {\n        fan.low();"][..]),
            ("relay off after 1 minute", "The relay goes on for 1 minute", &["wait_ms(60_000);\nrelay.low();"][..]),
            ("servo turns when i press the button", "When the button is pressed, the servo turns", &["servo.turn_to(90, 500);\n        wait_ms(1000);\n        servo.turn_to(0, 500);"][..]),
            ("open and close a servo every 3 seconds", "Every 3 seconds, the servo turns to and fro", &["servo.turn_to(90, 500);\n    wait_ms(3000);\n    servo.turn_to(0, 500);\n    wait_ms(3000);"][..]),
            ("turn on the led when someone comes near", "When something is nearer than 20 cm, the light goes on", &["Ultrasonic::new(PIN_A, PIN_B)", "distance < 20", "board.led.on();\n    } else {\n        board.led.off();"][..]),
            ("beep when something is closer than 35 cm", "When something is nearer than 35 cm, it beeps", &["distance < 35", "Buzzer::new(PIN_C)"][..]),
            ("detect motion and turn on a light", "When somebody moves, the light goes on", &["motion.is_high()"][..]),
            ("turn on the pump for 5 seconds when the soil is dry", "When the soil is dry, the pump runs for 5 seconds", &["if percent < 30 {\n        pump.high();\n        wait_ms(5000);\n        pump.low();"][..]),
            ("turn off the light when it is bright", "When it is bright, the light goes off", &["if bright > 700 {\n        board.led.off();\n    } else if bright < 600 {\n        board.led.on();"][..]),
            ("beep when i lift the lid", "When the lid is open, it beeps", &["if door.is_high() {"][..]),
            ("make the fan spin when the room warms", "When it is hotter than 30 degrees, the fan runs", &["degrees > 30"][..]),
            ("i want the bell to ring when the door is open", "When the door is open, it beeps", &["if door.is_high() {\n        buzzer.beep();"][..]),
            ("print a message when the door opens", "When the door is open, it tells the computer", &["if is_so && !was_so {  // it has just begun\n        println!(\"the door is open\");"][..]),
            ("if the reading is too high turn on the light", "When the reading is above 700, the light goes on", &["reading > 700", "reading < 650"][..]),
            ("when it rains close the window", "When it rains, the window shuts", &["servo.turn_to(0, 500);\n    } else if dry > 700 {\n        servo.turn_to(90, 500);"][..]),
            ("clap to turn on the light", "When it hears a clap, the light goes on or off", &["if sound.is_high() != quiet {\n        board.led.toggle();\n        wait_ms(300);"][..]),
            ("turn on the led and beep when i press the button", "When the button is pressed, the light goes on or off, and it beeps", &["board.led.toggle();\n        buzzer.beep();"][..]),
            ("pir sensor and buzzer code", "When somebody moves, it beeps", &["board.input(PIN_A)", "Buzzer::new(PIN_B)"][..]),
            ("light a red led while i press the button", "When the button is held, the LED goes on", &["board.button.is_pressed()", "Light::at(PIN_A)"][..]),
            ("turn on the pump every 6 hours for 10 seconds", "Every 6 hours, the pump runs for 10 seconds", &["pump.low();\n    wait_ms("][..]),
            ("make the fan run every hour", "Every hour, the fan runs for 5 seconds", &["fan.high();\n    wait_ms(5000);\n    fan.low();"][..]),
            ("make it so the light goes off when the sun is up", "When it is bright, the light goes off", &["bright > 700 {\n        board.led.off();"][..]),
            ("flash the lamp when i touch the button", "When the button is pressed, the light blinks", &["was_pressed()"][..]),
            ("light the led only at night", "When it is dark, the light goes on", &["bright < 300"][..]),
            ("wait for five seconds then turn on the light", "After 5 seconds, the light goes on", &["wait_ms(5000);\nboard.led.on();"][..]),
            ("set an alarm for ten minutes", "After 10 minutes, it beeps", &["wait_ms(10 * 60_000);\nbuzzer.beep();"][..]),
            ("beep if the door is open for 10 seconds", "When the door is open for 10 seconds, it beeps", &["let mut since = milsec();", "if !door.is_high() {\n        since = milsec();", "if milsec() - since > 10_000 {\n        buzzer.beep();"][..]),
            ("hold the button for 3 seconds to restart the board", "When the button is held for 3 seconds, the board restarts", &["milsec() - since > 3000"][..]),
            ("restart the board when the button is held for 3 seconds", "When the button is held for 3 seconds, the board restarts", &["if !board.button.is_pressed()", "restart();"][..]),
            ("reboot once every hour for safety", "Every hour, the board restarts", &[][..]),
            ("restart the board every hour", "Every hour, the board restarts", &["wait_ms(60 * 60_000);\nrestart();"][..]),
            ("turn on the led when the value is between 100 and 200", "When the reading is between 100 and 200, the light goes on", &["if (100..=200).contains(&reading) {"][..]),
            ("fan on when the temperature is between twenty and thirty degrees", "When it is between 20 and 30 degrees, the fan runs", &["(20..=30).contains(&degrees)"][..]),
            ("beep every 2 seconds while the door is open", "When the door is open, it beeps every 2 seconds", &["wait_ms(2000);"][..]),
            ("keep the light on while i hold the button", "When the button is held, the light goes on", &["board.button.is_pressed()"][..]),
            ("tell me when the door opens", "When the door is open, it tells the computer", &["println!(\"the door is open\");"][..]),
            ("check if the temp is over thirty", "When it is hotter than 30 degrees, it tells the computer", &["degrees > 30"][..]),
            ("turn on the garden light when it is dark", "When it is dark, the lamp goes on", &["let mut lamp = board.output(PIN_A);"][..]),
            ("flash the red led every second", "Every second, the LED blinks", &["Light::at(PIN_A)", "lamp.on();"][..]),
            ("play a tune when the door opens", "When the door opens, it plays a tune", &["buzzer.tone(hertz, length);"][..]),
            ("stop the pump when water is full", "When the water is high, the pump stops", &["water > 700", "pump.low();"][..]),
            ("activate fan when pressure goes high", "When the air pressure is above 1020 hPa, the fan runs", &["Bme280::new(&bus)", "pressure > 1020"][..]),
            ("make the light turn on when the pin is high", "When the pin is high, the light goes on", &["board.input(PIN_A)", "input.is_high()"][..]),
            ("water my plants when the soil is dry", "When the soil is dry, the pump runs", &["pump.high();"][..]),
            ("beep three times at startup", "At the start, it beeps 3 times", &["for _ in 0..3 {"][..]),
            ("turn the led off after 10 seconds", "The light goes on for 10 seconds", &["board.led.on();\nwait_ms(10_000);\nboard.led.off();"][..]),
            ("make the fan blow for ten seconds", "The fan runs for 10 seconds", &["fan.high();\nwait_ms(10_000);\nfan.low();"][..]),
            ("play a chime when the plant is dry", "When the soil is dry, it beeps", &["buzzer.beep();"][..]),
            ("activate the fan when the air is damp", "When the humidity is above 70 %, the fan runs", &["percent > 70"][..]),
            ("turn off the light at dawn", "When it is bright, the light goes off", &["bright > 700"][..]),
            ("make the lights turn on at dusk", "When it is dark, the light goes on", &["bright < 300"][..]),
            ("make the pump run for ten minutes", "The pump runs for 10 minutes", &["pump.high();\nwait_ms(10 * 60_000);\npump.low();"][..]),
            ("please turn the buzzer off after 10 seconds", "It beeps for 10 seconds", &["buzzer.tone(2000, 10000);"][..]),
            ("make the alarm go off after 10 seconds", "After 10 seconds, it beeps", &["wait_ms(10_000);\nbuzzer.beep();"][..]),
            ("pulse the buzzer 3 times fast", "It beeps 3 times", &["for _ in 0..3 {"][..]),
            ("when magnet is close beep twice", "When a magnet is near, it beeps 2 times", &["hall.is_low()", "for _ in 0..2 {"][..]),
            ("three beeps when the water is low", "When the water is low, it beeps 3 times", &["for _ in 0..3 {"][..]),
            ("code for a motion sensor alarm", "When somebody moves, it beeps", &["motion.is_high()"][..]),
            ("door alarm", "When the door is open, it beeps", &["door.is_high()"][..]),
            ("make a fire alarm", "When it sees a flame, it beeps", &["flame.is_low()"][..]),
            ("i want a night light", "When it is dark, the light goes on", &["bright < 300"][..]),
            ("stop the pump after filling the tank up", "When the water is high, the pump stops", &["water > 700"][..]),
            ("beep every time the light goes out", "When it is dark, it beeps", &["bright < 300"][..]),
            ("keep the garden light on all night", "When it is dark, the lamp goes on", &["lamp.high();"][..]),
            ("move the arm when i press the button", "When the button is pressed, the servo turns", &["servo.turn_to(90, 500);"][..]),
            ("listen for a clap and then light up the led", "When it hears a clap, the light goes on or off", &["board.led.toggle();"][..]),
            ("set the microphone to trigger an alarm", "When it hears a clap, it beeps", &["buzzer.beep();"][..]),
            ("notify me when the water is low", "When the water is low, it tells the computer", &["println!(\"the water is low\");"][..]),
            ("beep if the box is tilted", "When it is tilted, it beeps", &["let upright = tilt.is_high();", "if tilt.is_high() != upright {"][..]),
        ] {
            // What she cannot read yet has no title here. It must not become something else.
            if title.is_empty() {
                assert!(on(question).is_none(), "{question}: {}", on(question).unwrap().title);
                continue;
            }
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
            assert!(coach::practice(&told, boards::find(C3).unwrap()).is_some(), "{question}: {}", told.more);
        }
    }

    #[test]
    fn a_reading_is_shown_where_it_is_wished() {
        for (question, title, pieces) in [
            ("show the temperature on the oled", "The temperature on the OLED", &["use core::fmt::Write;", "Dht::dht22(PIN_A)", "Oled::new(&bus)", "write!(screen, \"{} C   \", climate.temperature)"][..]),
            ("print the temperature every second", "The temperature in the Serial tab, every 2 seconds", &["wait_ms(2000);", "println!(\"{} C\", climate.temperature)"][..]),
            ("show the distance in cm", "The distance in the Serial tab", &["println!(\"{} cm\", distance)"][..]),
            ("show the distance on the lcd", "The distance on the LCD", &["Lcd::new(&bus)", "screen.go_to(0, 0)"][..]),
            ("read a potentiometer as percent", "The knob in the Serial tab", &["knob.kilo() / 10"][..]),
            ("show the time on a display", "The time on the OLED", &["Ds3231::new(&bus)"][..]),
            ("show a counter on the tm1637 display", "A count on the four digits", &["Tm1637::new(PIN_A, PIN_B)", "digits.show_number(count);"][..]),
            ("display bme280 temperature on the oled", "The weather on the OLED", &["Bme280::new(&bus)"][..]),
            ("how to read humidity", "The humidity in the Serial tab", &["Dht::dht22(PIN_A)", "climate.humidity"][..]),
            ("read the ds18b20 every 5 seconds", "The temperature in the Serial tab, every 5 seconds", &["Ds18b20::new(PIN_A)", "wait_ms(5000);"][..]),
            ("read the light sensor and print it", "The light in the Serial tab", &["println!(\"light {}\", bright)"][..]),
            ("plot the temperature", "The temperature in the plotter", &["println!(\"temperature={}\", climate.temperature);", "wait_ms(2000);"][..]),
            ("show a graph of the light level", "The light in the plotter", &["println!(\"light={}\", bright);", "wait_ms(100);"][..]),
            ("show the temperature in large letters on the oled", "The temperature on the OLED in large letters", &["screen.print_big(climate.temperature);"][..]),
            ("show hello world on the oled", "A text on the OLED", &["screen.print(\"Hello, world!\");"][..]),
            ("display large letters saying room temp", "A text on the OLED in large letters", &["screen.print_big(\"room temp\");"][..]),
            ("please help me print the number 42 on the lcd", "A text on the LCD", &["screen.print(\"42\");"][..]),
            ("send hello world over serial", "A text in the Serial tab", &["loop {\n    println!(\"Hello, world!\");\n    wait_ms(1000);"][..]),
            ("connect the display to the i2c pins", "A text on the OLED", &["Oled::new(&bus)"][..]),
            ("log battery level every ten mins", "The battery in the Serial tab, every 10 minutes", &["let battery = 2 * input.milVolts();"][..]),
            ("read the dht11 sensor data once", "The temperature and the humidity in the Serial tab", &["Dht::dht11(PIN_A)", "break;  // once is enough"][..]),
            ("send the temperature value over uart", "The temperature over a serial port", &["board.serial(RX, TX, 9600)", "port.println(format_args!("][..]),
            ("write sensor data to a file", "The sensor into a file", &["println!(\"sensor={}\", reading);"][..]),
            ("print the button state to the serial console", "The button in the Serial tab", &["let state = if board.button.is_pressed() { \"down\" } else { \"up\" };"][..]),
            ("print the joystick position", "The joystick in the Serial tab", &["board.analog(ANALOG_B)", "println!(\"x {} y {}\", x, y)"][..]),
            ("read the sensor every two seconds", "The sensor in the Serial tab, every 2 seconds", &["sensor.kilo()"][..]),
            ("print the gyroscope readings", "The tilt in the Serial tab", &["Mpu6050::new(&bus)", "println!(\"x {} y {} z {}\", x, y, z)"][..]),
            ("show the gyro data on the lcd", "The tilt on the LCD", &["write!(screen, \"x {} y {}   \", x, y)", "screen.go_to(0, 1);"][..]),
            ("plot the x y and z axis of the accelerometer", "The tilt in the plotter", &["println!(\"x={} y={} z={}\", x, y, z)"][..]),
            ("show my gps location on the oled", "The place on the OLED", &["Gps::new(board.serial(RX, TX, 9600))", "write!(screen, \"{}   \", place)"][..]),
            ("show bme280 on the lcd", "The weather on the LCD", &["weather.pressure / 100);", "screen.go_to(0, 1);"][..]),
            ("send temp data over the serial port", "The temperature in the Serial tab", &["climate.temperature"][..]),
            ("please tell me the gas level now", "The gas level in the Serial tab", &["gas.milVolts()"][..]),
            ("show the humidity on my laptop screen", "The humidity in the Serial tab", &["println!("][..]),
            ("make a chart of the light levels", "The light in the plotter", &["light={}"][..]),
            ("display the time on four digits", "The time on the four digits", &["digits.show_time("][..]),
            ("display the humidity percentage on a 16x2 i2c screen", "The humidity on the LCD", &["Lcd::new(&bus)"][..]),
            ("show how far the wall is", "The distance in the Serial tab", &["sonar.distance_cm()"][..]),
            ("check the sensor every two minutes", "The sensor in the Serial tab, every 2 minutes", &["sensor.kilo()"][..]),
            ("check the air quality every minute", "The gas level in the Serial tab, every minute", &["\n    wait_ms(60_000);\n}"][..]),
            ("show the temperature on the oled and tell me how to wire it", "The temperature on the OLED", &["Oled::new(&bus)"][..]),
            ("help me show a clock on the oled display and give me the wiring diagram", "The time on the OLED", &["Ds3231::new(&bus)"][..]),
            ("print analog values from pin 3", "The voltage in the Serial tab", &["board.analog(3)"][..]),
            ("show the lux on the oled", "The light in lux on the OLED", &["Bh1750::new(&bus)"][..]),
            ("how can i show the count on a screen", "A count on the OLED", &["count += 1;"][..]),
            ("show random numbers on the lcd", "A random number on the LCD", &["let number = random(100);  // from 0 to 99"][..]),
            ("print a random number between 1 and 6", "A random number in the Serial tab", &["let number = 1 + random(6);  // from 1 to 6"][..]),
            ("show me the light level in percent", "The light in percent in the Serial tab", &["let percent = ldr.kilo() / 10;"][..]),
            ("display ina219 current on the oled", "The current on the OLED", &["Ina219::new(&bus)"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
            assert_eq!(told.more.matches("board.i2c").count(), usize::from(told.more.contains("&bus")), "{question}: one bus and no more");
        }
    }

    /// One word that is not known makes another wish of it, and then the notes are there as before.
    #[test]
    fn what_is_not_wholly_understood_is_left_alone() {
        let mut understood = Vec::new();
        for question in [
            "why does the light turn on when i press the button",
            "the light does not turn on when it is dark",
            "turn on the led when the wifi is connected",
            "send a message to my phone when the door opens",
            "will the led turn on when it is dark",
            "my led turns on when it is dark",
            "turn on the light when it is dark and somebody moves and it is hot",
            "make a second led blink",
            "please make a countdown that beeps twice",
            "how does a relay turn on when i press the button",
            "show the temperature on a web page",
            "what happens when i press the button",
            "turn on the light",
            "temperature",
            "open the door with an rfid card",
            "turn on the relay when the battery is low and beep twice then stop the motor",
            "how many times does it beep when it is hot",
            "make the led stop for 5 sec",
            "how to open the door with my finger",
            "show me a timer",
            "how do i read the program counter",
            "the servo only turns when i touch the wire",
            "the light flickers when i touch the wire",
            "how to tell the board to wait a second",
            "the board restarts every minute",
            "how do i reset the board if it freezes",
            "how do i close the serial monitor",
            "how far can i send data with esp now",
            "can it see the sensor",
            "check if the infrared sensor is working",
            "the motor gets hot",
            "how do i make the led blink and read a button at once",
            "can i light the led while reading the distance",
            "if the button is pressed and the light is off turn it on",
            "water pump",
            "heat lamp",
            "my fire alarm is going off",
            "what is a fire alarm",
            "stop the buzzer when the button is pressed",
            "tell me about the temperature sensor",
            "how do i make a sound with the buzzer?",
            "ultrasonic sensor trigger pin help",
            "how do i tell the computer the temperature is a number",
            "how to tell it is time",
            "do i need to know the voltage for the analog input",
            "can i use i2c for the distance sensor and display?",
            "write to flash every second",
            "flash the code when i press the button",
            "flash my board when the button is pressed",
            "light up the ring when the button is pressed",
            "beep when the temperature rises by 2 degrees",
            "blink faster every time i press the button",
            "check if my pin is high",
            "how do i make the text bigger on the screen",
            "how do i measure current with this meter",
            "the red light is blinking fast when it is too hot",
        ] {
            if let Some(told) = on(question) {
                understood.push(format!("{question}: {}", told.title));
            }
        }
        assert!(understood.is_empty(), "\n{}", understood.join("\n"));
    }

    /// The time from one flash to the next is the one that was wished, and what does not fit is not promised.
    #[test]
    fn a_rhythm_keeps_its_time() {
        for (question, lines) in [
            ("blink the led every second", "board.led.on();\n    wait_ms(200);\n    board.led.off();\n    wait_ms(800);\n}"),
            ("blink the led every half second", "wait_ms(200);\n    board.led.off();\n    wait_ms(300);"),
            ("blink the led every 100 ms", "board.led.on();\n    wait_ms(50);\n    board.led.off();\n    wait_ms(50);\n}"),
            ("blink three times every second", "for _ in 0..3 {\n        board.led.on();\n        wait_ms(80);\n        board.led.off();\n        wait_ms(80);\n    }\n    wait_ms(520);"),
            ("blink the led every 10 minutes", "wait_ms(10 * 60_000);"),
            ("beep every second when it is hot", "wait_ms(2000);"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}"));
            assert!(told.more.contains(lines), "{question}: {}", told.more);
        }
        assert!(on("beep every second when it is hot").unwrap().also.contains("every 2 seconds at most"));
        for question in ["blink four times every 100 ms", "blink the light 7 times, 40ms on", "read my dht22 every 40ms and blink the led", "beep every 40 ms when it is hot"] {
            assert!(on(question).is_none(), "{question}");
        }
    }

    #[test]
    fn the_board_that_is_named_is_meant() {
        let told = on("beep when the door opens on my pico").unwrap();
        assert!(told.also.contains("Raspberry Pi Pico") && told.also.contains("choose it at the top"), "{}", told.also);
        assert!(!on("beep when the door opens").unwrap().also.contains("at the top"));
        for question in ["beep when the door opens on my esp32-c3", "using rust beep when the door opens", "with a pico in rust beep when the door opens"] {
            assert_eq!(on(question).map(|told| told.title).as_deref(), Some("When the door opens, it beeps"), "{question}");
        }
        assert_eq!(on("turn on the board light when it is dark").unwrap().title, "When it is dark, the light goes on");
    }

    /// The coach asks for one detail more where it does not read a half, an hour or a color. These are whole wishes.
    #[test]
    fn a_wish_that_is_whole_is_not_asked_about() {
        let cx = Context { board: crate::boards::find("esp32-c3-supermini").unwrap(), source: "", help: None, problem: None, lesson: None };
        for (question, title) in [
            ("make the red light pulse once", "The LED blinks once"),
            ("blink two times every single second", "Every second, the light blinks 2 times"),
            ("make the blue led blink twice every second", "Every second, the LED blinks 2 times"),
            ("blink the led every half second", "Every 500 ms, the light blinks"),
            ("blink every five hundred ms now", "Every 500 ms, the light blinks"),
            ("blink the blue led three times quickly and stop", "The LED blinks 3 times"),
            ("toggle the relay every 2 hours", "Every 2 hours, the relay goes on or off"),
            ("turn the pump on and off every 5 minutes", "Every 5 minutes, the pump runs or stops"),
            ("blink the led once per second", "Every second, the light blinks"),
            ("toggle pin four every five hundred milliseconds", "Every 500 ms, the pin changes"),
            ("print the values of the potentiometer every 5 seconds", "The knob in the Serial tab, every 5 seconds"),
            ("blink once every twenty four hours", "Every 24 hours, the light blinks"),
        ] {
            assert_eq!(on(question).map(|told| told.title).as_deref(), Some(title), "{question}");
            let told = by_rule(question, &cx).map(|told| told.title);
            assert_ne!(told.as_deref(), Some("One detail first"), "{question}");
        }
    }

    /// A note is the answer where it was written for this very wish, and else the program is.
    #[test]
    fn a_note_goes_first_where_the_wish_is_its_own() {
        let board = &crate::boards::all()[0];
        for (question, id, is_its_own) in [
            ("please turn the fan on when it is hot", "how-fan-when-hot", true),
            ("water the plant when the soil is dry", "how-water-when-dry", true),
            ("turn the water pump on when the soil is wet", "how-water-when-dry", false),
            ("show the knob on the oled", "how-read-knob", false),
            ("if it is dark turn on the led", "led-dark", false),
            ("read a current sensor", "how-measure-current", true),
            // Its lines light a lamp, and here is a pump.
            ("run the pump for 5 seconds", "how-run-for", false),
        ] {
            let told = answer(question, board).unwrap_or_else(|| panic!("{question}"));
            let note = answers::find(id).unwrap_or_else(|| panic!("{id}"));
            assert_eq!(is_of_the_note(&told, note, board), is_its_own, "{question}: {}", told.title);
        }
        assert_eq!(answer("read a current sensor", board).unwrap().title, "The current in the Serial tab");
        let blue = answer("show the temperature of a dht11 on the oled", board).unwrap().more;
        assert!(blue.contains("Dht::dht11(PIN_A);\n") && !blue.contains("dht22"), "{blue}");
    }

    #[test]
    fn the_times_of_a_wish_are_read_with_their_units() {
        let read = |question: &str| {
            let mut words = words_in(question);
            take_times(&mut words).map(|times| (times, words.join(" ")))
        };
        let times = |every, lasts, after, count| Times { every, lasts, after, count, ..Times::default() };
        for (question, wanted, left) in [
            ("beep every 5 seconds", times(Some(5000), None, None, None), "beep"),
            ("beep once every half a minute", times(Some(30_000), None, None, None), "beep"),
            ("on for 1.5s then off", times(None, Some(1500), None, None), "on"),
            ("run the pump for 10 seconds every 6 hours", times(Some(21_600_000), Some(10_000), None, None), "run the pump"),
            ("wait 2 min then turn off", times(None, Some(120_000), None, None), ""),
            ("blink twice each second", times(Some(1000), None, None, Some(2)), "blink"),
            ("show the seconds", times(None, None, None, None), "show the seconds"),
        ] {
            assert_eq!(read(question), Some((wanted, left.to_string())), "{question}");
        }
        assert_eq!(read("beep every 5 seconds and every 7 seconds"), None);
        assert_eq!(read("make a second led blink"), None);
    }

    /// Every piece has its lines, its card and its lesson, and no two parts of one program are given the same pin.
    #[test]
    fn every_piece_is_whole() {
        for cause in &pieces().cause {
            assert!(cause.part.is_empty() || wires::parts().find(&cause.part).is_some(), "{}: no card {}", cause.name, cause.part);
            assert!(crate::lessons::find(&cause.lesson).is_some(), "{}: no lesson {}", cause.name, cause.lesson);
            assert_eq!(cause.kind == Kind::Level, !cause.over.is_empty(), "{}", cause.name);
            assert_eq!(cause.gap == 0, cause.kind != Kind::Level, "{}: a level wants a gap", cause.name);
            assert!(cause_in(&words_in(&cause.said.replace("{limit}", &cause.limit.to_string()).replace("{thing}", "door"))).is_some(), "{}: it does not know its own words", cause.name);
        }
        for reading in &pieces().reading {
            assert!(reading.part.is_empty() || wires::parts().find(&reading.part).is_some(), "{}: no card {}", reading.name, reading.part);
            assert!(crate::lessons::find(&reading.lesson).is_some(), "{}: no lesson {}", reading.name, reading.lesson);
        }
        let mut names = BTreeSet::new();
        for (name, lines) in programs() {
            assert!(names.insert(name), "{name} is there twice");
            for pin in ["PIN_A", "PIN_B", "PIN_C", "PIN_D", "(ANALOG)", "(ANALOG_B)"] {
                assert!(lines.matches(pin).count() <= 1, "{name}: {pin} is given twice\n{lines}");
            }
            assert!(!lines.contains("{1}") && !lines.contains("{limit}"), "{name}: {lines}");
            syn::parse_file(&format!("fn main() {{\n{lines}\n}}")).unwrap_or_else(|problem| panic!("{name}: {problem}\n{lines}"));
        }
        assert!(names.len() > 200, "{}", names.len());
    }
}
