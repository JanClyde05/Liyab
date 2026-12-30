//! Round 22: what is worked out on paper beside a breadboard.
//!
//! "What resistor for a red LED at 5 V?" "How long does a 2000 mAh battery last at 80 mA?" "Two 10k in parallel?" Of 52
//! such questions she worked out three, and gave a note on the matter for most of the others. The note is right and does
//! not say the number. Here the number is worked out, and each step of it is shown.
//!
//! What is no more than a sum, `sums.rs` has. A question is taken only when every word of it belongs to such a question,
//! and when it has all the numbers that are needed.

use super::facts::Row;
use super::syntax::belongs_to_another;
use super::wires::is_in;
use super::*;

mod electronics;

/// What a number is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    Volts,
    Amps,
    Ohms,
    Watts,
    Farads,
    Seconds,
    Hertz,
    AmpHours,
    Bits,
    Baud,
    Percent,
    Degrees,
    Celsius,
    Fahrenheit,
    Meters,
    Bytes,
    Henries,
    Decibels,
    /// So many decibels above a milliwatt.
    DecibelMilliwatts,
    Kilograms,
    Nothing,
}
use Of::*;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Given {
    value: f64,
    of: Of,
}

/// The units as they are written, in small letters: what they are of, and how many of the plain one.
const UNITS: &[(&str, Of, f64)] = &[
    ("v", Volts, 1.0), ("volt", Volts, 1.0), ("volts", Volts, 1.0), ("mv", Volts, 1e-3), ("millivolt", Volts, 1e-3), ("millivolts", Volts, 1e-3), ("kv", Volts, 1e3),
    ("a", Amps, 1.0), ("amp", Amps, 1.0), ("amps", Amps, 1.0), ("ampere", Amps, 1.0), ("amperes", Amps, 1.0), ("ma", Amps, 1e-3), ("milliamp", Amps, 1e-3),
    ("milliamps", Amps, 1e-3), ("ua", Amps, 1e-6), ("microamp", Amps, 1e-6), ("microamps", Amps, 1e-6),
    ("ohm", Ohms, 1.0), ("ohms", Ohms, 1.0), ("r", Ohms, 1.0), ("k", Ohms, 1e3), ("kohm", Ohms, 1e3), ("kohms", Ohms, 1e3), ("kilohm", Ohms, 1e3), ("kilohms", Ohms, 1e3),
    ("kiloohm", Ohms, 1e3), ("kiloohms", Ohms, 1e3), ("meg", Ohms, 1e6), ("megohm", Ohms, 1e6), ("megaohm", Ohms, 1e6), ("mohm", Ohms, 1e6),
    ("w", Watts, 1.0), ("watt", Watts, 1.0), ("watts", Watts, 1.0), ("mw", Watts, 1e-3), ("milliwatt", Watts, 1e-3), ("milliwatts", Watts, 1e-3), ("kw", Watts, 1e3),
    ("pf", Farads, 1e-12), ("picofarad", Farads, 1e-12), ("picofarads", Farads, 1e-12), ("nf", Farads, 1e-9), ("nanofarad", Farads, 1e-9), ("nanofarads", Farads, 1e-9),
    ("uf", Farads, 1e-6), ("microfarad", Farads, 1e-6), ("microfarads", Farads, 1e-6), ("mf", Farads, 1e-3), ("farad", Farads, 1.0), ("farads", Farads, 1.0),
    ("s", Seconds, 1.0), ("sec", Seconds, 1.0), ("secs", Seconds, 1.0), ("second", Seconds, 1.0), ("seconds", Seconds, 1.0), ("ms", Seconds, 1e-3), ("msec", Seconds, 1e-3),
    ("millisecond", Seconds, 1e-3), ("milliseconds", Seconds, 1e-3), ("us", Seconds, 1e-6), ("microsecond", Seconds, 1e-6), ("microseconds", Seconds, 1e-6),
    ("ns", Seconds, 1e-9), ("nanosecond", Seconds, 1e-9), ("nanoseconds", Seconds, 1e-9), ("min", Seconds, 60.0), ("minute", Seconds, 60.0), ("minutes", Seconds, 60.0),
    ("hour", Seconds, 3600.0), ("hours", Seconds, 3600.0),
    ("hz", Hertz, 1.0), ("hertz", Hertz, 1.0), ("khz", Hertz, 1e3), ("kilohertz", Hertz, 1e3), ("mhz", Hertz, 1e6), ("megahertz", Hertz, 1e6), ("ghz", Hertz, 1e9),
    ("rpm", Hertz, 1.0 / 60.0),
    ("mah", AmpHours, 1e-3), ("ah", AmpHours, 1.0),
    ("bit", Bits, 1.0), ("bits", Bits, 1.0), ("baud", Baud, 1.0), ("bps", Baud, 1.0), ("%", Percent, 1.0), ("percent", Percent, 1.0),
    ("degree", Degrees, 1.0), ("degrees", Degrees, 1.0), ("deg", Degrees, 1.0), ("c", Celsius, 1.0), ("celsius", Celsius, 1.0), ("f", Fahrenheit, 1.0), ("fahrenheit", Fahrenheit, 1.0),
    ("mm", Meters, 1e-3), ("cm", Meters, 1e-2), ("centimeter", Meters, 1e-2), ("centimeters", Meters, 1e-2), ("m", Meters, 1.0), ("meter", Meters, 1.0), ("meters", Meters, 1.0),
    ("inch", Meters, 0.0254), ("inches", Meters, 0.0254), ("ft", Meters, 0.3048), ("feet", Meters, 0.3048),
    ("byte", Bytes, 1.0), ("bytes", Bytes, 1.0), ("kb", Bytes, 1024.0), ("mb", Bytes, 1_048_576.0),
    ("nh", Henries, 1e-9), ("uh", Henries, 1e-6), ("microhenry", Henries, 1e-6), ("mh", Henries, 1e-3), ("millihenry", Henries, 1e-3), ("henry", Henries, 1.0), ("henries", Henries, 1.0),
    ("db", Decibels, 1.0), ("decibel", Decibels, 1.0), ("decibels", Decibels, 1.0), ("dbm", DecibelMilliwatts, 1.0),
    ("kg", Kilograms, 1.0), ("kilogram", Kilograms, 1.0), ("kilograms", Kilograms, 1.0), ("kilos", Kilograms, 1.0), ("g", Kilograms, 1e-3), ("gram", Kilograms, 1e-3), ("grams", Kilograms, 1e-3),
];

fn unit(word: &str) -> Option<(Of, f64)> {
    UNITS.iter().find(|(name, _, _)| *name == word).map(|(_, of, many)| (*of, *many))
}

/// Where to read on behind "10k", when "ohm" is said once more after it.
fn behind_ohm(letters: &[char], at: usize) -> usize {
    let from = at + letters[at..].iter().take_while(|letter| **letter == ' ').count();
    let word: String = letters[from..].iter().take_while(|letter| letter.is_alphanumeric()).collect();
    if matches!(word.as_str(), "ohm" | "ohms") { from + word.len() } else { at }
}

/// The numbers of a question with what they are of, and its words without them. Nothing for a number that cannot be read.
fn read(question: &str) -> Option<(Vec<Given>, Vec<String>)> {
    let small = question
        .to_lowercase()
        .replace(['\u{b5}', '\u{3bc}'], "u")
        .replace(['\u{3c9}', '\u{2126}'], "ohm")
        .replace('\u{2212}', "-")
        .replace('\u{b0}', " deg ")
        .replace('%', " percent ")
        .replace(['\'', '\u{2019}'], "")
        .replace("milliamp hours", "mah")
        .replace("milliamp hour", "mah")
        .replace("amp hours", "ah")
        .replace("kilo ohm", "kohm");
    let letters: Vec<char> = small.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut given: Vec<Given> = Vec::new();
    let mut at = 0;
    while at < letters.len() {
        let letter = letters[at];
        let starts_a_number = letter.is_ascii_digit() || letter == '.' && letters.get(at + 1).is_some_and(char::is_ascii_digit);
        if starts_a_number {
            let from = at;
            // "-40 c" and "minus 40 c", and not "0-10 V", "ESP32-C3" or "5 - 2".
            let has_a_sign = from > 0 && letters[from - 1] == '-' && (from == 1 || matches!(letters[from - 2], ' ' | '(' | '='));
            let is_said = words.last().is_some_and(|word| word == "minus");
            if is_said {
                words.pop();
            }
            let sign = if has_a_sign || is_said { -1.0 } else { 1.0 };
            while at < letters.len() && (letters[at].is_ascii_digit() || matches!(letters[at], '.' | ',') && letters.get(at + 1).is_some_and(char::is_ascii_digit)) {
                at += 1;
            }
            let figures: String = letters[from..at].iter().collect();
            // "1,000" is a thousand, and "3,3" is three and a bit.
            let figures = match figures.split_once(',') {
                Some((_, behind)) if behind.len() == 3 => figures.replace(',', ""),
                _ => figures.replace(',', "."),
            };
            let glued_from = at;
            while at < letters.len() && letters[at].is_ascii_alphanumeric() {
                at += 1;
            }
            let glued: String = letters[glued_from..at].iter().collect();
            // The kind of a cell is no number: an 18650 is 18 mm thick and 65 long.
            if figures == "18650" && glued.is_empty() {
                words.push(figures);
                continue;
            }
            let value: f64 = sign * figures.parse::<f64>().ok()?;
            // "4k7" is 4.7 k, "3v3" is 3.3 V and "4n7" 4.7 nF. A 2N2222 is a transistor: it has more figures.
            const BETWEEN: &[(char, Of, f64)] = &[('k', Ohms, 1e3), ('r', Ohms, 1.0), ('v', Volts, 1.0), ('p', Farads, 1e-12), ('n', Farads, 1e-9), ('u', Farads, 1e-6)];
            let between = BETWEEN.iter().find_map(|(letter, of, many)| {
                let behind = glued.strip_prefix(*letter).filter(|behind| (1..=2).contains(&behind.len()) && behind.bytes().all(|byte| byte.is_ascii_digit()))?;
                Some(Given { value: sign * format!("{figures}.{behind}").parse::<f64>().ok()? * many, of: *of })
            });
            if let Some(number) = between {
                given.push(number);
                at = behind_ohm(&letters, at);
                continue;
            }
            if let Some((of, many)) = unit(&glued) {
                given.push(Given { value: value * many, of });
                if of == Ohms {
                    at = behind_ohm(&letters, at);
                }
                continue;
            }
            if !glued.is_empty() {
                // "0x3f", "2n2222" and "5th" are words.
                words.push(format!("{figures}{glued}"));
                continue;
            }
            // The unit after a space. "A" there is mostly no ampere, and "in" is no inch.
            let mut ahead = at;
            while ahead < letters.len() && letters[ahead] == ' ' {
                ahead += 1;
            }
            let word_from = ahead;
            while ahead < letters.len() && letters[ahead].is_ascii_alphabetic() {
                ahead += 1;
            }
            // "1000 f64" are numbers of a kind, and no degrees.
            let ends_there = letters.get(ahead).is_none_or(|letter| !letter.is_alphanumeric());
            let next: String = if ends_there { letters[word_from..ahead].iter().collect() } else { String::new() };
            let is_last = letters[ahead..].iter().all(|letter| !letter.is_alphanumeric());
            // "5 m of wire" is a length.
            let behind: String = letters[ahead.min(letters.len())..].iter().skip_while(|letter| **letter == ' ').take_while(|letter| letter.is_alphanumeric()).collect();
            let is_a_length = next == "m" && matches!(behind.as_str(), "of" | "long" | "wire" | "cable" | "away");
            match unit(&next).filter(|_| !matches!(next.as_str(), "a" | "m" | "r") || is_last || is_a_length) {
                Some((of, many)) => {
                    given.push(Given { value: value * many, of });
                    at = if of == Ohms { behind_ohm(&letters, ahead) } else { ahead };
                }
                None => given.push(Given { value, of: Nothing }),
            }
            continue;
        }
        if letter.is_alphanumeric() {
            let from = at;
            while at < letters.len() && (letters[at].is_alphanumeric() || letters[at] == '_') {
                at += 1;
            }
            words.push(letters[from..at].iter().collect());
            continue;
        }
        at += 1;
    }
    // "25 degrees c" is a temperature and no angle.
    for number in &mut given {
        if number.of == Degrees {
            if let Some(at) = words.iter().position(|word| matches!(word.as_str(), "c" | "celsius" | "f" | "fahrenheit")) {
                let is_target = at > 0 && matches!(words[at - 1].as_str(), "in" | "to" | "into" | "as");
                if !is_target {
                    number.of = if words[at].starts_with('c') { Celsius } else { Fahrenheit };
                    words.remove(at);
                }
            }
        }
    }
    Some((given, words))
}

