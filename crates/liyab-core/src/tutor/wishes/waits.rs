//! "Wait until the door is shut", "wait for a signal on pin 5, then beep": the program stands still until something is so, and
//! then goes on.
//!
//! Round 24, 27 December 2026. What sets it off is the same here as in `wishes.rs`. To wait for a press on the button of the
//! board has a note of its own.

use super::*;

pub(super) struct Awaited {
    caused: Caused,
    deeds: Vec<Deed>,
    times: Times,
    /// "Wait for three presses."
    presses: Option<u32>,
    /// "Wait for me to type start."
    typed: Option<String>,
}

pub(super) fn awaited_in(question: &str) -> Option<Awaited> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let words = words_in(question);
    let from = words.iter().take_while(|word| is_in(word, ASK)).count();
    let rest = words.get(from..)?;
    if rest.first()? != "wait" || rest.len() > 20 {
        return None;
    }
    let skipped = 1 + rest[1..].iter().take_while(|word| is_in(word, "until till for to when")).count();
    let rest = &rest[skipped..];
    let refused = |word: &String| is_in(word, REFUSED) && !is_in(word, "until till");
    if rest.is_empty() || rest.iter().any(refused) || has("every each while startup", rest) {
        return None;
    }
    // "Until the button is pressed, then turn on the light": where the second half begins, the words say.
    let cut = (1..rest.len()).find(|at| is_in(&rest[*at], "then and before") && !rest[at + 1..].is_empty());
    let (cause_words, deed_words) = cut.map_or((rest, &rest[rest.len()..]), |at| (&rest[..at], &rest[at + 1..]));
    // "Then start" and "to begin" name nothing that is done.
    let deed_words: Vec<String> = deed_words.iter().filter(|word| !is_in(word, "then go continue begin starting start")).cloned().collect();
    let mut times = Times::default();
    let deeds = if deed_words.is_empty() {
        Vec::new()
    } else {
        let mut deed_words = deed_words;
        times = take_times(&mut deed_words)?;
        deeds_in(&deed_words, false)?
    };
    // A signal is a pin that goes high, also where nobody says which pin that is. And so is an input.
    let is_a_signal = has("signal input", cause_words) && (!pinned::all_in(cause_words).is_empty() || cause_words.iter().all(|word| is_in(word, SMALL) || word == "input"));
    let mut cause_words = cause_words.to_vec();
    if is_a_signal && !has("high low", &cause_words) {
        cause_words.extend(["pin".to_string(), "high".to_string()]);
    }
    let presses = presses_in(&mut cause_words);
    let typed = commands::word_awaited(&cause_words);
    if typed.is_some() {
        cause_words = vec!["typed".to_string()];
    }
    let caused = cause_in(&cause_words).filter(|caused| presses.is_none() || caused.cause.name == "press")?;
    let has_other_times = times.every.is_some() || times.after.is_some();
    let is_too_much = deeds.iter().any(|deed| matches!(deed.act, Act::Off | Act::Both | Act::Toggle));
    (!has_other_times && !is_too_much && caused.upper.is_none()).then_some(Awaited { caused, deeds, times, presses, typed })
}

/// "Three presses of the button": how many, and the words without that number.
fn presses_in(words: &mut Vec<String>) -> Option<u32> {
    if !has("press presses pressed click clicks clicked tap taps push pushes", words) {
        return None;
    }
    let at = words.iter().position(|word| number(word).is_some_and(|many| (2.0..=50.0).contains(&many) && many.fract() == 0.0))?;
    let many = number(&words[at])? as u32;
    words.remove(at);
    words.retain(|word| word != "times");
    Some(many)
}

/// "Run the pump until the tank is full", "beep until i press the button": it goes on, and ends when something is so.
pub(super) struct Lasting {
    deeds: Vec<Deed>,
    /// "Turn the stepper slowly until": whether it goes slowly, and whether backward.
    stepper: Option<(bool, bool)>,
    caused: Caused,
}

