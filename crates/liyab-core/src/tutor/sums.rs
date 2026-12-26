//! A sum that is typed into Ask: "5 * 3", "3.3 V / 10 mA", "0x1F in decimal", "how many ms in 2 minutes".
//!
//! She offered a choice of notes for these until the end of Round 20, and they are the one thing she can
//! never get wrong. Only what is a sum and nothing else is worked out here. One word that is not part of
//! it, and the question goes on to the coach and the notes.

use super::*;

/// What a number is of: how many volts, amperes and seconds are multiplied in it. Ohms are volts by
/// amperes, watts are volts times amperes, hertz are one by seconds.
type Kind = [i32; 3];
const PLAIN: Kind = [0, 0, 0];
const TIME: Kind = [0, 0, 1];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Amount {
    value: f64,
    of: Kind,
}

/// The units a student writes, in small letters: what they are of, and how many of the plain one.
const UNITS: &[(&str, Kind, f64)] = &[
    ("v", [1, 0, 0], 1.0), ("volt", [1, 0, 0], 1.0), ("volts", [1, 0, 0], 1.0), ("mv", [1, 0, 0], 1e-3), ("millivolts", [1, 0, 0], 1e-3),
    ("a", [0, 1, 0], 1.0), ("amp", [0, 1, 0], 1.0), ("amps", [0, 1, 0], 1.0), ("ma", [0, 1, 0], 1e-3), ("milliamps", [0, 1, 0], 1e-3),
    ("ua", [0, 1, 0], 1e-6), ("microamps", [0, 1, 0], 1e-6),
    ("ohm", [1, -1, 0], 1.0), ("ohms", [1, -1, 0], 1.0), ("kohm", [1, -1, 0], 1e3), ("kohms", [1, -1, 0], 1e3), ("kiloohms", [1, -1, 0], 1e3),
    ("w", [1, 1, 0], 1.0), ("watt", [1, 1, 0], 1.0), ("watts", [1, 1, 0], 1.0), ("mw", [1, 1, 0], 1e-3), ("milliwatts", [1, 1, 0], 1e-3),
    ("s", TIME, 1.0), ("sec", TIME, 1.0), ("secs", TIME, 1.0), ("second", TIME, 1.0), ("seconds", TIME, 1.0),
    ("ms", TIME, 1e-3), ("msec", TIME, 1e-3), ("millisecond", TIME, 1e-3), ("milliseconds", TIME, 1e-3),
    ("us", TIME, 1e-6), ("microsecond", TIME, 1e-6), ("microseconds", TIME, 1e-6),
    ("min", TIME, 60.0), ("mins", TIME, 60.0), ("minute", TIME, 60.0), ("minutes", TIME, 60.0),
    ("h", TIME, 3600.0), ("hour", TIME, 3600.0), ("hours", TIME, 3600.0), ("day", TIME, 86400.0), ("days", TIME, 86400.0),
    ("hz", [0, 0, -1], 1.0), ("hertz", [0, 0, -1], 1.0), ("khz", [0, 0, -1], 1e3), ("mhz", [0, 0, -1], 1e6),
    ("k", PLAIN, 1e3),
];

fn unit(word: &str) -> Option<(Kind, f64)> {
    UNITS.iter().find(|(name, _, _)| *name == word).map(|(_, of, many)| (*of, *many))
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(Amount, Option<u32>),
    Sign(char),
}

