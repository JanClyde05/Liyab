//! Bounded, unsigned endpoint exercises. A physical ADC needs its own transfer
//! function. The task label never supplies a number, board or reference.
use super::super::tokens;
use super::{
    Answer, Context, Manner, Parsed, Unit, board_note, clarify, has, quantities, unsigned,
    voiced_note,
};

const SCALE: &str = "What is the ADC's full-scale reference voltage, in V or mV? A supply or measured input is not a reference by itself.";
const WIDTH: &str = "What is the unsigned ADC resolution, in bits (1 to 24)?";
const READING: &str =
    "Which unsigned raw ADC count should I convert? Give one whole number, not a voltage.";
const MODEL: &str = "This exercise uses an unsigned endpoint model. For signed, bipolar, calibrated or other transfers, which converter and transfer rule should I use?";
const SEPARATE: &str = "Please separate the raw ADC conversion from other tasks. Give one unsigned count, resolution and full-scale reference with units.";
const MEASUREMENT: &str = "Use one unsigned raw count, 1 to 24 bits and a positive reference in V or mV, not another measurement or an expression.";
const MILLIVOLTS: &str = "Specify the reference from 1 to 65535 whole mV (up to three decimal places in volts). I won't round the reference.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Inputs {
    raw: Option<u32>,
    bits: Option<u32>,
    mv: Option<u32>,
}

/// Only verified integers, scoped to the selected profile. This is NOT a
/// monitor edit. Never store a prompt, a generated string or an assumed value.
#[derive(Clone, Copy, Debug)]
pub(in crate::tutor) struct AdcQuestion {
    board: &'static str,
    known: Inputs,
}

impl AdcQuestion {
    pub(in crate::tutor) fn hint(self) -> &'static str {
        match (self.known.raw, self.known.bits, self.known.mv) {
            (Some(_), Some(_), None) => "Reference in V or mV",
            (Some(_), None, Some(_)) => "Resolution in bits",
            (None, Some(_), Some(_)) => "Unsigned raw count",
            _ => "Add the missing values",
        }
    }

    fn ask(self, reason: &str) -> Answer {
        let mut labels = Vec::new();
        if let Some(raw) = self.known.raw {
            labels.push(format!("count {raw}"));
        }
        if let Some(width) = self.known.bits {
            labels.push(format!("{width} bits"));
        }
        if let Some(mv) = self.known.mv {
            labels.push(format!("reference {mv} mV"));
        }
        let mut answer = clarify(reason);
        if !labels.is_empty() {
            answer
                .also
                .push_str(&format!(" Keeping {}.", labels.join(", ")));
        }
        answer.title = "ADC conversion".into();
        answer.related = vec![("Cancel".into(), "Cancel".into())];
        answer.adc = Some(self);
        answer
    }
}

fn one(dest: &mut Option<u32>, value: u32) -> Parsed<()> {
    if dest.is_some() {
        return Err(
            "A value was supplied twice. Give just the missing ADC setting or start a new conversion.",
        );
    }
    *dest = Some(value);
    Ok(())
}

// Tokenization for routing deliberately discards punctuation and unit case.
// Check the original spelling too, before accepting it as an exact quantity.
fn check_spelling(text: &str) -> Parsed<()> {
    let clean = text.trim().trim_end_matches(['?', '!', '.']);
    if clean.contains("..")
        || clean.contains("MV")
        || clean.contains("Mv")
        || clean.chars().any(|c| {
            !(c.is_ascii_alphanumeric()
                || c.is_whitespace()
                || matches!(c, '.' | ',' | ':' | '=' | '-'))
        })
        || clean
            .as_bytes()
            .windows(2)
            .any(|pair| (pair[0] == b',' || pair[0] == b'-') && pair[1].is_ascii_digit())
    {
        return Err(MEASUREMENT);
    }
    Ok(())
}

