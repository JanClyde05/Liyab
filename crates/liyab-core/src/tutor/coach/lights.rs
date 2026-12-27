//! Round 23: a light that blinks, as beginners ask for it.
//!
//! "Blink pin 5", "blink led 5s" and "blink 3 times when I press the button" were each asked for one detail more:
//! which output, how many times, how long. The pin was named. How often does not matter to somebody who wants a
//! light that blinks. And for the length of a flash any number will do to begin with. So each of them gets its
//! program, and what was taken for granted is said beside it.

use super::planner::voiced_note;
use super::{board_note, clarify, count, intervals, number, phase_labels, Answer, Context, Interval, NEED_PHASES};
use crate::boards::Wires;
use crate::tutor::pins::{self, OnAPin};

/// How long the light is on, and then off, where a question does not say it.
const EXAMPLE: u32 = 200;
/// The same for "blink fast" and "blink slowly".
const FAST: u32 = 80;
const SLOW: u32 = 1000;
/// "Blink every 5 seconds" is a short flash and a long pause. From here on it is, and not a light that is on for five.
const A_LONG_PAUSE: u32 = 2000;
const BLINKS: &str = "blink blinks blinking blinky toggle toggles toggling";
/// These are said of the flash memory as well, so a light has to stand beside them.
const FLASHES: &str = "flash flashes flashing";
const LIGHTS: &str = "led leds light lights lamp lamps bulb diode";
/// A light of one color is a part of its own, unless it is said to be the one of the board.
const COLORS: &str = "red green blue yellow white orange";
const OF_THE_BOARD: &str = "onboard on-board board builtin built-in built";
const FASTS: &str = "fast quick quickly rapid rapidly";
const SLOWS: &str = "slow slowly";
/// What may stand in a wish for a light of some color, or for one that is fast or slow. One word more, and it is another wish:
/// "blink the red light when the soil is dry" gets its program in `wishes.rs`.
const PLAIN: &str = "a an the my one single some this that it its me you we i please can could would want wants need to how do make makes making let lets \
    have get gets go keep of on in at for and with using use code program sketch rust simple basic small little own external indicator signal status warning \
    alert alarm just only very really so now again over forever always constantly continuously repeatedly nonstop all the time times second seconds sec secs s \
    ms milliseconds millisecond milsec between blinks lit dark off then board pico arduino esp32 bluepill blackpill rp2040 zero stm32 supermini devkit raspberry pi c3 c6 s2 s3 help show give pin gpio resistor breadboard long";
/// With one of these there is a second task, another kind of light, or a time no wait is made for.
const ANOTHER_TASK: &str = "analog adc knob potentiometer sensor sensors sample samples print prints printing report reports reporting count counts \
    counter tally log send serial monitor percent brightness bright dim dims dimming fade fades fading duty pwm rgb color colors pixel neopixel \
    ws2812 pattern sos morse heartbeat minute minutes hour hours day days us microsecond microseconds microsec debounce debounced debouncing pause \
    interrupt async websocket wifi web hold held holding long random slower faster read reads reading measure measures measuring dht dht11 dht22 \
    temperature humidity distance servo motor pump fan relay buzzer beep sound screen display oled lcd camera";
const ENDS: &str = "stop stops stopped";
const PRESSES: &str = "press pressed presses pressing push pushed pushes pushing tap tapped taps click clicked clicks touch touched touches";
const BEGINS: &str = "when whenever if after once every each time upon on by";
/// Beside one of these a time stands between two changes, and is not how long all of it lasts.
const WAITS: &str = "wait waits waiting delay delays between every each interval";
const BESIDE: &str = "nonblocking without responsive concurrent asynchronously same while";

fn is_in(list: &str, word: &str) -> bool {
    list.split_ascii_whitespace().any(|known| known == word)
}

fn any_in(list: &str, words: &[String]) -> bool {
    words.iter().any(|word| is_in(list, word))
}

/// Whether the light is to begin with a press: "when I press the button", "each press", "press it and the led blinks".
fn begins_with_a_press(words: &[String]) -> bool {
    let Some(pressed) = words.iter().position(|word| is_in(PRESSES, word)) else { return false };
    let blinks = words.iter().position(|word| is_in(BLINKS, word) || is_in(FLASHES, word)).unwrap_or(0);
    pressed < blinks || words[..pressed].iter().rev().take(6).any(|word| is_in(BEGINS, word))
}

