//! One step after another: "turn the servo to 45, wait 2 seconds, then back to 0", "red for 5 seconds, then green for 3, and repeat", "the
//! relay on for 5 seconds and off for 10", "open the gate when a car is near and close it after 5 seconds".
//!
//! Round 30, 1 January 2027. A sentence is cut at "then", at its commas and, where a half says too little by itself, at an "and". Each
//! piece has to be a step that is known: a thing that does something, a wait, or the word that it begins again. One piece that is none of
//! these, and it is another wish.

use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Device {
    Servo,
    /// An LED by its color. Without one it is the light of the board.
    Lamp(String),
    /// What a relay switches, by its name.
    Machine(String),
    Motor,
    Stepper,
    Buzzer,
    /// A display, by its place among the places.
    Screen(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Does {
    On,
    Off,
    Angle(u32),
    /// From -100 to 100.
    Speed(i32),
    /// So many degrees further.
    Turn(i32),
    Tone(u32),
    Beep,
    Blink,
    Says(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    Do { device: Device, does: Does, lasts: Option<u32>, many: u32, pin: Option<u8> },
    Wait(u32),
    /// "One second between each."
    Between(u32),
    Again(Option<u32>),
}

pub(super) struct Order {
    caused: Option<Caused>,
    steps: Vec<Step>,
    between: u32,
    /// Nothing: it is done once. Else again and again, or so many times.
    again: Option<Option<u32>>,
    /// "Show welcome for 3 seconds, then the temperature": what is read from then on, and the display it goes to.
    then: Option<(&'static Reading, usize)>,
}

const MOVES: &str = "move moves moving turn turns turning rotate rotates go goes going set sets put run runs drive drives swing point bring position back return returns start starts motor arm \
    angle degree degrees deg to at from again by and the it with using door gate lid barrier curtain window lock";
const OPENS: &str = "open opens opened up raise raises lift lifts";
const SHUTS: &str = "close closes closed shut shuts down lower lowers";
const AHEAD: &str = "forward forwards ahead clockwise right";
const BACKWARDS: &str = "back backward backwards reverse reverses reversed reversing counterclockwise anticlockwise left";
const ROUNDS: &str = "turn turns rotation rotations revolution revolutions round rounds circle circles";
const SHOWS_IT: &str = "show shows display displays print prints write writes say says put puts";

/// What the whole sentence is about: a color alone is a light where it speaks of lights, and a motor that has a direction hangs on a driver.
struct About {
    lights: bool,
    drives: bool,
}

/// The pieces between "then", "after that" and the commas.
fn cut(question: &str) -> Vec<String> {
    const CUTS: [&str; 15] = [
        " and then ", " then ", " and after that ", " after that ", " afterwards ", " followed by ", " and finally ", " finally ", " and next ", " next ", "; ", " -> ", " - ", ". ", ", ",
    ];
    let plain = question.replace(':', " ");
    let small = plain.to_ascii_lowercase();
    let (mut found, mut from) = (Vec::new(), 0);
    let next = |from: usize| CUTS.iter().filter_map(|cut| small[from..].find(cut).map(|at| (from + at, cut.len()))).min_by_key(|(at, long)| (*at, std::cmp::Reverse(*long)));
    while let Some((at, long)) = next(from) {
        found.push(plain[from..at].trim().to_string());
        // The blank behind a cut may begin the next one: ", then ".
        from = at + long - 1;
    }
    found.push(plain[from..].trim().to_string());
    found.retain(|piece| !piece.is_empty());
    found
}

/// The steps of one piece. Two that are joined by an "and" are read one by one.
fn steps_in(piece: &str, before: &[Step], about: &About) -> Option<Vec<Step>> {
    step_in(piece, before, about).or_else(|| {
        let small = piece.to_ascii_lowercase();
        small.match_indices(" and ").find_map(|(at, joint)| {
            let first = steps_in(&piece[..at], before, about)?;
            let so_far: Vec<Step> = before.iter().chain(&first).cloned().collect();
            let second = steps_in(&piece[at + joint.len()..], &so_far, about)?;
            Some(first.into_iter().chain(second).collect())
        })
    })
}

fn step_in(piece: &str, before: &[Step], about: &About) -> Option<Vec<Step>> {
    const LEADS: &str = "and then now first next finally also lastly please";
    const AGAIN: &str = "repeat repeats repeating repeatedly again forever loop loops continuous continuously nonstop endless endlessly infinitely";
    const ROUND_IT: &str = "it this that the whole thing things sequence process steps everything all do from start beginning and over keep keeps in a on always to cycle go goes back";
    const WAITS: &str = "wait waits waiting pause pauses delay delays rest rests stay stays hold holds it there here still for a an the and with";
    const BETWEEN: &str = "between each in step steps them every one all of with wait pause delay the a and after";
    let (mut words, pin) = pinned::apart(&words_in(piece))?;
    words.drain(..words.iter().take_while(|word| is_in(word, LEADS)).count());
    if words.is_empty() || words.len() > 16 || has(REFUSED, &words) || a_relay_and_another(&words) {
        return None;
    }
    let has_again = has(AGAIN, &words);
    let times = take_times(&mut words)?;
    if times.every.is_some() {
        return None;
    }
    let length = times.lasts.or(times.after);
    if has_again && length.is_none() && words.iter().all(|word| is_in(word, AGAIN) || is_in(word, ROUND_IT)) {
        return Some(vec![Step::Again(times.count)]);
    }
    if let Some(length) = length.filter(|_| times.count.is_none() && pin.is_none()) {
        if has("between each", &words) && words.iter().all(|word| is_in(word, BETWEEN)) {
            return Some(vec![Step::Between(length)]);
        }
        if words.iter().all(|word| is_in(word, WAITS)) {
            return Some(vec![Step::Wait(length)]);
        }
    }
    let (device, does) = device_in(&words, piece, before, about)?;
    let does_it = Step::Do { device, does, lasts: times.lasts, many: times.count.unwrap_or(1), pin };
    Some(times.after.map(Step::Wait).into_iter().chain([does_it]).collect())
}

/// Round 30: "turn on the pump and the valve for 10 seconds": the time is said once, and it is the time of both. Before that only the last one
/// went off again, and the pump ran on.
fn for_the_same_time(mut steps: Vec<Step>, piece: &str) -> Vec<Step> {
    let is_on = |step: &Step| matches!(step, Step::Do { does: Does::On | Does::Speed(_) | Does::Beep, lasts: None, many: 1, .. });
    let Some((Step::Do { does: Does::On | Does::Speed(_) | Does::Beep | Does::Tone(_), lasts: Some(length), many: 1, .. }, before)) = steps.split_last() else { return steps };
    let length = *length;
    if before.is_empty() || !before.iter().all(is_on) {
        return steps;
    }
    // A buzzer that is on as long takes the time itself, so it comes last. A beep is over at once, and stays where it is.
    let words = words_in(piece);
    let is_long = has("buzzer alarm siren speaker", &words) && !has("beep beeps", &words);
    if let Some(at) = before.iter().position(|step| is_long && matches!(step, Step::Do { does: Does::Beep, .. })) {
        let tone = steps.remove(at);
        if let Some(Step::Do { lasts, .. }) = steps.last_mut() {
            *lasts = None;
        }
        steps.push(tone);
        if let Some(Step::Do { lasts, .. }) = steps.last_mut() {
            *lasts = Some(length);
        }
    }
    let ends = |step: &Step| match step {
        Step::Do { device, does: Does::On | Does::Speed(_), lasts: None, pin, .. } => Some(Step::Do { device: device.clone(), does: Does::Off, lasts: None, many: 1, pin: *pin }),
        _ => None,
    };
    let off: Vec<Step> = steps.iter().filter_map(ends).collect();
    steps.extend(off);
    steps
}

/// For how long all of them are on together, where the steps are no more than that.
fn together_for(steps: &[Step]) -> Option<u32> {
    let on = steps.iter().take_while(|step| matches!(step, Step::Do { does: Does::On | Does::Speed(_), lasts: None, .. })).count();
    let lasts = steps.get(on).and_then(|step| if let Step::Do { lasts, .. } = step { *lasts } else { None });
    let is_off = |step: &Step| matches!(step, Step::Do { does: Does::Off, lasts: None, .. });
    lasts.filter(|_| on > 0 && steps.len() == 2 * on + 1 && steps[on + 1..].iter().all(is_off))
}

/// What does something in this piece, and what. Where no thing is named it is the one of the step before.
fn device_in(words: &[String], piece: &str, before: &[Step], about: &About) -> Option<(Device, Does)> {
    let said = |list: &str| has(list, words);
    let knows = |lists: &[&str]| words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || lists.iter().any(|list| is_in(word, list)));
    let last = before.iter().rev().find_map(|step| if let Step::Do { device, does, .. } = step { Some((device, does)) } else { None });
    let goes_on_with = |device: &Device| last.is_some_and(|(last, _)| last == device);
    let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).collect();
    let is_off = said("off stop stops") && !said("on");
    if let Some(at) = screens::place_in(words).or_else(|| if let (Some((Device::Screen(at), _)), true) = (last, said(SHOWS_IT)) { Some(*at) } else { None }) {
        return Some((Device::Screen(at), Does::Says(screens::text_of(piece)?)));
    }
    let names_another = said(SWITCHED) || said(SOUNDS) || said(LIGHT) || said(COLOR) || said("stepper");
    if said("servo servos sg90") || (goes_on_with(&Device::Servo) && !names_another) {
        if !knows(&[MOVES, OPENS, SHUTS, "servo servos sg90 home original initial center centre middle straight"]) {
            return None;
        }
        let angle = match numbers.as_slice() {
            [angle] if (0.0..=180.0).contains(angle) && angle.fract() == 0.0 => *angle as u32,
            [] if said(OPENS) => 90,
            [] if said(SHUTS) || said("back return returns home original initial") => 0,
            [] if said("center centre middle straight") => 90,
            _ => return None,
        };
        return Some((Device::Servo, Does::Angle(angle)));
    }
    if said("stepper steppers 28byj") || (goes_on_with(&Device::Stepper) && !said(SOUNDS) && !said(LIGHT)) {
        if !knows(&[MOVES, ROUNDS, AHEAD, BACKWARDS, "stepper steppers 28byj half quarter full whole complete one single way other direction another"]) || numbers.len() > 1 {
            return None;
        }
        let sign = if said(BACKWARDS) { -1 } else { 1 };
        let degrees = match numbers.first() {
            Some(many) if said("degree degrees") => *many,
            Some(many) if said(ROUNDS) => many * 360.0,
            Some(degrees) => *degrees,
            None if said("half") => 180.0,
            None if said("quarter") => 90.0,
            None if said("full whole complete one a") && said(ROUNDS) => 360.0,
            // "Then turn it back": as far as it went.
            None => match last {
                Some((Device::Stepper, Does::Turn(degrees))) if said("back reverse") => f64::from(degrees.abs()),
                _ => return None,
            },
        };
        return Some((Device::Stepper, Does::Turn(sign * degrees as i32)));
    }
    let is_a_motor = said("motor motors wheel wheels") && !said("servo") && about.drives;
    if is_a_motor || (goes_on_with(&Device::Motor) && !said(SOUNDS) && !said(LIGHT)) {
        if !knows(&[MOVES, AHEAD, BACKWARDS, ON, OFF, SLOW, QUICK, "motor motors wheel wheels dc percent speed power half full maximum max direction other way spin spins"]) || numbers.len() > 1 {
            return None;
        }
        if said("stop stops off") {
            return Some((Device::Motor, Does::Off));
        }
        let percent = match numbers.first() {
            Some(percent) if (1.0..=100.0).contains(percent) => *percent as i32,
            Some(_) => return None,
            None if said("half") => 50,
            None if said("full maximum max") || said(QUICK) => 100,
            None if said(SLOW) => 35,
            None => 70,
        };
        return Some((Device::Motor, Does::Speed(if said(BACKWARDS) { -percent } else { percent })));
    }
    if let Some(at) = words.iter().position(|word| is_in(word, "hz hertz")) {
        let hertz = at.checked_sub(1).and_then(|before| number(&words[before])).filter(|hertz| (20.0..=20_000.0).contains(hertz))?;
        let is_known = numbers.len() == 1 && knows(&[SOUNDS, ON, HOW_IT_SOUNDS, "hz hertz play plays at frequency note then"]);
        return is_known.then_some((Device::Buzzer, Does::Tone(hertz as u32)));
    }
    if said(SOUNDS) && !said(SWITCHED) && !said(LIGHT) {
        return (numbers.is_empty() && !is_off && knows(&[SOUNDS, ON, HOW_IT_SOUNDS])).then_some((Device::Buzzer, Does::Beep));
    }
    if said(SWITCHED) {
        let deed = deed_in(words, true).filter(|_| numbers.is_empty())?;
        return match (deed.thing, deed.act) {
            (Thing::Switched(name), Act::On) => Some((Device::Machine(name), Does::On)),
            (Thing::Switched(name), Act::Off) => Some((Device::Machine(name), Does::Off)),
            _ => None,
        };
    }
    let colors: Vec<&String> = words.iter().filter(|word| is_in(word, COLOR)).collect();
    if said(LIGHT) || (about.lights && !colors.is_empty()) {
        let is_known = numbers.is_empty() && colors.len() <= 1 && knows(&[LIGHT, COLOR, ON, OFF, A_LIGHT, BLINK, "traffic signal it only"]);
        let does = if said(BLINK) { Does::Blink } else if is_off { Does::Off } else { Does::On };
        return is_known.then(|| (Device::Lamp(colors.first().map(|color| color.to_string()).unwrap_or_default()), does));
    }
    // "Off for 10 seconds": the thing of the step before. A light that blinks is another matter.
    let (device, _) = last.filter(|(device, does)| matches!(device, Device::Lamp(_) | Device::Machine(_) | Device::Motor) && **does != Does::Blink)?;
    let is_bare = numbers.is_empty() && knows(&["turn turns switch switches on off stop stops it goes go out dark"]) && said("on off stop stops out dark");
    is_bare.then(|| (device.clone(), if said("on") { Does::On } else { Does::Off }))
}

/// The first of the steps and what sets them off: "when it is dark, ...", "... when a car is near and ...".
fn with_its_cause(question: &str) -> Option<(Option<Caused>, String)> {
    let small = question.to_ascii_lowercase();
    const WHENS: [&str; 6] = ["when ", "if ", "once the ", "once it ", "as soon as ", "whenever "];
    let whens = WHENS.iter().filter_map(|when| small.match_indices(when).map(|(at, _)| at).find(|at| *at == 0 || small.as_bytes()[at - 1] == b' ').map(|at| (at, when.len())));
    let Some((at, long)) = whens.min() else { return Some((None, question.to_string())) };
    let long = if small[at..].starts_with("once ") { 5 } else { long };
    let (front, behind) = (question[..at].trim().trim_end_matches(','), &question[at + long..]);
    // The cause goes on until a comma, an "and" or a "then" behind which a step begins.
    let small = behind.to_ascii_lowercase();
    let ends = [", then ", ", ", " and then ", " then ", " and "].iter().flat_map(|end| small.match_indices(end).map(|(at, end)| (at, at + end.len())));
    // "When the button is pressed turn on the pump": a step begins with its verb as well.
    const VERBS: [&str; 17] = [" turn ", " switch ", " start ", " open ", " close ", " blink ", " beep ", " play ", " run ", " move ", " show ", " print ", " set ", " rotate ", " sound ", " light ", " activate "];
    let verbs = VERBS.iter().flat_map(|verb| small.match_indices(verb).map(|(at, _)| (at, at + 1)));
    let whole = Some((behind.len(), behind.len()));
    let mut ends: Vec<(usize, usize)> = ends.chain(verbs).chain(whole).collect();
    ends.sort_unstable();
    ends.into_iter().find_map(|(end, goes_on)| {
        let caused = cause_in(&words_in(behind[..end].trim_end_matches(['.', '?', '!'])))?;
        let steps = [front, behind[goes_on..].trim()].iter().filter(|part| !part.is_empty()).cloned().collect::<Vec<_>>().join(" then ");
        (!steps.is_empty()).then_some((Some(caused), steps))
    })
}

pub(super) fn order_in(question: &str) -> Option<Order> {
    if question.len() > 220 || question.contains(['`', '{', '=']) || !question.is_ascii() {
        return None;
    }
    let question = question.trim().trim_end_matches(['.', '?', '!']);
    let all = words_in(question);
    if all.len() > 44 || all.first().is_some_and(|first| is_in(first, "is are will was has does my why what which who where")) || has("while until every", &all) {
        return None;
    }
    let about = About {
        lights: has(LIGHT, &all) || has("traffic", &all),
        drives: has(AHEAD, &all) || has("backward backwards reverse reverses reversed half percent", &all) || (has("speed", &all) && has("motor motors", &all)),
    };
    let (caused, steps_of) = with_its_cause(question)?;
    let mut steps: Vec<Step> = Vec::new();
    let mut then = None;
    let pieces_of_it = cut(&steps_of);
    for (at, piece) in pieces_of_it.iter().enumerate() {
        if let Some(more) = steps_in(piece, &steps, &about) {
            steps.extend(for_the_same_time(more, piece));
            continue;
        }
        // "Then show the temperature": from then on it is read and shown.
        let place = steps.iter().rev().find_map(|step| if let Step::Do { device: Device::Screen(place), .. } = step { Some(*place) } else { None })?;
        let goes_on = at + 1 == pieces_of_it.len() && caused.is_none();
        let words = words_in(piece);
        let named: Vec<&String> = words.iter().filter(|word| !is_in(word, SHOWS_IT) && !is_in(word, "then the on in")).collect();
        let asked = format!("show the {} {}", named.iter().map(|word| word.as_str()).collect::<Vec<_>>().join(" "), if pieces().place[place].name == "on the LCD" { "on the lcd" } else { "on the oled" });
        let shown = Some(asked).filter(|_| goes_on && !named.is_empty()).and_then(|asked| reading_in(&asked))?;
        then = Some((shown.reading, place));
    }
    // What belongs to the whole of it, wherever it stands.
    let between = steps.iter().find_map(|step| if let Step::Between(length) = step { Some(*length) } else { None }).unwrap_or(0);
    let mut again = steps.iter().find_map(|step| if let Step::Again(many) = step { Some(*many) } else { None });
    steps.retain(|step| matches!(step, Step::Do { .. } | Step::Wait(_)));
    let doing: Vec<(&Device, &Does, Option<u32>)> = steps.iter().filter_map(|step| if let Step::Do { device, does, lasts, .. } = step { Some((device, does, *lasts)) } else { None }).collect();
    // "Play a tone of 1000 hertz for 2 seconds" is one step, and nobody else knows it.
    let is_a_tone = matches!(doing.as_slice(), [(Device::Buzzer, Does::Tone(_), _)]) && caused.is_none() && again.is_none();
    let is_enough = doing.len() >= 2 || (doing.len() == 1 && then.is_some()) || is_a_tone;
    // "On for 5 seconds, then off" is one thing for a while, and has its own program.
    let is_one_for_a_while = caused.is_none()
        && then.is_none()
        && matches!(doing.as_slice(), [(Device::Lamp(_) | Device::Machine(_), Does::On, _), (_, Does::Off, None)] if doing[0].0 == doing[1].0)
        && again.is_none();
    // "Turn on the led and beep when i press the button" has no order. It has one where something waits, lasts or comes back.
    let waits = steps.iter().any(|step| matches!(step, Step::Wait(_) | Step::Do { lasts: Some(_), .. }));
    let comes_back = doing.iter().enumerate().any(|(at, (device, ..))| doing[..at].iter().any(|(other, ..)| other == device));
    let has_an_order = caused.is_none() || waits || comes_back;
    if !is_enough || steps.len() > 16 || is_one_for_a_while || !has_an_order || (caused.is_some() && again.is_some()) {
        return None;
    }
    // "On for 5 seconds and off for 10": how long it is off matters only where it goes on again. And a traffic light never ends.
    let is_a_cycle = matches!(doing.as_slice(), [(one, Does::On, Some(_)), (other, Does::Off, Some(_))] if one == other);
    if (is_a_cycle || has("traffic", &all)) && caused.is_none() {
        again = again.or(Some(None));
    }
    Some(Order { caused, steps, between, again, then })
}

fn name_of(device: &Device) -> String {
    match device {
        Device::Servo => "the servo".into(),
        Device::Lamp(color) if color.is_empty() => "the light".into(),
        Device::Lamp(color) => format!("the {color} LED"),
        Device::Machine(name) => format!("the {name}"),
        Device::Motor => "the motor".into(),
        Device::Stepper => "the stepper".into(),
        Device::Buzzer => "the buzzer".into(),
        Device::Screen(_) => "the display".into(),
    }
}

/// "The red, the yellow and the green": a comma between each, and an "and" before the last.
pub(super) fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [front @ .., last] => format!("{} and {last}", front.join(", ")),
    }
}

