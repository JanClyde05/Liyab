//! Exact decimal unit changes, not a circuit model or a request for a sensor.
//! A symbol has one fixed dimension and one decimal exponent. Never conflate
//! mA (milli) with MA (mega), or milliseconds with a frequency.
use super::{Answer, Manner, clarify};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Dimension {
    Voltage,
    Current,
    Time,
    Frequency,
}

#[derive(Clone, Copy)]
struct Unit {
    symbol: &'static str,
    dimension: Dimension,
    power: i32,
}

fn unit(word: &str) -> Option<Unit> {
    use Dimension::*;
    let (symbol, dimension, power) = match word {
        "V" | "v" => ("V", Voltage, 0),
        "mV" | "mv" => ("mV", Voltage, -3),
        "uV" | "uv" => ("uV", Voltage, -6),
        "A" => ("A", Current, 0),
        "mA" | "ma" => ("mA", Current, -3),
        "uA" | "ua" => ("uA", Current, -6),
        "s" => ("s", Time, 0),
        "ms" => ("ms", Time, -3),
        "us" => ("us", Time, -6),
        "Hz" | "hz" => ("Hz", Frequency, 0),
        "kHz" | "khz" => ("kHz", Frequency, 3),
        _ => match word.to_ascii_lowercase().as_str() {
            "volt" | "volts" => ("V", Voltage, 0),
            "millivolt" | "millivolts" => ("mV", Voltage, -3),
            "microvolt" | "microvolts" => ("uV", Voltage, -6),
            "amp" | "amps" | "ampere" | "amperes" => ("A", Current, 0),
            "milliamp" | "milliamps" | "milliamperes" => ("mA", Current, -3),
            "microamp" | "microamps" | "microamperes" => ("uA", Current, -6),
            "sec" | "second" | "seconds" => ("s", Time, 0),
            "millisecond" | "milliseconds" => ("ms", Time, -3),
            "microsecond" | "microseconds" => ("us", Time, -6),
            "hertz" => ("Hz", Frequency, 0),
            "kilohertz" => ("kHz", Frequency, 3),
            _ => return None,
        },
    };
    Some(Unit {
        symbol,
        dimension,
        power,
    })
}

// Move the point in a checked decimal literal, so even 0.000001 mV is
// converted exactly. Do not pass source text or floating-point results to code.
fn decimal(raw: &str, shift: i32) -> Option<String> {
    let sign = if raw.starts_with('-') { "-" } else { "" };
    let magnitude = raw.strip_prefix(['-', '+']).unwrap_or(raw);
    let (whole, fraction) = magnitude.split_once('.').unwrap_or((magnitude, ""));
    let digits = format!("{whole}{fraction}");
    if digits.is_empty()
        || digits.len() > 24
        || !digits.bytes().all(|c| c.is_ascii_digit())
        || magnitude.ends_with('.')
    {
        return None;
    }
    let point = whole.len() as i32 + shift;
    let value = if point <= 0 {
        format!("0.{}{digits}", "0".repeat((-point) as usize))
    } else if point as usize >= digits.len() {
        format!("{digits}{}", "0".repeat(point as usize - digits.len()))
    } else {
        let (a, b) = digits.split_at(point as usize);
        format!("{a}.{b}")
    };
    let (a, b) = value.split_once('.').unwrap_or((&value, ""));
    let integer = a.trim_start_matches('0');
    let tail = b.trim_end_matches('0');
    if integer.is_empty() && tail.is_empty() {
        return Some("0".into());
    }
    let integer = if integer.is_empty() { "0" } else { integer };
    Some(if tail.is_empty() {
        format!("{sign}{integer}")
    } else {
        format!("{sign}{integer}.{tail}")
    })
}

const REQUEST: &str = "Give one decimal value and two supported units of the same kind, for example 0.75 mA to uA. Unit case matters.";

/// A quantity cut into its number and its unit: "500ms" and "500 ms" are the same two fields.
fn cut(token: &str) -> (&str, &str) {
    let split = token
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.')))
        .unwrap_or(token.len());
    token.split_at(split)
}