pub(super) fn lasting_in(question: &str) -> Option<Lasting> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let words = words_in(question);
    let at = words.iter().position(|word| is_in(word, "until till"))?;
    let (deed_words, cause_words) = (&words[..at], &words[at + 1..]);
    let refused = |word: &String| is_in(word, REFUSED) && !is_in(word, "keep keeps");
    let is_no_order = words.first().is_some_and(|first| is_in(first, "is are will was has my what how why the it wait"));
    if words.len() > 24 || is_no_order || deed_words.iter().chain(cause_words).any(refused) || has("when while every each startup until till", cause_words) {
        return None;
    }
    let mut deed_words: Vec<String> = deed_words.iter().filter(|word| !is_in(word, "keep keeps")).cloned().collect();
    if take_times(&mut deed_words)? != Times::default() {
        return None;
    }
    let caused = cause_in(cause_words)?;
    // Its coils take the four spare pins, so what ends it is the button of the board, or stands at a pin that the wish names. And
    // between two steps there is no time for a sensor that takes its own.
    if let Some(stepper) = follows::stepper_that_goes_on(&deed_words) {
        let has_a_pin = caused.pin.is_some() || !caused.seen().setup.contains("{1}");
        let is_quick = caused.cause.read.is_empty() && caused.cause.look <= 20 && !caused.cause.bus && caused.upper.is_none();
        return (has_a_pin && is_quick).then_some(Lasting { deeds: Vec::new(), stepper: Some(stepper), caused });
    }
    // "Keep the pump until": what is kept is on.
    let deeds = deeds_in(&deed_words, true)?;
    let goes_on = |deed: &Deed| match deed.thing {
        Thing::Buzzer | Thing::Blink { .. } => deed.act != Act::Off,
        Thing::Light { .. } | Thing::Switched(_) | Thing::Pin { is_output: true } => deed.act == Act::On,
        _ => false,
    };
    (deeds.len() == 1 && deeds.iter().all(goes_on) && caused.upper.is_none()).then_some(Lasting { deeds, stepper: None, caused })
}

pub(super) fn lasting_made(lasting: &Lasting, draft: &mut Draft) -> Made {
    let Lasting { deeds, stepper, caused } = lasting;
    let cause = caused.cause;
    let filled = |piece: &str| {
        let limit = caused.limit.unwrap_or(cause.limit);
        piece.replace("{limit}", &limit.to_string()).replace("{back}", &back_of(limit, cause.gap).to_string()).replace("{thing}", &caused.thing)
    };
    let lines: Vec<Lines> = deeds.iter().map(|deed| lines_of(deed, &Times::default(), "", draft)).collect();
    if stepper.is_some() {
        draft.take("let mut stepper = Stepper::new([PIN_A, PIN_B, PIN_C, PIN_D]);", "stepper motor", "", false);
        draft.pins = 4;
    }
    let seen = caused.seen();
    draft.take_at(&as_it_stood(&seen.setup), &seen.part, &seen.short, cause.bus, &[], caused.pin);
    if seen.test == cause.test {
        draft.say(&filled(&cause.told));
    }
    let (on, off) = (joined(&lines.iter().map(|line| line.on.clone()).collect::<Vec<_>>()), joined(&lines.iter().map(|line| line.off.clone()).collect::<Vec<_>>()));
    let does = lines.iter().map(|line| line.said.as_str()).collect::<Vec<_>>().join(", and ");
    if let Some((is_slow, is_back)) = stepper {
        let (way, step) = (if *is_back { "-" } else { "" }, if *is_slow { 5000 } else { 1200 });
        let round = format!("if {} {{\n    break;  // it is so: out of the loop\n}}\nstepper.step({way}8, {step});", without_the_line(&filled(&seen.test)));
        draft.say("After every eight steps it looks. With a minus sign it turns the other way.");
        let mut code = draft.setup.clone();
        code.push(format!("loop {{\n{}}}\nstepper.release();  // off, so that it stays cool", moved_in(&round, 1)));
        return Made { title: format!("The stepper turns until {}", filled(&cause.said)), voice: "wish-until", code: code.join("\n"), lesson: "a-stepper-motor" };
    }
    // A beep is over by itself and comes again. A pump goes on until it is told to stop.
    let comes_again = off.is_empty();
    let leaves = format!("if {} {{\n    break;  // it is so: out of the loop\n}}", without_the_line(&filled(&seen.test)));
    let pause = wait(cause.look.max(if comes_again { 100 } else { 10 }));
    let again = if comes_again { on.clone() } else { String::new() };
    let round = if cause.read.contains("continue") { [pause, cause.read.clone(), leaves, again] } else { [cause.read.clone(), leaves, again, pause] };
    let mut code = draft.setup.clone();
    if !comes_again {
        code.push(on);
    }
    code.push(format!("loop {{\n{}}}", moved_in(&joined(&round), 1)));
    if !comes_again {
        code.push(off);
    } else {
        code.push("println!(\"done\");".into());
    }
    Made { title: format!("{} until {}", capital(&does), filled(&cause.said)), voice: "wish-until", code: code.join("\n"), lesson: &cause.lesson }
}

