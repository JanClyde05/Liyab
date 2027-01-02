//! What a stepper shall do, in detail: "back and forth", "with two buttons, one for each way", "between two limit switches", "for one
//! hour", "faster with a knob", "from the serial monitor". It is the small 28BYJ-48 on four pins, or a NEMA behind a driver that takes a
//! pulse for each step, where one of those is named.
//!
//! Round 30, 1 January 2027. Of 240 titles out of forums that want a program 28 are about a stepper, and she had four programs for them.
//! People tell a story around it ("to move the sun shade on my porch"), so a few words may be strange to her here. What she understood
//! stands in the title.

use super::*;

const STEPPER: &str = "stepper steppers 28byj uln2003 nema nema17 nema23 nema14 nema11 a4988 drv8825 tmc2208 tmc2209 tb6560 tb6600";
/// A driver that takes a pulse for each step, or a motor that wants such a driver.
const BY_PULSES: &str = "nema nema17 nema23 nema14 nema11 a4988 drv8825 tmc2208 tmc2209 tb6560 tb6600 microstep microstepping";
/// What may stand around it and changes nothing.
const AROUND: &str = "motor motors move moves moving movement turn turns turning rotate rotates rotating rotation rotations revolution revolutions spin spins spinning run runs running drive drives \
    driving driver work works working go goes going control controls controlling using use with and then the a an to of in by at on for position arm shaft degrees degree deg step steps direction \
    directions way ways each time code write program my it its is when from into same again one two three four full half quarter small 48 angle round rounds";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Goal {
    /// There and back again, with a rest at both ends. An "emergency stop" is a button that holds it and lets it go on.
    BackAndForth { degrees: i32, rest: u32, has_a_stop: bool },
    /// So far, and no farther.
    Once { degrees: i32 },
    AtEachPress { degrees: i32 },
    WhileHeld,
    TwoButtons,
    /// A press starts it, and the next one stops it.
    StartAndStop,
    /// It goes on, and each press turns it round.
    RoundAtAPress,
    BetweenSwitches,
    /// Towards one switch, and there it stands still.
    UntilTheSwitch,
    /// One press turns it so far, and the next one back again.
    ThereAndBack { degrees: i32 },
    /// On and on, or as long as a time lasts.
    OnAndOn { lasts: Option<u32> },
    SpeedByKnob,
    /// A joystick, or a knob that rests in the middle: the farther from it, the faster, and the other way on the other side.
    BothWaysByHand { is_a_stick: bool },
    /// So many degrees as are typed.
    Typed,
    /// "start", "back" and "stop" are typed.
    TypedWords,
    WhileNothingIsNear { cm: u32 },
    FasterAndSlower,
    /// One place after another, as angles from where it began.
    Places(Vec<i32>),
    Several { many: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Plan {
    goal: Goal,
    by_pulses: bool,
    /// How long a step takes, in microseconds.
    pace: u32,
    /// "One turn in 60 seconds".
    within: Option<u32>,
}

/// How many steps are one turn: whole ones of a motor behind a driver, and half steps of the small one, as its library counts them.
const fn steps_of_a_turn(by_pulses: bool) -> i32 {
    if by_pulses { 200 } else { 4096 }
}

/// How far it shall turn, where the words say it: "90 degrees", "two turns", "half a turn", "200 steps".
fn far_in(words: &[String], by_pulses: bool) -> Option<i32> {
    const TURNS: &str = "turn turns revolution revolutions rotation rotations round rounds";
    let steps = f64::from(steps_of_a_turn(by_pulses));
    let counted = words.windows(2).find_map(|pair| {
        let many = number(&pair[0])?;
        let degrees = if is_in(&pair[1], "degrees degree deg") {
            many
        } else if is_in(&pair[1], TURNS) {
            many * 360.0
        } else if is_in(&pair[1], "step steps") {
            many * 360.0 / steps
        } else {
            return None;
        };
        Some(degrees.round() as i32)
    });
    let by_a_word = || {
        // The first "turn" may be the verb: "turn the stepper half a turn" had turned it all the way round.
        words.iter().enumerate().filter(|(_, word)| is_in(word, TURNS)).find_map(|(at, _)| {
            let before = &words[at.saturating_sub(3)..at];
            if has("half", before) {
                Some(180)
            } else if has("quarter", before) {
                Some(90)
            } else if has("full complete whole", before) {
                Some(360)
            } else {
                None
            }
        })
    };
    counted.or_else(by_a_word).filter(|degrees| (1..=36_000).contains(degrees))
}

pub(super) fn plan_in(question: &str) -> Option<Plan> {
    if question.len() > 170 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut words = words_in(question);
    if !has(STEPPER, &words) || words.len() > 30 || heard::is_no_order(&words) {
        return None;
    }
    let said = format!(" {} ", words.join(" "));
    let says = |ways: &[&str]| ways.iter().any(|way| said.contains(way));
    let by_pulses = has(BY_PULSES, &words);
    words.retain(|word| !is_in(word, STEPPER) && word != "48" && word != "17" && word != "23");
    // "One turn in 60 seconds" says how fast, and "after 60 seconds" when.
    let is_within = words.windows(3).any(|three| is_in(&three[0], "in within over") && number(&three[1]).is_some() && unit_of_time(&three[2], true).is_some());
    let mut times = take_times(&mut words)?;
    let degrees = far_in(&words, by_pulses);
    let within = times.after.or(times.lasts).filter(|_| is_within && degrees.is_some());
    if within.is_some() {
        times = Times::default();
    }
    let pace = match (has(SLOW, &words) || has("slower gently", &words) || said.contains(" over time "), has(QUICK, &words) || has("faster", &words)) {
        (true, false) => 5000,
        (false, true) => 1000,
        _ => USUAL_PACE,
    };
    // So many microseconds for a step, that the whole way takes that long.
    let pace = match within {
        Some(within) => (u64::from(within) * 1000 * 360 / (u64::from(degrees.unwrap_or(360).unsigned_abs().max(1)) * steps_of_a_turn(by_pulses) as u64)).clamp(1000, 60_000) as u32,
        None => pace,
    };
    let found = |goal: Goal, more: &[&str]| {
        let is_known = |word: &String| number(word).is_some() || [ASK, AROUND, SLOW, QUICK].iter().chain(more).any(|list| is_in(word, list));
        let strange: Vec<&String> = words.iter().filter(|word| !is_known(word)).collect();
        // A part that is named and is not in the program would be half of the wish.
        (strange.len() <= 3 && !strange.iter().any(|word| heard::is_a_part(word))).then_some(Plan { goal, by_pulses, pace, within })
    };
    const TO_AND_FRO: [&str; 19] = [
        " back and forth ", " back and fourth ", " forth and back ", " to and fro ", " forward and back ", " forward and backward ", " forward and backwards ", " forwards and backwards ", " backward and forward ",
        " backwards and forwards ", " clockwise and counterclockwise ", " clockwise and counter clockwise ", " clockwise and anticlockwise ", " clockwise and anti clockwise ", " cw and ccw ", " both directions ",
        " both ways ", " left and right ", " right and left ",
    ];
    const WAYS: &str = "back forth fourth fro forward forwards backward backwards clockwise counterclockwise anticlockwise counter anti cw ccw left right other reverse reverses reversing";
    const BUTTONS: &str = "button buttons press presses pressed pressing push pushes pushed pushbutton pushbuttons click momentary hold holds held holding while long released release stop stops start starts \
        emergency again next another other first second either it goes";
    const SWITCHES: &str = "limit switch switches endstop endstops end stop stops ends between until reaches reached hits hit home homing min max";
    let goes_to_and_fro = says(&TO_AND_FRO);
    let has_a_button = has("button buttons pushbutton pushbuttons", &words);
    let has_two = has("buttons pushbuttons", &words) || says(&[" 2 button ", " one button ", " another button ", " other button "]);
    let names_a_switch = has("endstop endstops", &words) || says(&[" limit switch ", " limit switches ", " end stop ", " end stops ", " 2 switches "]);

    // "Two steppers at the same time." With a button or a knob beside them it is more than one program can say.
    let all = words_in(question);
    let counted = all.windows(2).find(|pair| is_in(&pair[1], STEPPER)).and_then(|pair| number(&pair[0])).filter(|many| (2.0..=4.0).contains(many)).map(|many| many as usize);
    let at_once = says(&[" same time ", " simultaneously ", " simultaneous ", " together ", " at once ", " in parallel "]);
    let many = counted.or_else(|| ((has("steppers", &all) || said.contains(" stepper motors ")) && (at_once || has("multiple both several", &all))).then_some(2));
    if let Some(many) = many {
        let is_plain = !has_a_button && !names_a_switch && !has("knob potentiometer pot joystick serial sensor", &words);
        const TOGETHER: &str = "same time once together simultaneously simultaneous both several multiple independently separately least sync parallel";
        // Three with four wires each want twelve pins. Behind a driver each of them takes two.
        let plan = is_plain.then(|| found(Goal::Several { many }, &[TOGETHER, WAYS, "x y z xyz axis axes"])).flatten();
        return plan.map(|plan| Plan { by_pulses: by_pulses || many > 2, ..plan });
    }
    if has("joystick", &words) {
        return found(Goal::BothWaysByHand { is_a_stick: true }, &["joystick axis x y", WAYS, "speed"]);
    }
    let has_a_knob = has("knob potentiometer pot dial slider", &words) || says(&[" analog input ", " analog value "]);
    // "Stepper motor speed control": with what, nobody has said, and a knob is the usual way.
    let is_its_speed = has("speed", &words) && has("control controlling controls regulate adjust vary", &words) && !has_a_button && !has("serial sensor ldr remote encoder bluetooth position", &words);
    if has_a_knob || is_its_speed {
        const KNOBS: &str = "knob potentiometer pot dial slider analog input value speed speeds fast vary varies adjust adjusts change changing";
        if is_its_speed || has("speed fast faster rpm", &words) {
            return found(Goal::SpeedByKnob, &[KNOBS, WAYS]);
        }
        // Where the knob says where it stands, `follows.rs` has it.
        return goes_to_and_fro.then(|| found(Goal::BothWaysByHand { is_a_stick: false }, &[KNOBS, WAYS])).flatten();
    }
    if has("ultrasonic sonar sr04 hcsr04 distance near object obstacle", &words) && has("stop stops pause pauses halt halts until", &words) {
        let cm = words.windows(2).find(|pair| is_in(&pair[1], "cm centimeter centimeters")).and_then(|pair| number(&pair[0])).unwrap_or(20.0);
        const SEES: &str = "ultrasonic sonar sr04 hcsr04 hc distance near object obstacle sensor something anything comes close closer cm centimeter centimeters than within stop stops pause pauses halt halts until";
        return found(Goal::WhileNothingIsNear { cm: cm as u32 }, &[SEES]);
    }
    // "From the serial monitor": a number of degrees, or the words that start and stop it.
    let comes_from_there = has("serial", &words) && !has("print prints show shows display displays log software hardware", &words);
    if comes_from_there && !has_a_button && !names_a_switch {
        const TYPES: &str = "serial monitor interface communication communications command commands input via through type typed typing send sent enter computer pc port received start starts stop stops started stopped";
        let goal = if has("start starts stop stops started stopped", &words) { Goal::TypedWords } else { Goal::Typed };
        return found(goal, &[TYPES, WAYS]);
    }
    // One switch is where it begins to count, and that has a note of its own.
    if names_a_switch {
        let has_both = has("switches endstops both between", &words) || goes_to_and_fro;
        if !has_both && !has_a_button && has("stop stops stopping until home homing position zero reach reaches hit hits find", &words) {
            return found(Goal::UntilTheSwitch, &[SWITCHES, WAYS, "stopping position zero find its"]);
        }
        return (has_both && !has_a_button).then(|| found(Goal::BetweenSwitches, &[SWITCHES, WAYS])).flatten();
    }
    if has_a_button {
        let goal = if has("emergency", &words) || (goes_to_and_fro && has("stop stops", &words)) {
            Goal::BackAndForth { degrees: degrees.unwrap_or(360), rest: 0, has_a_stop: true }
        } else if has_two {
            Goal::TwoButtons
        } else if has("hold holds held holding while long released release", &words) {
            Goal::WhileHeld
        } else if says(&[" and back ", " back again ", " the other way ", " other direction "]) && says(&[" press again ", " push again ", " pressed again ", " next press "]) {
            Goal::ThereAndBack { degrees: degrees.unwrap_or(360) }
        } else if (has("start starts", &words) && has("stop stops", &words)) || says(&[" press again ", " push again ", " pressed again "]) {
            Goal::StartAndStop
        } else if has("direction reverse reverses change", &words) || goes_to_and_fro {
            Goal::RoundAtAPress
        } else {
            Goal::AtEachPress { degrees: degrees.unwrap_or(360) }
        };
        return found(goal, &[BUTTONS, WAYS, "change changes direction"]);
    }
    // A sensor that nobody has spoken of above sets it off as in `wishes.rs`.
    if has("when while sensor pir ldr motion dark light temperature remote touch", &words) {
        return None;
    }
    // "The stepper oscillates" tells of a fault, and "make it oscillate" is a wish.
    if goes_to_and_fro || has("oscillate oscillating", &words) {
        let has_a_stop = has("emergency", &words);
        let rest = times.every.or(times.after).unwrap_or(if has_a_stop { 0 } else { 500 });
        return found(Goal::BackAndForth { degrees: degrees.unwrap_or(360), rest, has_a_stop }, &[WAYS, "oscillate oscillates oscillating stop emergency repeat repeatedly loop forever continuously"]);
    }
    if let Some(lasts) = times.lasts {
        return found(Goal::OnAndOn { lasts: Some(lasts) }, &["long only stop stops"]);
    }
    if has("accelerate accelerates acceleration accelerating decelerate deceleration ramp ramping gradually sine wave", &words) || says(&[" speed up ", " slowly change direction ", " faster and slower "]) {
        return found(Goal::FasterAndSlower, &["accelerate accelerates acceleration accelerating decelerate deceleration ramp ramping gradually sine wave up down speed speeds follow change slower", WAYS]);
    }
    let angles: Vec<i32> = words.iter().filter_map(|word| number(word)).map(|value| value as i32).collect();
    if has("positions sequential sequence places", &words) || (angles.len() >= 2 && angles.iter().all(|angle| (0..=3600).contains(angle)) && has("degrees degree deg", &words)) {
        let places = if angles.len() >= 2 { angles } else { vec![90, 180, 270, 0] };
        return found(Goal::Places(places), &["positions sequential sequence places different follow several set certain"]);
    }
    let keeps_on = has("keep keeps", &words) && has("turning running spinning rotating moving", &words);
    if keeps_on || has("continuously continuous forever endless endlessly nonstop constantly", &words) {
        return found(Goal::OnAndOn { lasts: None }, &["continuously continuous forever endless endlessly nonstop constantly keep keeps speed constant"]);
    }
    // "Turn the stepper 90 degrees": the number is the wish. So many steps of the small one are in `follows.rs`.
    // "One turn clockwise, then one turn back" is a row of steps, and `in_order.rs` has those.
    // "Make a stepper motor move": one turn shows that it does.
    let only_moves = degrees.is_none() && has("move moves turn turns rotate rotates spin spins moving rotating turning spinning", &words) && words.iter().all(|word| is_in(word, ASK) || is_in(word, AROUND));
    if only_moves && times == Times::default() && !has("when while if speed fast", &words) {
        return found(Goal::Once { degrees: 360 }, &[]);
    }
    let is_one_move = times == Times::default() && !has("then back return", &words);
    (is_one_move && (by_pulses || !has("step steps", &words))).then_some(())?;
    found(Goal::Once { degrees: degrees? }, &["exact exactly only clockwise precise precisely"])
}

/// How long a step takes where nobody has said how fast.
const USUAL_PACE: u32 = 1500;

/// The one motor or the other, in the lines of a sketch.
struct Driven {
    by_pulses: bool,
    pace: u32,
}

impl Driven {
    fn take(&self, draft: &mut Draft) {
        if self.by_pulses {
            const PULSES: &str = "let mut step = board.output({1});\nlet mut direction = board.output({2});\n// So many steps, and below nothing the other way. 200 steps are one turn of a NEMA 17.\n\
                let mut steps = |many: i32, pause: u32| {\n    direction.set(many > 0);\n    for _ in 0..many.unsigned_abs() {\n        step.high();\n        wait_us(5);\n        step.low();\n        \
                wait_us(pause);  // less is faster, until it only hums\n    }\n};";
            draft.take(PULSES, "A4988", "", false);
            draft.say("The driver takes a pulse for each step. With its jumpers for small steps a turn has 16 times as many.");
        } else {
            draft.take("let mut stepper = Stepper::new([{1}, {2}, {3}, {4}]);", "stepper motor", "stepper", false);
        }
    }

    /// Some steps, and then the loop goes on and looks again: `way` is nothing, a minus sign, or a name and a star.
    fn some(&self, way: &str) -> String {
        if self.by_pulses { format!("steps({way}4, {});", self.pace) } else { format!("stepper.step({way}8, {});", self.pace) }
    }

    /// By an angle that is known.
    fn by(&self, degrees: i32) -> String {
        // `turn` of the library has a pace of its own, and "slowly" wants another.
        if !self.by_pulses && self.pace == USUAL_PACE {
            return format!("stepper.turn({degrees});");
        }
        let told = match degrees.abs() {
            360 => "  // one turn".to_string(),
            turns if turns % 360 == 0 => format!("  // {} turns", turns / 360),
            degrees => format!("  // {degrees} degrees"),
        };
        let steps = degrees * steps_of_a_turn(self.by_pulses) / 360;
        if self.by_pulses { format!("steps({steps}, {});{told}", self.pace) } else { format!("stepper.step({steps}, {});{told}, and {} microseconds for each step", self.pace, self.pace) }
    }

    /// By an angle that a name holds.
    fn by_name(&self, name: &str) -> String {
        let whole = if name.contains(' ') { format!("({name})") } else { name.to_string() };
        if self.by_pulses {
            format!("steps({whole} * 200 / 360, {});", self.pace)
        } else if self.pace == USUAL_PACE {
            format!("stepper.turn({name});")
        } else {
            format!("stepper.step({whole} * 4096 / 360, {});  // 4096 half steps are one turn", self.pace)
        }
    }

    /// Its coils off. What a driver does with them is its own business.
    fn rest(&self) -> &'static str {
        if self.by_pulses { "" } else { "stepper.release();  // off, so that it stays cool" }
    }
}

/// How far that is, as she says it.
fn as_a_way(degrees: i32) -> String {
    match degrees {
        180 => "half a turn".into(),
        360 => "one turn".into(),
        _ if degrees % 360 == 0 => format!("{} turns", degrees / 360),
        _ => format!("{degrees} degrees"),
    }
}

pub(super) fn plan_made(plan: &Plan, draft: &mut Draft) -> Made {
    let Plan { goal, by_pulses, pace, within } = plan;
    let it = Driven { by_pulses: *by_pulses, pace: *pace };
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    let still = joined(&[it.rest().into(), "wait_ms(10);".into()]);
    let how = if *pace > 4000 { " slowly" } else if *pace < 1200 { " fast" } else { "" };
    // Put into a loop that runs already, what takes a pin goes above the loop, down to the first line that takes none. The steps of a driver are
    // such a line, so the switch stands before them. Behind them its pin was taken again in every round.
    let take_the_switch = |draft: &mut Draft| {
        draft.take("let end = board.input_pullup({1});  // the switch joins the pin to ground when it is reached", "limit switch", "switch", false);
    };
    let switch_goes_first = matches!(goal, Goal::UntilTheSwitch) && *by_pulses;
    if switch_goes_first {
        take_the_switch(draft);
    }
    if !matches!(goal, Goal::Several { .. }) {
        it.take(draft);
    }
    let (title, voice, code) = match goal {
        Goal::BackAndForth { degrees, rest, has_a_stop: false } => {
            let body = joined(&[it.by(*degrees), wait(*rest), it.by(-degrees), wait(*rest)]);
            (format!("The stepper turns{how} back and forth, {} each way", as_a_way(*degrees)), "wish-time", looped(&body))
        }
        Goal::BackAndForth { degrees, .. } => {
            let (whole, piece) = (steps_of_a_turn(*by_pulses), if *by_pulses { 4 } else { 8 });
            let body = joined(&[
                "if board.button.was_pressed() {\n    is_stopped = !is_stopped;  // press to stop it, and again to go on\n}".into(),
                "if is_stopped {\n    wait_ms(10);\n    continue;\n}".into(),
                it.some("way * "),
                format!("gone += {piece};"),
                format!("if gone >= {} {{  // {}: now the other way\n    way = -way;\n    gone = 0;\n}}", degrees * whole / 360, as_a_way(*degrees)),
            ]);
            draft.say("It looks at the button after every few steps, so it stops at once. The button is the one on the board.");
            ("The stepper goes back and forth, and the button stops it".into(), "wish-moment", format!("let mut way = 1;\nlet mut gone = 0;\nlet mut is_stopped = false;\n{}", looped(&body)))
        }
        Goal::Once { degrees } if within.is_some() => (format!("The stepper turns {} in {}", as_a_way(*degrees), as_said(within.unwrap_or_default())), "wish-set", joined(&[it.by(*degrees), it.rest().into()])),
        Goal::Once { degrees } => (format!("The stepper turns{how} by {}", as_a_way(*degrees)).replace("by one", "one").replace("by half", "half"), "wish-set", joined(&[it.by(*degrees), it.rest().into()])),
        Goal::AtEachPress { degrees } => {
            draft.say("The button is the one on the board.");
            let body = format!("if board.button.was_pressed() {{\n{}}}\nwait_ms(10);", moved_in(&joined(&[it.by(*degrees), it.rest().into()]), 1));
            (format!("Each press turns the stepper by {}", as_a_way(*degrees)).replace("by one", "one").replace("by half", "half"), "wish-moment", looped(&body))
        }
        Goal::WhileHeld => {
            draft.say("The button is the one on the board.");
            let body = format!("if board.button.is_pressed() {{\n{}}} else {{\n{}}}", moved_in(&it.some(""), 1), moved_in(&still, 1));
            (format!("The stepper turns{how} while the button is held"), "wish-state", looped(&body))
        }
        Goal::TwoButtons => {
            draft.take("let mut ahead = Button::at({1});", "button", "first button", false);
            draft.take("let mut back = Button::at({1});", "button", "second button", false);
            let body = format!(
                "if ahead.is_pressed() {{\n{}}} else if back.is_pressed() {{\n{}}} else {{\n{}}}",
                moved_in(&it.some(""), 1),
                moved_in(&it.some("-"), 1),
                moved_in(&still, 1)
            );
            ("One button turns the stepper ahead, and the other one back".into(), "wish-state", looped(&body))
        }
        Goal::UntilTheSwitch => {
            if !switch_goes_first {
                take_the_switch(draft);
            }
            draft.say("If it turns away from the switch, take the minus sign away.");
            let goes = format!("while end.is_high() {{\n{}}}", moved_in(&it.some("-"), 1));
            let code = joined(&[goes, it.rest().into(), "println!(\"at the switch\");  // from here on every step can be counted".into()]);
            ("The stepper turns until it reaches the limit switch".into(), "wish-state", code)
        }
        Goal::ThereAndBack { degrees } => {
            draft.say("The button is the one on the board.");
            let way = format!("if is_there {{ {degrees} }} else {{ -{degrees} }}");
            let body = format!("if board.button.was_pressed() {{\n    is_there = !is_there;\n{}}}\nwait_ms(10);", moved_in(&joined(&[it.by_name(&way), it.rest().into()]), 1));
            (format!("One press turns the stepper {}, and the next one turns it back", as_a_way(*degrees)), "wish-moment", format!("let mut is_there = false;\n{}", looped(&body)))
        }
        Goal::StartAndStop => {
            draft.say("The button is the one on the board.");
            let body = format!("if board.button.was_pressed() {{\n    is_on = !is_on;\n}}\nif is_on {{\n{}}} else {{\n{}}}", moved_in(&it.some(""), 1), moved_in(&still, 1));
            ("One press starts the stepper, and the next one stops it".into(), "wish-moment", format!("let mut is_on = false;\n{}", looped(&body)))
        }
        Goal::RoundAtAPress => {
            draft.say("The button is the one on the board.");
            let body = format!("if board.button.was_pressed() {{\n    way = -way;\n}}\n{}", it.some("way * "));
            ("Each press turns the stepper the other way round".into(), "wish-moment", format!("let mut way = 1;\n{}", looped(&body)))
        }
        Goal::BetweenSwitches => {
            draft.take("let first = board.input_pullup({1});  // each switch joins its pin to ground when it is reached", "limit switch", "first switch", false);
            draft.take("let last = board.input_pullup({1});", "limit switch", "last switch", false);
            let body = format!("if last.is_low() {{\n    way = -1;\n}}\nif first.is_low() {{\n    way = 1;\n}}\n{}", it.some("way * "));
            draft.say("If it runs into the wrong switch and does not turn round, change the two switches.");
            ("The stepper goes from one limit switch to the other and back".into(), "wish-state", format!("let mut way = 1;\n{}", looped(&body)))
        }
        Goal::OnAndOn { lasts: Some(lasts) } => {
            let code = format!("let begun = milsec();\nwhile milsec() - begun < {} {{\n{}}}\n{}", counted_out(*lasts), moved_in(&it.some(""), 1), it.rest());
            (format!("The stepper turns{how} for {}", as_said(*lasts)), "wish-time", code.trim_end().to_string())
        }
        Goal::OnAndOn { lasts: None } => (format!("The stepper turns{how} on and on"), "wish-time", looped(&it.some(""))),
        Goal::SpeedByKnob => {
            draft.take("let mut knob = board.analog(ANALOG);", "potentiometer", "knob", false);
            let some = if *by_pulses { "steps(4, pause);" } else { "stepper.step(8, pause);" };
            let body = format!("let pause = 6000 - knob.kilo() * 5;  // from 6000 down to 1000 microseconds for a step\n{some}");
            ("The knob sets how fast the stepper turns".into(), "wish-follow", looped(&body))
        }
        Goal::BothWaysByHand { is_a_stick } => {
            let (setup, part) = if *is_a_stick { ("let mut hand = board.analog(ANALOG);  // one axis of the joystick", "joystick") } else { ("let mut hand = board.analog(ANALOG);", "potentiometer") };
            let legs: Vec<String> = if *is_a_stick { ["VRx: ANALOG", "+5V: 3V3", "GND: GND"].map(String::from).to_vec() } else { Vec::new() };
            draft.take_with(setup, part, if *is_a_stick { "joystick" } else { "knob" }, false, &legs);
            let some = if *by_pulses { "steps(from_the_middle.signum() * 4, pause);" } else { "stepper.step(from_the_middle.signum() * 8, pause);" };
            let body = format!(
                "let from_the_middle = hand.kilo() as i32 - 500;\nif from_the_middle.abs() < 80 {{\n{}    continue;\n}}\nlet pause = 5000 - 8 * from_the_middle.unsigned_abs();  // the farther, the faster\n{some}",
                moved_in(&still, 1)
            );
            let what = if *is_a_stick { "joystick" } else { "knob" };
            (format!("The {what} turns the stepper, either way"), "wish-follow", looped(&body))
        }
        Goal::Typed => {
            draft.say("Type a number of degrees in the Serial tab and press Enter. With a minus sign it turns the other way.");
            let body = format!("if let Some(degrees) = heard().and_then(|line| line.number()) {{\n    println!(\"{{}} degrees\", degrees);\n{}}}\nwait_ms(20);", moved_in(&joined(&[it.by_name("degrees"), it.rest().into()]), 1));
            ("The stepper turns by the degrees you type".into(), "wish-moment", looped(&body))
        }
        Goal::TypedWords => {
            draft.say("Type start, back or stop in the Serial tab and press Enter.");
            let body = format!(
                "if let Some(line) = heard() {{\n    if line.is(\"start\") {{\n        way = 1;\n    }} else if line.is(\"back\") {{\n        way = -1;\n    }} else if line.is(\"stop\") {{\n        way = 0;\n{}    }}\n}}\nif way != 0 {{\n{}}}",
                moved_in(it.rest(), 2),
                moved_in(&it.some("way * "), 1)
            );
            ("The words you type start and stop the stepper".into(), "wish-moment", format!("let mut way = 0;  // 1 is ahead, -1 is back, and at 0 it stands still\n{}", looped(&body)))
        }
        Goal::WhileNothingIsNear { cm } => {
            draft.take("let mut sonar = Ultrasonic::new({1}, {2});", "HC-SR04", "sonar", false);
            let some = if *by_pulses { format!("steps(32, {pace});") } else { format!("stepper.step(64, {pace});") };
            let body = format!("if sonar.distance_cm().is_some_and(|distance| distance < {cm}) {{\n    wait_ms(50);  // something is near: it waits\n    continue;\n}}\n{some}  // some steps, and then it looks again");
            (format!("The stepper turns, and stops while something is nearer than {cm} cm"), "wish-state", looped(&body))
        }
        Goal::FasterAndSlower => {
            let some = if *by_pulses { "steps(way * 8, pause);" } else { "stepper.step(way * 16, pause);" };
            let body = format!(
                "for way in [1, -1] {{\n    // The pause behind each step grows shorter and shorter, and then longer again.\n    for pause in (1000..5000).step_by(100).rev().chain((1000..5000).step_by(100)) {{\n        {some}\n    }}\n}}"
            );
            ("The stepper starts slowly, gets faster, and slows down before it turns round".into(), "wish-time", looped(&body))
        }
        Goal::Places(places) => {
            let list = places.iter().map(i32::to_string).collect::<Vec<_>>().join(", ");
            let body = format!("for place in [{list}] {{  // in degrees from where it began\n{}    at = place;\n    wait_ms(1000);\n}}", moved_in(&it.by_name("place - at"), 1));
            ("The stepper goes to one place after another".into(), "wish-time", format!("let mut at = 0;\n{}", looped(&body)))
        }
        Goal::Several { many } => {
            let names = &["first", "second", "third", "fourth"][..(*many).clamp(2, 4)];
            let body = if *by_pulses {
                for name in names {
                    draft.take(&format!("let mut {name} = board.output({{1}});  // its STEP\nlet mut {name}_way = board.output({{2}});  // its DIR"), "A4988", name, false);
                }
                let all = |does: &str| names.iter().map(|name| format!("{name}{does};")).collect::<Vec<_>>().join("\n");
                let step = joined(&[all(".high()"), "wait_us(5);".into(), all(".low()"), "wait_us(2000);  // less is faster, until they only hum".into()]);
                joined(&[format!("for _ in 0..200 {{\n{}}}", moved_in(&step, 1)), all("_way.toggle()"), "wait_ms(500);".into()])
            } else {
                for name in names {
                    draft.take(&format!("let mut {name} = Stepper::new([{{1}}, {{2}}, {{3}}, {{4}}]);"), "stepper motor", name, false);
                }
                let steps: Vec<String> = names.iter().enumerate().map(|(at, name)| format!("{name}.step({}, 1000);", if at % 2 == 0 { "1" } else { "-1" })).collect();
                format!("for _ in 0..4096 {{  // one turn\n{}}}\nwait_ms(500);", moved_in(&steps.join("\n"), 1))
            };
            if *many > 2 {
                draft.say("Motors with four wires each would want twelve pins and more. Behind a driver such as the A4988 each of them takes two.");
            }
            draft.say("One step of each in turn, so they turn at the same time. They want a strong supply of their own, with its ground joined to the board.");
            (format!("{} steppers at the same time", ["Two", "Three", "Four"][names.len() - 2]), "wish-time", looped(&body))
        }
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Made { title, voice, code: lines.join("\n"), lesson: "a-stepper-motor" }
}

/// One program for every kind, with the small motor and behind a driver, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let goals = [
        Goal::BackAndForth { degrees: 180, rest: 500, has_a_stop: false },
        Goal::BackAndForth { degrees: 360, rest: 0, has_a_stop: true },
        Goal::Once { degrees: 90 },
        Goal::AtEachPress { degrees: 360 },
        Goal::WhileHeld,
        Goal::TwoButtons,
        Goal::StartAndStop,
        Goal::RoundAtAPress,
        Goal::BetweenSwitches,
        Goal::UntilTheSwitch,
        Goal::ThereAndBack { degrees: 90 },
        Goal::OnAndOn { lasts: Some(3_600_000) },
        Goal::OnAndOn { lasts: None },
        Goal::SpeedByKnob,
        Goal::BothWaysByHand { is_a_stick: true },
        Goal::BothWaysByHand { is_a_stick: false },
        Goal::Typed,
        Goal::TypedWords,
        Goal::WhileNothingIsNear { cm: 20 },
        Goal::FasterAndSlower,
        Goal::Places(vec![90, 180, 0]),
        Goal::Several { many: 2 },
        Goal::Several { many: 3 },
    ];
    let both = goals.into_iter().flat_map(|goal| [false, true].map(|by_pulses| Plan { goal: goal.clone(), by_pulses, pace: USUAL_PACE, within: None }));
    // And how fast or slow it turns, where that was said.
    let paced = [(5000, None), (1000, None), (14_648, Some(60_000))].into_iter().flat_map(|(pace, within)| [false, true].map(|by_pulses| Plan { goal: Goal::Once { degrees: 360 }, by_pulses, pace, within }));
    let both = both.chain(paced);
    both.filter_map(|plan| {
        let mut draft = Draft::on(on);
        let made = plan_made(&plan, &mut draft);
        let kind = if plan.by_pulses { "behind a driver" } else { "on four pins" };
        (!draft.is_crowded).then(|| (format!("a stepper {kind}: {}", made.title), made.code))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(question: &str) -> Option<String> {
        let plan = plan_in(question)?;
        Some(plan_made(&plan, &mut Draft::default()).title)
    }

    #[test]
    fn what_people_want_of_a_stepper_is_understood() {
        for (asked, wanted) in [
            ("Trying to move a stepper motor back and forth", "The stepper turns back and forth, one turn each way"),
            ("how to write Arduino code for a stepper motor to move an arm back and forth 180 degrees", "The stepper turns back and forth, half a turn each way"),
            ("How to make my stepper motor run clockwise and counterclockwise?", "The stepper turns back and forth, one turn each way"),
            ("I want to make my stepper motor work for 1 hour", "The stepper turns for 1 hour"),
            ("Controlling stepper motor direction with push buttons", "One button turns the stepper ahead, and the other one back"),
            ("Control Stepper via Serial Monitor", "The stepper turns by the degrees you type"),
            ("Start and Stop Stepper Motor using Serial Interface", "The words you type start and stop the stepper"),
            ("How can I pause a stepper motor with a ultrasonic sensor?", "The stepper turns, and stops while something is nearer than 20 cm"),
            ("Control two stepper motors simultaneously?", "Two steppers at the same time"),
            ("Run two stepper at same time", "Two steppers at the same time"),
            ("Running Stepper motors (at least 2) at the same time", "Two steppers at the same time"),
            ("Stepper motor speed control by Arduino", "The knob sets how fast the stepper turns"),
            ("Controlling the stepper motor speed with potentiometer", "The knob sets how fast the stepper turns"),
            ("Stepper Motor with Limit Switches", "The stepper goes from one limit switch to the other and back"),
            ("Stepper Motor moving back and forth with emergency stop", "The stepper goes back and forth, and the button stops it"),
            ("turn the stepper 90 degrees", "The stepper turns by 90 degrees"),
            ("turn the nema 17 three turns", "The stepper turns by 3 turns"),
            ("turn the stepper one turn for each press of the button", "Each press turns the stepper one turn"),
        ] {
            assert_eq!(title(asked).as_deref(), Some(wanted), "{asked}");
        }
    }

    #[test]
    fn another_question_about_a_stepper_is_left_to_the_notes() {
        for asked in [
            "why does my stepper motor only vibrate and not turn",
            "what is a stepper motor",
            "stepper motor",
            "how does a stepper motor work",
            "Driving a NEMA11 stepper motor power supply",
            "stepper motor makes noise when moving back and forth",
            "Arduino RFID with stepper motor and limit switches",
            "control a stepper motor from a webpage",
            "stepper one turn clockwise then one turn back",
            "Running two stepper motors with two rotary encoders",
            "how steppers work",
            "Stepper motor oscillates with arduino and L293D",
            "stepper motor jittering back and forth",
            "how to keep stepper motors cool",
            "can stepper motor run continuously",
        ] {
            assert!(title(asked).is_none(), "{asked}: {:?}", title(asked));
        }
    }

    #[test]
    fn a_driver_takes_pulses_and_the_small_motor_its_four_wires() {
        let code = |question: &str| plan_made(&plan_in(question).expect("it is understood"), &mut Draft::default()).code;
        assert!(code("turn the stepper back and forth").contains("Stepper::new([PIN_A, PIN_B, PIN_C, PIN_D])"));
        let behind = code("turn the nema 17 with an a4988 back and forth");
        assert!(behind.contains("steps(200, 1500);  // one turn") && behind.contains("steps(-200, 1500);") && !behind.contains("Stepper::new"), "{behind}");
    }
}