/// Reads a sum into its numbers and signs. Nothing when there is anything else in it.
fn tokens(text: &str) -> Option<Vec<Token>> {
    let mut rest = text.trim();
    let mut found = Vec::new();
    'next: while !rest.is_empty() {
        let first = rest.chars().next()?;
        for (mark, base) in [("0x", 16), ("0b", 2), ("0o", 8)] {
            if let Some(figures) = rest.strip_prefix(mark) {
                let end = figures.find(|letter: char| !(letter.is_digit(base) || letter == '_')).unwrap_or(figures.len());
                let (number, after) = figures.split_at(end);
                if after.starts_with(|letter: char| letter.is_alphanumeric()) {
                    return None;
                }
                let value = u64::from_str_radix(&number.replace('_', ""), base).ok()?;
                found.push(Token::Number(Amount { value: value as f64, of: PLAIN }, Some(base)));
                rest = after.trim_start();
                continue 'next;
            }
        }
        if first.is_ascii_digit() || (first == '.' && rest[1..].starts_with(|letter: char| letter.is_ascii_digit())) {
            let end = rest.find(|letter: char| !(letter.is_ascii_digit() || matches!(letter, '.' | '_'))).unwrap_or(rest.len());
            let (number, after) = rest.split_at(end);
            let mut amount = Amount { value: number.replace('_', "").parse().ok()?, of: PLAIN };
            // A unit right behind it: "10 mA", "3.3v". An x is a sign when a number follows.
            let word_at = after.trim_start();
            let end = word_at.find(|letter: char| !letter.is_ascii_alphabetic()).unwrap_or(word_at.len());
            let word = &word_at[..end];
            rest = after.trim_start();
            if let Some((of, many)) = unit(word) {
                amount = Amount { value: amount.value * many, of };
                rest = word_at[end..].trim_start();
            }
            found.push(Token::Number(amount, None));
            continue;
        }
        for (words, sign) in [
            ("multiplied by", '*'), ("divided by", '/'), ("plus", '+'), ("minus", '-'), ("times", '*'), ("over", '/'), ("**", '^'),
            ("x", '*'), ("\u{d7}", '*'), ("\u{f7}", '/'), ("mod", '%'),
        ] {
            if let Some(after) = rest.strip_prefix(words) {
                let is_word = words.starts_with(|letter: char| letter.is_ascii_alphabetic());
                if !is_word || after.starts_with(|letter: char| letter.is_whitespace() || letter.is_ascii_digit()) {
                    found.push(Token::Sign(sign));
                    rest = after.trim_start();
                    continue 'next;
                }
            }
        }
        if matches!(first, '+' | '-' | '*' | '/' | '%' | '^' | '(' | ')') {
            found.push(Token::Sign(first));
            rest = rest[1..].trim_start();
            continue;
        }
        return None;
    }
    Some(found)
}

/// Why a sum has no value.
#[derive(Debug, PartialEq)]
enum Trouble {
    /// It is not one: a sign is missing, or volts are added to seconds.
    NoSum,
    ByZero,
}

/// Works a sum out, the strong signs first.
struct Working<'a> {
    tokens: &'a [Token],
    at: usize,
}

impl Working<'_> {
    fn takes(&mut self, signs: &[char]) -> Option<char> {
        match self.tokens.get(self.at) {
            Some(Token::Sign(sign)) if signs.contains(sign) => {
                self.at += 1;
                Some(*sign)
            }
            _ => None,
        }
    }

    fn sum(&mut self) -> Result<Amount, Trouble> {
        let mut left = self.product()?;
        while let Some(sign) = self.takes(&['+', '-']) {
            let right = self.product()?;
            if left.of != right.of {
                return Err(Trouble::NoSum);
            }
            left.value += if sign == '+' { right.value } else { -right.value };
        }
        Ok(left)
    }

    fn product(&mut self) -> Result<Amount, Trouble> {
        let mut left = self.power()?;
        while let Some(sign) = self.takes(&['*', '/', '%']) {
            let right = self.power()?;
            if sign != '*' && right.value == 0.0 {
                return Err(Trouble::ByZero);
            }
            let turn = |by: i32| std::array::from_fn(|at| left.of[at] + by * right.of[at]);
            left = match sign {
                '*' => Amount { value: left.value * right.value, of: turn(1) },
                '/' => Amount { value: left.value / right.value, of: turn(-1) },
                _ if left.of == right.of => Amount { value: left.value % right.value, of: left.of },
                _ => return Err(Trouble::NoSum),
            };
        }
        Ok(left)
    }

    fn power(&mut self) -> Result<Amount, Trouble> {
        let base = self.one()?;
        if self.takes(&['^']).is_some() {
            let by = self.power()?;
            if base.of != PLAIN || by.of != PLAIN {
                return Err(Trouble::NoSum);
            }
            return Ok(Amount { value: base.value.powf(by.value), of: PLAIN });
        }
        Ok(base)
    }

    fn one(&mut self) -> Result<Amount, Trouble> {
        if self.takes(&['-']).is_some() {
            let amount = self.one()?;
            return Ok(Amount { value: -amount.value, ..amount });
        }
        if self.takes(&['(']).is_some() {
            let inside = self.sum()?;
            return self.takes(&[')']).map(|_| inside).ok_or(Trouble::NoSum);
        }
        match self.tokens.get(self.at) {
            Some(Token::Number(amount, _)) => {
                self.at += 1;
                Ok(*amount)
            }
            _ => Err(Trouble::NoSum),
        }
    }
}