/// What any such question is made of, besides its own words.
const SAID: &str = "what whats is are the a an of for at in on with to from and my i we do does did need needs should would could can use used using calculate calculation \
    calculator calculating compute find finding get give gives tell show how much many value values which please will be it if this that by per work out long big make have \
    has one between sir maam po pls plz help me want know right correct like when so into as then there you";

fn only(words: &[String], own: &str) -> bool {
    words.iter().all(|word| is_in(word, SAID) || is_in(word, own))
}

fn says(words: &[String], any_of: &str) -> bool {
    words.iter().any(|word| is_in(word, any_of))
}

/// The one number of a kind. Nothing when there are none or several.
fn one(given: &[Given], of: Of) -> Option<f64> {
    let mut found = given.iter().filter(|number| number.of == of);
    let first = found.next()?;
    found.next().is_none().then_some(first.value)
}

fn all(given: &[Given], of: Of) -> Vec<f64> {
    given.iter().filter(|number| number.of == of).map(|number| number.value).collect()
}

/// Beside a divider or a resistor a number with nothing behind it is of ohms: "820 and 100", "680 and 4.7k".
fn as_ohms(given: &[Given]) -> Vec<Given> {
    given.iter().map(|number| if number.of == Nothing { Given { of: Ohms, ..*number } } else { *number }).collect()
}

/// Three figures are as much as any part on the table is good for.
fn near(value: f64) -> f64 {
    if value == 0.0 || !value.is_finite() {
        return value;
    }
    let step = 10f64.powi(2 - value.abs().log10().floor() as i32);
    (value * step).round() / step
}

/// A value with its unit, in the size that is read most easily.
fn shown(value: f64, of: Of) -> String {
    let value = near(value);
    if of == Ohms && value.abs() >= 1000.0 {
        // As it stands on the bag they come in: 4.7k, 1M.
        let (size, letter) = if value.abs() >= 999_999.0 { (1e6, "M") } else { (1e3, "k") };
        return format!("{}{letter}", sums::number(format!("{:.6}", value / size).parse().unwrap_or(value / size)));
    }
    let steps: &[(f64, &str)] = match of {
        Volts => &[(1.0, "V"), (1e-3, "mV")],
        Amps => &[(1.0, "A"), (1e-3, "mA"), (1e-6, "uA")],
        Ohms => &[(1.0, "ohms")],
        Watts => &[(1.0, "W"), (1e-3, "mW"), (1e-6, "uW")],
        Farads => &[(1.0, "F"), (1e-6, "uF"), (1e-9, "nF"), (1e-12, "pF")],
        Seconds => &[(3600.0, "hours"), (60.0, "minutes"), (1.0, "s"), (1e-3, "ms"), (1e-6, "us"), (1e-9, "ns")],
        Hertz => &[(1e9, "GHz"), (1e6, "MHz"), (1e3, "kHz"), (1.0, "Hz")],
        Meters => &[(1.0, "m"), (1e-2, "cm"), (1e-3, "mm")],
        Henries => &[(1.0, "H"), (1e-3, "mH"), (1e-6, "uH"), (1e-9, "nH")],
        AmpHours => &[(1e-3, "mAh")],
        _ => &[(1.0, "")],
    };
    let (size, name) = steps.iter().find(|(size, _)| value.abs() >= size * 0.999_999).or(steps.last()).copied().unwrap_or((1.0, ""));
    let figures = sums::number(format!("{:.9}", value / size).parse().unwrap_or(value / size));
    format!("{figures} {name}").trim_end().to_string()
}

/// So many hours as a person says them.
fn lasting(hours: f64) -> String {
    let (value, name) = if hours >= 24.0 * 60.0 { (hours / 24.0 / 30.4, "months") } else if hours >= 72.0 { (hours / 24.0, "days") } else if hours >= 2.0 { (hours, "hours") } else { (hours * 60.0, "minutes") };
    format!("{} {name}", sums::number(if value >= 10.0 { value.round() } else { near(value) }))
}

/// What was asked for stands first, and the steps to it after that: a number is looked for before the way to it.
fn worked(title: impl Into<String>, mut rows: Vec<Row>, next: &[&str]) -> Answer {
    rows.sort_by_key(|row| row.sign != super::facts::Sign::Result);
    Answer {
        rows,
        related: next.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect(),
        ..begun(title, "a-formula").in_the_manner(Manner::Count)
    }
}

/// The values a box of resistors has: twelve for each ten.
const VALUES: [f64; 12] = [1.0, 1.2, 1.5, 1.8, 2.2, 2.7, 3.3, 3.9, 4.7, 5.6, 6.8, 8.2];

/// The next resistor there is, going up.
fn next_value(ohms: f64) -> f64 {
    (0..7)
        .flat_map(|power| VALUES.iter().map(move |value| value * 10f64.powi(power)))
        .map(|value| near(value))
        .find(|value| *value >= ohms * 0.999)
        .unwrap_or(ohms)
}

const COLORS: [&str; 10] = ["black", "brown", "red", "orange", "yellow", "green", "blue", "violet", "grey", "white"];

/// The color of a band by the word for it, as a figure. Gold and silver are 10 and 11.
fn band(word: &str) -> Option<usize> {
    match word {
        "purple" => Some(7),
        "gray" => Some(8),
        "gold" => Some(10),
        "silver" => Some(11),
        _ => COLORS.iter().position(|color| *color == word),
    }
}

/// The three bands that say how many ohms, for a value of two figures.
fn bands_of(ohms: f64) -> Option<[&'static str; 3]> {
    (-2..=9).find_map(|power| {
        let figures = ohms / 10f64.powi(power);
        let whole = figures.round();
        if !(10.0..100.0).contains(&whole) || (figures - whole).abs() > 1e-6 * whole {
            return None;
        }
        let times = match power {
            -1 => "gold",
            -2 => "silver",
            power => COLORS[power as usize],
        };
        Some([COLORS[whole as usize / 10], COLORS[whole as usize % 10], times])
    })
}

/// What an LED keeps for itself, by its color.
const DROPS: &[(&str, f64)] = &[
    ("red", 2.0), ("orange", 2.1), ("yellow", 2.1), ("amber", 2.1), ("green", 2.2), ("blue", 3.0), ("white", 3.0), ("pink", 3.1), ("purple", 3.1), ("uv", 3.2), ("infrared", 1.2), ("ir", 1.2),
];

fn led_resistor(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "led leds resistor resistors resistance ohm ohms red orange yellow amber green blue white pink purple uv infrared ir light source power supply pin forward voltage current \
        series limiting drop size 5mm 3mm board esp32 pico arduino gpio connect wire put";
    if !says(words, "led leds") || !only(words, own) || !says(words, "resistor resistors resistance ohm ohms current") {
        return None;
    }
    let color = DROPS.iter().find(|(color, _)| words.iter().any(|word| word == color));
    let mut volts = all(given, Volts);
    volts.sort_by(|one, other| other.total_cmp(one));
    let amps = all(given, Amps);
    let ohms = all(given, Ohms);
    if volts.len() > 2 || amps.len() > 1 || ohms.len() > 1 || given.len() != volts.len() + amps.len() + ohms.len() || (volts.is_empty() && color.is_none()) {
        return None;
    }
    let supply = volts.first().copied().unwrap_or(3.3);
    let drop = volts.get(1).copied().or(color.map(|(_, drop)| *drop)).unwrap_or(2.0);
    let named = color.map_or("The LED".to_string(), |(color, _)| format!("A {color} LED"));
    let mut rows = Vec::new();
    if volts.is_empty() {
        rows.push(Row::plain("From a pin", "3.3 V"));
    }
    if supply <= drop {
        rows.push(Row::plain("The supply", shown(supply, Volts)));
        rows.push(Row::result("It stays dark", format!("{named} wants {} of its own before it lights.", shown(drop, Volts))));
        return Some(worked("The resistor of an LED", rows, &["led", "where-resistor"]));
    }
    rows.push(Row::plain(named, format!("keeps some {} for itself", shown(drop, Volts))));
    rows.push(Row::plain("Over the resistor", format!("{} - {} = {}", shown(supply, Volts), shown(drop, Volts), shown(supply - drop, Volts))));
    if let Some(ohms) = ohms.first().filter(|ohms| **ohms > 0.0 && amps.is_empty()) {
        rows.push(Row::result("Current", format!("{} / {} = {}", shown(supply - drop, Volts), shown(*ohms, Ohms), shown((supply - drop) / ohms, Amps))));
        return Some(worked("The current of an LED", rows, &["led", "output-current"]));
    }
    let amps = amps.first().copied().filter(|amps| *amps > 0.0 && ohms.is_empty()).or(Some(0.010).filter(|_| amps.is_empty() && ohms.is_empty()))?;
    let wanted = (supply - drop) / amps;
    let taken = next_value(wanted);
    rows.push(Row::plain("The resistor", format!("{} / {} = {}", shown(supply - drop, Volts), shown(amps, Amps), shown(wanted, Ohms))));
    let bands = bands_of(taken);
    let is_made = (taken - wanted).abs() < 0.005 * wanted;
    rows.push(Row::result(
        "Take",
        if is_made { shown(taken, Ohms) } else { format!("{}, the next there is above {}", shown(taken, Ohms), shown(wanted, Ohms)) },
    ));
    let heat = (supply - drop) * (supply - drop) / taken;
    if heat > 0.2 {
        rows.push(Row::plain("It gets warm", format!("{}: take one for 1 W, or a driver.", shown(heat, Watts))));
    }
    if amps > 0.0205 {
        rows.push(Row::plain("Mind", format!("{} is more than a pin gives. Switch it with a transistor.", shown(amps, Amps))));
    }
    let mut answer = worked("The resistor of an LED", rows, &["led", "where-resistor"]);
    answer.bands = bands.map(|bands| bands.iter().copied().chain(["gold"]).collect()).unwrap_or_default();
    Some(answer)
}

