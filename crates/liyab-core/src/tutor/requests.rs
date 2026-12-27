//! Round 22: whether a question is for the coach at all.
//!
//! The coach of the first rounds writes a small program from the values a request states, and asks for a value
//! that is missing. It knows a request by its words, and strangers use the same words for everything else: of
//! 125,000 questions its rules caught six hundred, and three in four of these asked for no program. "Can I enable
//! flash encryption after flashing once" got a light that flashes once, "why does my board blink only once" the
//! same, and "my led is on pin 25 but it wont blink" was asked which output is wired.
//!
//! So what the coach says stands before the notes only where something is to be done and the values for it are
//! there. Everywhere else the notes are weighed first. The coach asks for what is missing when they have nothing,
//! and is silent when nothing is to be done.

use super::{words_of, Answer};

/// A question that begins with one of these asks how things are.
const OF_A_STATE: &str = "why is are am was were does did has have had which who whose where when isnt arent doesnt didnt";
/// A sentence that begins with one of these is a request only if it tells of nothing that goes on.
const ABOUT_A_THING: &str = "my the this it its that there button led light lamp pin pins";
const GOES_ON: &str = "is are was were wont doesnt dont does isnt not never cant keeps keep only stopped stops goes makes when";
/// "How many", "how does": asked about, and not asked for.
const ASKED_ABOUT: &str = "many long much often fast big far come does did is are";
/// "What is the best way to debounce" is asked for a program, and "what is a program" is found by its note.
const A_PROGRAM: &str = "program programs code sketch loop way";
/// With one of these somebody wants to know, or speaks of the flash that is a memory.
const TO_KNOW: &str = "difference happens happened happen wrong broken vs versus encryption memory eeprom firmware bootloader stuck error errors";
const TO_FIND_OUT: &[[&str; 2]] = &[
    ["know", "if"], ["know", "whether"], ["tell", "if"], ["tell", "whether"], ["check", "if"], ["check", "whether"], ["i", "check"],
    ["see", "if"], ["find", "out"],
];
/// No program of the coach waits for a day or an hour.
const FAR_OFF: &str = "noon midnight day days daily week weeks weekly month year hour hours hourly minute minutes monday tuesday wednesday thursday friday saturday sunday morning evening night tomorrow oclock";
/// What a program can be told to do.
const ORDERS: &str = "repeat blink flash toggle pulse debounce count print format convert express show display read sample average smooth scale log report send stream set make turn switch light stop ignore filter keep wait trigger poll periodically write draw record track capture give use change slow speed";
/// What a number counts for the coach.
const COUNTED: &str = "ms milsec millisecond milliseconds s sec secs second seconds us microsec microsecond microseconds hz hertz khz kilohertz times blinks flashes pulses toggles presses samples sample readings reading measurements values digits digit bits bit percent counts count microamps ua milliamps milamps ma cycles";
const NUMBERS: &str = "half quarter one two three four five six seven eight nine ten twelve fifteen twenty thirty fifty hundred";
const VOLTS: &str = "v volt volts mv millivolt millivolts";
/// Beside one of these a voltage or a bare number is a limit, a reference, or what is to be converted.
const MEASURED: &str = "above below over under between threshold thresholds reference vref adc raw counts convert scale trip band hysteresis limit limits binary bin hex hexadecimal octal oct decimal dec base bases";
const COLORS: &str = "blue red green cyan purple yellow white orange pink";
/// The programs that do a job, and are not an explanation or a conversion.
const JOBS: &str = "ask/coach-blink ask/coach-press ask/coach-timer ask/coach-station ask/coach-phase ask/coach-window ask/coach-low ask/coach-color ask/how-every ask/how-threshold ask/how-blink ask/how-blink-own ask/how-blink-times ask/how-press-blinks";
/// How a wish begins, besides an order.
const WISHES: &str = "i we you can could would will please how let lets help light";
/// What the coach says when it has no program to change, and when a sum has words in it that it does not know. Without
/// a number in the question neither is what was asked for: "can I change the refresh rate of the serial monitor".
const WANTS_A_NUMBER: &[&str] = &["Start with a monitor first", "Use one unsigned raw count", "Please separate the raw ADC"];

