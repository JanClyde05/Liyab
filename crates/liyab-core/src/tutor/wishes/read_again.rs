//! Round 30: she reads her program before she gives it. What a request says with a number has to be in the lines: "for 10 seconds", "5 times",
//! "45 degrees". Of 2,537 requests that a script had put together 303 had lost one on the way, and some titles promised it all the same: "the
//! stepper turns 5 times", and it turned once. Where a number is missing she says which one.

use super::{number, unit_of_time, words_in, HOURS};
use crate::tutor::wires::is_in;
use crate::tutor::Answer;

/// The numbers of the lines, what is multiplied out ("10 * 60_000"), and how often something goes round ("0..12").
#[derive(Default)]
struct Numbers {
    all: Vec<f64>,
    rounds: Vec<f64>,
    /// Those that are no wait: seconds may be counted by themselves, as in a countdown, and the 10 of `wait_ms(10)` is no ten seconds.
    of_no_wait: Vec<f64>,
}

impl Numbers {
    fn of(code: &str) -> Numbers {
        let mut found = Numbers::default();
        for line in code.lines() {
            let line = line.split("//").next().unwrap_or_default();
            let letters: Vec<char> = line.chars().collect();
            let (mut at, mut product, mut is_multiplied) = (0, None::<f64>, false);
            while at < letters.len() {
                let letter = letters[at];
                if letter.is_ascii_digit() {
                    let from = at;
                    while at < letters.len() && (letters[at].is_ascii_digit() || letters[at] == '_' || (letters[at] == '.' && letters.get(at + 1).is_some_and(char::is_ascii_digit))) {
                        at += 1;
                    }
                    let is_of_a_name = from > 0 && (letters[from - 1].is_alphanumeric() || letters[from - 1] == '_');
                    let value = letters[from..at].iter().filter(|letter| **letter != '_').collect::<String>().parse::<f64>();
                    let Ok(value) = value else { continue };
                    if is_of_a_name {
                        continue;
                    }
                    let before: String = letters[..from].iter().collect();
                    if before.ends_with("0..") || before.ends_with("0..=") {
                        found.rounds.push(value);
                    }
                    found.all.push(value);
                    if !before.ends_with("wait_ms(") && !before.ends_with("wait_us(") {
                        found.of_no_wait.push(value);
                    }
                    let whole = if is_multiplied { product.unwrap_or(1.0) * value } else { value };
                    if is_multiplied {
                        found.all.push(whole);
                    }
                    (product, is_multiplied) = (Some(whole), false);
                    continue;
                }
                match letter {
                    '*' => is_multiplied = product.is_some(),
                    ' ' => {}
                    _ => (product, is_multiplied) = (None, false),
                }
                at += 1;
            }
        }
        found
    }

    fn has(&self, wanted: f64) -> bool {
        self.all.iter().any(|value| (value - wanted).abs() < 0.5)
    }

    fn has_as_it_is(&self, wanted: f64) -> bool {
        wanted >= 2.0 && self.of_no_wait.iter().any(|value| (value - wanted).abs() < 0.01)
    }

    /// A length of time: it stands there, or in two pieces ("every 30 minutes for 5"), or it is a wait that comes again and again, with a rest
    /// behind it ("3 times every 2 seconds").
    fn has_the_time(&self, wanted: f64) -> bool {
        let pairs = || self.all.iter().flat_map(|one| self.all.iter().map(move |other| one + other));
        let goes_round = || self.rounds.iter().flat_map(|rounds| self.all.iter().copied().chain(pairs()).map(move |wait| rounds * wait));
        let is_that = |length: f64| (length - wanted).abs() < 0.5;
        let is_about_that = |length: f64| (length - wanted).abs() <= wanted / 10.0;
        self.has(wanted) || pairs().any(is_that) || goes_round().any(is_about_that) || goes_round().any(|length| self.all.iter().any(|rest| is_that(length + rest)))
    }
}