/// Round 22: "is 500 ms like half a second?" gives two quantities, the second often in words, and asks
/// whether they are one. She used to ask for a value back, although nothing was missing.
fn whether_the_same(clean: &str) -> Option<Answer> {
    const BETWEEN: &[&str] = &[
        "like", "about", "the", "same", "as", "equal", "equals", "to", "really", "just", "exactly", "nearly", "almost", "roughly", "around",
        "basically", "actually", "=",
    ];
    let mut words = clean.split_ascii_whitespace();
    if !matches!(words.next()?.to_ascii_lowercase().as_str(), "is" | "are") {
        return None;
    }
    let (raw, mut source) = cut(words.next()?);
    if source.is_empty() {
        source = words.next()?;
    }
    let from = unit(source)?;
    let input = decimal(raw, 0)?;
    let mut rest: Vec<&str> = words.skip_while(|word| BETWEEN.contains(&word.to_ascii_lowercase().as_str())).collect();
    let to = unit(cut(rest.last()?).1)?;
    if from.dimension != to.dimension {
        return None;
    }
    // "2seconds" is a number as well, and "a second" is one of them.
    let (last_number, _) = cut(rest.pop()?);
    let said: Vec<String> = rest.iter().map(|word| word.to_ascii_lowercase()).collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let claimed = match (last_number, said.as_slice()) {
        ("", ["a" | "an" | "one" | "1"]) => "1".to_string(),
        ("", ["half", "a" | "an"] | ["a", "half"] | ["half"]) => "0.5".to_string(),
        ("", ["a", "quarter", "of", "a" | "an"] | ["quarter", "of", "a" | "an"] | ["a", "quarter"]) => "0.25".to_string(),
        ("", ["two"]) => "2".to_string(),
        ("", ["ten"]) => "10".to_string(),
        ("", [number]) => decimal(number, 0)?,
        (number, []) if !number.is_empty() => decimal(number, 0)?,
        _ => return None,
    };
    let output = decimal(raw, from.power - to.power)?;
    let yes = if output == claimed { "Yes. " } else { "" };
    let mut answer = Answer::new("Unit conversion", format!("{yes}{input} {} = {output} {}.", from.symbol, to.symbol)).in_the_manner(Manner::Count);
    answer.also = "This is an exact decimal conversion, not a sensor measurement.".into();
    Some(answer)
}