pub(super) fn wait_made(awaited: &Awaited, draft: &mut Draft) -> Made {
    let Awaited { caused, deeds, times, presses, typed } = awaited;
    let cause = caused.cause;
    let filled = |piece: &str| {
        let limit = caused.limit.unwrap_or(cause.limit);
        piece.replace("{limit}", &limit.to_string()).replace("{back}", &back_of(limit, cause.gap).to_string()).replace("{thing}", &caused.thing)
    };
    let mut seen = caused.seen();
    draft.take_at(&as_it_stood(&seen.setup), &seen.part, &seen.short, cause.bus, &[], caused.pin);
    if let Some(word) = typed {
        seen.test = format!("heard().is_some_and(|line| line.is(\"{word}\"))");
        draft.say(&format!("Type {word} in the Serial tab and press Enter. Large and small letters are the same to it."));
    } else if seen.test == cause.test {
        draft.say(&filled(&cause.told));
    }
    let said = match (typed, presses) {
        (Some(word), _) => format!("you type {word}"),
        (None, Some(many)) => format!("the button is pressed {many} times"),
        _ => filled(&cause.said),
    };
    let lines: Vec<Lines> = deeds.iter().map(|deed| lines_of(deed, times, &said, draft)).collect();
    let acts_only = deeds.iter().all(|deed| deed.act == Act::Once);
    let on = joined(&lines.iter().map(|line| line.on.clone()).collect::<Vec<_>>());
    let off = joined(&lines.iter().map(|line| line.off.clone()).collect::<Vec<_>>());
    let after = match times.lasts {
        _ if lines.is_empty() => format!("println!(\"{said}\");"),
        Some(lasts) if !acts_only => joined(&[on, wait(lasts), off]),
        _ => on,
    };
    // A sensor that did not answer is asked again behind the wait, so the wait comes first.
    let (pause, leaves) = (wait(cause.look.max(10)), format!("if {} {{\n    break;  // it is so: out of the loop\n}}", without_the_line(&filled(&seen.test))));
    let round = if cause.read.contains("continue") { [pause, cause.read.clone(), leaves] } else { [cause.read.clone(), leaves, pause] };
    let button = if caused.pin.is_some() { "button" } else { "board.button" };
    let waits = match presses {
        Some(many) => format!("for _ in 0..{many} {{\n    {button}.wait_for_press();\n}}"),
        None => format!("loop {{\n{}}}", moved_in(&joined(&round), 1)),
    };
    let does = lines.iter().map(|line| line.said.as_str()).collect::<Vec<_>>().join(", and ");
    let title = if does.is_empty() { format!("It waits until {said}") } else { format!("It waits until {said}, then {does}") };
    let mut code = draft.setup.clone();
    code.push(waits);
    code.push(after);
    Made { title, voice: "wish-until", code: code.join("\n"), lesson: &cause.lesson }
}

