//! One thing follows another: a knob sets how bright a light is, the temperature how fast a fan turns. And a thing that is set
//! once: a light in blue, a motor at half speed.
//!
//! An input hands over `amount`, from 0 to 1000, and an output takes it, so each input goes with each output. The pieces stand
//! in `answers/wishes.toml`.

use super::*;

/// What gives a number that goes up and down.
#[derive(Deserialize)]
pub(super) struct Input {
    pub(super) name: String,
    ways: String,
    #[serde(default)]
    beside: String,
    part: String,
    short: String,
    /// The legs that are used, where the part has more of them.
    #[serde(default)]
    legs: Vec<String>,
    #[serde(default)]
    bus: bool,
    setup: String,
    read: String,
    /// The middle is standing still, and each side of it a direction.
    #[serde(default)]
    has_a_middle: bool,
    #[serde(default)]
    look: u32,
    #[serde(default)]
    told: String,
    lesson: String,
}

/// What can be set to more and less.
#[derive(Deserialize)]
pub(super) struct Output {
    pub(super) name: String,
    ways: String,
    #[serde(default)]
    beside: String,
    #[serde(default)]
    part: String,
    #[serde(default)]
    short: String,
    #[serde(default)]
    setup: String,
    write: String,
    /// The same for an input with a middle.
    #[serde(default)]
    write_both_ways: String,
    /// How long it is held by its own line, so that the loop needs no wait.
    #[serde(default)]
    look: u32,
    #[serde(default)]
    told: String,
}

/// A color by its name, as red, green and blue.
#[derive(Deserialize)]
pub(super) struct Color {
    pub(super) name: String,
    pub(super) ways: String,
    pub(super) red: u8,
    pub(super) green: u8,
    pub(super) blue: u8,
}

/// Words that join the two and say nothing of their own.
const JOINS: &str = "to with using use uses used by from based on via of off the value values position input reading readings read reads setting settings level \
    control controls controlled controlling set sets setting change changes changing adjust adjusts adjusting regulate map maps mapped mapping move moves moving \
    rotate rotates turn turns turning follow follows following depend depends depending vary varies varying according match matches matching decide decides \
    then and up down it its pin analog power strength real time live smoothly smooth make makes pick picks select choose drive drives direct steer \
    glow glows light lights lit get gets goes go come comes more less i connect add main range ranges levels output direction use how";

/// The input that some words name, whatever else they say.
pub(super) fn input_in(words: &[String]) -> Option<&'static Input> {
    pieces().input.iter().find(|input| is_said(&input.ways, words))
}

/// The first of the words for an input: "knob", "encoder", "ldr".
pub(super) fn word_of(input: &Input) -> &str {
    input.ways.split([' ', '|']).next().unwrap_or("knob")
}

/// An input and an output, where every word of the wish is known.
pub(super) fn follows_in(question: &str) -> Option<(&'static Input, &'static Output)> {
    // "Make the light brighter when my hand comes closer": the more of the one, the more of the other.
    const MORE: &str = "brighter dimmer faster slower louder quieter higher lower";
    let said = words_in(question);
    let is_more = has(MORE, &said) || (has("up down", &said) && has("go goes", &said));
    // "Speed up the motor when i turn the knob" is the knob that sets the speed.
    let turned = [" when i turn ", " when i rotate ", " as i turn ", " when turning ", " by turning "].iter().fold(question.to_lowercase(), |said, turn| said.replace(turn, " with "));
    let words = plain_words(&if is_more { turned.replace(" when ", " with ").replace(" as ", " with ") } else { turned })?;
    if words.iter().any(|word| number(word).is_some_and(|value| value > 1.0)) {
        return None;
    }
    let pieces = pieces();
    let input = pieces.input.iter().find(|input| is_said(&input.ways, &words))?;
    // "The motor gets hot" is a complaint. "Faster when it is hot" is a wish, and so is the temperature by its name.
    if input.name == "the temperature" && !is_more && !has("temperature temp", &words) {
        return None;
    }
    // "Need pwm for a sensor", "blink and read the sensor": with that word alone it has to be said that the one sets the other. And
    // "the speed of my readings" is the speed of no motor.
    const LINKS: &str = "with by from using based depending depend depends according control controls controlled controlling set sets follow follows map maps mapped \
        adjust adjusts changes change vary varies when as via";
    const TURNS_OR_SOUNDS: &str = "motor motors fan wheel wheels buzzer speaker tone tones pitch note light led lamp lights leds servo pwm";
    let is_loose = !has(LINKS, &words) || (has("speed frequency", &words) && !has(TURNS_OR_SOUNDS, &words));
    if input.name == "the sensor" && is_loose {
        return None;
    }
    // "Make a sound with the buzzer": the sound is what comes out of it. A buzzer that listened would hear itself.
    if input.name == "the sound" && has("buzzer speaker tone tones", &words) {
        return None;
    }
    let output = pieces.output.iter().find(|output| {
        // What the input is called says nothing of the output: a light sensor is no light.
        let rest: Vec<String> = words.iter().filter(|word| !belongs(word, &input.ways, &input.beside)).cloned().collect();
        is_said(&output.ways, &rest)
            && words.iter().all(|word| is_in(word, ASK) || is_in(word, JOINS) || belongs(word, &input.ways, &input.beside) || belongs(word, &output.ways, &output.beside))
    })?;
    // "Flash an LED to music" wants a light in time with the music, and no light that blinks faster the louder it is.
    (input.name != "the sound" || output.name != "how fast the light blinks").then_some((input, output))
}