fn parse(text: &str, words: &[String], mut values: Inputs, follow: bool) -> Parsed<Inputs> {
    if has(
        words,
        &[
            "signed",
            "bipolar",
            "differential",
            "negative",
            "offset",
            "calibrated",
            "calibration",
            "gain",
            "saturated",
            "saturation",
            "attenuation",
            "twos",
            "complement",
            "lsb",
            "step",
            "steps",
            "per",
            "bins",
            "truncation",
            "truncate",
        ],
    ) {
        return Err(MODEL);
    }
    if has(
        words,
        &[
            "supply", "vcc", "vdd", "rail", "power", "battery", "powered", "vin",
        ],
    ) {
        return Err(SCALE);
    }
    if has(
        words,
        &[
            "every",
            "sampled",
            "duration",
            "average",
            "mean",
            "threshold",
            "alarm",
            "led",
            "blink",
            "toggle",
            "button",
            "switch",
            "pin",
            "gpio",
            "channel",
            "channels",
            "while",
            "during",
            "unless",
            "if",
            "or",
            "not",
            "instead",
            "without",
        ],
    ) {
        return Err(SEPARATE);
    }
    check_spelling(text)?;
    let fields = quantities(words);
    let mut used = vec![false; words.len()];
    for q in fields {
        let span = &mut used[q.start..q.end];
        if span.contains(&true) || unsigned(q.raw).is_none() && !q.raw.contains('.') {
            return Err(MEASUREMENT);
        }
        span.fill(true);
        match q.unit {
            Unit::Bits => {
                let bits = unsigned(q.raw)
                    .filter(|n| (1..=24).contains(n))
                    .ok_or(WIDTH)?;
                one(&mut values.bits, bits)?;
            }
            Unit::V | Unit::Mv => {
                // The reference marker must govern this quantity. A stray
                // reference elsewhere cannot turn an input voltage into Vref.
                let marker = |s: &str| matches!(s, "reference" | "vref" | "ref" | "full-scale");
                let mut before = words[..q.start]
                    .iter()
                    .rev()
                    .map(String::as_str)
                    .skip_while(|s| matches!(*s, "the" | "a" | "at" | "of" | "is" | "voltage"));
                let mut after = words[q.end..]
                    .iter()
                    .map(String::as_str)
                    .skip_while(|s| matches!(*s, "as" | "the" | "a"));
                let linked = match before.next() {
                    Some("scale") => before.next() == Some("full"),
                    other => other.is_some_and(marker),
                } || match after.next() {
                    Some("full") => after.next() == Some("scale"),
                    other => other.is_some_and(marker),
                };
                if !linked
                    && (!follow || has(words, &["reference", "vref", "ref", "full-scale", "scale"]))
                {
                    return Err(SCALE);
                }
                let mv = q
                    .mv()
                    .ok()
                    .filter(|n| (1..=65535).contains(n))
                    .ok_or(MILLIVOLTS)?;
                one(&mut values.mv, mv)?;
            }
            _ => return Err(SEPARATE),
        }
    }
    // Do not turn a mass, duration, pin, expression or unknown qualifier into
    // an unlabelled count. This vocabulary covers endpoint arithmetic only.
    const PHRASE: &str = "a an the at to in of as is are from by with using into for given on and my this it i have has want need find calculate determine estimate get recover what which how many much does would show give me please use using convert converted converting conversion translate scale map corresponds corresponding represent represents represented equal equals value equivalent input output sample result digital digitized number raw unsigned code codes count counts reading readings adc analog converter resolution bit bits depth volts voltage volt v mv millivolt millivolts reference ref vref full full-scale endpoint formula example helper function write rust implement range returns says did measure measured valid within possible";
    // Round 9: three more closed classes for indirect wording ("My ADC gave me 53
    // counts. How many mV is that?"). None of them carries a number, a unit, a role,
    // a task, a negation or an alternative: those are refused above, before these
    // words are read, and a word outside every class still refuses the request.
    // Linking verbs say that the converter produced the count.
    const LINKING: &str = "gave gives got gets returned return reads read showed shows shown produced produces yields yielded outputs reported reports printed prints displays displayed came comes back";
    // Pointing words refer to a value already given in the request.
    const POINTING: &str = "that these those";
    // Question and helper verbs that ask rather than state.
    const ASKING: &str = "was were be been can could should will do so just";
    let known = |word: &str| {
        [PHRASE, LINKING, POINTING, ASKING]
            .iter()
            .any(|class| class.split_ascii_whitespace().any(|w| w == word))
    };
    for (at, word) in words.iter().enumerate() {
        if used[at] {
            continue;
        }
        if let Some(raw) = unsigned(word) {
            // An unlabelled reference is not a count. Do not carry it into
            // a later turn where a voltage could make a false pair complete.
            let role = words[..at]
                .iter()
                .rev()
                .map(String::as_str)
                .find(|s| !matches!(*s, "is" | "of" | "a" | "the" | "at"));
            if matches!(
                role,
                Some("reference" | "ref" | "vref" | "voltage" | "scale" | "full-scale")
            ) {
                return Err(SCALE);
            }
            if role == Some("resolution") {
                return Err(WIDTH);
            }
            if follow
                && !has(words, &["count", "counts", "raw", "code"])
                && (values.bits.is_none() || values.mv.is_none() || words.len() != 1)
            {
                return Err(
                    "Please label the missing value: raw count, resolution in bits or reference in V or mV.",
                );
            }
            one(&mut values.raw, raw)?;
        } else if !known(word) {
            return Err(MEASUREMENT);
        }
    }
    Ok(values)
}

