//! What a servo shall do, in detail: "sweep it three times", "slowly from 0 to 90", "10 degrees further at each press", "90 while
//! the button is held, and back when it is released", "two servos at once".
//!
//! Round 30, 1 January 2027. Of 31 such requests she had a fitting program for 14, and a note on sweeping for most of the others. As
//! everywhere in `wishes.rs` each word of the request has to be known, and what was understood stands in the title.

use super::*;

const SERVO: &str = "servo servos sg90 mg90s mg995 mg996r";
/// Words that move it, and those that stand between them.
const MOVES: &str = "move moves moving turn turns turning rotate rotates rotating go goes going set sets put run runs running drive drives swing swings point spin spins bring position positions \
    start starts motor motors arm angle angles degree degrees deg to from between and the of at by then it back up down on with control controls using sample full way right left \
    range direction directions two into";
const SLOWLY: &str = "slow slowly slower gentle gently smooth smoothly soft softly gradually steadily";
const SWEEPS: &str = "sweep sweeps sweeping back forth fro left right wave waves waving side sides";
const ENDLESSLY: &str = "repeat repeats repeating repeatedly again forever loop loops continuous continuously nonstop endless endlessly keep keeps over always";
const PRESSES: &str = "press presses pressed pressing push pushed click clicked button buttons pushbutton when i";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Turn {
    /// From one angle to another and back: how many milliseconds a degree takes, how often, and how long it rests behind each time.
    Sweep { from: u32, to: u32, pace: u32, many: Option<u32>, rest: u32 },
    /// From one angle to another, a degree at a time, and it stays there.
    Slowly { from: u32, to: u32 },
    Several { many: usize },
    /// "10 degrees further each time i press the button."
    AtEachPress { step: u32 },
    /// "90 when the button is pressed and back to 0 when it is released."
    WhileHeld { pressed: u32, released: u32 },
    /// "Press to open it, press again to close it."
    ByPresses { open: u32, shut: u32 },
    /// The same a degree at a time: "slowly to 90 degrees when I press the button".
    SlowlyByPresses { open: u32, shut: u32 },
    /// "Type the angle in the serial monitor."
    Typed,
    AtRandom { every: u32 },
}

impl Turn {
    /// "How do I sweep a servo": nothing is said of how, and the note on sweeping explains it as well.
    pub(super) fn is_plain(&self) -> bool {
        *self == Turn::Sweep { from: 0, to: 180, pace: 20, many: None, rest: 0 }
    }
}

fn angles_in(words: &[String]) -> Option<Vec<u32>> {
    let is_an_angle = |value: &f64| (0.0..=180.0).contains(value) && value.fract() == 0.0;
    words.iter().filter_map(|word| number(word)).map(|value| Some(value).filter(is_an_angle).map(|value| value as u32)).collect()
}

