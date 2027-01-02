//! Two things that have to be so at once: "turn on the light when it is dark and somebody moves", "if the temperature is high or the
//! humidity is low, turn on the fan".
//!
//! Round 24, 27 December 2026. Each of the two is a cause of `wishes.rs`, read in the same round, and an `&&` or an `||` stands
//! between them. Three are a project, and those are left alone.

use super::*;

pub(super) struct Both {
    first: Caused,
    second: Caused,
    is_or: bool,
    deeds: Vec<Deed>,
}

/// The two halves of "it is dark and somebody moves", each with all of its words known.
fn two_causes(words: &[String]) -> Option<(Caused, Caused, bool)> {
    let joints = words.iter().enumerate().filter(|(_, word)| is_in(word, "and or but"));
    joints.map(|(at, word)| (at, word == "or")).find_map(|(at, is_or)| {
        let (first, second) = (cause_in(&words[..at])?, cause_in(&words[at + 1..])?);
        (first.cause.name != second.cause.name).then_some((first, second, is_or))
    })
}

pub(super) fn both_in(question: &str) -> Option<Both> {
    if question.len() > 180 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut words = words_in(question);
    without_else(&mut words);
    let refused = |word: &String| is_in(word, REFUSED) && !is_in(word, "or but");
    let is_no_order = words.first().is_some_and(|first| is_in(first, "is are will was has my why what which how who whose the it"));
    let joints = words.iter().filter(|word| is_in(word, "and or but")).count();
    if words.len() > 28 || !(1..=2).contains(&joints) || is_no_order || words.iter().any(refused) || means_another_thing(&words) {
        return None;
    }
    let at = words.iter().position(|word| word == "when")?;
    let is_filler = words[..at].iter().all(|word| is_in(word, ASK));
    let ((first, second, is_or), deeds) = if is_filler {
        // "When it is dark and somebody moves turn on the light": where the third part begins, the words say.
        (at + 4..words.len()).find_map(|cut| Some((two_causes(&words[at + 1..cut])?, deeds_in(&words[cut..], false)?)))?
    } else {
        (two_causes(&words[at + 1..])?, deeds_in(&words[..at], false)?)
    };
    let has_limits = first.upper.is_some() || second.upper.is_some();
    // "And the light is off, turn it on" speaks of the light that is to be switched, and not of the dark.
    let speaks_of_it = deeds.iter().any(|deed| deed.thing == Thing::Unnamed);
    let is_too_much = speaks_of_it || deeds.len() > 1 || has_limits || deeds.iter().any(|deed| matches!(deed.act, Act::Both));
    // A press is over in a moment, and a sensor that takes two seconds would miss it.
    let looks = [&first, &second].map(|caused| (caused.cause.kind == Kind::Moment, caused.cause.look));
    let is_missed = looks.iter().any(|(is_a_moment, _)| *is_a_moment) && looks.iter().any(|(_, look)| *look >= 1000);
    let is_twice_a_moment = looks.iter().all(|(is_a_moment, _)| *is_a_moment) || (is_or && looks.iter().any(|(is_a_moment, _)| *is_a_moment));
    (!is_too_much && !is_missed && !is_twice_a_moment).then_some(Both { first, second, is_or, deeds })
}

/// The names that some lines make: "let mut ldr = ..." makes `ldr`.
pub(super) fn names_made(lines: &str) -> BTreeSet<&str> {
    let made = lines.lines().filter_map(|line| line.trim().strip_prefix("let "));
    made.map(|line| line.trim_start_matches("mut ").trim_start_matches("Some(")).filter_map(|line| line.split(|sign: char| !(sign.is_alphanumeric() || sign == '_')).next()).collect()
}