/// The words of a wish that is no "when", has no times in it and complains of nothing.
fn plain_words(question: &str) -> Option<Vec<String>> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let words = words_in(question);
    // "The light is always full brightness" tells of something, and asks for nothing.
    let tells = words.first().is_some_and(|first| is_in(first, "the it")) && has("is", &words);
    let is_a_wish = words.len() <= 24
        && !tells
        && !has(REFUSED, &words)
        && !has("when while every each until startup", &words)
        && !words.first().is_some_and(|first| is_in(first, "is are will was has my does"))
        && !(words.first().is_some_and(|first| first == "how") && words.get(1).is_some_and(|second| is_in(second, "is are much many long fast big")));
    is_a_wish.then_some(words)
}

pub(super) fn follow_made(input: &'static Input, output: &'static Output, draft: &mut Draft) -> Made {
    draft.take_with(&input.setup, &input.part, &input.short, input.bus, &input.legs);
    draft.take(&output.setup, &output.part, &output.short, false);
    draft.say(&input.told);
    draft.say(&output.told);
    let write = if input.has_a_middle && !output.write_both_ways.is_empty() { &output.write_both_ways } else { &output.write };
    let pause = wait(if input.look > 0 { input.look } else { output.look });
    // A sensor that did not answer is asked again behind the wait, so the wait comes first.
    let lines = if input.read.contains("continue") { [pause, input.read.clone(), write.clone()] } else { [input.read.clone(), write.clone(), pause] };
    let mut code = draft.setup.clone();
    code.push(format!("loop {{\n{}}}", moved_in(&joined(&lines), 1)));
    Made { title: format!("{} sets {}", capital(&input.name), output.name), voice: "wish-follow", code: code.join("\n"), lesson: &input.lesson }
}

/// A thing that is set once, and to what.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fixed {
    /// The light of the board in a color: its place among the colors.
    Color(usize),
    /// A light at so many percent, the one of the board or an own one.
    Brightness { percent: u32, is_own: bool },
    Servo(u32),
    /// A servo that goes from one angle to another and back, again and again.
    Sweep { from: u32, to: u32, is_quick: bool },
    /// A pin that is switched on and off so many times a second.
    Beat { hertz: u32, percent: u32, is_light: bool },
    /// A stepper that turns by so many degrees, or goes on turning.
    Stepper { degrees: Option<i32>, steps: Option<i32>, is_slow: bool, is_back: bool },
    /// A motor, or a fan that hangs on one, in percent: below 0 it turns the other way. And for how many milliseconds.
    Motor { is_a_fan: bool, percent: i32, lasts: Option<u32> },
}

/// Words that a thing is set with.
const SETS: &str = "set sets put turn turns make makes change changes switch run runs keep move moves rotate rotates drive drives point spin dim bring to at the in into on of a \
    level value speed brightness bright intensity power position angle now only one it percent degrees degree full half maximum max strength light led";