fn complete(board: &'static str, known: Inputs, example: bool) -> Answer {
    let pending = AdcQuestion { board, known };
    let (Some(bits), Some(mv)) = (known.bits, known.mv) else {
        let question = match (known.raw, known.bits, known.mv) {
            (Some(_), Some(_), None) => SCALE,
            (Some(_), None, Some(_)) => WIDTH,
            (Some(_), None, None) => {
                "What ADC resolution in bits and reference voltage in V or mV should I use?"
            }
            (None, None, Some(_)) => "What raw count and ADC resolution in bits should I use?",
            (None, Some(_), None) => {
                "What raw count and reference voltage in V or mV should I use?"
            }
            _ => {
                "Give the raw ADC count, resolution in bits and full-scale reference voltage in V or mV."
            }
        };
        return pending.ask(question);
    };
    let top = (1u32 << bits) - 1;
    let (raw, prefix) = match known.raw {
        Some(raw) => (raw, ""),
        None if example => (top, "Full-scale example: "),
        None => return pending.ask(READING),
    };
    let result = if raw <= top {
        let converted = (u64::from(raw) * u64::from(mv) + u64::from(top / 2)) / u64::from(top);
        format!("{prefix}{raw} counts give {converted} mV.")
    } else {
        format!("{raw} exceeds the largest code {top}. The function returns None.")
    };
    let code = format!(
        r#"fn to_mv(raw: u32) -> Option<u32> {{
    if raw > {top} {{ return None; }}
    let scaled = u64::from(raw) * {mv};
    Some(((scaled + {half}) / {top}) as u32)
}}
println!("{{:?}}", to_mv({raw}));"#,
        half = top / 2
    );
    voiced_note(
        "coach-convert",
        "Raw ADC count to millivolts",
        format!(
            "{result} Unsigned {bits}-bit endpoint model: 0 to {top} maps to 0 to {mv} mV. Round to nearest. This is math, not a pin rating or calibration."
        ),
        code,
        "analog-input",
    )
}

pub(in crate::tutor) fn resume_adc(
    text: &str,
    cx: &Context<'_>,
    previous: Option<&Answer>,
) -> Option<Answer> {
    let pending = previous?.adc?;
    let words = tokens(text);
    if matches!(
        words.join(" ").as_str(),
        "cancel" | "never mind" | "nevermind" | "start fresh"
    ) {
        return Some(
            Answer::new(
                "Calculation cancelled",
                "I cleared those ADC values. The sketch has not changed.",
            )
            .in_the_manner(Manner::Look),
        );
    }
    // Only short, typed answers can consume context. A standalone new task,
    // including a new conversion, must be reinterpreted from scratch.
    const SHORT: &str = "v mv volt volts millivolt millivolts reference vref ref full-scale full scale bit bits resolution raw count counts code is the and or use please";
    let slot = words.iter().all(|w| {
        w.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '.')
            || SHORT.split_ascii_whitespace().any(|s| s == w)
    });
    let starts_number = words
        .first()
        .is_some_and(|w| w.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '-'));
    if words.is_empty() || words.len() > 12 || !slot && !(starts_number && words.len() <= 3) {
        return None;
    }
    if cx.board.id != pending.board || cx.lesson.is_some() || !cx.board.can_build() {
        return Some(clarify(
            "Context changed. Please give the raw count, resolution and reference again.",
        ));
    }
    match parse(text, &words, pending.known, true) {
        Ok(given) if given != pending.known => Some(complete(pending.board, given, false)),
        Ok(_) => Some(pending.ask(MEASUREMENT)),
        Err(reason) => Some(pending.ask(reason)),
    }
}