fn divider(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "voltage divider dividers divide divides dividing divided resistor resistors resistive output input signal down level pin values esp32 pico board battery drop reduce circuit";
    if !says(words, "divider dividers divide divides dividing divided") || !only(words, own) {
        return None;
    }
    // "Divider 5 to 3.3" speaks of volts, and every other number with nothing behind it of ohms.
    let are_volts = given.len() == 2 && says(words, "to") && given.iter().all(|number| matches!(number.of, Nothing | Volts));
    let given: Vec<Given> = if are_volts { given.iter().map(|number| Given { of: Volts, ..*number }).collect() } else { as_ohms(given) };
    let given = given.as_slice();
    let ohms = all(given, Ohms);
    let volts = all(given, Volts);
    if given.len() != ohms.len() + volts.len() {
        return None;
    }
    match (volts.as_slice(), ohms.as_slice()) {
        ([volts], [first, second]) if first + second > 0.0 => {
            let out = volts * second / (first + second);
            let mut rows = vec![
                Row::plain("From the signal", format!("{} to the pin", shown(*first, Ohms))),
                Row::plain("From the pin", format!("{} to ground", shown(*second, Ohms))),
                Row::result("At the pin", format!("{} x {} / {} = {}", shown(*volts, Volts), shown(*second, Ohms), shown(first + second, Ohms), shown(out, Volts))),
            ];
            if (first - second).abs() > 1.0 {
                rows.push(Row::plain("The other way round", format!("{} at the pin", shown(volts * first / (first + second), Volts))));
            }
            if out > 3.35 {
                rows.push(Row::plain("Mind", "That is too much for a pin of these boards: they bear 3.3 V."));
            }
            Some(worked("A voltage divider", rows, &["voltage-divider", "which-divider"]))
        }
        ([one, other], []) if one != other && *one > 0.0 && *other > 0.0 => {
            let (high, low) = (one.max(*other), one.min(*other));
            // The pairs that a box of resistors has, some ten thousand ohms together, and never much above what is wanted.
            let values: Vec<f64> = VALUES.iter().copied().chain([2.0, 5.1]).collect();
            let of_the_box = |power: i32| values.iter().map(move |value| near(value * 10f64.powi(power))).collect::<Vec<_>>();
            let every: Vec<f64> = [3, 4].into_iter().flat_map(of_the_box).collect();
            let pairs: Vec<(f64, f64, f64)> = every
                .iter()
                .flat_map(|first| every.iter().map(move |second| (*first, *second, high * second / (first + second))))
                .filter(|(first, second, out)| *out <= low * 1.011 && (8_000.0..=100_000.0).contains(&(first + second)))
                .collect();
            // How far it is off, in whole hundredths: 10k and 20k are as good as 5.1k and 10k, and take less current.
            let off = |pair: &(f64, f64, f64)| ((pair.2 - low).abs() / low * 80.0).floor() as i64;
            let has_a_ten = |pair: &&(f64, f64, f64)| pair.0 == 10_000.0 || pair.1 == 10_000.0;
            let best = |among: Vec<&(f64, f64, f64)>| among.into_iter().min_by(|one, other| off(one).cmp(&off(other)).then((other.0 + other.1).total_cmp(&(one.0 + one.1)))).copied();
            let (first, second, out) =
                best(pairs.iter().filter(has_a_ten).collect()).filter(|pair| off(pair) <= 4).or_else(|| best(pairs.iter().collect()))?;
            Some(worked(
                format!("A divider from {} to {}", shown(high, Volts), shown(low, Volts)),
                vec![
                    Row::result("From the signal", format!("{} to the pin", shown(first, Ohms))),
                    Row::result("From the pin", format!("{} to ground", shown(second, Ohms))),
                    Row::plain("At the pin", format!("{} x {} / {} = {}", shown(high, Volts), shown(second, Ohms), shown(first + second, Ohms), shown(out, Volts))),
                    Row::plain("Only for a signal", "It feeds nothing: a part wants a regulator."),
                ],
                &["voltage-divider", "levels"],
            ))
        }
        _ => None,
    }
}

fn battery(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "battery batteries last lasts lasting life run runs running hours hour days lipo lithium cell pack 18650 power powering esp32 pico board project microcontroller load current draw draws \
        drawing time continuously capacity powered feed";
    let holds = one(given, AmpHours)?;
    if !only(words, own) || holds <= 0.0 {
        return None;
    }
    let next = &["battery-life", "wifi-power", "sleep"];
    let held = shown(holds, AmpHours);
    if let Some(amps) = one(given, Amps).filter(|amps| *amps > 0.0 && given.len() == 2) {
        let hours = holds / amps;
        return Some(worked(
            "How long the battery lasts",
            vec![
                Row::plain("By the numbers", format!("{held} / {} = {}", shown(amps, Amps), lasting(hours))),
                Row::result("Count on", lasting(hours * 0.8)),
                Row::plain("Why less", "A battery gives about four fifths of what is printed on it."),
            ],
            next,
        ));
    }
    let of_a_board = says(words, "esp32 board pico project microcontroller");
    (given.len() == 1 && of_a_board).then(|| {
        worked(
            "How long the battery lasts",
            vec![
                Row::result("Awake all the time", format!("{held} / 80 mA = {}, and some {} of them in truth.", lasting(holds / 0.080), lasting(holds / 0.080 * 0.8))),
                Row::result("Asleep in between", format!("{held} / 0.3 mA = {}: awake for 2 seconds in every 10 minutes.", lasting(holds / 0.0003))),
                Row::plain("The 80 mA", "are a guess for a board with Wi-Fi. Measure yours with a multimeter in the wire of the battery."),
            ],
            next,
        )
    })
}

/// Round 28: "base resistor for 100 mA at 3.3 V". A twentieth of the load into the base opens a common NPN transistor for sure.
fn base_resistor(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "base resistor resistors transistor npn 2n2222 bc547 bc337 load switch pin gpio led relay motor collector gain hfe beta dc";
    // The gain says how large the resistor may be at the most. It is no reason to take that one.
    let gain = one(given, Nothing).filter(|gain| (10.0..=1000.0).contains(gain) && says(words, "gain hfe beta"));
    let load = one(given, Amps).filter(|amps| (0.001..=1.0).contains(amps))?;
    let volts = match all(given, Volts).as_slice() {
        [] => 3.3,
        [volts] if (1.5..=24.0).contains(volts) => *volts,
        _ => return None,
    };
    if given.len() > 2 + usize::from(gain.is_some()) || !only(words, own) || !says(words, "base") || !says(words, "resistor resistors transistor npn 2n2222 bc547 bc337") {
        return None;
    }
    let into = load / 20.0;
    let exact = (volts - 0.7) / into;
    // The next smaller one, so that rather more than less flows into the base.
    let taken = (0..7).flat_map(|power| VALUES.iter().map(move |value| near(value * 10f64.powi(power)))).filter(|value| *value <= exact * 1.001).fold(1.0, f64::max);
    let mut rows = vec![
        Row::result("Take", format!("{}, the next there is below {}", shown(taken, Ohms), shown(exact, Ohms))),
        Row::plain("Into the base", format!("a twentieth of the load: {} / 20 = {}", shown(load, Amps), shown(into, Amps))),
        Row::plain("Over the resistor", format!("{} - 0.7 V = {}", shown(volts, Volts), shown(volts - 0.7, Volts))),
        Row::plain("The way to it", format!("{} / {} = {}", shown(volts - 0.7, Volts), shown(into, Amps), shown(exact, Ohms))),
    ];
    if let Some(gain) = gain {
        let most = (volts - 0.7) / (load / gain);
        rows.push(Row::result("At the most, by its gain", format!("{} / ({} / {}) = {}", shown(volts - 0.7, Volts), shown(load, Amps), sums::number(gain), shown(most, Ohms))));
    }
    if into > 0.02 {
        rows.push(Row::plain("Too much for a pin", "Take a MOSFET that opens at 3.3 V, or a Darlington such as the TIP120."));
    }
    Some(worked("The resistor at a base", rows, &["transistor", "switch-choice"]))
}

/// A kind of cell: the words for it, how it is called over an answer, and its volts as they are named, full and empty.
struct Cell {
    said: &'static str,
    name: &'static str,
    volts: f64,
    full: f64,
    empty: f64,
}

const LITHIUM: Cell = Cell { said: "18650 lipo lithium li ion 21700 14500", name: "Lithium cells", volts: 3.6, full: 4.2, empty: 3.0 };
const AA: Cell = Cell { said: "aa aaa alkaline mignon", name: "AA cells", volts: 1.5, full: 1.6, empty: 1.0 };
const OTHERS: [Cell; 2] = [
    Cell { said: "lifepo4 lifepo", name: "LiFePO4 cells", volts: 3.2, full: 3.65, empty: 2.5 },
    Cell { said: "nimh nicd rechargeable", name: "Rechargeable AA cells", volts: 1.2, full: 1.4, empty: 1.0 },
];

/// "Rechargeable AA batteries" are the ones that are named first.
fn cell_in(words: &[String]) -> Option<&'static Cell> {
    OTHERS.iter().chain([&AA, &LITHIUM]).find(|cell| says(words, cell.said))
}

