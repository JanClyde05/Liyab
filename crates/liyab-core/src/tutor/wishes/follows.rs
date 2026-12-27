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
    setup: String,
    read: String,
    /// The middle is standing still, and each side of it a direction.
    #[serde(default)]
    has_a_middle: bool,
    #[serde(default)]
    look: u32,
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
    name: String,
    ways: String,
    red: u8,
    green: u8,
    blue: u8,
}

/// Words that join the two and say nothing of their own.
const JOINS: &str = "to with using use uses used by from based on via of off the value values position input reading readings read reads setting settings level \
    control controls controlled controlling set sets setting change changes changing adjust adjusts adjusting regulate map maps mapped mapping move moves moving \
    rotate rotates turn turns turning follow follows following depend depends depending vary varies varying according match matches matching decide decides \
    then and up down it its pin analog power strength real time live smoothly smooth make makes pick picks select choose drive drives direct steer \
    glow glows light lights lit get gets goes go come comes more less i";

/// An input and an output, where every word of the wish is known.
pub(super) fn follows_in(question: &str) -> Option<(&'static Input, &'static Output)> {
    // "Make the light brighter when my hand comes closer": the more of the one, the more of the other.
    const MORE: &str = "brighter dimmer faster slower louder quieter higher lower";
    let said = words_in(question);
    let is_more = has(MORE, &said) || (has("up down", &said) && has("go goes", &said));
    let words = plain_words(&if is_more { question.to_lowercase().replace(" when ", " with ").replace(" as ", " with ") } else { question.to_string() })?;
    if words.iter().any(|word| number(word).is_some_and(|value| value > 1.0)) {
        return None;
    }
    let pieces = pieces();
    let input = pieces.input.iter().find(|input| is_said(&input.ways, &words))?;
    // "The motor gets hot" is a complaint. "Faster when it is hot" is a wish, and so is the temperature by its name.
    if input.name == "the temperature" && !is_more && !has("temperature temp", &words) {
        return None;
    }
    let output = pieces.output.iter().find(|output| {
        // What the input is called says nothing of the output: a light sensor is no light.
        let rest: Vec<String> = words.iter().filter(|word| !belongs(word, &input.ways, &input.beside)).cloned().collect();
        is_said(&output.ways, &rest)
            && words.iter().all(|word| is_in(word, ASK) || is_in(word, JOINS) || belongs(word, &input.ways, &input.beside) || belongs(word, &output.ways, &output.beside))
    })?;
    Some((input, output))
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
    draft.take_with(&input.setup, &input.part, &input.short, false, &input.legs);
    draft.take(&output.setup, &output.part, &output.short, false);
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
    Brightness(u32),
    Servo(u32),
    /// A motor, or a fan that hangs on one, in percent: below 0 it turns the other way. And for how many milliseconds.
    Motor { is_a_fan: bool, percent: i32, lasts: Option<u32> },
}

/// Words that a thing is set with.
const SETS: &str = "set sets put turn turns make makes change changes switch run runs keep move moves rotate rotates point spin dim bring to at the in into on of a \
    level value speed brightness bright intensity power position angle now only one it percent degrees degree full half maximum max strength light led";

/// What is to be set, and to what, where every word of it is known.
pub(super) fn fixed_in(question: &str) -> Option<Fixed> {
    // "Keep the fan at half speed" is an order, and "it keeps turning" is none.
    let question = question.to_lowercase();
    let words = plain_words(&if question.contains(" at ") { question.replacen("keep ", "set ", 1) } else { question })?;
    if let Some(motor) = motor_in(&words) {
        return Some(motor);
    }
    let named = |list: &str| words.iter().any(|word| is_in(word, list));
    let knows = |lists: &[&str]| words.iter().all(|word| number(word).is_some() || is_in(word, ASK) || is_in(word, SETS) || lists.iter().any(|list| is_in(word, list)));
    let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).filter(|value| *value != 1.0).collect();
    if numbers.len() > 1 {
        return None;
    }
    let is_set = named("set sets put turn turns make makes change changes switch run runs keep move moves rotate rotates point spin dim light");
    // "Half" and "full" are shares, "to 80" is one with percent or of a brightness.
    let share = numbers.first().copied().or_else(|| named("half").then_some(50.0)).or_else(|| named("full maximum max").then_some(100.0));
    let is_a_share = share.is_some_and(|share| (1.0..=100.0).contains(&share) && share.fract() == 0.0);
    if !is_set {
        return None;
    }
    if named("servo servos") {
        const SERVO: &str = "servo servos motor sg90 mg90 arm horn slowly";
        let degrees = numbers.first().filter(|degrees| (0.0..=180.0).contains(*degrees))?;
        return (knows(&[SERVO]) && !named("percent half full")).then_some(Fixed::Servo(degrees.round() as u32));
    }
    if !named("led light lamp lights color colors rgb neopixel brightness") {
        return None;
    }
    if is_a_share && named("brightness bright dim percent half full intensity") {
        return knows(&["led light lamp onboard board rgb neopixel dim"]).then(|| Fixed::Brightness(share.unwrap_or(100.0) as u32));
    }
    if numbers.is_empty() && !named("half full off") {
        let at = pieces().color.iter().position(|color| is_said(&color.ways, &words))?;
        let color = &pieces().color[at];
        // "The red led" is a lamp that is red, and "the led red" is what it shall become.
        let last = |list: &str| words.iter().rposition(|word| belongs(word, list, ""));
        if !named("color colors") && last(&color.ways) < last("led light lamp lights neopixel rgb") {
            return None;
        }
        return words.iter().all(|word| is_in(word, ASK) || is_in(word, SETS) || is_in(word, "led light lamp lights color colors rgb neopixel onboard shine shines glow glows go goes solid just") || belongs(word, &color.ways, "")).then_some(Fixed::Color(at));
    }
    None
}