pub(super) fn solve(text: &str, words: &[String], cx: &Context<'_>) -> Option<Answer> {
    let values = quantities(words);
    let has_bits =
        values.iter().any(|q| q.unit == Unit::Bits) || has(words, &["bit", "bits", "resolution"]);
    let raw = has(
        words,
        &["count", "counts", "code", "codes", "raw", "digitized"],
    );
    let converter = has(words, &["adc", "converter", "analog", "vref"]);
    let voltage = has(
        words,
        &[
            "mv",
            "millivolt",
            "millivolts",
            "volt",
            "volts",
            "voltage",
            "vref",
            "full-scale",
        ],
    ) || values.iter().any(|q| matches!(q.unit, Unit::V | Unit::Mv));
    let mapping = has(
        words,
        &[
            "convert",
            "converted",
            "converting",
            "conversion",
            "scale",
            "reference",
            "vref",
            "full-scale",
        ],
    );
    let validity = raw && has_bits && has(words, &["valid", "possible", "within"]);
    if !(validity
        || (raw && (has_bits || converter) && (voltage || mapping))
        || (converter && has_bits && (mapping || voltage))
        || (converter && mapping && voltage && !has(words, &["led", "alarm", "threshold"]))
        || (raw && voltage && has(words, &["convert", "reference", "resolution", "scale"])))
    {
        return None;
    }
    if !cx.board.can_build() {
        return Some(board_note(
            cx,
            "Select a supported build profile before generating a program.",
        ));
    }
    let demo = has(
        words,
        &["readings", "function", "formula", "helper", "example"],
    );
    match parse(text, words, Inputs::default(), false) {
        Err(reason) => Some(clarify(reason)),
        Ok(Inputs {
            raw: Some(raw),
            bits: Some(bits),
            mv: None,
        }) if validity => {
            let top = (1u32 << bits) - 1;
            let position = if raw > top { "outside" } else { "within" };
            Some(Answer::new("Unsigned code range", format!(
                "{raw} is {position} the unsigned {bits}-bit range 0 to {top}. You need the reference voltage to convert a valid code to mV, not to check this range."
            )).in_the_manner(Manner::Look))
        }
        Ok(values) => Some(complete(cx.board.id, values, demo)),
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        boards,
        tutor::{self, Answer, Context},
    };
    const C3: &str = "esp32-c3-supermini";
    const ZERO: &str = "rp2040-zero";
    const START: &str = "What voltage is count 77 at 9 bit resolution?";

    fn turn(text: &str, profile: &str, last: Option<&Answer>) -> Answer {
        let cx = Context {
            board: boards::find(profile).unwrap(),
            source: "",
            help: None,
            problem: None,
            lesson: None,
        };
        tutor::ask_next(text, cx, last)
    }

    /// Round 9: indirect wording is answered; a negation, an alternative, a second
    /// value, a missing unit or a second task still stops it.
    #[test]
    fn indirect_wording_keeps_every_stop() {
        for board in [C3, ZERO] {
            let solved = turn(
                "My 7-bit ADC gave me 53 counts. Vref is 1.536 V. How many mV is that?",
                board,
                None,
            );
            assert!(solved.also.starts_with("53 counts give 641 mV."), "{solved:?}");
            assert!(solved.practice.is_some());
            for stop in [
                "My 7-bit ADC gave me 53 counts. Vref isn't 1.536 V. How many mV is that?",
                "My 7-bit ADC gave me 53 counts. Do not use Vref 1.536 V. How many mV is that?",
                "My 7-bit ADC gave me 53 or 54 counts. Vref is 1.536 V. How many mV is that?",
                "My 7-bit ADC gave me 53 counts and 60 counts. Vref is 1.536 V. How many mV is that?",
                "My 7-bit ADC gave me 53 counts. Vref is 1.536. How many mV is that?",
                "My 7-bit ADC gave me 53 counts. The supply is 1.536 V. How many mV is that?",
                "My 7-bit ADC gave me 53 counts. Vref is 1.536 V. How many mV is that, and blink the LED?",
            ] {
                let answer = turn(stop, board, None);
                assert!(answer.practice.is_none() && answer.more.is_empty(), "{stop}: {answer:?}");
            }
        }
    }

    #[test]
    fn answers_from_either_order_match_direct_requests() {
        for board in [C3, ZERO] {
            let initial = turn("Convert raw ADC code 77 to mV.", board, None);
            let direct = turn(
                "Convert raw ADC code 77 to mV, 9 bits, reference 2.50 V",
                board,
                None,
            );
            assert!(direct.practice.is_some());
            for (a, b) in [("9 bits", "2500 mV"), ("2.5V", "9-bit")] {
                let next = turn(a, board, Some(&initial));
                assert!(next.adc.is_some() && next.more.is_empty() && next.practice.is_none());
                let completed = turn(b, board, Some(&next));
                assert_eq!(completed.practice, direct.practice);
                assert_eq!(completed.also, direct.also);
                assert!(completed.adc.is_none() && !completed.can_revise());
            }
        }
    }

    #[test]
    fn short_answers_cannot_cross_a_context_boundary() {
        let question = turn(START, C3, None);
        assert_eq!(question.clarification_hint(), Some("Reference in V or mV"));
        let switched = turn("2 V", ZERO, Some(&question));
        assert!(switched.adc.is_none() && switched.practice.is_none() && switched.more.is_empty());
        for fresh in [
            "Cancel",
            "Start fresh",
            "Explain Rust ownership",
            "Print 40 in hex",
            "1 mA to uA",
        ] {
            let reset = turn(fresh, C3, Some(&question));
            assert!(reset.adc.is_none(), "{fresh}");
            let orphan = turn("3.3 V", C3, Some(&reset));
            assert_ne!(orphan.voice.as_deref(), Some("ask/coach-convert"));
        }
        let new = turn(
            "Convert 8-bit raw ADC code 6 with 2 V reference to mV",
            C3,
            Some(&question),
        );
        assert!(new.also.contains("6 counts give 47 mV"));
    }

    #[test]
    fn bad_replies_are_atomic_and_a_valid_retry_consumes_the_state() {
        let initial = turn(START, C3, None);
        for bad in [
            "2 V or 3 V",
            "0 mV",
            "2.00001 V",
            "9 kg",
            "4 Hz",
            "11 bits",
            "2.5 MV",
            "-2 V",
            "2,5 V",
            "3.3 V 1.8 V",
            "2.5 V 12 bits",
        ] {
            let reply = turn(bad, C3, Some(&initial));
            assert!(
                reply.more.is_empty() && reply.adc.is_some() && !reply.put,
                "{bad}: {reply:?}"
            );
            let fixed = turn("3.3 V", C3, Some(&reply));
            assert!(
                fixed.adc.is_none() && fixed.also.contains("77 counts give 497 mV"),
                "{bad}: {fixed:?}"
            );
        }
    }

    #[test]
    fn no_cross_binding_of_a_unitless_reference_or_width() {
        for bad in [
            "Convert ADC count to mV at 10 bits with reference 3300",
            "Convert a 10-bit ADC code with Vref 5 into volts",
            "Scale a raw ADC code with 2 V reference and resolution 12",
        ] {
            let reply = turn(bad, C3, None);
            assert!(
                reply.adc.is_none() && reply.practice.is_none() && reply.more.is_empty(),
                "{bad}"
            );
            let follow = turn("2.5 V", C3, Some(&reply));
            assert_ne!(follow.voice.as_deref(), Some("ask/coach-convert"));
        }
    }

    #[test]
    fn no_dropped_units_or_hidden_transfer_assumptions() {
        for item in [
            "signed",
            "bipolar",
            "with gain",
            "before calibration",
            "per step",
            "on pin",
            "at 25 Hz",
            "during startup",
            "-1",
            "0.50",
            "9 kg",
            "with a 2 V supply",
        ] {
            let question =
                format!("Convert ADC count 300 at 10 bits with a 2500mV reference {item} to mV");
            let answer = turn(&question, ZERO, None);
            assert!(
                answer.more.is_empty() && answer.practice.is_none() && !answer.put,
                "{question}"
            );
        }
    }
}