pub(super) fn both_made(both: &Both, draft: &mut Draft) -> Option<Made> {
    let Both { first, second, is_or, deeds } = both;
    let filled = |caused: &Caused, piece: &str| {
        let limit = caused.limit.unwrap_or(caused.cause.limit);
        piece.replace("{limit}", &limit.to_string()).replace("{thing}", &caused.thing)
    };
    let (one, other) = (first.seen(), second.seen());
    draft.take_at(&one.setup, &one.part, &one.short, first.cause.bus, &[], first.pin);
    draft.say(&filled(first, &first.cause.told));
    let is_one_part = one.setup == other.setup && !one.setup.is_empty();
    if !is_one_part {
        // Two parts that go by one name in the program would hide each other.
        let clash = |mine: &str, theirs: &str| !names_made(mine).is_disjoint(&names_made(theirs));
        let measures = |setup: &str| setup.contains("(ANALOG)");
        if clash(&one.setup, &other.setup) || clash(&first.cause.read, &second.cause.read) || (measures(&one.setup) && measures(&other.setup)) {
            return None;
        }
        draft.take_at(&other.setup, &other.part, &other.short, second.cause.bus, &[], second.pin);
    }
    draft.say(&filled(second, &second.cause.told));
    let lines = lines_of(&deeds[0], &Times::default(), "", draft);
    let mut read = first.cause.read.clone();
    for line in second.cause.read.lines().filter(|line| !first.cause.read.lines().any(|mine| mine == *line)) {
        read = joined(&[read, line.to_string()]);
    }
    let tests = [without_the_line(&filled(first, &one.test)), without_the_line(&filled(second, &other.test))];
    let test = tests.join(if *is_or { " || " } else { " && " });
    let is_a_moment = [first, second].iter().any(|caused| caused.cause.kind == Kind::Moment);
    let is_off = deeds[0].act == Act::Off;
    let is_once = deeds[0].act == Act::Once;
    let comes_again = is_once && matches!(deeds[0].thing, Thing::Buzzer | Thing::Blink { .. });
    let mut before = String::new();
    let (so, else_so) = if is_off { (lines.off.clone(), lines.on.clone()) } else { (lines.on.clone(), lines.off.clone()) };
    let does = if is_a_moment && !is_once && !is_off { lines.said.replace(" goes on", " goes on or off").replace(" runs", " starts or stops") } else { lines.said.clone() };
    let choice = if is_a_moment {
        let body = if is_once || is_off || lines.toggle.is_empty() || lines.is_slow { so } else { lines.toggle.clone() };
        let moment = if first.cause.kind == Kind::Moment { first } else { second };
        format!("if {test} {{\n{}}}", moved_in(&joined(&[body, moment.cause.after.clone()]), 1))
    } else if comes_again {
        format!("if {test} {{\n{}}}", moved_in(&so, 1))
    } else if is_once || lines.is_slow {
        before = "let mut was_so = false;".into();
        let ends = if else_so.is_empty() { String::new() } else { format!(" else if !is_so && was_so {{\n{}}}", moved_in(&else_so, 1)) };
        format!("let is_so = {test};\nif is_so && !was_so {{\n{}}}{ends}\nwas_so = is_so;", moved_in(&so, 1))
    } else {
        format!("if {test} {{\n{}}} else {{\n{}}}", moved_in(&so, 1), moved_in(&else_so, 1))
    };
    let looks = [first.cause.look, second.cause.look];
    let pause = wait(if looks.iter().any(|look| *look >= 1000) { looks[0].max(looks[1]) } else { looks[0].min(looks[1]).max(10) });
    let round = if read.contains("continue") { [pause, read, choice] } else { [read, choice, pause] };
    let mut code = draft.setup.clone();
    if !before.is_empty() {
        code.push(before);
    }
    code.push(format!("loop {{\n{}}}", moved_in(&joined(&round), 1)));
    let joint = if *is_or { "or" } else { "and" };
    let title = format!("When {} {joint} {}, {does}", filled(first, &first.cause.said), filled(second, &second.cause.said));
    draft.say(if *is_or { "Two strokes, ||, stand for \"or\": one of the two is enough." } else { "The sign && stands for \"and\": both have to be so." });
    Some(Made { title, voice: if is_a_moment { "wish-moment" } else { "wish-state" }, code: code.join("\n"), lesson: "choosing-and-repeating" })
}

/// One program for every pair that goes together, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    [
        "turn on the light when it is dark and somebody moves",
        "turn on the fan when the temperature is high or the humidity is high",
        "beep when the door is open and it is dark",
        "turn on the relay when the button is pressed and it is dark",
        "if it is raining and the window is open sound the alarm",
        "tell me when it is dark and the door is open",
        "stop the pump when the tank is full or the button is held",
        "fade the light when it is dark and somebody moves",
    ]
    .into_iter()
    .filter_map(|wish| Some((wish.to_string(), both_made(&both_in(wish)?, &mut Draft::on(on))?.code)))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_things_have_to_be_so_at_once() {
        let on = |question: &str| answer(question, boards::find("esp32-c3-supermini").unwrap());
        for (question, title, pieces) in [
            (
                "turn on the light when it is dark and somebody moves",
                "When it is dark and somebody moves, the light goes on",
                &["board.analog(ANALOG)", "board.input(PIN_A)", "if bright < 300 && motion.is_high() {\n        board.led.on();\n    } else {\n        board.led.off();"][..],
            ),
            ("if the temperature is high or the humidity is low turn on the fan", "When it is hotter than 30 degrees or the humidity is below 40 %, the fan runs", &["degrees > 30 || percent < 40", "wait_ms(2000);"][..]),
            ("if button is pressed and light is low turn on relay", "When the button is pressed and it is dark, the relay goes on or off", &["if board.button.was_pressed() && bright < 300 {\n        relay.toggle();"][..]),
            ("if it is raining and the door is open sound alarm", "When it rains and the door is open, it beeps", &["door.is_high()", "buzzer.beep();"][..]),
            ("stop the pump when the tank is full or the button is held", "When the water is high or the button is held, the pump stops", &["pump.low();"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
        }
        // The library asks a DHT once in two seconds, and that would miss the press.
        for question in ["if the button is pressed and the light is off turn it on", "turn on the light when it is dark and somebody moves and it is hot", "if the button is pressed and the temp is high turn on fan", "turn on the light when it is dark or"] {
            assert!(on(question).is_none(), "{question}: {}", on(question).unwrap().title);
        }
    }
}