fn is_a_rate(word: &str) -> bool {
    word.ends_with("hz") || word.ends_with("hertz")
}

/// The whole number of hertz a question gives, if it gives one.
fn hertz(words: &[String]) -> Option<u32> {
    let at = words.iter().position(|word| is_a_rate(word))?;
    let alone = words[at].trim_end_matches("hz").trim_end_matches("hertz");
    let value = if alone.is_empty() { number(words.get(at.checked_sub(1)?)?) } else { number(alone) };
    value.filter(|hertz| (1..=500).contains(hertz))
}

/// What a program switches or asks, the line that makes it, and what there is to know of it.
struct Named {
    setup: String,
    name: &'static str,
    told: String,
}

/// A rhythm: on, then off, in the unit of the waits, and what was taken for granted in it.
#[derive(Clone, Copy)]
struct Rhythm {
    on: u32,
    off: u32,
    unit: &'static str,
    assumed: &'static str,
}

/// What a question asks of the light, read once.
struct Wish<'a> {
    words: &'a [String],
    durations: Vec<Interval>,
    times: Option<u32>,
    hertz: Option<u32>,
    on_a_press: bool,
    /// The light stands on a pin that is not named: "an external led".
    is_own: bool,
    /// Something else goes on beside it: "without delay".
    has_company: bool,
}

/// "Once a second", "once every 5 seconds", "each second": that is how often it comes round, and no single flash.
fn without_once(words: &[String]) -> Vec<String> {
    let is_a_time = |word: &str| word.starts_with(|first: char| first.is_ascii_digit()) || is_in("second seconds sec s", word) || number(word).is_some();
    let mut words = words.to_vec();
    if let Some(at) = words.windows(3).position(|three| three[0] == "once" && is_in("every each a per", &three[1]) && is_a_time(&three[2])) {
        words[at + 1] = "every".into();
        words.remove(at);
    }
    if let Some(at) = words.windows(2).position(|pair| pair[0] == "each" && is_a_time(&pair[1])) {
        words[at] = "every".into();
    }
    words
}

/// Whether a time says how often: "every second", "every 5 seconds".
fn is_every(words: &[String], time: &Interval) -> bool {
    let is_there = |at: usize| words.get(at).is_some_and(|word| word == "every");
    is_there(time.start) || time.start.checked_sub(1).is_some_and(is_there)
}

/// Whether a light of a color is meant that is not on the board. Nothing where there are two colors, and nothing for "blink the
/// led red": that is what it shall become.
fn has_a_color(words: &[String]) -> Option<bool> {
    let colors = words.iter().filter(|word| is_in(COLORS, word)).collect::<std::collections::BTreeSet<_>>().len();
    let is_a_light = words.windows(2).any(|pair| is_in(COLORS, &pair[0]) && is_in(LIGHTS, &pair[1]));
    (colors == 0 || colors == 1 && is_a_light).then_some(is_a_light && !any_in(OF_THE_BOARD, words))
}

/// Whether nothing but a light and its rhythm is spoken of.
fn is_plain(words: &[String]) -> bool {
    let lists = [PLAIN, BLINKS, FLASHES, LIGHTS, COLORS, OF_THE_BOARD, FASTS, SLOWS, ENDS, "every each once"];
    let is_known = |word: &String| number(word).is_some() || word.starts_with(|first: char| first.is_ascii_digit()) || lists.iter().any(|list| is_in(list, word));
    words.iter().all(is_known) && !(any_in(FASTS, words) && any_in(SLOWS, words))
}

/// "Pressed twice": the count belongs to the finger, and not to the light.
fn is_pressed_so_often(words: &[String]) -> bool {
    words.windows(2).any(|pair| is_in(PRESSES, &pair[0]) && (pair[1] == "twice" || number(&pair[1]).is_some_and(|times| times > 1)))
}