/// What the request says with a number and its unit, and the lines do not have.
pub(super) fn left_out(question: &str, code: &str) -> Vec<String> {
    let words = words_in(question);
    let there = Numbers::of(code);
    let mut missing = Vec::new();
    for (at, pair) in words.windows(2).enumerate() {
        let (Some(value), unit) = (number(&pair[0]), pair[1].as_str()) else { continue };
        let next = words.get(at + 2).map_or("", String::as_str);
        // "24 hour clock" names a kind of clock, and "10 times per second" how fast it is.
        let is_a_kind = is_in(unit, HOURS) && (value == 12.0 || value == 24.0) && is_in(next, "clock format time display mode style am pm");
        let is_a_pace = is_in(unit, "times time") && is_in(next, "per a an every each");
        if value == 0.0 || is_a_kind || is_a_pace {
            continue;
        }
        let is_there = if let Some(length) = unit_of_time(unit, true) {
            there.has_the_time(value * length) || there.has_as_it_is(value)
        } else if is_in(unit, "times time") {
            value < 2.0 || there.has(value)
        } else if is_in(unit, "degrees degree") {
            // A stepper counts steps: 4,096 of the small motor for a turn, and 200 behind a driver.
            is_in(next, "f fahrenheit") || [1.0, 4096.0 / 360.0, 200.0 / 360.0].iter().any(|share| there.has(value * share))
        } else if unit == "percent" {
            value == 100.0 || [value, 10.0 * value, 100.0 - value, 1000.0 - 10.0 * value, (value * 2.55).round(), (value * 2.55).floor()].iter().any(|one| there.has(*one))
        } else if is_in(unit, "turns revolutions rotations") {
            [value, 360.0 * value, 200.0 * value, 4096.0 * value].iter().any(|one| there.has(*one))
        } else if is_in(unit, "cm steps") {
            there.has(value.round())
        } else {
            true
        };
        if !is_there {
            missing.push(format!("{} {unit}", pair[0]));
        }
    }
    missing.dedup();
    missing
}

/// The answer, and above what it says of itself a word on what is not in its lines.
pub(in crate::tutor) fn with_what_is_missing(question: &str, mut answer: Answer) -> Answer {
    // "The sensor has a new number every 2 seconds at most, so it goes by that" says it already.
    if answer.more.is_empty() || answer.also.contains("so it goes by that") {
        return answer;
    }
    let missing = left_out(question, &answer.more);
    if !missing.is_empty() {
        answer.also = format!("Not in these lines yet: {}. {}", missing.join(", "), answer.also).trim().to_string();
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_in_the_lines_is_found_there() {
        for (question, code) in [
            ("turn on the relay for 10 seconds", "relay.high();\nwait_ms(10_000);\nrelay.low();"),
            ("turn on a relay every 30 minutes for 5 minutes", "relay.high();\nwait_ms(5 * 60_000);\nrelay.low();\nwait_ms(25 * 60_000);"),
            ("blink 3 times every 2 seconds", "for _ in 0..3 {\n    lamp.on();\n    wait_ms(200);\n    lamp.off();\n    wait_ms(200);\n}\nwait_ms(800);"),
            ("blink the led for 5 seconds", "for _ in 0..12 {\n    board.led.on();\n    wait_ms(200);\n    board.led.off();\n    wait_ms(200);\n}"),
            ("servo random angle every 2 seconds", "servo.turn_to(angle, 500);\nwait_ms(1500);"),
            ("count down from 10 seconds", "let mut left = 10;"),
            ("beep 3 times", "for _ in 0..3 {\n    buzzer.beep();\n}"),
            ("turn the stepper 90 degrees", "steps(50, 1500);"),
            ("turn the stepper 2 turns", "stepper.turn(720);"),
            ("the light at 40 percent", "board.led.brightness(40);"),
            ("relay when the knob is above 50%", "if turned > 500 {"),
            ("a 24 hour clock on the oled", "screen.print(\"hello\");"),
            ("blink 10 times per second", "wait_ms(50);"),
            ("beep when it is nearer than 20cm", "distance < 20"),
            ("turn on the light for 1.5 seconds", "wait_ms(1500);"),
            ("show the temperature", "screen.print(\"hello\");"),
        ] {
            assert_eq!(left_out(question, code), Vec::<String>::new(), "{question}");
        }
    }

    #[test]
    fn what_is_not_in_the_lines_is_said() {
        for (question, code, missing) in [
            ("turn the stepper one turn at most 5 times", "stepper.turn(360);  // 5 times", "5 times"),
            ("turn on the relay for 10 seconds", "relay.high();", "10 seconds"),
            ("toggle the relay 1 minute after the press", "relay.toggle();\nwait_ms(10);", "1 minute"),
            ("turn the servo to 45 degrees", "servo.turn_to(90, 500);", "45 degrees"),
            ("fan at 30 percent", "fan.speed(50);", "30 percent"),
            ("turn the stepper every 10 seconds", "stepper.release();\nwait_ms(10);", "10 seconds"),
            ("show it on the lcd every 10 seconds", "let mut pad = board.input(PIN_10);\nwait_ms(200);", "10 seconds"),
        ] {
            assert_eq!(left_out(question, code), [missing], "{question}");
        }
        let answer = Answer { more: "relay.high();".into(), also: "The pins are those of the board.".into(), ..Answer::new("The relay goes on", "Here is a program for that.") };
        let told = with_what_is_missing("turn on the relay for 10 seconds", answer.clone());
        assert_eq!(told.also, "Not in these lines yet: 10 seconds. The pins are those of the board.");
        assert_eq!(with_what_is_missing("turn on the relay", answer.clone()).also, answer.also);
    }
}