const ABOUT_CELLS: &str = "18650 cell cells battery batteries lipo lithium ion li pack packs series row connect connected wire build together serial output total rated s bms combine reach volt volts voltage nominal \
    number 21700 14500 aa aaa alkaline mignon nimh nicd rechargeable lifepo4 lifepo size sized side parallel in";

/// Round 28: "how many 18650 batteries to make 12 V", "how many 1.5 V batteries for 9 V". Cells in a row, between empty and full.
fn cells(given: &[Given], words: &[String]) -> Option<Answer> {
    if !only(words, ABOUT_CELLS) || !says(words, "many number series row") || !says(words, "battery batteries cell cells 18650 lipo pack") {
        return None;
    }
    let volts = all(given, Volts);
    let in_a_row = |volts: f64, one: f64| (volts / one).round().max(1.0);
    let way = |volts: f64, one: f64| format!("{} / {} = {}", shown(volts, Volts), shown(one, Volts), sums::number(near(volts / one)));
    match (volts.as_slice(), cell_in(words)) {
        // Both are said: the smaller number is the cell.
        ([one, other], _) if given.len() == 2 && one != other && one.min(*other) >= 1.0 => {
            let (cell, volts) = (one.min(*other), one.max(*other));
            let count = in_a_row(volts, cell);
            Some(worked(
                format!("{} out of cells of {}", shown(volts, Volts), shown(cell, Volts)),
                vec![
                    Row::result("In a row", format!("{} cells", sums::number(count))),
                    Row::plain("The way to it", way(volts, cell)),
                    Row::plain("For more hours", "Put two or more side by side in each place of the row: the hours add up, and the volts stay."),
                    Row::plain("Mind", "All of them shall be of one kind and one age, and equally full."),
                ],
                &["two-batteries", "battery-life"],
            ))
        }
        ([volts], Some(cell)) if given.len() == 1 && (cell.volts * 1.5..=100.0).contains(volts) => {
            let row = in_a_row(*volts, cell.volts);
            let count = sums::number(row);
            let last = if cell.volts > 3.0 {
                Row::plain("Never without", format!("A circuit that protects and balances them, sold as a BMS for {count}S, and cells of the same kind and age."))
            } else {
                Row::plain("Mind", "All of them shall be of one kind and one age, and equally full.")
            };
            Some(worked(
                format!("{} for {}", cell.name, shown(*volts, Volts)),
                vec![
                    Row::result("In a row", format!("{count} cells")),
                    Row::plain("The way to it", way(*volts, cell.volts)),
                    Row::plain("When they are full", format!("{count} x {} = {}", shown(cell.full, Volts), shown(row * cell.full, Volts))),
                    Row::plain("When they are empty", format!("{count} x {} = {}", shown(cell.empty, Volts), shown(row * cell.empty, Volts))),
                    Row::plain("For more hours", "Put two or more of them side by side in each place of the row: the hours add up, and the volts stay."),
                    last,
                ],
                &["battery", "battery-life"],
            ))
        }
        // Which cells, nobody said: the two that people have.
        ([volts], None) if given.len() == 1 && (6.0..=100.0).contains(volts) => Some(worked(
            format!("Cells for {}", shown(*volts, Volts)),
            vec![
                Row::result("Lithium, 3.6 V each", format!("{} in a row: {}", sums::number(in_a_row(*volts, LITHIUM.volts)), way(*volts, LITHIUM.volts))),
                Row::result("AA, 1.5 V each", format!("{} in a row: {}", sums::number(in_a_row(*volts, AA.volts)), way(*volts, AA.volts))),
                Row::plain("For more hours", "Put two or more of them side by side in each place of the row: the hours add up, and the volts stay."),
            ],
            &["two-batteries", "battery-life"],
        )),
        _ => None,
    }
}

/// "How many volts do 4 AA batteries make".
fn cells_make(given: &[Given], words: &[String]) -> Option<Answer> {
    let count = one(given, Nothing).filter(|count| (1.0..=50.0).contains(count) && count.fract() == 0.0)?;
    let cell = cell_in(words)?;
    if given.len() != 1 || !only(words, ABOUT_CELLS) || !says(words, "volt volts voltage") {
        return None;
    }
    let many = sums::number(count);
    let row = |one: f64| format!("{many} x {} = {}", shown(one, Volts), shown(count * one, Volts));
    Some(worked(
        format!("{}: {many} of them", cell.name),
        vec![
            Row::result("In a row", row(cell.volts)),
            Row::plain("When they are full", row(cell.full)),
            Row::plain("When they are empty", row(cell.empty)),
            Row::plain("Side by side", format!("{}, and they last {many} times as long", shown(cell.volts, Volts))),
        ],
        &["two-batteries", "battery-life"],
    ))
}

/// Volts, amperes, ohms and watts: any two give the others.
fn ohms_law(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "ohm ohms law current voltage resistance resistor power watt watts wattage amp amps ampere amperes milliamps volt volts drop dropped through across over flows flow flowing consume \
        consumes dissipate dissipates dissipated heat load draw draws supply no equal equals bulb lamp light motor pump fan heater iron device appliance ac dc mains";
    let asks = "current voltage resistance resistor power watt watts wattage amp amps ampere amperes milliamps volt volts drop ohm ohms heat";
    if given.len() != 2 || given[0].of == given[1].of || !only(words, own) || !says(words, asks) || given.iter().any(|number| number.value <= 0.0) {
        return None;
    }
    let of = |of: Of| one(given, of);
    let (volts, amps) = match (of(Volts), of(Amps), of(Ohms), of(Watts)) {
        (Some(volts), Some(amps), None, None) => (volts, amps),
        (Some(volts), None, Some(ohms), None) => (volts, volts / ohms),
        (None, Some(amps), Some(ohms), None) => (amps * ohms, amps),
        (Some(volts), None, None, Some(watts)) => (volts, watts / volts),
        (None, Some(amps), None, Some(watts)) => (watts / amps, amps),
        (None, None, Some(ohms), Some(watts)) => ((watts * ohms).sqrt(), (watts / ohms).sqrt()),
        _ => return None,
    };
    let (ohms, watts) = (volts / amps, volts * amps);
    let (v, a, r, w) = (shown(volts, Volts), shown(amps, Amps), shown(ohms, Ohms), shown(watts, Watts));
    let mut rows: Vec<Row> = Vec::new();
    // What is asked for, where the words say it. "The resistor" that a current goes through is given.
    let wants_power = says(words, "power watt watts wattage heat");
    let wants_current = says(words, "current amp amps ampere amperes milliamps") && of(Amps).is_none();
    let wants_ohms = says(words, "resistance resistor ohm ohms");
    let mut line = |of_this: Of, name: &str, value: String| {
        if of(of_this).is_some() || of_this == Ohms && !wants_ohms && (wants_power || wants_current) {
            return;
        }
        let is_wanted = match of_this {
            Watts => wants_power,
            Amps => wants_current && !wants_power,
            _ => !wants_power && !wants_current,
        };
        rows.push(if is_wanted { Row::result(name, value) } else { Row::plain(name, value) });
    };
    line(Volts, "Voltage", if of(Watts).is_some() { format!("{w} / {a} = {v}") } else { format!("{a} x {r} = {v}") });
    line(Amps, "Current", if of(Watts).is_some() && of(Volts).is_some() { format!("{w} / {v} = {a}") } else { format!("{v} / {r} = {a}") });
    line(Ohms, "Resistance", format!("{v} / {a} = {r}"));
    line(Watts, "Power", format!("{v} x {a} = {w}"));
    if watts > 0.25 && of(Ohms).is_some() {
        rows.push(Row::plain("Mind", "A common resistor stands a quarter of a watt."));
    }
    Some(worked("Ohm's law", rows, &["ohms-law", "resistor-watts"]))
}

fn period(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "period frequency cycle cycles wave square signal hz hertz pulse pulses second time rate full clock ms us milliseconds microseconds pwm timer";
    if given.len() != 1 || !only(words, own) || !says(words, "period frequency cycle cycles rate hz hertz") {
        return None;
    }
    let (title, rows) = match (one(given, Hertz), one(given, Seconds)) {
        (Some(hertz), None) if hertz > 0.0 => (
            format!("One round at {}", shown(hertz, Hertz)),
            vec![Row::plain("Half of it", format!("{}: so long it is high, and so long low.", shown(0.5 / hertz, Seconds))), Row::result("One round", format!("1 / {} = {}", shown(hertz, Hertz), shown(1.0 / hertz, Seconds)))],
        ),
        (None, Some(seconds)) if seconds > 0.0 => (
            format!("A round of {}", shown(seconds, Seconds)),
            vec![Row::result("How often", format!("1 / {} = {}", shown(seconds, Seconds), shown(1.0 / seconds, Hertz)))],
        ),
        _ => return None,
    };
    Some(worked(title, rows, &["pwm-wrap", "timers"]))
}

/// The colors of the bands of a resistor, read or written.
fn bands(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "resistor resistors color colors colour colours code codes band bands stripe stripes ring rings ohm ohms mean means read 4 5 four five first last";
    let seen: Vec<usize> = words.iter().filter_map(|word| band(word)).collect();
    let next = &["resistor-rings", "ohms-law"];
    if seen.is_empty() {
        let ohms = one(given, Ohms).filter(|ohms| given.len() == 1 && *ohms > 0.0)?;
        if !only(words, own) || !says(words, "color colors colour colours band bands stripe stripes ring rings") {
            return None;
        }
        let [first, second, times] = bands_of(ohms)?;
        let five = bands_of(ohms / 10.0).map(|[_, _, times]| format!("{first}, {second}, black, {times} and brown (1 %)"));
        let mut rows = vec![Row::result("Four bands", format!("{first}, {second}, {times} and gold (5 %)"))];
        rows.extend(five.map(|five| Row::plain("Five bands", five)));
        let mut answer = worked(format!("The colors of {}", shown(ohms, Ohms)), rows, next);
        answer.bands = vec![first, second, times, "gold"];
        return Some(answer);
    }
    let others: Vec<String> = words.iter().filter(|word| band(word).is_none()).cloned().collect();
    if !given.is_empty() || !(3..=5).contains(&seen.len()) || !only(&others, own) {
        return None;
    }
    // Three colors alone may be those of a light: they are read as a resistor when there is one of that value.
    let (figures, behind) = if seen.len() == 5 { seen.split_at(3) } else { seen.split_at(2) };
    if figures.iter().any(|figure| *figure > 9) || figures[0] == 0 {
        return None;
    }
    let number = figures.iter().fold(0.0, |number, figure| number * 10.0 + *figure as f64);
    let times = match behind[0] {
        10 => 0.1,
        11 => 0.01,
        power => 10f64.powi(power as i32),
    };
    let ohms = number * times;
    let is_a_value = VALUES.iter().any(|value| (value * 10.0 - number / if seen.len() == 5 { 10.0 } else { 1.0 }).abs() < 0.01);
    if !says(words, "resistor resistors band bands code ohm ohms gold silver stripe stripes ring rings") && !is_a_value {
        return None;
    }
    let good_to = match behind.get(1) {
        None => "20 %, as it has no fourth band",
        Some(10) => "5 %",
        Some(11) => "10 %",
        Some(1) => "1 %",
        Some(2) => "2 %",
        Some(5) => "0.5 %",
        Some(6) => "0.25 %",
        Some(7) => "0.1 %",
        Some(_) => return None,
    };
    let name = |figure: usize| match figure {
        10 => "gold",
        11 => "silver",
        figure => COLORS[figure],
    };
    let mut rows = vec![
        Row::plain("The figures", format!("{} = {number}", figures.iter().map(|figure| name(*figure)).collect::<Vec<_>>().join(", "))),
        Row::plain("Times", format!("{} = {}", name(behind[0]), sums::number(times))),
        Row::result("The resistor", shown(ohms, Ohms)),
        Row::plain("Good to", good_to),
    ];
    if seen.len() == 3 {
        rows.pop();
    }
    let mut answer = worked("A resistor by its colors", rows, next);
    answer.bands = seen.iter().map(|figure| name(*figure)).collect();
    Some(answer)
}