impl Wish<'_> {
    /// "Blink for 5 seconds" is over after them. "Blink led 5s" waits so long between two changes.
    fn lasts(&self) -> Option<u32> {
        let [all] = self.durations.as_slice() else { return None };
        let before = |far: usize| all.start.checked_sub(far).map_or("", |at| self.words[at].as_str());
        // "On for 200 ms" is the length of a flash.
        let is_a_length = self.hertz.is_some() || before(1) == "for" && !matches!(before(2), "on" | "off" | "lit" | "dark") && !any_in(WAITS, self.words);
        (is_a_length && self.times.is_none() && !self.on_a_press).then_some(all.ms)
    }

    fn rhythm(&self) -> Result<Rhythm, Box<Answer>> {
        let ms = |on, off, assumed| Rhythm { on, off, unit: "ms", assumed };
        if let Some(hertz) = self.hertz {
            return Ok(match 500 % hertz {
                0 => ms(500 / hertz, 500 / hertz, ""),
                _ => Rhythm { on: 500_000 / hertz, off: 500_000 / hertz, unit: "us", assumed: " That is half a cycle, cut to a whole number." },
            });
        }
        if let Some(all) = self.lasts() {
            let half = all / (2 * (all / 500).max(1));
            return Ok(ms(half, half, ""));
        }
        let toggles = any_in("toggle toggles toggling", self.words);
        match self.durations.as_slice() {
            [] if any_in(FASTS, self.words) => Ok(ms(FAST, FAST, " Fast is 80 ms here. For another speed change both numbers.")),
            [] if any_in(SLOWS, self.words) => Ok(ms(SLOW, SLOW, " Slowly is 1000 ms here. For another speed change both numbers.")),
            [] => Ok(ms(EXAMPLE, EXAMPLE, " These 200 ms are an example.")),
            // "With 2 seconds between the blinks" is how long it is dark.
            [pause] if self.words.get(pause.end).is_some_and(|next| next == "between") => Ok(ms(EXAMPLE, pause.ms, " The length of the flash is an example.")),
            // One flash every second: half of it lit, and half of it dark.
            [pause] if pause.ms == 1000 && !toggles && is_every(self.words, pause) => Ok(ms(500, 500, " That is one flash a second.")),
            [pause] if pause.ms >= A_LONG_PAUSE && !toggles && is_every(self.words, pause) => {
                Ok(ms(EXAMPLE, pause.ms - EXAMPLE, " The length of the flash is an example."))
            }
            [both] => Ok(ms(both.ms, both.ms, "")),
            [first, second] => match phase_labels(self.words, &[(first.start, first.end), (second.start, second.end)]).as_deref() {
                Some(["on", "off"]) => Ok(ms(first.ms, second.ms, "")),
                Some(["off", "on"]) => Ok(ms(second.ms, first.ms, "")),
                _ => Err(Box::new(clarify(NEED_PHASES))),
            },
            _ => Err(Box::new(clarify("Give at most two times: how long it is on, then how long it is off."))),
        }
    }
}

fn the_light(on_a_pin: Option<&OnAPin>, is_own: bool, cx: &Context<'_>, wires: &Wires) -> Result<Named, Box<Answer>> {
    let own = |pin: &str, told: String| Named { setup: format!("let mut lamp = Light::at(board.pin({pin}));\n"), name: "lamp", told };
    let of_the_board = |told: String| Named { setup: String::new(), name: "board.led", told };
    Ok(match on_a_pin {
        Some(pin) if pin.is_the_boards => of_the_board(pin.note.trim().to_string()),
        Some(pin) => own(&pin.written, format!("The LED goes on pin {} through a resistor of 220 to 330 ohms.{}", pin.written, pin.note)),
        None if is_own => own("PIN_A", format!("PIN_A is {} on this board. The LED goes there through a resistor of 220 to 330 ohms.", wires.pin_a)),
        None if cx.board.led.is_none() => return Err(Box::new(board_note(cx, "It has no light of its own. Say on which pin yours is."))),
        None => of_the_board(String::new()),
    })
}

fn the_button(on_a_pin: Option<&OnAPin>, cx: &Context<'_>, wires: &Wires) -> Named {
    let own = |pin: &str, told: String| Named { setup: format!("let mut button = Button::at(board.pin({pin}));\n"), name: "button", told };
    let of_the_board = |told: String| Named { setup: String::new(), name: "board.button", told };
    match on_a_pin {
        Some(pin) if pin.is_the_boards => of_the_board(pin.note.clone()),
        Some(pin) => own(&pin.written, format!(" The button goes between pin {} and ground.{}", pin.written, pin.note)),
        None if cx.board.button.is_some() || cx.board.family.key() == "rp" => of_the_board(String::new()),
        None => own("PIN_B", format!(" The button goes between {}, which is PIN_B, and ground.", wires.pin_b)),
    }
}