/// What is to be set, and to what, where every word of it is known, and the pin that is named for it.
pub(super) fn fixed_in(question: &str) -> Option<(Fixed, Option<u8>)> {
    // "Keep the fan at half speed" is an order, and "it keeps turning" is none.
    let question = question.to_lowercase();
    let words = plain_words(&if question.contains(" at ") { question.replacen("keep ", "set ", 1) } else { question })?;
    let (words, pin) = pinned::apart(&words)?;
    let fixed = sweep_in(&words).or_else(|| beat_in(&words)).or_else(|| stepper_in(&words)).or_else(|| fixed_of(&words, pin.is_some()))?;
    // A motor has two pins and a color belongs to the light of the board, so none can be named for them.
    let has_one = matches!(fixed, Fixed::Brightness { .. } | Fixed::Servo(_) | Fixed::Sweep { .. } | Fixed::Beat { .. });
    (pin.is_none() || has_one).then_some((fixed, pin))
}

/// "Sweep the servo from 0 to 90 degrees", "make the servo turn back and forth".
fn sweep_in(words: &[String]) -> Option<Fixed> {
    const SWEEPS: &str = "sweep sweeps sweeping";
    const WAYS: &str = "back forth forward backward left right to and from between degrees degree angle servo servos motor arm sg90 fast quickly slowly slow continuously forever again over up down fully";
    let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).collect();
    let is_a_sweep = has(SWEEPS, words) || (has("back", words) && has("forth forward", words)) || (has("left", words) && has("right", words));
    let is_known = words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || is_in(word, SETS) || is_in(word, SWEEPS) || is_in(word, WAYS));
    let is_an_angle = |angle: &f64| (0.0..=180.0).contains(angle) && angle.fract() == 0.0;
    if !has("servo servos", words) || !is_a_sweep || !is_known || !numbers.iter().all(is_an_angle) {
        return None;
    }
    let (from, to) = match numbers.as_slice() {
        [] => (0, 180),
        [to] => (0, *to as u32),
        [from, to] => (from.min(*to) as u32, from.max(*to) as u32),
        _ => return None,
    };
    (from < to).then(|| Fixed::Sweep { from, to, is_quick: has("fast quickly", words) })
}

/// "Pulse the led at 500 hertz using pwm": how often a pin goes round, and which share of it it is on.
fn beat_in(words: &[String]) -> Option<Fixed> {
    const BEATS: &str = "pwm pulse pulses pulsing signal frequency hz hertz khz kilohertz square wave duty cycle percent output generate create give led light lamp blink flash put out with using use on at of a and";
    let at = words.iter().position(|word| is_in(word, "hz hertz khz kilohertz"))?;
    let value = number(words.get(at.checked_sub(1)?)?)?;
    let hertz = value * if is_in(&words[at], "khz kilohertz") { 1000.0 } else { 1.0 };
    let is_known = words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || is_in(word, SETS) || is_in(word, BEATS));
    let shares: Vec<f64> = words.iter().enumerate().filter(|(place, _)| *place + 1 != at).filter_map(|(_, word)| number(word)).collect();
    let percent = match shares.as_slice() {
        [] => 50.0,
        [share] if has("percent duty", words) => *share,
        _ => return None,
    };
    let is_so = has("pwm duty frequency square signal", words) && (10.0..=40_000.0).contains(&hertz) && hertz.fract() == 0.0 && (1.0..=99.0).contains(&percent) && percent.fract() == 0.0;
    (is_known && is_so).then(|| Fixed::Beat { hertz: hertz as u32, percent: percent as u32, is_light: has("led light lamp", words) })
}