fn worked_out(tokens: &[Token]) -> Result<Amount, Trouble> {
    let mut working = Working { tokens, at: 0 };
    let amount = working.sum()?;
    if working.at == tokens.len() && amount.value.is_finite() {
        Ok(amount)
    } else {
        Err(Trouble::NoSum)
    }
}

/// A number as a person writes it: whole where it is whole, and six figures where it is not.
pub(super) fn number(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1e15 {
        return format!("{value:.0}");
    }
    let before = value.abs().log10().floor() as i32;
    let behind = (5 - before).clamp(0, 12) as usize;
    let shown = format!("{value:.behind$}");
    if shown.contains('.') {
        shown.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        shown
    }
}

/// An amount with its unit, in the size that is read most easily: 0.02 seconds are 20 ms. Nothing for
/// a unit that has no name here.
fn shown(amount: Amount) -> Option<String> {
    let unit = match amount.of {
        PLAIN => return Some(number(amount.value)),
        [1, 0, 0] => "V",
        [0, 1, 0] => "A",
        [1, -1, 0] => "ohms",
        [1, 1, 0] => "W",
        TIME => "s",
        [0, 0, -1] => "Hz",
        _ => return None,
    };
    let steps: &[(f64, &str)] = match unit {
        "s" => &[(1.0, ""), (1e-3, "m"), (1e-6, "u")],
        "Hz" | "ohms" => &[(1e6, "M"), (1e3, "k"), (1.0, "")],
        _ => &[(1.0, ""), (1e-3, "m"), (1e-6, "u")],
    };
    let (size, letter) = steps
        .iter()
        .find(|(size, _)| amount.value.abs() >= size * 0.999_999_9)
        .or(steps.last())
        .copied()?;
    // A sum of fractions is a hair off: 0.1 and 0.2 are 0.3.
    let value = format!("{:.9}", amount.value / size).parse().unwrap_or(amount.value / size);
    Some(format!("{} {letter}{unit}", number(value)))
}

/// The base that a word names.
pub(super) fn base(word: &str) -> Option<u32> {
    match word {
        "decimal" | "dec" => Some(10),
        "hex" | "hexadecimal" => Some(16),
        "binary" | "bin" => Some(2),
        "octal" | "oct" => Some(8),
        _ => None,
    }
}

pub(super) fn in_base(value: u64, base: u32) -> String {
    match base {
        16 => format!("0x{value:X}"),
        2 => format!("0b{value:b}"),
        8 => format!("0o{value:o}"),
        _ => value.to_string(),
    }
}

/// The sum as it was typed, with its capitals: `text` is what is left of it in small letters.
fn as_typed<'a>(said: &'a str, small: &str, text: &'a str) -> &'a str {
    let at = small.find(text).filter(|_| small.len() == said.len());
    at.and_then(|at| said.get(at..at + text.len())).unwrap_or(text)
}

/// The answer to a sum: the sum and what it comes to over it, and what else is worth knowing.
fn answer(title: String, also: String, next: &[&str]) -> Answer {
    Answer {
        also,
        related: next.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect(),
        ..begun(title, "a-sum").in_the_manner(Manner::Count)
    }
}

/// An amount with a space between a number and its unit: "5.125ms" is written "5.125 ms".
fn spaced(amount: &str) -> String {
    let words = amount.split_whitespace().map(|word| {
        let end = word.find(|letter: char| letter.is_alphabetic()).unwrap_or(word.len());
        let (number, unit) = word.split_at(end);
        let is_both = number.parse::<f64>().is_ok() && unit.chars().all(char::is_alphabetic);
        if is_both && !unit.is_empty() { format!("{number} {unit}") } else { word.to_string() }
    });
    words.collect::<Vec<_>>().join(" ")
}