/// The lines of the steps, in their order.
fn lines_in_order(steps: &[Step], between: u32, is_endless: bool) -> String {
    let mut lines: Vec<String> = Vec::new();
    for (at, step) in steps.iter().enumerate() {
        let (device, does, lasts, many) = match step {
            Step::Do { device, does, lasts, many, .. } => (device, does, *lasts, *many),
            Step::Wait(length) => {
                lines.push(wait(*length));
                continue;
            }
            _ => continue,
        };
        // What lasts ends by itself, unless the next step is about the same thing.
        let next = steps.get(at + 1);
        let goes_on = matches!(next, Some(Step::Do { device: other, .. }) if other == device);
        let for_a_while = |on: String, off: String| match lasts {
            Some(length) if goes_on => joined(&[on, wait(length)]),
            Some(length) => joined(&[on, wait(length), off]),
            None => on,
        };
        let line = match (device, does) {
            (Device::Servo, Does::Angle(angle)) => format!("servo.turn_to({angle}, {});", lasts.unwrap_or(500)),
            (Device::Lamp(color), _) => {
                let lamp = if color.is_empty() { "board.led" } else { color.as_str() };
                match does {
                    Does::Off => joined(&[format!("{lamp}.off();"), lasts.map(wait).unwrap_or_default()]),
                    Does::Blink => {
                        let flashes = lasts.map_or(many, |length| (length / 400).max(1));
                        format!("for _ in 0..{flashes} {{\n    {lamp}.on();\n    wait_ms(200);\n    {lamp}.off();\n    wait_ms(200);\n}}")
                    }
                    _ => for_a_while(format!("{lamp}.on();"), format!("{lamp}.off();")),
                }
            }
            (Device::Machine(name), Does::Off) => joined(&[format!("{name}.low();"), lasts.map(wait).unwrap_or_default()]),
            (Device::Machine(name), _) => for_a_while(format!("{name}.high();"), format!("{name}.low();")),
            (Device::Motor, Does::Speed(percent)) => for_a_while(format!("motor.speed({percent});"), "motor.stop();".into()),
            (Device::Motor, _) => joined(&["motor.stop();".into(), lasts.map(wait).unwrap_or_default()]),
            (Device::Stepper, Does::Turn(degrees)) => format!("stepper.turn({degrees});"),
            (Device::Buzzer, Does::Tone(hertz)) => format!("buzzer.tone({hertz}, {});", lasts.unwrap_or(500)),
            (Device::Buzzer, _) => match (lasts, many) {
                (Some(length), _) => format!("buzzer.tone(2000, {length});"),
                (None, 1) => "buzzer.beep();".to_string(),
                (None, many) => format!("for _ in 0..{many} {{\n    buzzer.beep();\n    wait_ms(150);\n}}"),
            },
            (Device::Screen(_), Does::Says(text)) => joined(&["screen.clear();".into(), format!("screen.print(\"{text}\");"), lasts.map(wait).unwrap_or_default()]),
            _ => String::new(),
        };
        lines.push(line);
        let is_the_last = !steps[at + 1..].iter().any(|step| matches!(step, Step::Do { .. }));
        if between > 0 && (!is_the_last || is_endless) {
            lines.push(wait(between));
        }
    }
    // A stepper that stands still is switched off, or it gets hot.
    if steps.iter().any(|step| matches!(step, Step::Do { device: Device::Stepper, .. })) {
        lines.push("stepper.release();  // off, so that it stays cool".into());
    }
    joined(&lines)
}

