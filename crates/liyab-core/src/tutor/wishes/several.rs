//! Several LEDs and nothing that sets them off: "turn on all the leds", "blink four leds", "make the lights run one after
//! another". They stand in one row of values, and the program goes through it.
//!
//! Round 24, 27 December 2026.

use super::*;

/// What the LEDs do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Does {
    On,
    Off,
    Blink,
    /// One after another, and from the first again.
    InTurn,
    /// There and back again.
    ToAndFro,
    AtRandom,
}

pub(super) struct Several {
    many: usize,
    does: Does,
    /// The time from one step to the next.
    pause: u32,
    /// "Four LEDs", or "all of them": how many those are, nobody says.
    is_counted: bool,
}

const LIGHTS: &str = "leds lights lamps";
const IN_TURN: &str = "row line sequence order after another other between alternate alternating alternately alternates opposite phase phases chase chasing chases running snake knight rider wave cycle
    cycles turn turns shift shifting next marquee";
const TO_AND_FRO: &str = "back forth fro bounce bounces bouncing scanner cylon";
const TOGETHER: &str = "together once same time simultaneously";

pub(super) fn several_in(question: &str) -> Option<Several> {
    if question.len() > 120 || question.contains(['`', '{', '=', ';', '?']) {
        return None;
    }
    let mut words = words_in(question);
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    let is_no_order = has(REFUSED, &words) || words.first().is_some_and(|first| is_in(first, "is are will was has my the how why"));
    if words.len() > 18 || is_no_order || !says(LIGHTS) || says("when while until till startup") || !pinned::all_in(&words).is_empty() {
        return None;
    }
    // "In turn" is one word here, and "turn on" another.
    let in_turn = words.windows(2).any(|pair| pair[0] == "in" && is_in(&pair[1], "turn turns"));
    let in_a_row = in_turn || says("row line sequence order another each alternate alternating alternately alternates opposite chase chasing chases snake knight wave cycle cycles marquee");
    let to_and_fro = says(TO_AND_FRO);
    let at_random = says("random randomly");
    let blinks = says(BLINK);
    let is_off = says("off stop") && !says("on");
    let is_on = says("on light glow shine");
    let is_quick = says(QUICK);
    let is_slow = says(SLOW);
    // "All at once" counts nothing.
    if let Some(at) = words.windows(2).position(|pair| pair[0] == "at" && pair[1] == "once") {
        words.drain(at..at + 2);
    }
    let times = take_times(&mut words)?;
    if times.count.is_some() || times.lasts.is_some() || times.after.is_some() {
        return None;
    }
    // "One after another" counts nothing either.
    let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).filter(|value| *value != 1.0).collect();
    // Four pins are free on every board.
    let many = match numbers.as_slice() {
        [] if has("both pair", &words) => 2,
        [] if has("all every multiple several row line many", &words) || in_a_row || to_and_fro => 3,
        [many] if (2.0..=4.0).contains(many) => *many as usize,
        _ => return None,
    };
    let is_known = |word: &String| {
        const REST: &str = "all every both multiple several many pair of one by goes go make run running move moves moving light glow shine color colored different external own my on off
            turn switch start stop activate each few pattern patterns effect show do at up the pins board connected wired";
        number(word).is_some()
            || [ASK, LIGHTS, IN_TURN, TO_AND_FRO, TOGETHER, BLINK, QUICK, SLOW, COLOR, "random randomly led", REST].iter().any(|list| is_in(word, list))
    };
    if !words.iter().all(is_known) {
        return None;
    }
    let does = if at_random {
        Does::AtRandom
    } else if to_and_fro {
        Does::ToAndFro
    } else if in_a_row {
        Does::InTurn
    } else if blinks {
        Does::Blink
    } else if is_off {
        Does::Off
    } else if is_on {
        Does::On
    } else {
        return None;
    };
    let usual = match does {
        Does::Blink => 500,
        _ => 200,
    };
    let pause = times.every.unwrap_or(if is_quick {
        usual / 4
    } else if is_slow {
        usual * 3
    } else {
        usual
    });
    // "Turn on the lights" is said of one switch as well, and two colors are two lamps that differ.
    let is_plain = numbers.is_empty() && !has("leds", &words) && matches!(does, Does::On | Does::Off | Does::Blink) && !has("all every both", &words);
    (!is_plain && pause >= 20).then_some(Several { many, does, pause, is_counted: !numbers.is_empty() || has("both pair", &words) })
}