/// Resistors or capacitors side by side, and one after the other.
fn joined(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "parallel series resistor resistors resistance capacitor capacitors capacitance cap caps total combined together two three four five six equivalent put";
    let is_parallel = says(words, "parallel");
    if is_parallel == says(words, "series") || !only(words, own) || given.is_empty() {
        return None;
    }
    // "2 10k resistors" are two of them, and "33 and 2.7k" is one of each. Where it could be both, nothing is said.
    let bare = all(given, Nothing);
    let has_an_and = says(words, "and");
    let may_count = |number: &Given| number.of == Nothing && number.value.fract() == 0.0 && (2.0..=20.0).contains(&number.value);
    let is_a_count = given.len() == 2 && bare.len() == 1 && !has_an_and && given.iter().any(may_count);
    let as_many = as_ohms(given);
    let given = if bare.is_empty() || is_a_count {
        given
    } else {
        let is_of_resistors = says(words, "resistor resistors resistance ohm ohms") || given.iter().any(|number| number.of == Ohms);
        let may_be_both = given.len() > 2 && may_count(&given[0]) && given[1].of != Nothing || given.len() == 2 && bare.len() == 2 && !has_an_and;
        if !is_of_resistors || may_be_both {
            return None;
        }
        as_many.as_slice()
    };
    let of = given.iter().map(|number| number.of).find(|of| *of != Nothing)?;
    if !matches!(of, Ohms | Farads) || given.iter().any(|number| number.value <= 0.0) {
        return None;
    }
    let mut values = all(given, of);
    let many = ["one", "two", "three", "four", "five", "six"].iter().position(|name| words.iter().any(|word| word == name)).filter(|at| *at > 0).map(|at| at + 1);
    match (values.len(), many, given.len()) {
        (1, Some(many), 1) => values = vec![values[0]; many],
        (1, None, 2) => {
            // "2 10k resistors in parallel".
            let many = one(given, Nothing).filter(|many| (2.0..=20.0).contains(many) && many.fract() == 0.0)?;
            values = vec![values[0]; many as usize];
        }
        (several, _, all) if several >= 2 && several == all => {}
        _ => return None,
    }
    // Resistors in a row add up, and so do capacitors side by side.
    let adds = is_parallel == (of == Farads);
    let total = if adds { values.iter().sum::<f64>() } else { 1.0 / values.iter().map(|value| 1.0 / value).sum::<f64>() };
    let list: Vec<String> = values.iter().map(|value| shown(*value, of)).collect();
    let how = if adds {
        list.join(" + ")
    } else if let [first, second] = list.as_slice() {
        format!("{first} x {second} / {}", shown(values.iter().sum(), of))
    } else {
        format!("1 / ({})", list.iter().map(|value| format!("1 / {value}")).collect::<Vec<_>>().join(" + "))
    };
    let title = format!("{} in {}", if of == Ohms { "Resistors" } else { "Capacitors" }, if is_parallel { "parallel" } else { "series" });
    Some(worked(title, vec![Row::plain("The sum", how), Row::result("Together", shown(total, of))], &["ohms-law", "resistor-rings"]))
}

/// A resistor and a capacitor: how fast it fills, and what a filter of them lets through.
fn filter(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "rc time constant tau cutoff cut off corner frequency low high pass filter charge charges charging capacitor resistor cap lowpass highpass fill full takes take hardware circuit";
    let given = &as_ohms(given);
    let (ohms, farads) = (one(given, Ohms)?, one(given, Farads)?);
    if given.len() != 2 || !only(words, own) || ohms <= 0.0 || farads <= 0.0 || !says(words, "rc constant tau cutoff cut corner filter pass lowpass highpass charge charges charging fill full frequency") {
        return None;
    }
    let tau = ohms * farads;
    let of_a_filter = says(words, "cutoff cut corner frequency filter pass lowpass highpass");
    let time = Row::plain("Time constant", format!("{} x {} = {}", shown(ohms, Ohms), shown(farads, Farads), shown(tau, Seconds)));
    let full = format!("after 5 of them, {}. After one it has 63 %.", shown(tau * 5.0, Seconds));
    let cutoff = format!("1 / (2 x 3.14 x {}) = {}", shown(tau, Seconds), shown(1.0 / (std::f64::consts::TAU * tau), Hertz));
    let rows = if of_a_filter {
        vec![time, Row::result("Cutoff", cutoff)]
    } else {
        vec![Row { sign: super::facts::Sign::Result, ..time }, Row::plain("Full", full), Row::plain("As a filter", cutoff)]
    };
    Some(worked("A resistor and a capacitor", rows, &["button", "adc-off"]))
}

/// How much goes over a serial line.
fn serial(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "byte bytes send sending sent second seconds time take takes transfer rate speed baud uart serial character characters letter letters fast data transmit long receive line";
    let baud = one(given, Baud).or_else(|| one(given, Nothing).filter(|_| says(words, "baud")))?;
    let bytes = one(given, Bytes);
    if !only(words, own) || !says(words, "byte bytes character characters letter letters send sending transfer transmit data") || baud < 50.0 || given.len() != 1 + usize::from(bytes.is_some()) {
        return None;
    }
    let mut rows = vec![
        Row::plain("One byte", format!("10 bits, with its start and its stop: 10 / {} = {}", sums::number(baud), shown(10.0 / baud, Seconds))),
        Row::plain("In a second", format!("{} / 10 = {} bytes", sums::number(baud), sums::number((baud / 10.0).floor()))),
    ];
    match bytes.filter(|bytes| *bytes > 1.0) {
        Some(bytes) => rows.push(Row::result(format!("{} bytes", sums::number(bytes)), shown(bytes * 10.0 / baud, Seconds))),
        None => {
            let at = usize::from(!says(words, "time long"));
            rows[at].sign = super::facts::Sign::Result;
        }
    }
    Some(worked(format!("Over a line of {} baud", sums::number(baud)), rows, &["baud-rates", "uart"]))
}

fn duty(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "duty cycle pwm percent bit bits resolution compare set level on off high time pulse width number count voltage average mean";
    let percent = one(given, Percent)?;
    if given.len() != 2 || !only(words, own) || !says(words, "duty pwm") && one(given, Bits).is_none() || !(0.0..=100.0).contains(&percent) {
        return None;
    }
    if let Some(bits) = one(given, Bits).filter(|bits| (1.0..=20.0).contains(bits)) {
        let top = 2f64.powf(bits) - 1.0;
        return Some(worked(
            "The duty cycle as a number",
            vec![
                Row::plain("All of it", format!("2 to the power of {}, less 1 = {}", sums::number(bits), sums::number(top))),
                Row::result(format!("{} %", sums::number(percent)), format!("{} x {} / 100 = {}", sums::number(top), sums::number(percent), sums::number((top * percent / 100.0).round()))),
            ],
            &["duty-cycle", "pwm-wrap"],
        ));
    }
    // Round 28: "PWM 25 percent of 3.3 V", and which voltage a motor or a slow filter makes of it.
    if let Some(volts) = one(given, Volts) {
        return Some(worked(
            "The duty cycle as a voltage",
            vec![
                Row::result("Acts like", format!("{} x {} / 100 = {}", shown(volts, Volts), sums::number(percent), shown(volts * percent / 100.0, Volts))),
                Row::plain("At the pin", format!("still only 0 V and {}, one after the other.", shown(volts, Volts))),
            ],
            &["duty-cycle", "pwm-wrap"],
        ));
    }
    let round = one(given, Hertz).filter(|hertz| *hertz > 0.0).map(|hertz| 1.0 / hertz).or(one(given, Seconds))?;
    Some(worked(
        "The duty cycle as a time",
        vec![
            Row::plain("One round", shown(round, Seconds)),
            Row::result("High for", format!("{} x {} / 100 = {}", shown(round, Seconds), sums::number(percent), shown(round * percent / 100.0, Seconds))),
        ],
        &["duty-cycle", "pwm-wrap"],
    ))
}

fn servo(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "servo servos pulse pulses width length angle position sg90 mg90s mg996r microseconds us ms move turn degrees";
    let degrees = one(given, Degrees).or_else(|| one(given, Nothing)).filter(|degrees| given.len() == 1 && (0.0..=360.0).contains(degrees))?;
    if !says(words, "servo servos") || !says(words, "pulse pulses width length microseconds us ms") || !only(words, own) {
        return None;
    }
    let pulse = |from: f64, to: f64| from + (to - from) * degrees.min(180.0) / 180.0;
    Some(worked(
        format!("The pulse of a servo at {} degrees", sums::number(degrees.min(180.0))),
        vec![
            Row::result("Liyab libraries", format!("500 + 1900 x {} / 180 = {} us, for a servo from 500 to 2400", sums::number(degrees.min(180.0)), sums::number(pulse(500.0, 2400.0).round()))),
            Row::plain("By the book", format!("{} us, for a servo from 1000 to 2000", sums::number(pulse(1000.0, 2000.0).round()))),
            Row::plain("Again", "every 20 ms, for as long as it is to hold."),
        ],
        &["servo", "how-servo-sweep"],
    ))
}