pub(super) fn solve(text: &str, words: &[String], cx: &Context<'_>) -> Option<Answer> {
    let words = &without_once(words);
    let is_light = any_in(BLINKS, words) || any_in(FLASHES, words) && any_in(LIGHTS, words);
    if !is_light || any_in(ANOTHER_TASK, words) || !cx.board.can_build() {
        return None;
    }
    let is_of_a_color = has_a_color(words)?;
    let wires = cx.board.wires()?;
    let times = count(words);
    let hertz = hertz(words);
    let without_the_rate: Vec<String> = words.iter().filter(|word| !is_a_rate(word)).cloned().collect();
    if hertz.is_none() && without_the_rate.len() < words.len() || hertz.is_some() && times.is_some() || times.is_none() && any_in(ENDS, words) {
        return None;
    }
    let wish = Wish {
        durations: intervals(if hertz.is_some() { &without_the_rate } else { words })?,
        words,
        times,
        hertz,
        on_a_press: begins_with_a_press(words),
        // "In its own task" and "on its own" speak of no light.
        is_own: any_in("external breadboard", words) || words.windows(2).any(|pair| pair[0] == "own" && is_in(LIGHTS, &pair[1])),
        has_company: any_in(BESIDE, words),
    };
    // "Flash the light every second when it is hot" waits for something, and "twice every second" is a round of two flashes.
    let has_a_cause = any_in("when whenever if", words) && !wish.on_a_press;
    let is_a_round = times.is_some() && wish.durations.iter().any(|time| is_every(words, time));
    if has_a_cause || is_a_round || wish.on_a_press && is_pressed_so_often(words) {
        return None;
    }
    let on_pins = match pins::lights_and_buttons(text, cx.board) {
        Ok(found) => found,
        Err(answer) => return Some(*answer),
    };
    // "Blink led on pin 5 not working" tells of a trouble, and the lines are there already. That the board has no such pin
    // was said before.
    let is_not_so = |pair: &[String]| pair[0] == "not" && [BLINKS, FLASHES, "work works working lit on lighting"].iter().any(|list| is_in(list, &pair[1]));
    if words.windows(2).any(is_not_so) || any_in("wont doesnt isnt fails failed broken", words) {
        return None;
    }
    let (buttons, lights): (Vec<&OnAPin>, Vec<&OnAPin>) = on_pins.iter().partition(|pin| pin.is_button);
    if lights.len() > 1 || buttons.len() > 1 {
        return None;
    }
    // A pin or a relay is toggled as well, but only a light blinks.
    let is_about_a_light = any_in("blink blinks blinking blinky", words) || any_in(LIGHTS, words);
    // The light of the board that blinks a number of times, or beside something else, has its programs already.
    let has_a_pace = any_in(FASTS, words) || any_in(SLOWS, words);
    let has_a_time = !wish.durations.is_empty() || hertz.is_some();
    let is_wished_so = (is_of_a_color || has_a_pace && is_about_a_light) && is_plain(words) && !wish.on_a_press && !wish.has_company;
    let is_mine = !lights.is_empty()
        || wish.is_own
        || wish.on_a_press && (times.is_some() || has_a_time || !buttons.is_empty())
        || times.is_none()
            && has_a_time
            && (hertz.is_none() || wish.durations.is_empty())
            && is_about_a_light
            && !wish.has_company
            && !any_in("button switch key", words)
        || is_wished_so;
    if !is_mine {
        return None;
    }
    let wish = Wish { is_own: wish.is_own || is_of_a_color, ..wish };
    if times.is_some_and(|times| !(1..=10_000).contains(&times)) {
        return Some(clarify("Give a count of 1 to 10000 and at most two durations: on, then off."));
    }
    let light = lights.first().copied();
    Some(program(&wish, light, buttons.first().copied(), cx, wires).unwrap_or_else(|answer| *answer))
}

fn how_often(times: u32) -> String {
    if times == 1 { "one flash".to_string() } else { format!("{times} flashes") }
}