/// One program for every cause, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let made = |cause: &'static Cause| {
        let caused = Caused { cause, limit: None, back: None, upper: None, thing: "door".into(), held_for: None, pin: None, is_a_moment: false };
        let awaited = Awaited { caused, deeds: vec![Deed::of(Thing::Light { is_own: true }, Act::On)], times: Times::default(), presses: None, typed: None };
        (format!("wait until {}", cause.name), wait_made(&awaited, &mut Draft::on(on)).code)
    };
    let lasting = |cause: &'static Cause, thing: Thing, act: Act| {
        let caused = Caused { cause, limit: None, back: None, upper: None, thing: "door".into(), held_for: None, pin: None, is_a_moment: false };
        let name = format!("until {}: {act:?}", cause.name);
        (name, lasting_made(&Lasting { deeds: vec![Deed::of(thing, act)], stepper: None, caused }, &mut Draft::on(on)).code)
    };
    let causes = || pieces().cause.iter();
    let runs = causes().map(|cause| lasting(cause, Thing::Switched("pump".into()), Act::On));
    let beeps = causes().map(|cause| lasting(cause, Thing::Buzzer, Act::Once));
    let said = ["wait for three presses then beep", "wait for me to type start"];
    let said = said.into_iter().filter_map(|wish| Some((wish.to_string(), wait_made(&awaited_in(wish)?, &mut Draft::on(on)).code)));
    let steps = ["turn the stepper until the button is pressed", "run the stepper slowly to the left until the button is pressed"];
    let steps = steps.into_iter().filter_map(|wish| Some((wish.to_string(), lasting_made(&lasting_in(wish)?, &mut Draft::on(on)).code)));
    causes().map(made).chain(runs).chain(beeps).chain(said).chain(steps).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_waits_until_it_is_so() {
        let on = |question: &str| answer(question, boards::find("esp32-c3-supermini").unwrap());
        for (question, title, pieces) in [
            ("wait until the door is closed", "It waits until the door is shut", &["loop {\n    if door.is_low() {\n        break;", "}\nprintln!(\"the door is shut\");"][..]),
            ("wait until the sensor goes low", "It waits until the reading is below 300", &["if reading < 300 {\n        break;"][..]),
            ("wait for a signal on pin five", "It waits until the pin is high", &["board.input(5)", "if input.is_high() {"][..]),
            ("wait for a button press then turn on the light", "It waits until the button is pressed, then the light goes on", &["if board.button.was_pressed() {\n        break;", "}\nboard.led.on();"][..]),
            ("wait for a signal then blink the red led three times", "It waits until the pin is high, then the LED blinks", &["board.input(PIN_A)", "Light::at(PIN_B)", "for _ in 0..3 {"][..]),
            ("wait until it is dark and then beep 3 times", "It waits until it is dark, then it beeps", &["for _ in 0..3 {"][..]),
            ("make it wait for three presses then blink the led", "It waits until the button is pressed 3 times, then the light blinks", &["for _ in 0..3 {\n    board.button.wait_for_press();\n}"][..]),
            ("wait for me to type start now", "It waits until you type start", &["if heard().is_some_and(|line| line.is(\"start\")) {", "println!(\"you type start\");"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
        }
        for (question, title, pieces) in [
            ("run the pump until the tank is full", "The pump runs until the water is high", &["pump.high();\nloop {", "break;", "}\npump.low();"][..]),
            ("keep the fan on until the button is pressed", "The fan runs until the button is pressed", &["fan.high();", "if board.button.was_pressed() {", "fan.low();"][..]),
            ("pump water until the soil is wet", "The pump runs until the soil is wet", &["percent > 60"][..]),
            ("beep until i press the button", "It beeps until the button is pressed", &["    buzzer.beep();\n    wait_ms(100);"][..]),
            ("turn the stepper until the button is pressed", "The stepper turns until the button is pressed", &["if board.button.was_pressed() {", "stepper.step(8, 1200);", "}\nstepper.release();"][..]),
            ("run the motor until the limit switch is hit", "The motor runs until the switch is on", &["if switch.is_low() {", "motor.low();"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
        }
        for question in ["wait for the motor to reach end", "wait for wifi", "wait 5 seconds", "how do i wait until something happens"] {
            assert!(on(question).is_none(), "{question}: {}", on(question).unwrap().title);
        }
    }
}