fn temperature(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "c f celsius fahrenheit degrees degree temperature convert converted deg dew point humidity air relative";
    if !only(words, own) {
        return None;
    }
    if says(words, "dew") && given.len() == 2 {
        let (warm, damp) = (one(given, Celsius).or_else(|| one(given, Degrees)).or_else(|| one(given, Nothing))?, one(given, Percent).filter(|damp| *damp > 0.0 && *damp <= 100.0)?);
        // The formula of Magnus, good to half a degree from -45 to 60.
        let part = (damp / 100.0).ln() + 17.62 * warm / (243.12 + warm);
        let dew = 243.12 * part / (17.62 - part);
        return Some(worked(
            "The dew point",
            vec![
                Row::plain("The air", format!("{} C with {} % humidity", sums::number(warm), sums::number(damp))),
                Row::result("Dew point", format!("{} C, by the formula of Magnus. What is colder than that gets wet.", sums::number((dew * 10.0).round() / 10.0))),
            ],
            &["how-temperature"],
        ));
    }
    if given.len() != 1 {
        return None;
    }
    let to_f = |warm: f64| warm * 9.0 / 5.0 + 32.0;
    let to_c = |warm: f64| (warm - 32.0) * 5.0 / 9.0;
    let tenth = |value: f64| sums::number((value * 10.0).round() / 10.0);
    let number = given[0];
    // "C to F 25": the word before "to" is what the number is of.
    let from = match number.of {
        Celsius | Fahrenheit => number.of,
        Nothing | Degrees => {
            let first = words.iter().find(|word| matches!(word.as_str(), "c" | "celsius" | "f" | "fahrenheit"))?;
            if first.starts_with('c') { Celsius } else { Fahrenheit }
        }
        _ => return None,
    };
    let other = if from == Celsius { "f fahrenheit" } else { "c celsius" };
    if !says(words, other) {
        return None;
    }
    let value = sums::number(number.value);
    let (title, row) = if from == Celsius {
        (format!("{value} C = {} F", tenth(to_f(number.value))), Row::result("Fahrenheit", format!("{value} x 9 / 5 + 32 = {}", tenth(to_f(number.value)))))
    } else {
        (format!("{value} F = {} C", tenth(to_c(number.value))), Row::result("Celsius", format!("({value} - 32) x 5 / 9 = {}", tenth(to_c(number.value)))))
    };
    Some(worked(title, vec![row], &["how-temperature"]))
}

/// The way of a sound there and back.
fn echo(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "echo distance ultrasonic sonar sound speed pulse time travel far hc sr04 hcsr04 sensor cm centimeters us microseconds away back";
    if given.len() != 1 || !says(words, "echo distance ultrasonic sonar sound sr04 hcsr04") || !only(words, own) {
        return None;
    }
    let next = &["distance", "how-distance"];
    if let Some(seconds) = one(given, Seconds).filter(|seconds| *seconds > 0.0 && *seconds < 0.1) {
        let us = seconds * 1e6;
        return Some(worked(
            format!("An echo after {}", shown(seconds, Seconds)),
            vec![
                Row::plain("Sound goes", "0.0343 cm in a microsecond, at 20 degrees"),
                Row::plain("There and back", format!("{} x 0.0343 = {} cm", sums::number(near(us)), sums::number(near(us * 0.0343)))),
                Row::result("So far away", format!("{} cm, half of the way there and back", sums::number(near(us * 0.0343 / 2.0)))),
            ],
            next,
        ));
    }
    let meters = one(given, Meters).filter(|meters| *meters > 0.0 && *meters < 20.0 && says(words, "echo time pulse"))?;
    Some(worked(
        format!("The echo of {}", shown(meters, Meters)),
        vec![
            Row::plain("There and back", format!("2 x {} = {}", shown(meters, Meters), shown(meters * 2.0, Meters))),
            Row::result("It takes", format!("{} / 343 m a second = {}", shown(meters * 2.0, Meters), shown(meters * 2.0 / 343.0, Seconds))),
        ],
        next,
    ))
}

fn prescaler(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "prescaler prescale psc arr reload auto timer timers clock count counter period frequency interrupt tick register registers value stm32 pwm bit";
    let hertz = all(given, Hertz);
    if hertz.len() != 2 || given.len() != 2 || !says(words, "prescaler prescale psc arr reload timer") || !only(words, own) {
        return None;
    }
    let (clock, wanted) = (hertz[0].max(hertz[1]), hertz[0].min(hertz[1]));
    if wanted <= 0.0 || clock / wanted < 2.0 {
        return None;
    }
    let ticks = clock / wanted;
    let fits = |by: f64| by >= 1.0 && by <= 65_536.0 && by.fract() == 0.0 && (2.0..=65_536.0).contains(&(ticks / by)) && (ticks / by).fract().abs() < 1e-9;
    let by = [clock / 1e6, clock / 1e5, clock / 1e4].into_iter().find(|by| fits(*by)).unwrap_or_else(|| (ticks / 65_536.0).ceil().max(1.0));
    let count = (ticks / by).round();
    Some(worked(
        format!("A timer for {} from {}", shown(wanted, Hertz), shown(clock, Hertz)),
        vec![
            Row::plain("Ticks in a round", format!("{} / {} = {}", shown(clock, Hertz), shown(wanted, Hertz), sums::number(ticks.round()))),
            Row::result("Prescaler", format!("{}, so it ticks at {}", sums::number(by), shown(clock / by, Hertz))),
            Row::result("Count to", format!("{} / {} = {}", sums::number(ticks.round()), sums::number(by), sums::number(count))),
            Row::plain("In the registers", format!("one less of each: PSC = {} and ARR = {}", sums::number(by - 1.0), sums::number(count - 1.0))),
        ],
        &["prescaler", "timers"],
    ))
}

/// How much a row of numbers takes in memory.
fn in_memory(given: &[Given], words: &[String]) -> Option<Answer> {
    const TYPES: &[(&str, f64)] = &[
        ("u8", 1.0), ("i8", 1.0), ("bool", 1.0), ("bools", 1.0), ("u16", 2.0), ("i16", 2.0), ("u32", 4.0), ("i32", 4.0), ("f32", 4.0), ("char", 4.0), ("u64", 8.0), ("i64", 8.0), ("f64", 8.0), ("u128", 16.0),
    ];
    let own = "array arrays buffer memory ram bytes byte take takes size elements items values samples readings numbers number store hold big large";
    let (name, each) = TYPES.iter().find(|(name, _)| words.iter().any(|word| word == name))?;
    let others: Vec<String> = words.iter().filter(|word| word != name).cloned().collect();
    let many = one(given, Nothing).filter(|many| given.len() == 1 && *many >= 2.0 && many.fract() == 0.0)?;
    if !only(&others, own) || !says(words, "array arrays buffer memory ram bytes size take takes") {
        return None;
    }
    let bytes = many * each;
    let mut rows = vec![Row::result("Bytes", format!("{} x {} = {}", sums::number(many), sums::number(*each), sums::number(bytes)))];
    if bytes >= 1024.0 {
        rows.push(Row::plain("In kB", sums::number(near(bytes / 1024.0))));
    }
    Some(worked(format!("{} of {name}", sums::number(many)), rows, &["integers", "stack-size"]))
}

/// What a strip of colored lights draws.
fn strip(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "ws2812 ws2812b neopixel neopixels pixel pixels led leds strip strips sk6812 current amps amp ampere amperes power supply draw draws drawing run light lights addressable rgb colored big psu volt volts milliamps feed \
        maximum max full brightness white";
    if !says(words, "ws2812 ws2812b neopixel neopixels pixel pixels sk6812 strip addressable") || !only(words, own) || !says(words, "current amps amp ampere amperes power supply psu draw draws milliamps run feed") {
        return None;
    }
    let is_five = all(given, Volts).iter().all(|volts| *volts == 5.0);
    let volts = all(given, Volts).len();
    if let Some(many) = one(given, Nothing).filter(|many| is_five && given.len() == 1 + volts && (1.0..=5000.0).contains(many)) {
        let amps = many * 0.060;
        return Some(worked(
            format!("{} colored lights", sums::number(many)),
            vec![
                Row::plain("White, at full", format!("{} x 60 mA = {}", sums::number(many), shown(amps, Amps))),
                Row::plain("Colors that move", format!("about a third of it: {}", shown(amps / 3.0, Amps))),
                Row::result("Take a supply", format!("of 5 V that gives {} or more, or keep the brightness down in the sketch.", shown((amps * 1.2).ceil().max(1.0), Amps))),
            ],
            &["strip-wiring", "neopixel"],
        ));
    }
    let amps = one(given, Amps).filter(|amps| is_five && given.len() == 1 + volts && *amps > 0.0 && says(words, "many"))?;
    Some(worked(
        format!("Colored lights on {}", shown(amps, Amps)),
        vec![
            Row::result("White, at full", format!("{} / 60 mA = {} lights", shown(amps, Amps), sums::number((amps / 0.060).floor()))),
            Row::plain("Colors that move", format!("about three times as many: {}", sums::number((amps / 0.020).floor()))),
        ],
        &["strip-wiring", "neopixel"],
    ))
}

fn antenna(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "antenna aerial wire length quarter wave half long lora radio wavelength module";
    let hertz = one(given, Hertz).filter(|hertz| given.len() == 1 && *hertz >= 1e6)?;
    if !says(words, "antenna aerial wavelength") || !only(words, own) {
        return None;
    }
    let wave = 299_792_458.0 / hertz;
    Some(worked(
        format!("An antenna for {}", shown(hertz, Hertz)),
        vec![
            Row::plain("One wave", format!("300 / {} = {}", sums::number(near(hertz / 1e6)), shown(wave, Meters))),
            Row::result("The wire", format!("{}, straight: a quarter of one wave.", shown(wave / 4.0, Meters))),
        ],
        &["lora-range"],
    ))
}