pub(super) fn several_made(several: &Several, draft: &mut Draft) -> Made {
    let Several { many, does, pause, is_counted } = *several;
    const PINS: [&str; 4] = ["PIN_A", "PIN_B", "PIN_C", "PIN_D"];
    let lamps: Vec<String> = PINS[..many].iter().map(|pin| format!("Light::at({pin})")).collect();
    draft.setup.push(format!("let mut lamps = [{}];", lamps.join(", ")));
    draft.legs_of_lamps(&PINS[..many]);
    if !is_counted {
        draft.say("How many there are you did not say: three stand here, and each more is one more in the row.");
    }
    let wait_here = wait(pause);
    let name = |many: usize| ["", "", "two", "three", "four"][many];
    let every = |line: &str| format!("for lamp in &mut lamps {{\n    lamp.{line}();\n}}");
    let one_by_one = "lamp.on();";
    let (code, title) = match does {
        Does::On => (every("on"), format!("All {} LEDs go on", name(many))),
        Does::Off => (every("off"), format!("All {} LEDs go off", name(many))),
        Does::Blink => (format!("loop {{\n{}}}", moved_in(&joined(&[every("toggle"), wait_here]), 1)), format!("All {} LEDs blink together", name(many))),
        Does::InTurn => (
            format!("loop {{\n    for lamp in &mut lamps {{\n        {one_by_one}\n        {wait_here}\n        lamp.off();\n    }}\n}}"),
            format!("{} LEDs go on one after another", capital(name(many))),
        ),
        Does::ToAndFro => {
            // There over all of them, and back without the two at the ends, or those would shine twice as long.
            let places: Vec<String> = (0..many).chain((1..many.saturating_sub(1)).rev()).map(|at| at.to_string()).collect();
            (
                format!("loop {{\n    for at in [{}] {{\n        lamps[at].on();\n        {wait_here}\n        lamps[at].off();\n    }}\n}}", places.join(", ")),
                format!("A light runs over {} LEDs, there and back", name(many)),
            )
        }
        Does::AtRandom => (
            format!("loop {{\n    let at = random({many}) as usize;  // one of them, whichever\n    lamps[at].toggle();\n    {wait_here}\n}}"),
            format!("{} LEDs flash at random", capital(name(many))),
        ),
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    let title = title.replace("All two LEDs", "Both LEDs");
    let voice = if matches!(does, Does::On | Does::Off) { "wish-set" } else { "wish-time" };
    Made { title, voice, code: lines.join("\n"), lesson: "tuples-and-arrays" }
}

impl Draft {
    /// The wires of several LEDs, each with its own resistor.
    fn legs_of_lamps(&mut self, pins: &[&str]) {
        if let Some(card) = wires::parts().find("LED") {
            self.parts.push("LED".to_string());
            for (at, pin) in pins.iter().enumerate() {
                let own = card.legs.iter().map(|leg| leg.replace("PIN_A", pin)).map(|leg| {
                    let is_named = leg.starts_with("LED");
                    if is_named { leg.replacen("LED", &format!("LED {}", at + 1), 1) } else { format!("LED {} {leg}", at + 1) }
                });
                self.legs.extend(own);
            }
        }
    }
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    ["turn on all the leds", "turn off all leds", "blink four leds", "blink two leds in turn", "make the leds go back and forth", "flash all the leds in a random pattern"]
        .into_iter()
        .filter_map(|wish| Some((wish.to_string(), several_made(&several_in(wish)?, &mut Draft::on(on)).code)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<Answer> {
        answer(question, boards::find("esp32-c3-supermini").unwrap())
    }

    #[test]
    fn several_leds_stand_in_one_row() {
        for (question, title, piece) in [
            ("turn on all the leds", "All three LEDs go on", "for lamp in &mut lamps {\n    lamp.on();"),
            ("turn off all leds", "All three LEDs go off", "lamp.off();"),
            ("make all the leds turn on at once", "All three LEDs go on", "Light::at(PIN_C)"),
            ("i need to blink four leds now", "All four LEDs blink together", "Light::at(PIN_D)"),
            ("blink two leds in turn", "Two LEDs go on one after another", "lamp.on();\n        wait_ms(200);\n        lamp.off();"),
            ("alternate between two leds every second", "Two LEDs go on one after another", "wait_ms(1000);"),
            ("can you make three leds blink in a row", "Three LEDs go on one after another", "[Light::at(PIN_A), Light::at(PIN_B), Light::at(PIN_C)]"),
            ("make the leds light up one after another", "Three LEDs go on one after another", "for lamp in &mut lamps {"),
            ("make the leds move like a snake", "Three LEDs go on one after another", "for lamp in &mut lamps {"),
            ("make the leds go back and forth", "A light runs over three LEDs, there and back", "for at in [0, 1, 2, 1] {"),
            ("flash all the leds in a random pattern", "Three LEDs flash at random", "random(3)"),
            ("turn both leds on", "Both LEDs go on", "[Light::at(PIN_A), Light::at(PIN_B)]"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
        }
        for question in [
            "blink twelve leds",
            "turn on the lights",
            "why do all my leds blink",
            "how many leds can i connect",
            "the leds blink one after another",
            "turn on all the leds when it is dark",
            "use three buttons to control three leds",
        ] {
            let told = on(question);
            assert!(told.is_none() || !told.as_ref().unwrap().more.contains("lamps"), "{question}: {}", told.unwrap().title);
        }
    }
}