fn program(wish: &Wish<'_>, light: Option<&OnAPin>, button: Option<&OnAPin>, cx: &Context<'_>, wires: &Wires) -> Result<Answer, Box<Answer>> {
    let Named { setup, name, told } = the_light(light, wish.is_own, cx, wires)?;
    let rhythm = wish.rhythm()?;
    let Rhythm { on, off, unit, assumed } = rhythm;
    let times = wish.lasts().map(|all| (u64::from(all) * 1000 / micros(rhythm)).max(1) as u32).or(wish.times);
    let flash = |margin: &str| format!("{margin}{name}.on();\n{margin}wait_{unit}({on});\n{margin}{name}.off();\n{margin}wait_{unit}({off});\n");
    let flashes = |margin: &str, times: u32| match times {
        1 => flash(margin),
        _ => format!("{margin}for _ in 0..{times} {{\n{}{margin}}}\n", flash(&format!("{margin}    "))),
    };
    let first = if told.is_empty() { told } else { format!("{told} ") };
    if wish.on_a_press {
        let button = the_button(button, cx, wires);
        let example = if times.is_none() { " Three are an example." } else { "" };
        let times = times.unwrap_or(3);
        let code = format!(
            "{setup}{}loop {{\n    if {}.was_pressed() {{\n{}    }}\n    wait_ms(10);\n}}",
            button.setup,
            button.name,
            flashes("        ", times)
        );
        let told = format!("{first}Each press gives {}, {on} {unit} on and {off} {unit} off.{example}{assumed}{}", how_often(times), button.told);
        return Ok(voiced_note("how-press-blinks", "A press that makes the light blink", told, code, "the-button"));
    }
    let own = (name != "board.led").then_some(("how-blink-own", "Blinking an LED of your own", "pins-by-number"));
    if let Some(times) = times {
        let all = micros(rhythm) * u64::from(times) / 1000;
        let told = format!("{first}In all {}, {on} {unit} on and {off} {unit} off: {all} ms.{assumed}", how_often(times));
        let (voice, title, lesson) = own.unwrap_or(("how-blink-times", "Blinking a number of times", "choosing-and-repeating"));
        return Ok(voiced_note(voice, title, told, format!("{setup}{}", flashes("", times).trim_end()), lesson));
    }
    let round = if wish.has_company && on == off && unit == "ms" {
        format!("let mut blink = Every::ms({on});\nloop {{\n    if blink.is_due() {{\n        {name}.toggle();\n    }}\n    // Whatever else there is to do stands here.\n}}")
    } else if on == off {
        format!("loop {{\n    {name}.toggle();\n    wait_{unit}({on});\n}}")
    } else {
        format!("loop {{\n{}}}", flash("    "))
    };
    let mut told = format!("{first}{on} {unit} on, then {off} {unit} off, again and again.{assumed}");
    if let [Interval { ms, .. }] = wish.durations[..] {
        if ms >= 1000 && ms % 1000 == 0 && !any_in("every each", wish.words) {
            let length = if ms == 1000 { "1 second".to_string() } else { format!("{} seconds", ms / 1000) };
            told.push_str(&format!(" To blink through {length} and then stop, write: blink for {length}."));
        }
    }
    let (voice, title, lesson) = own.unwrap_or(("how-blink", "Blinking the light", "first-light"));
    Ok(voiced_note(voice, title, told, format!("{setup}{round}"), lesson))
}