fn is_in(list: &str, word: &str) -> bool {
    list.split_ascii_whitespace().any(|known| known == word)
}

fn any_in(list: &str, words: &[String]) -> bool {
    words.iter().any(|word| is_in(list, word))
}

/// The number a word begins with, and what is left of it: "200ms", "12-bit", "3.3v".
fn number_of(word: &str) -> Option<(&str, &str)> {
    let digits = word.strip_prefix('-').unwrap_or(word);
    let end = digits.find(|letter: char| !(letter.is_ascii_digit() || letter == '.')).unwrap_or(digits.len());
    let end = end + word.len() - digits.len();
    word[..end].bytes().any(|byte| byte.is_ascii_digit()).then(|| (&word[..end], word[end..].trim_start_matches('-')))
}

/// Whether something is to be done, and not why it happens, what a thing is, or how to find out.
fn asks_for_a_deed(words: &[String]) -> bool {
    let Some(first) = words.first().map(String::as_str) else { return false };
    let second = words.get(1).map_or("", String::as_str);
    // Round 23: "when I press the button blink the led" is an order. "When does it blink" is none, and "when I blink the led
    // the board does not start" tells of a fault.
    let is_said_first = first == "when" && is_in("i we the it my a an someone somebody", second);
    if is_said_first && any_in("blink flash toggle beep turn switch print light", words) && !any_in("not never dont doesnt wont cant isnt stops resets restarts", words) {
        return true;
    }
    if is_in(OF_A_STATE, first)
        || any_in(TO_KNOW, words)
        || words.windows(2).any(|pair| TO_FIND_OUT.iter().any(|known| pair[0] == known[0] && pair[1] == known[1]))
        || any_in("measure measuring", words) && any_in("between gap width", words)
    {
        return false;
    }
    match first {
        "what" | "whats" => any_in(A_PROGRAM, words),
        // "Can I use a ticker for that" asks whether it fits, and "do I need one" whether it must be.
        "can" | "could" | "may" | "should" if is_in("i we you", second) && words.get(2).is_some_and(|third| third == "use") => false,
        "do" if is_in("i we you", second) => false,
        "how" => !is_in(ASKED_ABOUT, second),
        // "Light the LED when it is dark" is an order.
        "light" if is_in("the a an my up it", second) => true,
        first if is_in(ABOUT_A_THING, first) => !any_in(GOES_ON, words),
        _ => true,
    }
}

/// Round 23: whether something is wished for, and not only named. "24 bit adc for a 10 V signal" gives two numbers
/// and nothing to do with them, and was asked for a third.
fn is_a_wish(words: &[String]) -> bool {
    let first = words.iter().find(|word| !is_in("now then also and ok okay so just next", word));
    // "A burst of 12 flashes" and "ADC code to mV at 7 bits" name a thing that the coach makes.
    let is_named = any_in("burst flashes blinks pulses", words) || (any_in("code count counts raw", words) && any_in("bit bits", words));
    is_named || first.is_some_and(|first| is_in(ORDERS, first) || is_in(WISHES, first)) || any_in("should must want wants need needs please how", words)
}

/// Whether there is a value a program can be made with: a time, a rate, a count of something, a limit, a
/// color for a pixel. The number of a pin is none, and neither is the voltage of a supply.
fn holds_a_value(words: &[String]) -> bool {
    let is_measured = any_in(MEASURED, words);
    if any_in(COLORS, words) && any_in("neopixel pixel rgb ws2812", words) {
        return true;
    }
    words.iter().enumerate().any(|(at, word)| {
        let before = at.checked_sub(1).map_or("", |at| words[at].as_str());
        let after = words.get(at + 1).map_or("", String::as_str);
        match word.as_str() {
            "once" => return before != "at",
            "twice" => return !matches!(after, "as" | "the"),
            "thrice" => return true,
            "every" => return is_in(COUNTED, after),
            word if word.starts_with("0x") || word.starts_with("0b") || word.starts_with("0o") => return true,
            word if is_in(NUMBERS, word) => return is_in(COUNTED, after),
            _ => {}
        }
        let Some((_, unit)) = number_of(word) else { return false };
        if is_in("pin pins gpio gp line port usb esp stm", before) {
            return false;
        }
        let counts = if unit.is_empty() { after } else { unit };
        is_in(COUNTED, counts) || is_measured && (unit.is_empty() || is_in(VOLTS, unit))
    })
}