/// What the servo shall do, where every word of it is known, and the pin that is named for it.
pub(super) fn turn_in(question: &str) -> Option<(Turn, Option<u8>)> {
    if question.len() > 160 || question.contains(['`', '{', '=']) {
        return None;
    }
    let said = format!(" {} ", question.to_lowercase().replace([',', '.', ':', '!', '?'], " ").split_whitespace().collect::<Vec<_>>().join(" "));
    let says = |ways: &[&str]| ways.iter().any(|way| said.contains(way));
    let (mut words, pin) = pinned::apart(&words_in(question))?;
    // "Keep it at 90" is an order, and "it keeps turning" a complaint.
    let refuses = words.iter().any(|word| is_in(word, REFUSED) && word != "keep");
    let is_no_order = refuses || words.first().is_some_and(|first| is_in(first, "is are will was has does my"));
    if !has(SERVO, &words) || is_no_order || words.len() > 26 {
        return None;
    }
    let knows = |words: &[String], more: &[&str]| words.iter().all(|word| number(word).is_some() || [ASK, SERVO, MOVES].iter().chain(more).any(|list| is_in(word, list)));
    let found = |turn: Turn| Some((turn, pin));
    // A press, and what of it counts: each one, how long it lasts, or every second one.
    if has("press presses pressed pressing push pushed click clicked button hold holds held holding", &words) {
        let angles = angles_in(&words)?;
        let is_each = says(&[" every time ", " each time ", " each press ", " every press ", " each button press ", " every button press ", " each click ", " further ", " more each ", " per press "]);
        if let ([step @ 1..=90], true) = (angles.as_slice(), is_each) {
            return if knows(&words, &[PRESSES, "further more per step steps time each every"]) { found(Turn::AtEachPress { step: *step }) } else { None };
        }
        let is_held = says(&[" released ", " release ", " releases ", " let go ", " hold ", " holding ", " held ", " as long as ", " while "]);
        if is_held && angles.len() <= 2 {
            const LETS_GO: &str = "release released releases let go goes hold holds held holding while keep keeps long stay stays down";
            let (pressed, released) = (angles.first().copied().unwrap_or(90), angles.get(1).copied().unwrap_or(0));
            let is_one = pressed != released && knows(&words, &[PRESSES, LETS_GO, "open opens close closes"]);
            return if is_one { found(Turn::WhileHeld { pressed, released }) } else { None };
        }
        if has(SLOWLY, &words) && angles.len() <= 2 && !is_held {
            let (open, shut) = (angles.first().copied().unwrap_or(90), angles.get(1).copied().unwrap_or(0));
            let is_one = open != shut && knows(&words, &[PRESSES, SLOWLY, "again next second first back toggle toggles open opens close closes shut shuts between"]);
            return if is_one { found(Turn::SlowlyByPresses { open, shut }) } else { None };
        }
        let is_by_turns = says(&[" press again ", " pressed again ", " push again ", " pushed again ", " again to ", " next press ", " second press ", " press it again ", " toggle ", " toggles "]);
        if is_by_turns && angles.len() <= 2 {
            let (open, shut) = (angles.first().copied().unwrap_or(90), angles.get(1).copied().unwrap_or(0));
            let is_one = open != shut && knows(&words, &[PRESSES, "again next second first toggle toggles open opens close closes shut shuts"]);
            return if is_one { found(Turn::ByPresses { open, shut }) } else { None };
        }
        return None;
    }
    if has("when while until startup", &words) {
        return None;
    }
    // "Send the angle from the computer", "control the servo from the serial monitor".
    const TYPES: &str = "type types typed typing enter enters keyboard send sends input receive number value";
    const THERE: &str = "serial monitor computer console terminal pc laptop keyboard tab port";
    let comes_from_there = has(THERE, &words) && !has("print prints show shows display see log", &words) && angles_in(&words)?.is_empty();
    if comes_from_there && (has(TYPES, &words) || has("from with by using control", &words)) && knows(&words, &[TYPES, THERE, "in into"]) {
        return found(Turn::Typed);
    }
    let times = take_times(&mut words)?;
    if times.lasts.is_some() || times.after.is_some() {
        return None;
    }
    if has("random randomly", &words) {
        let is_known = times.count.is_none() && angles_in(&words)?.is_empty() && knows(&words, &["random randomly any other new different position"]);
        return is_known.then_some((Turn::AtRandom { every: times.every.unwrap_or(1000) }, pin));
    }
    // "Two servos", "both servos at the same time". An angle for each of them would be another wish.
    let counted = words.windows(2).position(|pair| number(&pair[0]).is_some_and(|many| (2.0..=4.0).contains(&many)) && is_in(&pair[1], SERVO));
    let many = counted.and_then(|at| number(&words[at])).or((has("both pair", &words) || words.iter().any(|word| word == "servos")).then_some(2.0));
    if let Some(many) = many {
        if let Some(at) = counted {
            words.remove(at);
        }
        const TOGETHER: &str = "both pair same time together simultaneously once each other independently separately several multiple more than one connect two";
        let is_known = pin.is_none() && times == Times::default() && angles_in(&words)?.is_empty() && knows(&words, &[TOGETHER, SWEEPS, SLOWLY]);
        return is_known.then_some((Turn::Several { many: many as usize }, None));
    }
    let angles = angles_in(&words)?;
    let sweeps = has("sweep sweeps sweeping wave waves waving", &words) || (has("back", &words) && has("forth fro", &words)) || (has("left", &words) && has("right", &words));
    let is_slow = has(SLOWLY, &words);
    let is_quick = has(QUICK, &words);
    let pace = if is_slow { 40 } else if is_quick { 4 } else { 20 };
    let has_an_end = has("stop stops end ends", &words);
    let is_known = knows(&words, &[SWEEPS, SLOWLY, QUICK, ENDLESSLY, "stop stops end ends then once time times around"]);
    if !is_known || (is_slow && is_quick) {
        return None;
    }
    let (low, high) = match angles.as_slice() {
        [] => (0, 180),
        [to] => (0, *to),
        [from, to] => (*from, *to),
        _ => return None,
    };
    let is_bare = angles.is_empty() && times == Times::default();
    // "Servo on pin 5" wants it tried there.
    let is_tried = is_bare && pin.is_some() && words.iter().all(|word| is_in(word, ASK) || is_in(word, SERVO) || is_in(word, "motor on at control connect connected"));
    if sweeps || is_tried || (is_bare && is_slow) || (is_quick && angles.len() == 2) {
        if low == high || (has_an_end && times.count.is_none()) {
            return None;
        }
        return found(Turn::Sweep { from: low.min(high), to: low.max(high), pace, many: times.count, rest: times.every.unwrap_or(0) });
    }
    let goes_slowly = (is_slow || angles.len() == 2 && has("from", &words)) && !angles.is_empty() && low != high && times == Times::default();
    goes_slowly.then_some((Turn::Slowly { from: low, to: high }, pin))
}