/// What a sum comes to. Nothing for whatever is not one.
pub(super) fn reply(said: &str) -> Option<Answer> {
    // "How many seconds are in a day" has no figure in it.
    let has_a_number = said.contains(|letter: char| letter.is_ascii_digit()) || said.trim_start().to_lowercase().starts_with("how many ");
    if said.len() > 120 || !has_a_number {
        return None;
    }
    let small = said
        .to_lowercase()
        .replace("k\u{3c9}", "kohm")
        .replace("k \u{3c9}", "kohm")
        .replace('\u{3c9}', "ohm")
        .replace(['\u{b5}', '\u{3bc}'], "u");
    let mut text = small.trim().trim_end_matches(['?', '=', '.', ' ']).to_string();
    for ask in ["what is ", "whats ", "what's ", "how much is ", "calculate ", "compute ", "solve ", "work out ", "convert ", "what does ", "how many "] {
        if let Some(rest) = text.strip_prefix(ask) {
            // "How many milliseconds in 2 minutes" is "2 minutes in milliseconds".
            text = match (ask, rest.split_once(" in ")) {
                ("how many ", Some((wanted, amount))) => {
                    let wanted = wanted.trim_end_matches(" are").trim_end_matches(" are there").trim();
                    let amount = amount.trim().trim_start_matches("a ").trim_start_matches("an ");
                    let amount = if amount.starts_with(|letter: char| letter.is_ascii_digit()) { amount.to_string() } else { format!("1 {amount}") };
                    format!("{amount} in {wanted}")
                }
                ("how many ", None) => return None,
                _ => rest.trim_end_matches(" equal").to_string(),
            };
            break;
        }
    }
    let text = text.trim();
    // Into another base, or another unit of time.
    let split = [" into ", " to ", " in ", " as "].iter().find_map(|word| text.rsplit_once(word));
    if let Some((amount, wanted)) = split {
        let read = tokens(amount)?;
        if let ([Token::Number(value, Some(_))], Some(base)) = (read.as_slice(), base(wanted.trim())) {
            let written = in_base(value.value as u64, base);
            let amount = as_typed(said, &small, amount.trim());
            return Some(answer(format!("{amount} = {written}"), String::new(), &["hex-binary", "numbers-written", "bits"]));
        }
        let (of, many) = unit(wanted.trim())?;
        let value = worked_out(&read).ok()?;
        if of != TIME || value.of != TIME {
            return None;
        }
        let comes_to = number(format!("{:.9}", value.value / many).parse().ok()?);
        return Some(answer(format!("{} = {comes_to} {}", spaced(amount), wanted.trim()), String::new(), &["how-wait", "how-measure-time"]));
    }
    let read = tokens(text)?;
    // One number alone, with or without a sign, is no sum.
    let signs = read.iter().filter(|token| matches!(token, Token::Sign('+' | '-' | '*' | '/' | '%' | '^'))).count();
    let numbers = read.iter().filter(|token| matches!(token, Token::Number(..))).count();
    if signs == 0 || numbers < 2 {
        return None;
    }
    let amount = match worked_out(&read) {
        Ok(amount) => amount,
        Err(Trouble::ByZero) => {
            return Some(answer(
                "Nothing can be divided by zero".into(),
                "In Rust a whole number divided by zero stops the program with a panic, and a fraction gives inf.".into(),
                &["division", "panic"],
            ));
        }
        Err(Trouble::NoSum) => return None,
    };
    let rounded = Amount { value: format!("{:.12}", amount.value).parse().unwrap_or(amount.value), ..amount };
    let comes_to = shown(rounded)?;
    let mut also = String::new();
    let whole = |value: f64| value == value.trunc() && (0.0..=f64::from(u32::MAX)).contains(&value);
    if amount.of == PLAIN && whole(rounded.value) && rounded.value > 9.0 {
        let value = rounded.value as u64;
        also = format!("In hexadecimal {}, in binary {}.", in_base(value, 16), in_base(value, 2));
        // 200 + 100 is a common way to the first overflow.
        let fits_a_byte = |token: &Token| !matches!(token, Token::Number(amount, _) if amount.value > 255.0);
        if value > 255 && read.iter().all(fits_a_byte) {
            also += " It does not fit into a u8, which ends at 255.";
        }
    }
    // The first surprise of every beginner.
    if let [Token::Number(one, None), Token::Sign('/'), Token::Number(other, None)] = read.as_slice() {
        if amount.of == PLAIN && whole(one.value) && whole(other.value) && !whole(rounded.value) {
            also = format!(
                "In a program {0} / {1} is {2}, because both are whole numbers and the rest is dropped. Write {0}.0 / {1}.0 for {comes_to}.",
                number(one.value), number(other.value), number((one.value / other.value).trunc())
            );
        }
    }
    let next: &[&str] = match amount.of {
        PLAIN => &["how-arithmetic", "whole-to-fraction", "hex-binary"],
        [0, 0, _] => &["timers", "clock"],
        _ => &["ohms-law", "led-why-resistor"],
    };
    Some(answer(format!("{} = {comes_to}", as_typed(said, &small, text)), also, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(said: &str) -> Option<String> {
        reply(said).map(|answer| answer.title)
    }

    #[test]
    fn a_sum_is_worked_out() {
        for (said, comes_to) in [
            ("2+2", "2+2 = 4"),
            ("what is 5 times 3", "5 times 3 = 15"),
            ("what is 12 * 12?", "12 * 12 = 144"),
            ("3.3 / 0.01", "3.3 / 0.01 = 330"),
            ("5 x 3", "5 x 3 = 15"),
            ("(2 + 3) * 4 - 6 / 2", "(2 + 3) * 4 - 6 / 2 = 17"),
            ("0.1 + 0.2", "0.1 + 0.2 = 0.3"),
            ("2 ^ 10", "2 ^ 10 = 1024"),
            ("-3 * 2", "-3 * 2 = -6"),
            ("1/3", "1/3 = 0.333333"),
            ("0x1F + 1", "0x1F + 1 = 32"),
            ("What is 3 * (4 + 1)?", "3 * (4 + 1) = 15"),
        ] {
            assert_eq!(title(said).as_deref(), Some(comes_to), "{said}");
        }
        assert!(reply("7 / 2").unwrap().also.contains("7 / 2 is 3"));
        assert!(reply("5 / 0").unwrap().title.contains("zero"));
        assert!(reply("200 + 55").unwrap().also.contains("0xFF"));
        assert!(reply("200 + 100").unwrap().also.contains("u8, which ends at 255"));
    }

    #[test]
    fn units_are_carried_through_it() {
        for (said, comes_to) in [
            ("3.3 V / 10 mA", "330 ohms"),
            ("(3.3V - 2V) / 10mA", "130 ohms"),
            ("5 V * 20 mA", "100 mW"),
            ("1 / 50 Hz", "20 ms"),
            ("16 MHz / 64", "250 kHz"),
            ("5V / 10kohm", "500 uA"),
            ("20 mA * 150 ohm", "3 V"),
            ("5 V / 1 k\u{3a9}", "5 mA"),
        ] {
            let title = title(said).unwrap_or_else(|| panic!("{said}"));
            assert!(title.ends_with(&format!("= {comes_to}")), "{said}: {title}");
        }
        assert_eq!(title("3 V + 2 s"), None, "volts and seconds are not added");
        assert_eq!(title("what is 3.3 V / 10 mA?").as_deref(), Some("3.3 V / 10 mA = 330 ohms"), "as it was typed");
    }

    #[test]
    fn a_number_is_written_in_another_base_and_a_time_in_another_unit() {
        for (said, comes_to) in [
            ("what is 0x1F in decimal", "0x1F = 31"),
            ("0b1010 to decimal", "0b1010 = 10"),
            ("0xFF to binary", "0xFF = 0b11111111"),
            ("how many milliseconds in 2 minutes", "2 minutes = 120000 milliseconds"),
            ("how many seconds are in a day?", "1 day = 86400 seconds"),
            ("1500 ms in seconds", "1500 ms = 1.5 seconds"),
            // With the space that belongs before a unit, as the coach has written it since Round 7.
            ("Convert 5.125ms to us", "5.125 ms = 5125 us"),
        ] {
            assert_eq!(title(said).as_deref(), Some(comes_to), "{said}");
        }
    }

    #[test]
    fn whatever_is_not_a_sum_is_left_alone() {
        for said in [
            "5", "-5", "3.3 V", "0x3C", "192.168.1.1", "1.2.3", "ESP32-C3", "what is 1 << 3", "5v or 3.3v", "3 blinks", "2n3904",
            "dht22 + oled", "how many pins", "blink 3 times", "0.75 mA to uA", "convert 255 to hex", "5 +", "10 pins / 2 hands",
            "u8 + u8", "a / b", "i2c + spi",
        ] {
            assert_eq!(title(said), None, "{said}");
        }
        // No question that a note declares is taken for one, but for two that ask for the number.
        for note in answers::all() {
            for way in note.points.iter().map(String::as_str).chain(note.ask.split('|')) {
                let wants_the_number = ["255 plus 1", "how many milliseconds in an hour"].contains(&way);
                assert!(reply(way).is_none() || wants_the_number, "{way}");
            }
        }
    }
}