/// Whether a count of a converter is to be made a voltage: two numbers, and a word of the matter.
fn converts(words: &[String]) -> bool {
    let mut numbers: Vec<&str> = words.iter().filter_map(|word| number_of(word)).map(|(number, _)| number).collect();
    numbers.sort_unstable();
    numbers.dedup();
    numbers.len() >= 2 && (any_in("adc count counts vref bit bits reference raw", words) || words.iter().any(|word| word.ends_with("-bit")))
}

fn names_a_pin(words: &[String]) -> bool {
    words.iter().any(|word| {
        let number = ["gpio", "pin", "gp"].iter().find_map(|name| word.strip_prefix(name));
        is_in("pin pins gpio gp", word) || number.is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()))
    })
}

/// The words with their numbers whole, as the coach reads them: "3.3v" and "-700" are one word each.
fn with_numbers(question: &str) -> Vec<String> {
    question
        .to_lowercase()
        .replace('%', " percent ")
        .replace(['\u{b5}', '\u{3bc}'], "u")
        .split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '.' && letter != '-')
        .map(|word| word.trim_end_matches('.').to_string())
        .filter(|word| !word.is_empty())
        .collect()
}

/// What the coach has to say in a matter that the notes may know as well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Claim {
    /// It is the coach's: something is to be done, and the values for it are there.
    Stands,
    /// An order that lacks a value. The coach asks for it, unless a note answers at once.
    UnlessSaid,
    /// Something is to be done, and there is nothing to do it with: any note that comes near goes first.
    UnlessNear,
    /// Nothing is to be done. What the coach made of it is no answer, whether a note knows one or not.
    Nothing,
}