/// "Rotate the stepper three full turns", "move the motor ten degrees to the left": a motor that knows how far it went.
fn stepper_in(words: &[String]) -> Option<Fixed> {
    const TURNS: &str = "turn turns rotation rotations revolution revolutions round rounds circle";
    const BACK: &str = "back backward backwards left counterclockwise anticlockwise reverse";
    const AROUND: &str = "stepper step steps motor motors 28byj 48 uln2003 full complete whole one single exactly precisely clockwise forward forwards ahead right slow slowly fast quickly speed degree \
        degrees go goes do does by continuous continuously forever moving turning spinning keep very another direction way steadily do nonstop";
    const GOES_ON: &str = "slow slowly fast quickly speed continuous continuously forever moving turning spinning keep nonstop";
    let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).collect();
    let is_known = words.iter().all(|word| number(word).is_some() || [ASK, SETS, TURNS, BACK, AROUND, ON].iter().any(|list| is_in(word, list)));
    let is_in_steps = has("step steps", words) && !numbers.is_empty();
    let is_a_stepper = has("stepper", words) || (has("motor", words) && !has("servo", words) && !numbers.is_empty() && has(&format!("degree degrees step steps {TURNS}"), words));
    // "Stepper speed" names a thing, and nothing to be done with it.
    let has_a_verb = has("turn turns turning move moves moving rotate rotates rotation spin spins spinning run runs drive drives go goes make makes keep start", words);
    if !is_known || !is_a_stepper || !has_a_verb || numbers.len() > 1 || has("percent off stop", words) {
        return None;
    }
    // "One full turn", "ten degrees". "Turn the stepper slowly" goes on.
    let is_in_degrees = has("degree degrees", words);
    let has_a_length = has("full complete whole", words) || words.windows(2).any(|pair| (number(&pair[0]).is_some() || pair[0] == "a") && is_in(&pair[1], TURNS));
    let degrees = match numbers.first() {
        Some(_) if is_in_steps => None,
        Some(many) if is_in_degrees => Some(*many),
        Some(many) if has_a_length => Some(many * 360.0),
        Some(_) => return None,
        None if has_a_length => Some(360.0),
        None if has(GOES_ON, words) || has("clockwise counterclockwise anticlockwise backward backwards reverse forward forwards", words) => None,
        None => return None,
    };
    // "Ten steps" are ten of the 4096 that make a turn.
    let steps = numbers.first().filter(|_| is_in_steps).copied();
    if degrees.or(steps).is_some_and(|many| !(1.0..=36_000.0).contains(&many)) {
        return None;
    }
    let whole = |many: Option<f64>| many.map(|many| many.round() as i32);
    Some(Fixed::Stepper { degrees: whole(degrees), steps: whole(steps), is_slow: has("slow slowly", words), is_back: has(BACK, words) })
}

/// "Run the stepper", with nothing said of how far: whether it goes slowly, and whether backward.
pub(super) fn stepper_that_goes_on(words: &[String]) -> Option<(bool, bool)> {
    let mut words = words.to_vec();
    words.push("keep".into());
    match stepper_in(&words)? {
        Fixed::Stepper { degrees: None, steps: None, is_slow, is_back } => Some((is_slow, is_back)),
        _ => None,
    }
}

fn fixed_of(words: &[String], has_a_pin: bool) -> Option<Fixed> {
    if let Some(motor) = motor_in(words) {
        return Some(motor);
    }
    let named = |list: &str| words.iter().any(|word| is_in(word, list));
    let knows = |lists: &[&str]| words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || is_in(word, SETS) || lists.iter().any(|list| is_in(word, list)));
    let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).filter(|value| *value != 1.0).collect();
    if numbers.len() > 1 {
        return None;
    }
    let is_set = named("set sets put turn turns make makes change changes switch run runs keep move moves rotate rotates point spin dim light drive drives");
    // "Half" and "full" are shares, "to 80" is one with percent or of a brightness.
    let share = numbers.first().copied().or_else(|| named("half").then_some(50.0)).or_else(|| named("full maximum max").then_some(100.0));
    let is_a_share = share.is_some_and(|share| (1.0..=100.0).contains(&share) && share.fract() == 0.0);
    if !is_set {
        return None;
    }
    if named("servo servos") {
        const SERVO: &str = "servo servos motor sg90 mg90 arm horn slowly mark position point spot";
        let degrees = numbers.first().filter(|degrees| (0.0..=180.0).contains(*degrees))?;
        return (knows(&[SERVO, "using pwm using by"]) && !named("percent half full")).then_some(Fixed::Servo(degrees.round() as u32));
    }
    if !named("led light lamp lights color colors rgb neopixel brightness") {
        return None;
    }
    if is_a_share && named("brightness bright dim percent half full intensity") {
        // "The green light at half" is an own one, for the light of the board has its color or all of them.
        let is_own = has_a_pin || has("external own", words) || has(COLOR, words);
        return knows(&["led light lamp onboard board rgb neopixel dim external own", COLOR]).then(|| Fixed::Brightness { percent: share.unwrap_or(100.0) as u32, is_own });
    }
    if numbers.is_empty() && !named("half full off") && !has_a_pin {
        let at = pieces().color.iter().position(|color| is_said(&color.ways, words))?;
        let color = &pieces().color[at];
        // "The red led" is a lamp that is red, and "the led red" is what it shall become. "Make a warm light" wants one.
        let last = |list: &str| words.iter().rposition(|word| belongs(word, list, ""));
        let first = words.iter().position(|word| belongs(word, &color.ways, ""));
        let wants_one = first.and_then(|at| at.checked_sub(1)).is_some_and(|at| is_in(&words[at], "a some")) && has("light", words);
        if !named("color colors") && !wants_one && last(&color.ways) < last("led light lamp lights neopixel rgb") {
            return None;
        }
        return words.iter().all(|word| is_in(word, ASK) || is_in(word, SETS) || is_in(word, "led light lamp lights color colors rgb neopixel onboard shine shines glow glows go goes solid just") || is_in(word, IN_A_HOUSE) || belongs(word, &color.ways, "")).then_some(Fixed::Color(at));
    }
    None
}