/// The lines that go from one angle to another and back again.
pub(super) fn sweep_of(from: u32, to: u32, pace: u32) -> String {
    let (steps, step, told) = match pace {
        ..=19 => (".step_by(5)", 20, "five degrees every 20 ms, about as fast as it can"),
        20 => ("", 20, "one degree every 20 ms: a larger number is slower"),
        _ => ("", pace, "one degree each time: a larger number is slower"),
    };
    format!("for angle in ({from}..={to}).chain(({from}..{to}).rev()){steps} {{\n    servo.turn_to(angle, {step});  // {told}\n}}")
}

pub(super) fn turn_made(turn: &Turn, pin: Option<u8>, draft: &mut Draft) -> Made {
    const SETUP: &str = "let mut servo = Servo::new({1});";
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    if !matches!(turn, Turn::Several { .. }) {
        draft.take_at(SETUP, "servo", "servo", false, &[], pin);
    }
    let (title, voice, code) = match *turn {
        Turn::Sweep { from, to, pace, many, rest } => {
            let sweep = joined(&[sweep_of(from, to, pace), wait(rest)]);
            let how = if pace > 20 { " slowly" } else if pace < 20 { " fast" } else { "" };
            let (code, often) = match many {
                Some(many) => (format!("for _ in 0..{many} {{\n{}}}", moved_in(&sweep, 1)), format!(", {many} times").replace(", 1 times", ", once")),
                None => (looped(&sweep), String::new()),
            };
            let every = if rest > 0 { format!(", and rests {} each time", as_said(rest)) } else { String::new() };
            (format!("The servo sweeps{how} from {from} to {to} degrees{often}{every}"), "wish-time", code)
        }
        Turn::Slowly { from, to } => {
            let steps = if from < to { format!("{from}..={to}") } else { format!("({to}..={from}).rev()") };
            (
                format!("The servo goes slowly from {from} to {to} degrees"),
                "wish-time",
                format!("for angle in {steps} {{\n    servo.turn_to(angle, 40);  // one degree each time: a larger number is slower\n}}"),
            )
        }
        Turn::Several { many } => {
            const NAMES: [&str; 4] = ["first", "second", "third", "fourth"];
            let names = &NAMES[..many.clamp(2, 4)];
            for name in names {
                draft.take(&format!("let mut {name} = Servo::new({{1}});"), "servo", &format!("{name} servo"), false);
            }
            draft.say("All of them go in the same rounds, so they move together. Each has its own pin for the signal, and a strong supply of 5 volts that they share, with its ground joined to the board.");
            // Every second one goes the other way, so that one sees that each has an angle of its own.
            let lines: Vec<String> = names.iter().enumerate().map(|(at, name)| format!("{name}.turn_to({}, 20);", if at % 2 == 0 { "angle" } else { "180 - angle" })).collect();
            let sweep = format!("for angle in (0..=180).chain((0..180).rev()) {{\n{}}}", moved_in(&lines.join("\n"), 1));
            let many = ["Two", "Three", "Four"][names.len() - 2];
            (format!("{many} servos at the same time"), "wish-time", looped(&sweep))
        }
        Turn::AtEachPress { step } => {
            let body = format!("if board.button.was_pressed() {{\n    angle = if angle >= 180 {{ 0 }} else {{ angle + {step} }};  // behind 180 it begins again\n    servo.turn_to(angle, 300);\n}}\nwait_ms(10);");
            (format!("Each press turns the servo {step} degrees further"), "wish-moment", format!("let mut angle = 0;\n{}", looped(&body)))
        }
        Turn::WhileHeld { pressed, released } => {
            let body = format!("let angle = if board.button.is_pressed() {{ {pressed} }} else {{ {released} }};\nservo.turn_to(angle, 20);");
            (format!("The servo is at {pressed} degrees while the button is held"), "wish-state", looped(&body))
        }
        Turn::ByPresses { open, shut } => {
            draft.say(&format!("{open} degrees is open here, and {shut} is shut: put in your own two angles."));
            let body = format!("if board.button.was_pressed() {{\n    is_open = !is_open;\n    servo.turn_to(if is_open {{ {open} }} else {{ {shut} }}, 500);\n}}\nwait_ms(10);");
            ("One press opens the servo, and the next one shuts it".to_string(), "wish-moment", format!("let mut is_open = false;\n{}", looped(&body)))
        }
        Turn::SlowlyByPresses { open, shut } => {
            draft.say(&format!("{open} degrees and {shut} are the two places here: put in your own."));
            let body = format!("if board.button.was_pressed() {{\n    wanted = if wanted == {shut} {{ {open} }} else {{ {shut} }};\n}}\nif angle < wanted {{\n    angle += 1;\n}} else if angle > wanted {{\n    angle -= 1;\n}}\nservo.turn_to(angle, 20);  // one degree every 20 ms, so it goes slowly");
            (format!("One press moves the servo slowly to {open} degrees, and the next one back"), "wish-moment", format!("let mut angle = {shut};\nlet mut wanted = {shut};\n{}", looped(&body)))
        }
        Turn::Typed => {
            draft.say("Type a number from 0 to 180 in the Serial tab and press Enter.");
            const BODY: &str = "if let Some(angle) = heard().and_then(|line| line.number()) {\n    let angle = angle.clamp(0, 180) as u32;\n    servo.turn_to(angle, 500);\n    println!(\"now at {} degrees\", angle);\n}\nwait_ms(10);";
            ("The servo goes to the angle you type".to_string(), "wish-moment", looped(BODY))
        }
        Turn::AtRandom { every } => {
            let body = joined(&["let angle = random(181);  // from 0 to 180".into(), "servo.turn_to(angle, 500);".into(), wait(every.saturating_sub(500))]);
            (format!("The servo goes to any angle, every {}", as_said(every)).replace("every 1 ", "every "), "wish-time", looped(&body))
        }
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Made { title, voice, code: lines.join("\n"), lesson: "a-servo" }
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    [
        ("a sweep that is counted", Turn::Sweep { from: 20, to: 160, pace: 20, many: Some(3), rest: 0 }),
        ("a slow sweep that rests", Turn::Sweep { from: 0, to: 180, pace: 40, many: None, rest: 5000 }),
        ("a fast sweep", Turn::Sweep { from: 0, to: 180, pace: 4, many: None, rest: 0 }),
        ("a slow turn", Turn::Slowly { from: 90, to: 0 }),
        ("three servos", Turn::Several { many: 3 }),
        ("a step at each press", Turn::AtEachPress { step: 10 }),
        ("a servo while the button is held", Turn::WhileHeld { pressed: 90, released: 0 }),
        ("a servo that opens and shuts", Turn::ByPresses { open: 90, shut: 0 }),
        ("a servo that goes slowly at a press", Turn::SlowlyByPresses { open: 90, shut: 0 }),
        ("an angle that is typed", Turn::Typed),
        ("any angle", Turn::AtRandom { every: 2000 }),
    ]
    .into_iter()
    .map(|(name, turn)| (format!("servo: {name}"), turn_made(&turn, None, &mut Draft::on(on)).code))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(question: &str) -> Option<String> {
        let (turn, pin) = turn_in(question)?;
        Some(format!("{turn:?}{}", pin.map(|pin| format!(" @{pin}")).unwrap_or_default()))
    }

    #[test]
    fn a_servo_does_it_as_it_was_said() {
        for (question, wanted) in [
            ("sweep servo 3 times then stop", "Sweep { from: 0, to: 180, pace: 20, many: Some(3), rest: 0 }"),
            ("sweep the servo from 20 to 160 degrees", "Sweep { from: 20, to: 160, pace: 20, many: None, rest: 0 }"),
            ("repeat the servo sweep 5 times", "Sweep { from: 0, to: 180, pace: 20, many: Some(5), rest: 0 }"),
            ("servo sweep fast", "Sweep { from: 0, to: 180, pace: 4, many: None, rest: 0 }"),
            ("make the servo move slowly", "Sweep { from: 0, to: 180, pace: 40, many: None, rest: 0 }"),
            ("move servo back and forth every 5 seconds", "Sweep { from: 0, to: 180, pace: 20, many: None, rest: 5000 }"),
            ("rotate servo left and right", "Sweep { from: 0, to: 180, pace: 20, many: None, rest: 0 }"),
            ("servo on pin 5", "Sweep { from: 0, to: 180, pace: 20, many: None, rest: 0 } @5"),
            ("control servo on pin 4 using liyab", "Sweep { from: 0, to: 180, pace: 20, many: None, rest: 0 } @4"),
            ("how can i make a servo sweep between 30 and 150 using liyab", "Sweep { from: 30, to: 150, pace: 20, many: None, rest: 0 }"),
            ("move servo slowly from 0 to 90", "Slowly { from: 0, to: 90 }"),
            ("gently move the servo to 180", "Slowly { from: 0, to: 180 }"),
            ("code for two servos", "Several { many: 2 }"),
            ("move two servos at the same time", "Several { many: 2 }"),
            ("how to control 3 servos", "Several { many: 3 }"),
            ("servo moves 10 degrees every time i press the button", "AtEachPress { step: 10 }"),
            ("each button press turns the servo 20 degrees further", "AtEachPress { step: 20 }"),
            ("servo to 90 when button pressed and back to 0 when released", "WhileHeld { pressed: 90, released: 0 }"),
            ("hold the button to keep the servo at 90, let go and it goes back", "WhileHeld { pressed: 90, released: 0 }"),
            ("press button to open servo, press again to close", "ByPresses { open: 90, shut: 0 }"),
            ("type the angle in the serial monitor to move the servo", "Typed"),
            ("send the servo angle from the computer", "Typed"),
            ("servo random angle every 2 seconds", "AtRandom { every: 2000 }"),
        ] {
            assert_eq!(told(question).as_deref(), Some(wanted), "{question}");
        }
        for question in [
            "why does my servo shake",
            "servo not moving",
            "how does a servo work",
            "what is a servo",
            "move the servo when the button is pressed",
            "turn the servo when it is dark",
            "control a servo with a potentiometer",
            "show the servo angle on the oled",
            "how much current does a servo draw",
            "servo on pin 5 when it is dark",
            "print the servo angle to the serial monitor",
            "stop the servo",
        ] {
            assert_eq!(told(question), None, "{question}");
        }
    }

    #[test]
    fn a_sweep_goes_as_fast_as_it_was_said() {
        assert!(sweep_of(0, 180, 20).contains("turn_to(angle, 20)") && !sweep_of(0, 180, 20).contains("step_by"));
        assert!(sweep_of(0, 180, 4).contains(".rev()).step_by(5) {"));
        assert!(sweep_of(0, 180, 40).contains("turn_to(angle, 40)"));
        // Five degrees at a time there and back: it meets 180, and ends where it began.
        let angles: Vec<u32> = (0..=180).chain((0..180).rev()).step_by(5).collect();
        assert!(angles.contains(&180) && angles.last() == Some(&0) && angles.windows(2).all(|pair| pair[0].abs_diff(pair[1]) == 5));
    }
}