/// Whose a question is that the coach has an answer to.
pub(super) fn claim(question: &str, answer: &Answer) -> Claim {
    let words = words_of(question);
    let numbered = with_numbers(question);
    let is_deed = asks_for_a_deed(&words);
    let has_value = holds_a_value(&numbered);
    let is_far_off = any_in(FAR_OFF, &words);
    let is_order = words.first().is_some_and(|first| is_in(ORDERS, first));
    match answer.voice.as_deref().unwrap_or("") {
        // A camera is no part of hers, and she says so.
        "ask/coach-clarify" if any_in("camera cameras", &words) || converts(&numbered) && (is_a_wish(&words) || any_in("what whats which", &words)) => Claim::Stands,
        // A sensor without a name says nothing yet.
        "ask/coach-clarify" if answer.also.contains("sensor model") => Claim::UnlessSaid,
        "ask/coach-clarify" | "ask/coach-profile" if !is_deed => Claim::Nothing,
        "ask/coach-clarify" if !is_a_wish(&words) => Claim::Nothing,
        "ask/coach-clarify" if !question.bytes().any(|byte| byte.is_ascii_digit()) && WANTS_A_NUMBER.iter().any(|start| answer.also.starts_with(start)) => Claim::Nothing,
        "ask/coach-clarify" | "ask/coach-profile" if has_value && !is_far_off => Claim::Stands,
        "ask/coach-clarify" if is_order && !is_far_off && !names_a_pin(&words) => Claim::UnlessSaid,
        "ask/coach-clarify" | "ask/coach-profile" => Claim::UnlessNear,
        voice if is_in(JOBS, voice) && (!is_deed || is_far_off) => Claim::Nothing,
        _ => Claim::Stands,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tutor::begun;

    fn claimed(voice: &str, question: &str) -> Claim {
        claim(question, &begun("A title", voice))
    }

    #[test]
    fn a_program_is_for_whoever_asks_for_one() {
        for question in [
            "Blink 5 times with 12ms on and 38ms off",
            "how do I blink the led ten times",
            "how do i debounce a button in rust",
            "what is the best way to debounce a button in rust?",
            "led blink 5 times then stop",
            "Can I make it blink two times",
            "The light should flash six times, 80 ms on and 220 ms off",
            "how to make the led blink only once",
        ] {
            assert_eq!(claimed("coach-blink", question), Claim::Stands, "{question}");
        }
        // The questions of strangers that got a flashing light, or a debounced button, for an answer.
        for question in [
            "can i enable flash encryption after flashing once",
            "why does my board blink only once",
            "Why is it taking so long to blink once?",
            "why did it blink twice then stop",
            "how to check if blink happens twice",
            "how to measure the gap between two pulses",
            "rust code to blink once every day",
            "Blink twice at midnight",
            "how many samples do i need to stop the button from bouncing",
            "Is this a good way to debounce a switch?",
            "how do i know if my button is bouncing or just not connected right",
            "the button is bouncing like crazy and triggering ten times",
            "my led blink very fast when press once",
        ] {
            assert_eq!(claimed("coach-blink", question), Claim::Nothing, "{question}");
        }
    }

    #[test]
    fn a_question_back_is_for_whoever_gave_a_value() {
        for question in [
            "Blink on pin 5 with 200 ms",
            "Turn the LED on above 2.5 V",
            "My 8-bit ADC gave me 143 counts. How many mV is that?",
            "What is the voltage represented by count 412 at 10 bit resolution",
            "Print 4294967296 in binary",
            "Can you count cars with my camera?",
            "can i change the blink to 500ms",
            "light the LED when the battery voltage drops below 3.3 V",
            // Round 23: a thing that is named with its number, and an order behind a small word.
            "A burst of 12 flashes while staying responsive",
            "Repeat five pulses with a half second gap",
            "ADC code to mV at 7 bits with reference 1536 mV",
            "Now change only the report interval to 1 second.",
            "Scale a raw ADC code with 2 V reference and resolution 12",
        ] {
            assert_eq!(claimed("coach-clarify", question), Claim::Stands, "{question}");
        }
        assert_eq!(claimed("coach-press", "when i press the button blink the led 80 ms on and 220 ms off"), Claim::Stands);
        for question in ["when does the led blink", "when i blink the led the board does not start"] {
            assert_eq!(claimed("coach-blink", question), Claim::Nothing, "{question}");
        }
        assert_eq!(claimed("coach-clarify", "periodically toggle the lamp and poll a button"), Claim::UnlessSaid);
        for question in ["blink led pin 25", "make led blink every hour", "how do i calculate the voltage from the raw adc value"] {
            assert_eq!(claimed("coach-clarify", question), Claim::UnlessNear, "{question}");
        }
        for question in [
            "is 3.3v enough to power my servo or do i need an external supply",
            "why does the light blink twice when i press the button",
            "my led is on pin 25 but it wont blink",
            "Is the input range 0 to vref or 0 to vcc",
            // Round 23: numbers, and no wish with them. And whether a thing fits is no order for it.
            "24 bit adc to read +/-10V analog input signal",
            "adc pin reference voltage 3.3v",
            "Can i use ticker for 1hz blink",
            "do i need 3.3 V for a blink of 5 ms",
            "Why doesn't pin 9 blink?",
            "what is vref",
        ] {
            assert_eq!(claimed("coach-clarify", question), Claim::Nothing, "{question}");
        }
        assert_eq!(claimed("coach-profile", "Set the onboard NeoPixel to dim red"), Claim::Stands);
        assert_eq!(claimed("coach-profile", "how do i put the attiny85 to sleep?"), Claim::UnlessNear);
        assert_eq!(claimed("coach-profile", "pico adc resolution 12 vs 16 bits"), Claim::Nothing);
        // What explains or converts is no job, and is left alone.
        assert_eq!(claimed("coach-current", "Why does -700 microamps show zero milliamps?"), Claim::Stands);
    }

    #[test]
    fn numbers_are_read_whole() {
        assert_eq!(with_numbers("Is it 3.3v, -700 or 12-bit at 50%?"), ["is", "it", "3.3v", "-700", "or", "12-bit", "at", "50", "percent"]);
        assert_eq!(number_of("200ms"), Some(("200", "ms")));
        assert_eq!(number_of("-3.3v"), Some(("-3.3", "v")));
        assert_eq!(number_of("12-bit"), Some(("12", "bit")));
        assert_eq!(number_of("bit"), None);
        assert_eq!(number_of("-"), None);
    }
}