/// "Run the motor backwards for 3 seconds", "spin the fan slowly", "motor at half speed": a direction, a speed or both have to
/// be said, for a motor that only runs hangs on a relay as well.
fn motor_in(words: &[String]) -> Option<Fixed> {
    const MOTOR: &str = "motor motors fan dc small wheel wheels";
    const MOVES: &str = "run runs move moves turn turns spin spins drive drives rotate rotates go goes set sets make keep start starts put";
    const AHEAD: &str = "forward forwards ahead clockwise";
    const BACK: &str = "backward backwards back reverse reversed counterclockwise anticlockwise";
    const SLOW: &str = "slow slowly slower";
    const FAST: &str = "fast quickly faster";
    const SHARES: &str = "percent half full maximum max speed power very really at to of in the direction";
    let mut words = words.to_vec();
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
    if (named(AHEAD) && named(BACK)) || (named(SLOW) && named(FAST)) || tells {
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

pub(super) fn fixed_made(fixed: Fixed, draft: &mut Draft) -> Made {
    const BOARD_LIGHT: &str = "The light is the one on the board.";
    let (title, code, lesson) = match fixed {
        Fixed::Color(at) => {
            let color = &pieces().color[at];
            draft.say(&format!("{BOARD_LIGHT} Where it has no colors, it only goes on. The numbers are red, green and blue, each from 0 to 255."));
            (format!("The light in {}", color.name), format!("board.led.color({}, {}, {});  // red, green, blue", color.red, color.green, color.blue), "the-light")
        }
        Fixed::Brightness(percent) => {
            draft.say(&format!("{BOARD_LIGHT} The eye takes little for a lot: 20 looks about half as bright as 100."));
            (format!("The light at {percent} percent"), format!("board.led.brightness({percent});  // from 0 to 100"), "pwm")
        }
        Fixed::Servo(degrees) => {
            draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
            draft.say("The second number is for how many milliseconds it is held there, which is the time it has to get there.");
            (format!("The servo at {degrees} degrees"), format!("servo.turn_to({degrees}, 500);"), "a-servo")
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
pub(super) fn every_kind() -> Vec<(String, String)> {
    let mut programs = Vec::new();
    for input in &pieces().input {
        for output in &pieces().output {
            let made = follow_made(input, output, &mut Draft::default());
            programs.push((format!("{} sets {}", input.name, output.name), made.code));
        }
    }
    for (name, fixed) in [
        ("a color", Fixed::Color(0)),
        ("a brightness", Fixed::Brightness(80)),
        ("an angle", Fixed::Servo(90)),
        ("a speed", Fixed::Motor { is_a_fan: true, percent: 50, lasts: None }),
        ("a speed for a while", Fixed::Motor { is_a_fan: false, percent: -70, lasts: Some(3000) }),
    ] {
        programs.push((format!("set {name}"), fixed_made(fixed, &mut Draft::default()).code));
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
            ("turn the knob to set the blink speed", "The knob sets how fast the light blinks", &["wait_ms(50 + amount);"][..]),
            ("change the pitch of the buzzer with the distance", "The distance sets how high the tone is", &["Ultrasonic::new(PIN_A, PIN_B)", "Buzzer::new(PIN_C)"][..]),
            ("fan speed based on temperature", "The temperature sets how fast the motor turns", &["Dht::dht22(PIN_A)", "Motor::new(PIN_B, PIN_C)"][..]),
            ("make the light brighter when my hand comes closer", "The distance sets how bright the light is", &["scale(distance as i32, (5, 50), (1000, 0))"][..]),
            ("make the fan go faster when it is hot", "The temperature sets how fast the motor turns", &["motor.speed(amount as i32 / 10);"][..]),
            ("make the tone go up when i turn the knob", "The knob sets how high the tone is", &["buzzer.tone(200 + amount * 2, 50);"][..]),
            ("make the led brightness follow the knob", "The knob sets how bright the light is", &["knob.kilo()"][..]),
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
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.more.contains(piece), "{question}: {}", told.more);
        }
        for question in ["the led is red", "the light is always full brightness", "help me with the blue light", "turn on the red led", "make the red led glow", "why is the light red", "what does the red light mean", "set the baud rate to 9600", "red led", "turn on the light", "make the led go off", "set the time to 12", "run the motor", "run the motor forward and backward", "why does the motor run slowly", "the motor runs backwards"] {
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