/// "ADC 2048 to voltage", "ADC value for 1.5 V", "step of a 12 bit ADC at 3.3 V". Where it is asked by the words of a
/// converter, with a count and a reference, the coach writes the lines of a program for it.
fn converter(given: &[Given], words: &[String], board: &Board) -> Option<Answer> {
    let own = "adc analog reading raw number voltage volts volt millivolts mv bit bits resolution step steps size lsb full scale max maximum input converter convert digital equals equal esp32 pico board each smallest";
    if !says(words, "adc analog") || !only(words, own) {
        return None;
    }
    let volts = all(given, Volts);
    let bits = one(given, Bits).filter(|bits| (6.0..=24.0).contains(bits));
    let count = one(given, Nothing).filter(|count| *count >= 0.0);
    if given.len() != volts.len() + usize::from(bits.is_some()) + usize::from(count.is_some()) || volts.len() > 2 {
        return None;
    }
    let of_the_board = board.wires().map_or(4095.0, |wires| f64::from(wires.adc_max));
    let top = bits.map_or(of_the_board, |bits| 2f64.powf(bits) - 1.0);
    let full = volts.iter().copied().fold(f64::NAN, f64::max);
    let next = &["adc-bits", "vref", "attenuation"];
    let counts = Row::plain("Counts", format!("0 to {}{}", sums::number(top), if bits.is_none() { ", as on this board" } else { "" }));
    let guess = Row::plain("Mind", "A real converter ends somewhat below its supply. In a sketch take millivolts() of the kit: it knows the chip.");
    if let Some(count) = count {
        // Without the others, "count" and "code" are asked of the coach.
        if volts.len() == 2 || (bits.is_some() != (volts.len() == 1)) || count > top {
            return None;
        }
        let full = if volts.is_empty() { 3.3 } else { full };
        return Some(worked(
            format!("A reading of {}", sums::number(count)),
            vec![counts, Row::result("Voltage", format!("{} / {} x {} = {}", sums::number(count), sums::number(top), shown(full, Volts), shown(count / top * full, Volts))), guess],
            next,
        ));
    }
    // "Is the resolution 12 bits?" asks about the board, and its facts have that.
    let asks_for_a_step = says(words, "step steps lsb smallest") || says(words, "resolution") && !volts.is_empty();
    if asks_for_a_step && volts.len() <= 1 && (bits.is_some() || !volts.is_empty()) {
        let full = if volts.is_empty() { 3.3 } else { full };
        return Some(worked("One step of an ADC", vec![counts, Row::result("One step", format!("{} / {} = {}", shown(full, Volts), sums::number(top), shown(full / top, Volts)))], next));
    }
    let wanted = volts.iter().copied().fold(f64::NAN, f64::min);
    if volts.is_empty() || !says(words, "value values reading number") {
        return None;
    }
    let full = if volts.len() == 2 { full } else { 3.3 };
    if wanted > full {
        return None;
    }
    Some(worked(
        format!("What an ADC gives for {}", shown(wanted, Volts)),
        vec![counts, Row::result("Reading", format!("{} / {} x {} = {}", shown(wanted, Volts), shown(full, Volts), sums::number(top), sums::number((wanted / full * top).round()))), guess],
        next,
    ))
}

/// "3300 mV in V", "how many mA is 2 A", "4.7k in ohms". Times go to `sums.rs`.
fn converted(question: &str) -> Option<Answer> {
    let small = question.to_lowercase();
    let mut text = small.trim().trim_end_matches(['?', '.', ' ']);
    for ask in ["what is ", "whats ", "what's ", "how much is ", "convert ", "please convert "] {
        text = text.strip_prefix(ask).unwrap_or(text);
    }
    let (amount, wanted) = match text.strip_prefix("how many ") {
        Some(rest) => {
            let (wanted, amount) = [" are there in ", " are in ", " is ", " in ", " are "].iter().find_map(|word| rest.split_once(word))?;
            (amount.trim_start_matches("a ").trim_start_matches("one ").to_string(), wanted)
        }
        None => {
            let (amount, wanted) = [" into ", " to ", " in ", " as "].iter().find_map(|word| text.rsplit_once(word))?;
            (amount.to_string(), wanted)
        }
    };
    let (of, size) = unit(wanted.trim())?;
    let amount = if unit(amount.trim()).is_some() { format!("1 {}", amount.trim()) } else { amount };
    let (given, words) = read(&amount)?;
    let [number] = given.as_slice() else { return None };
    let is_rpm = wanted.trim() == "rpm" || amount.contains("rpm");
    // Volts, amperes and hertz the coach turns to the last figure, with the case of the letters: MA is no mA.
    if question.contains("MA") || question.contains("MV") {
        return None;
    }
    let name_of = |amount: &str| amount.trim_start_matches(|letter: char| !letter.is_ascii_alphabetic()).trim().to_string();
    let of_the_coach = |name: &str| matches!(name, "v" | "mv" | "volt" | "volts" | "millivolt" | "millivolts" | "a" | "ma" | "ua" | "amp" | "amps" | "milliamp" | "milliamps" | "hz" | "khz" | "hertz" | "kilohertz");
    if !text.starts_with("how many ") && of_the_coach(wanted.trim()) && of_the_coach(&name_of(&amount)) {
        return None;
    }
    if !words.is_empty() || number.of != of || matches!(of, Seconds | Celsius | Fahrenheit | Degrees | Percent | Bits | Baud) {
        return None;
    }
    let comes_to = sums::number(format!("{:.12}", number.value / size).parse().ok()?);
    let name = match wanted.trim() {
        "v" => "V", "mv" => "mV", "a" => "A", "ma" => "mA", "ua" => "uA", "w" => "W", "mw" => "mW", "mah" => "mAh", "ah" => "Ah", "hz" => "Hz", "khz" => "kHz", "mhz" => "MHz",
        "nf" => "nF", "uf" => "uF", "pf" => "pF", "kb" => "kB", "mb" => "MB", "k" => "k", "ohm" => "ohms",
        other => other,
    };
    let next: &[&str] = match of {
        Bytes => &["bytes"],
        Hertz if is_rpm => &["timers"],
        Hertz => &["pwm-wrap"],
        _ => &["ohms-law", "explain-more-simply"],
    };
    let mut answer = worked(format!("{} = {comes_to} {name}", spaced(&amount)), Vec::new(), next);
    answer.text = begun("", "a-sum").text;
    answer.voice = begun("", "a-sum").voice;
    Some(answer)
}

/// "3.3v" as "3.3 V".
fn spaced(amount: &str) -> String {
    let (number, name): (String, String) = amount.trim().chars().partition(|letter| letter.is_ascii_digit() || matches!(letter, '.' | ',' | '-'));
    let name = name.trim();
    let nice = match name {
        "v" => "V", "mv" => "mV", "a" => "A", "ma" => "mA", "ua" => "uA", "w" => "W", "mw" => "mW", "mah" => "mAh", "ah" => "Ah", "hz" => "Hz", "khz" => "kHz", "mhz" => "MHz",
        "nf" => "nF", "uf" => "uF", "pf" => "pF", "kb" => "kB", "mb" => "MB", "k" => "k", "ohm" => "ohms",
        other => other,
    };
    if nice == "k" { format!("{number}k") } else { format!("{number} {nice}") }
}

/// "255 in binary", "1010 in decimal", "hex ff to decimal".
fn in_another_base(question: &str) -> Option<Answer> {
    let small = question.to_lowercase();
    let mut text = small.trim().trim_end_matches(['?', '.', ' ']);
    for ask in ["what is ", "whats ", "what's ", "convert ", "how do i write ", "how to write ", "write "] {
        text = text.strip_prefix(ask).unwrap_or(text);
    }
    let (amount, wanted) = [" into ", " to ", " in ", " as "].iter().find_map(|word| text.rsplit_once(word))?;
    let wanted = sums::base(wanted.trim())?;
    let mut from: Option<u32> = None;
    let mut number: Option<&str> = None;
    for word in amount.split_whitespace() {
        if let Some(base) = sums::base(word) {
            from = Some(base);
        } else if !matches!(word, "the" | "number" | "a" | "value") {
            if number.replace(word).is_some() {
                return None;
            }
        }
    }
    let number = number?;
    let from = from.or_else(|| {
        if wanted != 10 {
            return number.bytes().all(|byte| byte.is_ascii_digit()).then_some(10);
        }
        // Into decimal, from what it looks like.
        if number.len() >= 3 && number.bytes().all(|byte| matches!(byte, b'0' | b'1')) {
            Some(2)
        } else {
            // "1f" and "ff" are such numbers, and "add" and "bed" are words.
            let is_hex = number.len() >= 2 && number.bytes().all(|byte| byte.is_ascii_hexdigit()) && number.bytes().any(|byte| byte.is_ascii_alphabetic());
            (is_hex && (number.bytes().any(|byte| byte.is_ascii_digit()) || number.len() == 2 || number.contains("ff"))).then_some(16)
        }
    })?;
    let value = u64::from_str_radix(number, from).ok()?;
    let name = |base: u32| match base {
        2 => "Binary",
        8 => "Octal",
        16 => "Hexadecimal",
        _ => "Decimal",
    };
    let mut rows = vec![Row::plain(name(from), sums::in_base(value, from))];
    rows.extend([10, 16, 2].into_iter().filter(|base| *base != from && *base != wanted).map(|base| Row::plain(name(base), sums::in_base(value, base))));
    rows.push(Row::result(name(wanted), sums::in_base(value, wanted)));
    let mut answer = worked(format!("{number} = {}", sums::in_base(value, wanted)), rows, &["hex-binary", "numbers-written", "bits"]);
    answer.text = begun("", "a-sum").text;
    answer.voice = begun("", "a-sum").voice;
    Some(answer)
}