/// "Run the motor backwards for 3 seconds", "spin the fan slowly", "motor at half speed": a direction, a speed or both have to
/// be said, for a motor that only runs hangs on a relay as well.
fn motor_in(words: &[String]) -> Option<Fixed> {
    const MOTOR: &str = "motor motors fan dc small wheel wheels";
    const MOVES: &str = "run runs move moves turn turns spin spins drive drives rotate rotates go goes set sets make keep start starts put pulse pulses";
    const AHEAD: &str = "forward forwards ahead clockwise right";
    const BACK: &str = "backward backwards back reverse reversed counterclockwise anticlockwise left";
    const SLOW: &str = "slow slowly slower";
    const FAST: &str = "fast quickly faster";
    const SHARES: &str = "percent half full maximum max speed power very really at to of in the direction";
    // "Spin one way" is forward.
    let mut words: Vec<String> = words.to_vec();
    if let Some(at) = words.windows(2).position(|pair| pair[0] == "one" && is_in(&pair[1], "way direction")) {
        words.drain(at..at + 2);
        words.push("forward".into());
    }
    let times = take_times(&mut words)?;
    let has_other_times = times.every.is_some() || times.after.is_some() || times.count.is_some();
    let named = |list: &str| words.iter().any(|word| is_in(word, list));
    let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).filter(|value| *value != 1.0).collect();
    let is_known = words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || [MOTOR, MOVES, AHEAD, BACK, SLOW, FAST, SHARES].iter().any(|list| is_in(word, list)));
    if !named("motor motors fan wheel wheels") || !named(MOVES) || !is_known || has_other_times || numbers.len() > 1 || named("servo stepper") {
        return None;
    }
    // "Forward and backward" is two wishes, and has a note of its own. "The motor runs backwards" tells of a fault.
    let tells = words.first().is_some_and(|first| is_in(first, "the it")) && named("runs moves turns spins drives rotates goes starts");
    // Wheels that turn left are a robot that takes a bend, and that is a thing for two motors.
    let takes_a_bend = named("wheel wheels") && named("left right");
    if (named(AHEAD) && named(BACK)) || (named(SLOW) && named(FAST)) || tells || takes_a_bend {
        return None;
    }
    let share = match numbers.first() {
        // "Run the motor at 50" may be anything, and "at 50 percent" is not.
        Some(share) if named("percent") && (1.0..=100.0).contains(share) => Some(share.round() as i32),
        Some(_) => return None,
        None if named("half") => Some(50),
        None if named("full maximum max") => Some(100),
        None if named(SLOW) => Some(35),
        None if named(FAST) => Some(100),
        None => None,
    };
    if share.is_none() && !named(AHEAD) && !named(BACK) {
        return None;
    }
    let percent = share.unwrap_or(70);
    Some(Fixed::Motor { is_a_fan: named("fan"), percent: if named(BACK) { -percent } else { percent }, lasts: times.lasts })
}