pub(super) fn order_made(order: &Order, draft: &mut Draft) -> Made {
    let Order { caused, steps, between, again, then } = order;
    draft.wants_a_bus = steps.iter().any(|step| matches!(step, Step::Do { device: Device::Screen(_), .. }));
    if let Some(caused) = caused {
        let seen = caused.seen();
        draft.take_at(&seen.setup, &seen.part, &seen.short, caused.cause.bus, &caused.cause.legs, caused.pin);
    }
    if let Some((reading, _)) = then {
        draft.setup.insert(0, "use core::fmt::Write;  // for write!, which puts a number into the text".into());
        draft.take_at(&reading.setup, &reading.part, &reading.short, reading.bus, &reading.legs, None);
        draft.say(&reading.told);
    }
    // Each thing once, in the order in which the steps name them.
    let mut things: Vec<&Device> = Vec::new();
    for step in steps {
        let Step::Do { device, pin, .. } = step else { continue };
        if things.contains(&device) {
            continue;
        }
        things.push(device);
        match device {
            Device::Servo => draft.take_at("let mut servo = Servo::new({1});", "servo", "servo", false, &[], *pin),
            Device::Lamp(color) if color.is_empty() => draft.say("The light is the one on the board."),
            Device::Lamp(color) => draft.take_at(&format!("let mut {color} = Light::at({{1}});"), "LED", &format!("{color} LED,"), false, &[], *pin),
            Device::Machine(name) => {
                draft.take_at(&format!("let mut {name} = board.output({{1}});"), "relay module", "relay", false, &[], *pin);
                let supply = if name == "relay" { String::new() } else { format!("The {name} hangs on a relay module, and has a supply of its own. ") };
                draft.say(&format!("{supply}Many relay modules switch on when IN is low: if yours does, swap high and low."));
            }
            Device::Motor => {
                draft.take("let mut motor = Motor::new({1}, {2});", "L298N", "driver", false);
                draft.say("The speed goes from -100 to 100, and below 0 it turns the other way. If forwards is backwards, swap its two wires.");
            }
            Device::Stepper => {
                draft.take("let mut stepper = Stepper::new([{1}, {2}, {3}, {4}]);", "stepper motor", "stepper", false);
                draft.say("The number is in degrees, and with a minus sign it turns the other way.");
            }
            Device::Buzzer => draft.take_at("let mut buzzer = Buzzer::new({1});", "buzzer", "buzzer", false, &[], *pin),
            Device::Screen(place) => {
                let place = &pieces().place[*place];
                draft.take(&place.setup, &place.part, &place.short, place.bus);
                draft.say(&place.told);
            }
        }
    }
    if things.contains(&&Device::Servo) {
        draft.say("The second number of turn_to is for how many milliseconds the angle is held, which is the time it has to get there.");
    }
    let angles: Vec<String> = steps.iter().filter_map(|step| if let Step::Do { does: Does::Angle(angle), .. } = step { Some(angle.to_string()) } else { None }).collect();
    let names: Vec<String> = things.iter().map(|device| name_of(device)).collect();
    let does = match things.as_slice() {
        [Device::Servo] if (2..=4).contains(&angles.len()) => format!("the servo goes to {} degrees", listed(&angles)),
        [Device::Screen(place)] if then.is_some() => format!("first a text, and then {} {}", then.map_or("", |(reading, _)| reading.name.as_str()), pieces().place[*place].name),
        [Device::Buzzer] if steps.len() == 1 => {
            let tone = steps.iter().find_map(|step| if let Step::Do { does: Does::Tone(hertz), lasts, .. } = step { Some((*hertz, lasts.unwrap_or(500))) } else { None });
            tone.map(|(hertz, length)| format!("a tone of {hertz} hertz for {}", as_said(length))).unwrap_or_default()
        }
        [_] => format!("{}, step by step", names[0]),
        _ => match together_for(steps) {
            Some(length) => format!("{} together for {}", listed(&names), as_said(length)),
            None => format!("{}, one after another", listed(&names)),
        },
    };
    let body = lines_in_order(steps, *between, *again == Some(None));
    let mut code = draft.setup.clone();
    let Some(caused) = caused else {
        let (line, often) = match again {
            Some(None) => (format!("loop {{\n{}}}", moved_in(&body, 1)), ", again and again".to_string()),
            Some(Some(many)) => (format!("for _ in 0..{many} {{\n{}}}", moved_in(&body, 1)), format!(", {many} times")),
            None => (body, String::new()),
        };
        if again.is_none() && then.is_none() && steps.len() > 1 {
            draft.say("It goes through the steps once. For again and again, put them between loop { and }.");
        }
        code.push(line);
        if let Some((reading, place)) = then {
            let place = &pieces().place[*place];
            let write = if place.name == "on the LCD" && !reading.on_lcd.is_empty() { &reading.on_lcd } else { &place.write };
            let write = write.replace("{text}", &reading.text).replace("{value}", &reading.value);
            let round = if reading.read.contains("continue") || reading.read.starts_with("count +=") { [wait(reading.look), reading.read.clone(), write, String::new()] } else { [String::new(), reading.read.clone(), write, wait(reading.look)] };
            code.push("screen.clear();".into());
            code.push(format!("loop {{\n{}}}", moved_in(&joined(&round), 1)));
        }
        return Made { title: format!("{}{often}", capital(&does)), voice: "wish-time", code: code.join("\n"), lesson: "time-and-printing" };
    };
    let cause = caused.cause;
    let limit = caused.limit.unwrap_or(cause.limit);
    let filled = |text: &str| text.replace("{limit}", &limit.to_string()).replace("{high}", &caused.upper.unwrap_or_default().to_string()).replace("{thing}", &caused.thing).replace("{back}", &back_of(limit, cause.gap).to_string());
    draft.say(&filled(&cause.told));
    let seen = caused.seen();
    let test = without_the_line(&filled(if caused.upper.is_some() { &cause.within } else { &seen.test }));
    let choice = format!("if {test} {{\n{}}}", moved_in(&joined(&[body, cause.after.clone()]), 1));
    let pause = wait(cause.look);
    let round = if cause.read.contains("continue") { [pause, cause.read.clone(), choice] } else { [cause.read.clone(), choice, pause] };
    code.push(format!("loop {{\n{}}}", moved_in(&joined(&round), 1)));
    let said = filled(if caused.upper.is_some() { &cause.said_within } else { &cause.said });
    let voice = if cause.kind == Kind::Moment { "wish-moment" } else { "wish-state" };
    Made { title: format!("When {said}: {does}"), voice, code: code.join("\n"), lesson: &cause.lesson }
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    [
        "turn servo to 45 then wait 2 seconds then go back to 0",
        "red led for 5 seconds then green led for 3 seconds then repeat",
        "turn relay on for 5 seconds and off for 10 seconds",
        "motor forward 2 seconds then backward 2 seconds, repeat 3 times",
        "stepper one turn clockwise then one turn back",
        "blink the red led 3 times then beep twice then play 1000 hz for 2 seconds",
        "show \"Welcome\" on the lcd for 3 seconds then show temperature",
        "open the gate with servo when a car is near and close it after 5 seconds",
        "when the button is pressed turn on the pump for 5 seconds then beep",
        "play a 1000 hz tone for 2 seconds",
    ]
    .into_iter()
    .filter_map(|wish| Some((format!("in order: {wish}"), order_made(&order_in(wish)?, &mut Draft::on(on)).code)))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<Made> {
        let mut draft = Draft::default();
        order_in(question).map(|order| order_made(&order, &mut draft))
    }

    #[test]
    fn the_steps_stand_in_their_order() {
        for (question, title, lines) in [
            ("turn servo to 45 then wait 2 seconds then go back to 0", "The servo goes to 45 and 0 degrees", "servo.turn_to(45, 500);\nwait_ms(2000);\nservo.turn_to(0, 500);"),
            (
                "move servo to 0, wait 1 second, move to 180, wait 1 second and repeat",
                "The servo goes to 0 and 180 degrees, again and again",
                "loop {\n    servo.turn_to(0, 500);\n    wait_ms(1000);\n    servo.turn_to(180, 500);\n    wait_ms(1000);\n}",
            ),
            ("servo goes to 30 then 60 then 90", "The servo goes to 30, 60 and 90 degrees", "servo.turn_to(30, 500);\nservo.turn_to(60, 500);\nservo.turn_to(90, 500);"),
            ("set the servo to 90 for 3 seconds then back to 0", "The servo goes to 90 and 0 degrees", "servo.turn_to(90, 3000);\nservo.turn_to(0, 500);"),
            ("i want the sg90 to go to 60 degrees, stay there for 4 seconds and return to 0", "The servo goes to 60 and 0 degrees", "servo.turn_to(60, 500);\nwait_ms(4000);\nservo.turn_to(0, 500);"),
            (
                "servo: 0 degrees, then 90 degrees, then 180 degrees, one second between each",
                "The servo goes to 0, 90 and 180 degrees",
                "servo.turn_to(0, 500);\nwait_ms(1000);\nservo.turn_to(90, 500);\nwait_ms(1000);\nservo.turn_to(180, 500);",
            ),
            (
                "red led for 5 seconds then green led for 3 seconds then repeat",
                "The red LED and the green LED, one after another, again and again",
                "    red.on();\n    wait_ms(5000);\n    red.off();\n    green.on();\n    wait_ms(3000);\n    green.off();",
            ),
            ("turn relay on for 5 seconds and off for 10 seconds", "The relay, step by step, again and again", "    relay.high();\n    wait_ms(5000);\n    relay.low();\n    wait_ms(10_000);"),
            ("pump on for 10 seconds, off for one minute, again and again", "The pump, step by step, again and again", "    pump.high();\n    wait_ms(10_000);\n    pump.low();\n    wait_ms(60_000);"),
            ("motor forward 2 seconds then backward 2 seconds", "The motor, step by step", "motor.speed(70);\nwait_ms(2000);\nmotor.speed(-70);\nwait_ms(2000);\nmotor.stop();"),
            ("dc motor half speed for 5 seconds then stop", "The motor, step by step", "motor.speed(50);\nwait_ms(5000);\nmotor.stop();"),
            ("motor runs forward for 3 seconds, stops for 1 second and then reverses", "The motor, step by step", "motor.speed(70);\nwait_ms(3000);\nmotor.stop();\nwait_ms(1000);\nmotor.speed(-70);"),
            ("play a 1000 hz tone for 2 seconds", "A tone of 1000 hertz for 2 seconds", "buzzer.tone(1000, 2000);"),
            ("buzzer 500 hertz for one second", "A tone of 500 hertz for 1 second", "buzzer.tone(500, 1000);"),
            ("stepper one turn clockwise then one turn back", "The stepper, step by step", "stepper.turn(360);\nstepper.turn(-360);\nstepper.release();"),
            ("turn the stepper half a turn, wait a second, then turn it back", "The stepper, step by step", "stepper.turn(180);\nwait_ms(1000);\nstepper.turn(-180);"),
            (
                "red for 4 seconds, yellow for 1 second, green for 4 seconds traffic light",
                "The red LED, the yellow LED and the green LED, one after another, again and again",
                "    yellow.on();\n    wait_ms(1000);\n    yellow.off();",
            ),
            (
                "open the gate with servo when a car is near and close it after 5 seconds",
                "When something is nearer than 20 cm: the servo goes to 90 and 0 degrees",
                "        servo.turn_to(90, 500);\n        wait_ms(5000);\n        servo.turn_to(0, 500);",
            ),
        ] {
            let made = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(made.title, title, "{question}");
            assert!(made.code.contains(lines), "{question}:\n{}", made.code);
        }
    }

    #[test]
    fn a_text_may_stand_there_first() {
        let made = on("welcome message on lcd for 3 seconds then show temperature").expect("a text and a reading");
        for lines in ["screen.print(\"Welcome\");\nwait_ms(3000);", "Dht::dht22(PIN_A)", "screen.clear();\nloop {"] {
            assert!(made.code.contains(lines), "{lines}:\n{}", made.code);
        }
        assert_eq!(made.title, "First a text, and then the temperature on the LCD");
    }

    #[test]
    fn another_sentence_is_left_alone() {
        for question in [
            "turn on the light for 5 seconds then off",
            "blink led 5 times then stop",
            "what happens then",
            "the led blinks and then it stops",
            "how do i read a sensor and then show it",
            "turn on the led",
            "connect the servo, then upload the code",
            "first install the driver, then plug in the board",
            "if the button is pressed turn on the led",
            "servo and oled",
            "red, green and blue",
        ] {
            assert!(on(question).is_none(), "{question}: {}", on(question).map(|made| made.code).unwrap_or_default());
        }
    }
}