/// What a question of this kind comes to. Nothing for every other question.
pub(super) fn reply(question: &str, board: &Board) -> Option<Answer> {
    if question.len() > 140 || !question.is_ascii() && question.chars().filter(|letter| !letter.is_ascii()).count() > 4 {
        return None;
    }
    if belongs_to_another(question, "", &[]) || coach::turns(question) {
        return None;
    }
    if let Some(answer) = converted(question).or_else(|| in_another_base(question)) {
        return Some(answer);
    }
    let (given, words) = read(question)?;
    // Below nought there are temperatures, and nothing else on this table.
    if given.iter().any(|number| number.value < 0.0) {
        return temperature(&given, &words);
    }
    // "10 ma" beside an LED, "2 a" behind a supply, "20 percent": each of these knows its own.
    const WORKS: &[fn(&[Given], &[String]) -> Option<Answer>] = &[
        base_resistor, led_resistor, divider, strip, battery, cells, cells_make, bands, joined, filter, serial, duty, servo, temperature, echo, prescaler, in_memory, antenna, ohms_law, period,
    ];
    converter(&given, &words, board).or_else(|| WORKS.iter().chain(electronics::WORKS).find_map(|work| work(&given, &words)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tutor::facts::Sign;

    fn told(question: &str) -> String {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let Some(answer) = reply(question, board) else { return String::new() };
        let results: Vec<&str> = answer.rows.iter().filter(|row| row.sign == Sign::Result).map(|row| row.value.as_str()).collect();
        if results.is_empty() { answer.title } else { results.join(" | ") }
    }

    #[test]
    fn what_is_worked_out_beside_a_breadboard() {
        for (question, wanted) in [
            // A resistor for an LED: what is over it by what goes through it, and the next one there is.
            ("what resistor for a red led at 3.3v", "150 ohms"),
            ("resistor for a blue led at 5v", "220 ohms"),
            ("what resistor do i need for an led with 5v", "330 ohms"),
            ("calculate led resistor 12v 20ma", "560 ohms"),
            ("led resistor for 3.3v 10ma 2v", "150 ohms"),
            ("what resistor for a white led on 3v", "It wants 3 V"),
            ("current of a red led with 220 ohm at 5v", "3 V / 220 ohms = 13.6 mA"),
            // A divider, both ways.
            ("voltage divider for 5v to 3.3v", "10k to the pin | 20k to ground"),
            ("which resistors divide 12v to 3.3v", "27k to the pin | 10k to ground"),
            ("output of a divider with 10k and 20k at 5v", "5 V x 20k / 30k = 3.33 V"),
            ("voltage divider 10k 20k 5v", "5 V x 20k / 30k = 3.33 V"),
            // A battery holds less than is printed on it.
            ("how long does a 2000mah battery last at 80ma", "20 hours"),
            ("18650 3000mah 100ma how many hours", "24 hours"),
            ("battery life 1200 mah 50 ma", "19 hours"),
            // The base of a transistor, and what a beat acts like.
            ("base resistor for 100ma at 3.3v", "470 ohms, the next there is below 520 ohms"),
            ("what resistor for the base of a 2n2222 with 50ma load at 5v", "1.5k"),
            ("pwm 25 percent of 3.3v", "3.3 V x 25 / 100 = 825 mV"),
            // Cells in a row.
            ("how many 18650 batteries to make 12v", "3 cells"),
            ("how many cells in series for 12v", "3 in a row: 12 V / 3.6 V = 3.33 | 8 in a row: 12 V / 1.5 V = 8"),
            ("how many 1.5v batteries to make 9v", "6 cells"),
            ("how many aa batteries for 6v", "4 cells"),
            ("how many volts do 4 aa batteries make", "4 x 1.5 V = 6 V"),
            ("voltage of 3 18650 in series", "3 x 3.6 V = 10.8 V"),
            ("base resistor for 100ma with gain 100 from 3.3v", "2.6 V / (100 mA / 100) = 2.6k"),
            ("how many 18650 in series for 24 volts", "7 cells"),
            ("how many lipo cells for 36v", "10 cells"),
            ("how many 18650 cells do i need for 48v", "13 cells"),
            // Any two of volts, amperes, ohms and watts.
            ("current through 220 ohm at 3.3v", "3.3 V / 220 ohms = 15 mA"),
            ("power of a resistor 5v 220 ohm", "5 V x 22.7 mA = 114 mW"),
            ("how many watts is 12v 2a", "12 V x 2 A = 24 W"),
            ("how many amps is 60w at 12v", "60 W / 12 V = 5 A"),
            ("how much current for a 60w bulb at 220v", "60 W / 220 V = 273 mA"),
            // The bands of a resistor, both ways.
            ("color code of a 220 ohm resistor", "red, red, brown and gold"),
            ("color code 4.7k", "yellow, violet, red and gold"),
            ("what color is a 10k resistor", "brown, black, orange and gold"),
            ("brown black red gold resistor", "1k"),
            ("yellow violet red", "4.7k"),
            ("resistor color red red black black brown what ohm", "220 ohms"),
            // Side by side, and one after the other.
            ("two 10k resistors in parallel", "5k"),
            ("10k and 4.7k in parallel", "3.2k"),
            ("1k and 2k in series", "3k"),
            ("resistors 680 and 4.7k in series", "5.38k"),
            ("820 and 100 ohm resistors in series", "920 ohms"),
            ("2 10k resistors in parallel", "5k"),
            ("4 resistors of 100 ohm in parallel", "25 ohms"),
            ("270, 560, 39k ohm resistors in parallel", "181 ohms"),
            ("voltage divider 680 2.2k 3.3v output", "= 2.52 V"),
            ("voltage divider from 5 to 3.3", "10k to the pin | 20k to ground"),
            ("divider from 5v to 3v3", "10k to the pin | 20k to ground"),
            ("rc time constant 120 10uf", "= 1.2 ms"),
            ("resistors 4k7 and 10k in series", "14.7k"),
            ("voltage divider with 10k ohm and 20 k ohms at 5v", "= 3.33 V"),
            ("capacitors in parallel 100nf 10uf", "10.1 uF"),
            ("rc time constant 10k 100nf", "10k x 100 nF = 1 ms"),
            ("cutoff frequency 10k 100nf", "= 159 Hz"),
            ("how many bytes can i send per second at 9600 baud", "9600 / 10 = 960 bytes"),
            ("time for one byte at 115200 baud", "= 86.8 us"),
            ("how long to send 100 bytes at 9600 baud", "104 ms"),
            ("25 percent duty at 8 bit", "255 x 25 / 100 = 64"),
            ("50% duty at 1 khz how long high", "1 ms x 50 / 100 = 500 us"),
            ("servo pulse for 45 degrees", "= 975 us"),
            ("1 mhz period", "= 1 us"),
            ("50 hz period", "= 20 ms"),
            ("frequency of a 20 ms period", "= 50 Hz"),
            ("dew point 25c 60%", "16.7 C"),
            ("25 celsius in fahrenheit", "= 77"),
            ("c to f 25", "= 77"),
            ("77 f to c", "= 25"),
            ("-40 c in f", "-40 x 9 / 5 + 32 = -40"),
            ("what is minus 10 celsius in fahrenheit", "-10 x 9 / 5 + 32 = 14"),
            ("dew point -5 c 80%", "-7.9 C"),
            ("speed of sound distance for 580 microseconds", "9.95 cm"),
            ("prescaler for 1 khz on 72 mhz", "72, so it ticks at 1 MHz | 72000 / 72 = 1000"),
            ("how much memory does an array of 1000 u16 take", "1000 x 2 = 2000"),
            ("how much memory does an array of 64 f64 take", "64 x 8 = 512"),
            ("how much current do 60 neopixels need", "of 5 V that gives 5 A or more"),
            ("how many ws2812 can a 2a supply run", "2 A / 60 mA = 33 lights"),
            ("antenna length for 433 mhz", "17.3 cm"),
            // What a converter gives on this board, which has twelve bits.
            ("adc 2048 to voltage", "2048 / 4095 x 3.3 V = 1.65 V"),
            ("what voltage is adc value 1000 at 3.3v 12 bit", "806 mV"),
            ("adc value for 1.5 v", "= 1861"),
            ("12 bit adc step size at 3.3v", "0.806 mV"),
            // From one unit into another, and from one base into another.
            ("5 mhz in khz", "5 MHz = 5000 kHz"),
            ("how many ma are there in 2 a", "2 A = 2000 mA"),
            ("how many khz is 16 mhz", "16 MHz = 16000 kHz"),
            ("how many a in 500 ma", "500 mA = 0.5 A"),
            ("0.1uf in nf", "0.1 uF = 100 nF"),
            ("3000 rpm in hz", "= 50 Hz"),
            ("255 in binary", "0b11111111"),
            ("1010 in decimal", "10"),
            ("hex 1f to decimal", "31"),
            ("ff in decimal", "255"),
            ("convert 200 to hex", "0xC8"),
        ] {
            let told = told(question);
            let is_right = if let Some(wanted) = wanted.strip_prefix("It wants ") { told.contains(&format!("wants {wanted}")) } else { told.contains(wanted) };
            assert!(is_right, "{question}: {told}");
            // The number that was asked for stands over the steps to it.
            let signs: Vec<bool> = reply(question, boards::find("esp32-c3-supermini").unwrap()).unwrap().rows.iter().map(|row| row.sign == Sign::Result).collect();
            assert!(signs.is_empty() || signs[0] && signs.windows(2).all(|pair| pair[0] || !pair[1]), "{question}: {signs:?}");
        }
    }

    /// The same words, and no such sum: or a number is missing, or there is one too many.
    #[test]
    fn what_is_no_such_sum_is_left_alone() {
        for question in [
            "why does an led need a resistor",
            "my led with a 220 ohm resistor does not light",
            "where does the resistor go for the led",
            "can i use a 10k resistor for a button",
            "red green blue",
            "red yellow green",
            "red green blue led",
            "how do i wire a red green blue led",
            "how long does the battery last",
            "my 2000mah battery gets hot",
            "battery 3.7v 2000mah to 5v",
            "motor 12v 2a which driver",
            "is 5v 2a enough for a pi",
            "time tick 5 sec",
            "blink every 500 ms",
            "wait 20 ms",
            "pwm at 1 khz",
            "servo at 45 degrees",
            "turn the servo to 90 degrees",
            "distance is 20 cm",
            "the sensor shows 25 c",
            "set the timer to 5 minutes",
            "i2c at 400 khz",
            "uart 9600 baud not working",
            "what does 9600 baud mean",
            "print 2 decimals",
            "count to 10 in binary on leds",
            "12 bit adc",
            "add in decimal",
            "write to 0x3c",
            "2 buttons and 3 leds",
            // The coach turns these, to their last figure and with their sign.
            "How many A in -371 uA?",
            "How many Hz in 0.050 kHz?",
            "how many ma in 2 a",
            "Convert 2 MA to mA",
            "led resistor for -5 v",
            // Four of a hundred, or four and a hundred? Nobody can say.
            "4 resistors of 100 in parallel",
            "2 10k resistors and a 4.7k in parallel",
            "capacitors 10 and 22 in parallel",
            "2n2222 with 5v",
            "is the adc resolution 12 bits",
            "",
        ] {
            assert_eq!(told(question), "", "{question}");
        }
    }

    #[test]
    fn the_bands_of_a_resistor_are_read_as_they_are_written() {
        for ohms in [1.0, 4.7, 10.0, 22.0, 100.0, 220.0, 330.0, 1e3, 4.7e3, 1e4, 1e5, 1e6] {
            let [first, second, times] = bands_of(ohms).unwrap();
            let words = format!("{first} {second} {times} gold resistor");
            assert_eq!(told(&words), shown(ohms, Ohms), "{words}");
        }
        assert_eq!((next_value(130.0), next_value(330.0), next_value(1010.0)), (150.0, 330.0, 1200.0));
    }

    #[test]
    fn numbers_are_shown_as_a_person_writes_them() {
        for (value, of, wanted) in [
            (0.0136363, Amps, "13.6 mA"),
            (4700.0, Ohms, "4.7k"),
            (1e6, Ohms, "1M"),
            (330.0, Ohms, "330 ohms"),
            (0.0000868, Seconds, "86.8 us"),
            (90.0, Seconds, "1.5 minutes"),
            (1.0e-8, Farads, "10 nF"),
            (0.1729, Meters, "17.3 cm"),
        ] {
            assert_eq!(shown(value, of), wanted);
        }
        assert_eq!((lasting(20.0), lasting(0.5), lasting(100.0), lasting(8000.0)), ("20 hours".into(), "30 minutes".into(), "4.17 days".into(), "11 months".into()));
    }
}