/// How long one flash and its pause take, in microseconds.
fn micros(rhythm: Rhythm) -> u64 {
    (u64::from(rhythm.on) + u64::from(rhythm.off)) * if rhythm.unit == "ms" { 1000 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tutor::requests::{claim, Claim};
    use crate::{boards, tutor};

    fn ask(question: &str, board: &str) -> Answer {
        tutor::ask(
            question,
            Context { board: boards::find(board).unwrap(), source: "use liyab::prelude::*;", help: None, problem: None, lesson: None },
        )
    }

    #[test]
    fn a_wish_for_a_blink_gets_its_program_and_no_question_back() {
        const C3: &str = "esp32-c3-supermini";
        for (question, voice, code, told) in [
            ("blink led 5s rust", "ask/how-blink", "loop {\n    board.led.toggle();\n    wait_ms(5000);\n}", "5000 ms on, then 5000 ms off"),
            ("can i change the blink to 500ms", "ask/how-blink", "wait_ms(500);", "500 ms on"),
            ("make the blink time 500 milliseconds", "ask/how-blink", "wait_ms(500);", "again and again."),
            ("how to blink pin 5", "ask/how-blink-own", "let mut lamp = Light::at(board.pin(5));\nloop {\n    lamp.toggle();\n    wait_ms(200);\n}", "on pin 5"),
            ("Blink on pin 5 with 200 ms", "ask/how-blink-own", "lamp.toggle();\n    wait_ms(200);", "through a resistor"),
            ("blink an external led every 300 ms", "ask/how-blink-own", "board.pin(PIN_A)", "PIN_A is GPIO5"),
            ("how to toggle led pin every 5 seconds", "ask/how-blink", "board.led.toggle();\n    wait_ms(5000);", "5000 ms on"),
            ("blink the led every 5 seconds", "ask/how-blink", "board.led.on();\n    wait_ms(200);\n    board.led.off();\n    wait_ms(4800);", "200 ms on"),
            ("blink pin 8 every second", "ask/how-blink", "board.led.toggle();\n    wait_ms(500);", "the light of the board"),
            ("blink the led once a second", "ask/how-blink", "board.led.toggle();\n    wait_ms(500);", "one flash a second"),
            ("blink the led once every 5 seconds", "ask/how-blink", "board.led.on();\n    wait_ms(200);\n    board.led.off();\n    wait_ms(4800);", "200 ms on"),
            ("toggle the led every second", "ask/how-blink", "board.led.toggle();\n    wait_ms(1000);", "1000 ms on"),
            ("blink the led with 3 seconds between blinks", "ask/how-blink", "wait_ms(200);\n    board.led.off();\n    wait_ms(3000);", "200 ms on"),
            ("blink the led fast", "ask/how-blink", "board.led.toggle();\n    wait_ms(80);", "Fast is 80 ms"),
            ("make the led blink slowly", "ask/how-blink", "board.led.toggle();\n    wait_ms(1000);", "Slowly is 1000 ms"),
            ("blink the red led every 300 ms", "ask/how-blink-own", "board.pin(PIN_A)", "PIN_A is GPIO5"),
            ("blink a green led", "ask/how-blink-own", "board.pin(PIN_A)", "These 200 ms are an example"),
            ("blink the blue led of the board every 300 ms", "ask/how-blink", "board.led.toggle();", "300 ms on"),
            ("blink the led on pin 10 4 times", "ask/how-blink-own", "for _ in 0..4 {\n    lamp.on();", "4 flashes"),
            ("blink for five seconds then stay off", "ask/how-blink-times", "for _ in 0..10 {", "5000 ms"),
            ("blink the led for 5 seconds", "ask/how-blink-times", "for _ in 0..10 {\n    board.led.on();\n    wait_ms(250);", "10 flashes, 250 ms on and 250 ms off: 5000 ms"),
            ("blink the led on pin 10 without delay every 250 ms", "ask/how-blink-own", "Every::ms(250)", "250 ms on"),
            ("make the led blink at 2 hz", "ask/how-blink", "board.led.toggle();\n    wait_ms(250);", "250 ms on"),
            ("blink pin 10 at 3hz", "ask/how-blink-own", "wait_us(166666);", "half a cycle"),
            ("blink pin 10 at 2 hz for 5 seconds", "ask/how-blink-own", "for _ in 0..10 {", "5000 ms"),
            ("Blink 6 times with 15 ms on and 30 ms off using GPIO10", "ask/how-blink-own", "for _ in 0..6 {\n    lamp.on();\n    wait_ms(15);\n    lamp.off();\n    wait_ms(30);", "on pin 10"),
        ] {
            let answer = ask(question, C3);
            assert_eq!(answer.voice.as_deref(), Some(voice), "{question}: {answer:?}");
            assert!(answer.more.contains(code), "{question}: {}", answer.more);
            assert!(answer.also.contains(told), "{question}: {}", answer.also);
            assert!(answer.practice.is_some(), "{question}");
        }
    }

    #[test]
    fn a_blink_that_begins_with_a_press_waits_for_it() {
        for (question, pieces) in [
            (
                "I need to blink an LED three times when the button is pressed, then stop.",
                &["loop {\n    if board.button.was_pressed() {\n        for _ in 0..3 {\n            board.led.on();"][..],
            ),
            ("make it blink once when I press button", &["was_pressed() {\n        board.led.on();\n        wait_ms(200);\n        board.led.off();"][..]),
            ("blink 3 times when button pressed", &["for _ in 0..3"][..]),
            ("each press flashes the led 2 times", &["for _ in 0..2"][..]),
            (
                "blink the led on pin 5 twice when the button on pin 4 is pressed",
                &["Light::at(board.pin(5))", "Button::at(board.pin(4))", "if button.was_pressed()", "lamp.on()"][..],
            ),
            ("when i press the button blink the led 80 ms on and 220 ms off", &["wait_ms(80)", "wait_ms(220)", "0..3"][..]),
        ] {
            let answer = ask(question, "esp32-c3-supermini");
            assert_eq!(answer.voice.as_deref(), Some("ask/how-press-blinks"), "{question}: {answer:?}");
            for piece in pieces {
                assert!(answer.more.contains(piece), "{question}: {}", answer.more);
            }
        }
        // A press that is only told of, or counted, begins nothing.
        let words = |text: &str| super::super::tokens(text);
        assert!(!begins_with_a_press(&words("blink five times then report button presses")));
        assert!(begins_with_a_press(&words("press the button and the led blinks 3 times")));
    }

    #[test]
    fn a_pin_that_cannot_light_anything_is_told_of() {
        for (question, board, voice) in [
            ("blink led on pin 25", "esp32-c3-supermini", "ask/pin-not-there"),
            ("blink an led on pin 35", "esp32-devkit-v1", "ask/pin-only-reads"),
            ("blink an led on pin 6", "esp32-devkit-v1", "ask/pin-taken"),
            // The kit has made a button of it, and a second part on one pin stops the program.
            ("blink an led on pin 9", "esp32-c3-supermini", "ask/pin-taken"),
        ] {
            let answer = ask(question, board);
            assert_eq!(answer.voice.as_deref(), Some(voice), "{question}: {answer:?}");
        }
        // Pin 13 is the light of an Arduino Uno, and many a sketch from there says so.
        let answer = ask("blink pin 13", "esp32-c3-supermini");
        assert!(answer.more.contains("board.led.toggle()") && answer.also.contains("Arduino Uno"), "{answer:?}");
        // An STM32 names a pin by a letter and a number.
        let answer = ask("blink an led on PB5", "bluepill");
        assert!(answer.more.contains("Light::at(board.pin(PB5))"), "{answer:?}");
        let answer = ask("blink an led on pin 5", "bluepill");
        assert!(answer.more.contains("board.pin(PIN_A)") && answer.also.contains("PA5"), "{answer:?}");
    }

    /// Whose a question is, `requests` says: it stands before every program of the coach.
    #[test]
    fn what_asks_for_no_program_gets_none() {
        for question in [
            "why does the light blink twice when i press the button",
            "my led is on pin 5 but it wont blink",
            "what if i press flash 2 times",
            "i have to press the boot button 2 times to flash the board",
            "blink the led 3 times and print hello when the button is pressed",
            "fade the led on pin 5 when i press the button",
            "blink two leds on pin 5 and pin 6",
            "blink the red led and the green led",
            "blink a red light when the soil is dry",
            "blink the led fast then slow",
            "flash the red light every 2 seconds when it is hot",
            "make the red led blink twice every second",
            "toggle the red led when the button is pressed twice",
            "make the strip of lights blink slowly",
            "blink the led red",
            "can i use a ticker for a 1hz blink",
        ] {
            let cx = Context { board: boards::find("esp32-c3-supermini").unwrap(), source: "", help: None, problem: None, lesson: None };
            if let Some(answer) = solve(question, &super::super::tokens(question), &cx) {
                assert_eq!(claim(question, &answer), Claim::Nothing, "{question}: {answer:?}");
            }
        }
    }

    /// Every program made here is whole Rust, on every board Liyab builds for.
    #[test]
    fn every_program_of_a_blink_is_whole() {
        for board in boards::all().iter().filter(|board| board.can_build()) {
            for question in [
                "blink the led every 500 ms",
                "blink an external led 4 times",
                "blink an external led without delay every 250 ms",
                "blink 3 times when button pressed",
                "blink an external led at 3 hz",
            ] {
                let answer = ask(question, board.id);
                assert!(answer.practice.is_some(), "{} {question}: {answer:?}", board.id);
            }
        }
    }
}