pub(super) fn convert(text: &str) -> Option<Answer> {
    let clean = text
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .replace(['µ', 'μ'], "u");
    if let Some(answer) = whether_the_same(&clean) {
        return Some(answer);
    }
    // Retain connector order. "mA in 2 A" and "2 mA in A" go in opposite
    // directions. A list of unbound numbers and unit tokens is not sufficient.
    let lower = clean.to_ascii_lowercase();
    let prefix = [
        "how long is ",
        "how much is ",
        "please convert ",
        "how many ",
        "how much ",
        "what is ",
        "convert ",
        "express ",
    ]
    .into_iter()
    .find(|s| lower.starts_with(s))
    .unwrap_or("");
    let body = &clean[prefix.len()..];
    let words: Vec<_> = body.split_ascii_whitespace().collect();
    let mut fields = Vec::new();
    let mut separated = None;
    let mut ambiguous = false;
    for token in words {
        if token.eq_ignore_ascii_case("expressed") && fields.len() == 2 && separated.is_none() {
            continue;
        }
        if matches!(
            token.to_ascii_lowercase().as_str(),
            "to" | "in" | "into" | "as" | "is" | "are" | "equals" | "="
        ) {
            if separated.replace(fields.len()).is_some() {
                ambiguous = true;
            }
            continue;
        }
        let (number, rest) = cut(token);
        if !number.is_empty() {
            fields.push(number);
        }
        if !rest.is_empty() {
            fields.push(rest);
        }
    }
    // "How long is 1500 ms?" names no other unit: whole seconds are meant.
    let whole = match (separated, prefix, fields.as_slice()) {
        (None, "how long is " | "how much is ", [_, source]) => unit(source).filter(|unit| unit.power != 0).map(|unit| match unit.dimension {
            Dimension::Voltage => "V",
            Dimension::Current => "A",
            Dimension::Time => "s",
            Dimension::Frequency => "Hz",
        }),
        _ => None,
    };
    if let Some(whole) = whole {
        separated = Some(2);
        fields.push(whole);
    }
    let pivot = separated?;
    // "Is 5 V too high for this part?" begins with a word that stands between two units elsewhere, and
    // asks for no sum.
    if pivot == 0 {
        return None;
    }
    let has_unit = fields.iter().any(|w| unit(w).is_some());
    // Even a malformed leading number should get a unit/format question,
    // not fall through to a weak keyword match.
    let quantity_first = fields.first().is_some_and(|s| {
        unit(s).is_some()
            || s.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '+' | '-'))
    });
    if !has_unit || !quantity_first || !clean.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    // A named job, such as an ADC conversion, must go through its own planner.
    if fields.iter().any(|w| {
        matches!(
            w.to_ascii_lowercase().as_str(),
            "adc"
                | "code"
                | "bit"
                | "bits"
                | "raw"
                | "count"
                | "counts"
                | "reading"
                | "sample"
                | "sampling"
                | "every"
                | "led"
                | "blink"
                | "press"
                | "button"
                | "threshold"
                | "meter"
                | "debounce"
                | "reference"
                | "vref"
                | "timer"
                | "sensor"
                | "print"
                | "pin"
                | "switch"
                | "log"
                | "report"
        )
    }) {
        return None;
    }
    // "Convert 4095 to volts" says volts and no unit before it: it is a count of a converter, and no sum of units.
    if fields.iter().filter(|field| unit(field).is_some()).count() == 1 && fields.len() == 2 {
        return None;
    }
    let (raw, from, to) = match (fields.as_slice(), pivot) {
        ([number, source, target], 2) if !ambiguous => (*number, *source, *target),
        ([target, number, source], 1) if !ambiguous => (*number, *source, *target),
        _ => return Some(clarify(REQUEST)),
    };
    // "2 a in ma": a small a beside another current is an ampere, and nowhere else.
    let is_a_current = |word: &str| unit(word).is_some_and(|unit| unit.dimension == Dimension::Current);
    let (from, to) = match (from, to) {
        ("a", other) if is_a_current(other) => ("A", other),
        (other, "a") if is_a_current(other) => (other, "A"),
        both => both,
    };
    let (Some(a), Some(b)) = (unit(from), unit(to)) else {
        return Some(clarify(REQUEST));
    };
    if a.dimension != b.dimension {
        return Some(clarify(
            "These units measure different quantities. Which physical relation should connect them? A change of units alone cannot do that.",
        ));
    }
    let shift = a.power - b.power;
    let (Some(input), Some(output)) = (decimal(raw, 0), decimal(raw, shift)) else {
        return Some(clarify(REQUEST));
    };
    let how = match shift {
        0 => "The units are the same.".to_string(),
        n if n > 0 => format!("Multiply by {}.", 10u32.pow(n as u32)),
        n => format!("Divide by {}.", 10u32.pow((-n) as u32)),
    };
    let mut answer = Answer::new(
        "Unit conversion",
        format!("{input} {} = {output} {}.", a.symbol, b.symbol),
    )
    .in_the_manner(Manner::Count);
    answer.also = format!("{how} This is an exact decimal conversion, not a sensor measurement.");
    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_is_exact_and_canonical_even_at_small_magnitudes() {
        for (raw, power, result) in [
            ("-00000.0000", 6, "0"),
            ("0.000001", -6, "0.000000000001"),
            ("-.02", 3, "-20"),
            ("+01.020", -3, "0.00102"),
            (
                "999999999999999999999999",
                6,
                "999999999999999999999999000000",
            ),
        ] {
            assert_eq!(decimal(raw, power).as_deref(), Some(result));
        }
        for raw in [
            "3.2.4",
            "-",
            "",
            "3e4",
            "4.",
            "0x30",
            "2222222222222222222222222",
        ] {
            assert_eq!(decimal(raw, 3), None);
        }
    }

    #[test]
    fn round_trip_prefixes_preserve_the_original_quantity() {
        for shift in [-6, -3, 0, 3, 6] {
            for n in -999..=999 {
                let raw = n.to_string();
                let other = decimal(&raw, shift).unwrap();
                assert_eq!(decimal(&other, -shift), Some(raw));
            }
        }
    }

    #[test]
    fn round22_whether_two_quantities_are_one_is_answered() {
        for (asked, said) in [
            ("is 500 ms like half a second?", "Yes. 500 ms = 0.5 s."),
            ("is 1000ms one second", "Yes. 1000 ms = 1 s."),
            ("is 250 ms a quarter of a second", "Yes. 250 ms = 0.25 s."),
            ("is 1000 ms the same as 1 second?", "Yes. 1000 ms = 1 s."),
            ("is 200 ms about a second", "200 ms = 0.2 s."),
            ("Is 3300 mV 3.3V?", "Yes. 3300 mV = 3.3 V."),
            ("is 3 V = 3000 mV", "Yes. 3 V = 3000 mV."),
            ("how long is 1500 ms", "1500 ms = 1.5 s."),
            ("how much is 2 A in mA", "2 A = 2000 mA."),
            ("2 a in ma", "2 A = 2000 mA."),
            ("how many ma is 2 a", "2 A = 2000 mA."),
        ] {
            assert_eq!(convert(asked).map(|answer| answer.text).as_deref(), Some(said), "{asked}");
        }
        // These ask for no sum, and the notes have them.
        for asked in ["is 5v too high for this part", "is 5v ok for 3.3v", "is 3.3v enough", "how long is the cable", "are 2 seconds enough"] {
            assert!(convert(asked).is_none(), "{asked}: {:?}", convert(asked));
        }
    }

    #[test]
    fn refuse_unknown_relations_and_never_emit_code() {
        for text in [
            "Convert 3 V to mA",
            "2 ms to Hz",
            "1 kHz in A",
            "1 MV to V",
            "2 ms in 4 s",
            "0.2 A to mA or uA",
        ] {
            let reply = convert(text).unwrap();
            assert_eq!(reply.voice.as_deref(), Some("ask/coach-clarify"), "{text}");
            assert!(reply.more.is_empty() && !reply.put && reply.practice.is_none());
        }
    }
}