pub(super) fn fixed_made(fixed: Fixed, pin: Option<u8>, draft: &mut Draft) -> Made {
    const BOARD_LIGHT: &str = "The light is the one on the board.";
    let (title, code, lesson) = match fixed {
        Fixed::Color(at) => {
            let color = &pieces().color[at];
            draft.say(&format!("{BOARD_LIGHT} Where it has no colors, it only goes on. The numbers are red, green and blue, each from 0 to 255."));
            (format!("The light in {}", color.name), format!("board.led.color({}, {}, {});  // red, green, blue", color.red, color.green, color.blue), "the-light")
        }
        Fixed::Brightness { percent, is_own } => {
            const EYE: &str = "The eye takes little for a lot: 20 looks about half as bright as 100.";
            if is_own {
                draft.take_at("let mut lamp = Light::at({1});", "LED", "LED", false, &[], pin);
                draft.say(EYE);
                (format!("The LED at {percent} percent"), format!("lamp.brightness({percent});  // from 0 to 100"), "pwm")
            } else {
                draft.say(&format!("{BOARD_LIGHT} {EYE}"));
                (format!("The light at {percent} percent"), format!("board.led.brightness({percent});  // from 0 to 100"), "pwm")
            }
        }
        Fixed::Sweep { from, to, is_quick } => {
            draft.take_at("let mut servo = Servo::new({1});", "servo", "servo", false, &[], pin);
            // A pulse takes 20 ms, so a quick one goes more than one degree at a time.
            let sweep = turns::sweep_of(from, to, if is_quick { 4 } else { 20 });
            (format!("The servo sweeps from {from} to {to} degrees"), format!("loop {{\n{}}}", moved_in(&sweep, 1)), "a-servo")
        }
        Fixed::Beat { hertz, percent, is_light } => {
            let part = if is_light { "LED" } else { "" };
            draft.take_at("let mut output = Pwm::at({1});", part, part, false, &[], pin);
            if percent == 50 {
                draft.say("Which share of each round it is on you did not say: half of it stands here.");
            }
            draft.say("The chip goes on with it by itself. Above some 60 rounds a second the eye sees no blinking, only a light that is less bright.");
            (format!("A pin at {hertz} hertz"), format!("output.hertz({hertz});  // rounds a second\noutput.percent({percent});  // the share of each round that it is on"), "part-of-the-time")
        }
        Fixed::Servo(degrees) => {
            draft.take_at("let mut servo = Servo::new({1});", "servo", "servo", false, &[], pin);
            draft.say("The second number is for how many milliseconds it is held there, which is the time it has to get there.");
            (format!("The servo at {degrees} degrees"), format!("servo.turn_to({degrees}, 500);"), "a-servo")
        }
        Fixed::Stepper { degrees, steps, is_slow, is_back } => {
            draft.take("let mut stepper = Stepper::new([PIN_A, PIN_B, PIN_C, PIN_D]);", "stepper motor", "", false);
            let way = if is_back { "-" } else { "" };
            if let Some(degrees) = degrees {
                draft.say("With a minus sign it turns the other way.");
                let title = if degrees % 360 == 0 {
                    format!("The stepper makes {} turns", degrees / 360).replace("makes 1 turns", "makes one turn")
                } else {
                    format!("The stepper turns by {degrees} degrees")
                };
                (title, format!("stepper.turn({way}{degrees});\nstepper.release();  // off, so that it stays cool"), "a-stepper-motor")
            } else if let Some(steps) = steps {
                let pace = if is_slow { 5000 } else { 1200 };
                draft.say("The usual small one, the 28BYJ-48, makes a whole turn in 4096 of these steps, so ten of them are hardly seen. The second number is how many microseconds a step takes. With a minus sign it turns the other way.");
                let title = format!("The stepper makes {steps} steps");
                (title, format!("stepper.step({way}{steps}, {pace});\nstepper.release();  // off, so that it stays cool"), "a-stepper-motor")
            } else {
                let step = if is_slow { 5000 } else { 1200 };
                draft.say(&format!("Each step takes {step} microseconds: a larger number is slower, and below 900 this motor only hums. With a minus sign it turns the other way."));
                (format!("The stepper turns on and on{}", if is_slow { ", slowly" } else { "" }), format!("loop {{\n    stepper.step({way}8, {step});\n}}"), "a-stepper-motor")
            }
        }
        Fixed::Motor { is_a_fan, percent, lasts } => {
            let name = if is_a_fan { "fan" } else { "motor" };
            draft.take(&format!("let mut {name} = Motor::new({{1}}, {{2}});"), "L298N", "driver", false);
            draft.say("Below 30 or so a small motor often only hums. If it turns the wrong way, swap its two wires.");
            let speed = format!("{name}.speed({percent});  // from -100 to 100: below 0 it turns the other way");
            let lines = [speed, lasts.map(wait).unwrap_or_default(), if lasts.is_some() { format!("{name}.stop();") } else { String::new() }];
            let way = if percent < 0 { " backwards" } else { "" };
            let length = lasts.map(|lasts| format!(" for {}", as_said(lasts))).unwrap_or_default();
            (format!("The {name} at {} percent{way}{length}", percent.abs()), joined(&lines), "a-dc-motor")
        }
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Made { title, voice: "wish-set", code: lines.join("\n"), lesson }
}

/// One program for every pair and for every kind of a fixed value, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let mut programs = Vec::new();
    for input in &pieces().input {
        for output in &pieces().output {
            let made = follow_made(input, output, &mut Draft::on(on));
            programs.push((format!("{} sets {}", input.name, output.name), made.code));
        }
    }
    for (name, fixed) in [
        ("a color", Fixed::Color(0)),
        ("a brightness", Fixed::Brightness { percent: 80, is_own: false }),
        ("a brightness of an own light", Fixed::Brightness { percent: 80, is_own: true }),
        ("an angle", Fixed::Servo(90)),
        ("a sweep", Fixed::Sweep { from: 0, to: 90, is_quick: false }),
        ("a sweep that does not begin at 0", Fixed::Sweep { from: 45, to: 135, is_quick: true }),
        ("a beat", Fixed::Beat { hertz: 500, percent: 50, is_light: true }),
        ("a speed", Fixed::Motor { is_a_fan: true, percent: 50, lasts: None }),
        ("a speed for a while", Fixed::Motor { is_a_fan: false, percent: -70, lasts: Some(3000) }),
        ("a turn of a stepper", Fixed::Stepper { degrees: Some(360), steps: None, is_slow: false, is_back: true }),
        ("steps of a stepper", Fixed::Stepper { degrees: None, steps: Some(200), is_slow: false, is_back: false }),
        ("a stepper that goes on", Fixed::Stepper { degrees: None, steps: None, is_slow: true, is_back: false }),
    ] {
        programs.push((format!("set {name}"), fixed_made(fixed, None, &mut Draft::on(on)).code));
    }
    programs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<Answer> {
        answer(question, boards::find("esp32-c3-supermini").unwrap())
    }

    #[test]
    fn one_thing_follows_another() {
        for (question, title, pieces) in [
            ("control motor speed with a knob", "The knob sets how fast the motor turns", &["board.analog(ANALOG)", "motor.speed(amount as i32 / 10);"][..]),
            ("set the led brightness with joystick", "The joystick sets how bright the light is", &["board.led.brightness(amount / 10);"][..]),
            ("map joystick to motor speed", "The joystick sets how fast the motor turns", &["(amount as i32 - 500) / 5"][..]),
            ("move the servo based on joystick input", "The joystick sets where the servo stands", &["servo.turn_to(amount * 180 / 1000, 20);"][..]),
            ("use the knob to pick led color", "The knob sets the color of the light", &["board.led.color(red, 0, 255 - red);"][..]),
            ("turn the knob to set the blink speed", "The knob sets how fast the light blinks", &["wait_ms(1050 - amount);"][..]),
            ("change the pitch of the buzzer with the distance", "The distance sets how high the tone is", &["Ultrasonic::new(PIN_A, PIN_B)", "Buzzer::new(PIN_C)"][..]),
            ("fan speed based on temperature", "The temperature sets how fast the motor turns", &["Dht::dht22(PIN_A)", "Motor::new(PIN_B, PIN_C)"][..]),
            ("make the light brighter when my hand comes closer", "The distance sets how bright the light is", &["scale(distance as i32, (5, 50), (1000, 0))"][..]),
            ("make the fan go faster when it is hot", "The temperature sets how fast the motor turns", &["motor.speed(amount as i32 / 10);"][..]),
            ("make the tone go up when i turn the knob", "The knob sets how high the tone is", &["buzzer.tone(200 + amount * 2, 50);"][..]),
            ("make the led brightness follow the knob", "The knob sets how bright the light is", &["knob.kilo()"][..]),
            ("speed up the motor when i turn the knob", "The knob sets how fast the motor turns", &["motor.speed("][..]),
            ("connect a pot to dim the main light", "The knob sets how bright the light is", &["board.led.brightness(amount / 10);"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
        }
        for question in ["why does the servo shake with the knob", "how does a knob work", "read the knob", "knob and joystick", "turn on the led with the knob when it is dark", "is the servo speed set by the knob"] {
            assert!(on(question).is_none_or(|told| !told.title.contains(" sets ")), "{question}");
        }
    }

    #[test]
    fn a_thing_is_set_once() {
        for (question, title, piece) in [
            ("set led brightness to eighty percent", "The light at 80 percent", "board.led.brightness(80);"),
            ("change the color to blue", "The light in blue", "board.led.color(0, 0, 255);"),
            ("change the light to blue", "The light in blue", "board.led.color(0, 0, 255);"),
            ("make the led light blue", "The light in light blue", "board.led.color(40, 160, 255);"),
            ("make the led warm white", "The light in warm white", "board.led.color(255, 150, 60);"),
            ("move the servo to ninety degrees", "The servo at 90 degrees", "servo.turn_to(90, 500);"),
            ("turn the servo to forty five degrees", "The servo at 45 degrees", "servo.turn_to(45, 500);"),
            ("set the dc motor speed to half power", "The motor at 50 percent", "motor.speed(50);"),
            ("please keep the fan at half speed", "The fan at 50 percent", "fan.speed(50);"),
            ("make the dc motor go backward for three seconds", "The motor at 70 percent backwards for 3 seconds", "motor.speed(-70);  // from -100 to 100: below 0 it turns the other way\nwait_ms(3000);\nmotor.stop();"),
            ("spin the dc motor forward slowly", "The motor at 35 percent", "motor.speed(35);"),
            // Round 24: what the sealed wishes asked for.
            ("sweep the servo motor from zero to ninety degrees", "The servo sweeps from 0 to 90 degrees", "for angle in (0..=90).chain((0..90).rev()) {\n        servo.turn_to(angle, 20);"),
            ("make the servo turn back and forth fast", "The servo sweeps fast from 0 to 180 degrees", ".rev()).step_by(5) {"),
            ("drive the servo motor to ninety degrees", "The servo at 90 degrees", "servo.turn_to(90, 500);"),
            ("move servo on pin 7 to 90", "The servo at 90 degrees", "Servo::new(7)"),
            ("pulse the led at 500 hertz using pwm", "A pin at 500 hertz", "output.hertz(500);"),
            ("move the stepper motor ten steps", "The stepper makes 10 steps", "stepper.step(10, 1200);"),
            ("move the motor back 200 steps slowly", "The stepper makes 200 steps", "stepper.step(-200, 5000);"),
            ("set the brightness of the green light to half", "The LED at 50 percent", "lamp.brightness(50);"),
            ("make a warm light for my desk", "The light in warm white", "board.led.color(255, 150, 60);"),
            ("turn on the red led", "The LED goes on", "let mut lamp = Light::at(PIN_A);\nlamp.on();"),
            ("make the red led glow", "The LED goes on", "lamp.on();"),
            ("run the motor", "The motor runs", "motor.high();"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.more.contains(piece), "{question}: {}", told.more);
        }
        for question in ["the led is red", "the light is always full brightness", "help me with the blue light", "why is the light red", "what does the red light mean", "set the baud rate to 9600", "red led", "turn on the light", "make the led go off", "set the time to 12", "why does the motor run slowly", "the motor runs backwards"] {
            assert!(on(question).is_none(), "{question}: {:?}", on(question).map(|told| told.title));
        }
    }

    #[test]
    fn every_input_goes_with_every_output() {
        for input in &pieces().input {
            assert!(wires::parts().find(&input.part).is_some(), "{}: no card {}", input.name, input.part);
            assert!(crate::lessons::find(&input.lesson).is_some(), "{}: no lesson {}", input.name, input.lesson);
        }
        for output in &pieces().output {
            assert!(output.part.is_empty() || wires::parts().find(&output.part).is_some(), "{}: no card {}", output.name, output.part);
        }
        for (_, lesson) in [("color", "the-light"), ("brightness", "pwm"), ("servo", "a-servo"), ("motor", "a-dc-motor")] {
            assert!(crate::lessons::find(lesson).is_some(), "no lesson {lesson}");
        }
    }
}
