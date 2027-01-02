//! Several of the same by hand, and what is typed: "two servos with two knobs", "a joystick for two servos", "turn the servo left with one
//! button and right with the other", "count down from 500 with a button", "four buttons and four texts on the LCD", "show what I type on
//! the OLED", "one text for 1 and another one for 2", "the relay on when I send 1 and off when I send 0".
//!
//! Round 30, 1 January 2027. Each of these is a title that somebody wrote in a forum, or near to one, and for none of them was there a
//! program. As everywhere, what was understood stands in the title.

use super::*;

const BUTTONS: &str = "button buttons pushbutton pushbuttons push press presses pressed pressing key keys switch switches click tact";
const SERVOS: &str = "servo servos sg90 mg90s mg995 mg996r motor motors arm angle angles degree degrees position positions move moves moving turn turns rotate rotates";
const KNOBS: &str = "knob knobs potentiometer potentiometers pot pots dial dials analog value values";
const LAMPS: &str = "led leds light lights lamp lamps rgb";
/// Words that join such a wish and say nothing of their own.
const AROUND: &str = "with using use by from and then to at on off in of for when while if is are it its them their the a an each every one two three four another other second first different both control controls controlling \
    controlled individually independently separately independent individual own same time single program code write make simple basic via through different certain specific respective corresponding";
const DISPLAYS: &str = "lcd oled display displays displaying screen ssd1306 1602 16x2 i2c 0.96 inch text texts message messages word words string strings show shows showing print prints printing write writes writing put";
const TYPES: &str = "serial monitor type types typed typing send sends sent sending enter input receive received receives receiving incoming entire computer pc keyboard command commands character characters char letter letters \
    data string line based port";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Hand {
    /// Each button has a light of its own, or a relay.
    ButtonsAndLights { many: usize, is_a_relay: bool },
    /// Each of two buttons opens and shuts a servo.
    ButtonsAndServos,
    /// Each button sends the servo to an angle.
    ButtonsAndAngles { angles: Vec<u32> },
    /// One button for each way, as long as it is held.
    LeftAndRight,
    ButtonsAndTexts { many: usize, place: usize },
    /// A count with a button for each way, or with one that only takes away.
    Count { from: i32, has_both: bool, place: Option<usize> },
    KnobsAndServos,
    /// A joystick for two servos, one for each axis.
    StickAndServos,
    /// The tilt of a board for two servos.
    TiltAndServos,
    /// Two knobs mix red and blue.
    KnobsAndColor,
    KnobAndTexts { place: usize },
    /// "The servo at certain places when the knob shows certain values."
    KnobAndPlaces,
    /// A press shows the text, and the next one takes it away.
    ShownByAPress { place: usize },
    TypedText { place: usize },
    TypedTexts { place: usize, one: String, other: String },
    /// A number that is typed, on the four digits.
    TypedNumber { place: usize },
    /// Each press goes on to the next way to shine: on, slowly, fast, off.
    WaysToShine,
    /// Each press makes the light brighter, and behind full it is dark again.
    BrighterByAPress,
    /// "23 \u{b0}C" on a display.
    DegreeSign { place: usize, number: i32 },
    /// The servo goes to and fro, and two buttons make it faster and slower.
    ServoSpeed,
    /// How many turns a minute: the pulses of a sensor at the wheel, counted for a second.
    TurnsAMinute { place: Option<usize> },
    /// One word switches it on, and another one off.
    TypedSwitch { thing: &'static str, on: String, off: String },
    TypedAngles { one: String, other: String },
}

/// How many of a thing are named: "two buttons", "4 different buttons", "buttons".
pub(super) fn many_of(words: &[String], ways: &str) -> usize {
    let counted = words.iter().enumerate().find_map(|(at, word)| {
        let many = number(word).filter(|many| (1.0..=8.0).contains(many) && many.fract() == 0.0)?;
        let behind = words[at + 1..].iter().take(3).position(|next| is_in(next, ways))?;
        let between = &words[at + 1..at + 1 + behind];
        between.iter().all(|word| is_in(word, "different push small own separate touch limit") || is_in(word, COLOR)).then_some(many as usize)
    });
    counted.unwrap_or_else(|| usize::from(has(ways, words)) + usize::from(words.iter().any(|word| is_in(word, ways) && word.ends_with('s'))))
}

/// "Relay 1, relay 2 and relay 3", "LED 1 and 2": how many are told apart by their numbers.
pub(super) fn numbered(words: &[String], ways: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let is_one = |before: usize| at >= before && is_in(&words[at - before], ways);
        let goes_on = at >= 3 && is_in(&words[at - 1], "and to") && number(&words[at - 2]).is_some() && is_in(&words[at - 3], ways);
        let many = number(word).filter(|many| (is_one(1) || goes_on) && (1.0..=8.0).contains(many) && many.fract() == 0.0);
        if let Some(many) = many.map(|many| many as u32).filter(|many| !seen.contains(many)) {
            seen.push(many);
        }
    }
    seen.len()
}

/// The two things that are typed, where the words name them: "1" and "0", "a" and "b".
fn two_typed(said: &str) -> Option<(String, String)> {
    let words: Vec<&str> = said.split_whitespace().collect();
    let is_one = |word: &str| (word.len() == 1 && word.chars().all(|sign| sign.is_ascii_alphanumeric())) && !matches!(word, "i" | "a") || matches!(word, "on" | "off" | "open" | "close");
    let behind = |at: usize| words.get(at + 1).filter(|word| is_one(word) || (at > 0 && is_in(words[at], "character letter key") && word.len() == 1));
    let mut found: Vec<String> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        if is_in(word, "send type enter press receive input get character letter key is") {
            if let Some(typed) = behind(at).filter(|typed| !found.iter().any(|found| found == *typed)) {
                found.push(typed.to_string());
            }
        }
    }
    (found.len() == 2).then(|| (found.remove(0), found.remove(0)))
}

/// "When I send '1'": the marks around a letter or a number say that it is one, and say no more.
fn without_small_marks(question: &str) -> String {
    const MARKS: [char; 6] = ['\'', '"', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}'];
    let signs: Vec<char> = question.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < signs.len() {
        let length = (1..=3).find(|length| MARKS.contains(&signs[at]) && signs.get(at + length + 1).is_some_and(|sign| MARKS.contains(sign)) && signs[at + 1..=at + length].iter().all(char::is_ascii_alphanumeric));
        if let Some(length) = length {
            out.extend(&signs[at + 1..=at + length]);
            at += length + 2;
        } else {
            out.push(signs[at]);
            at += 1;
        }
    }
    out
}

pub(super) fn hand_in(question: &str) -> Option<Hand> {
    // "Show what I type": the what is the text itself, and nothing is asked.
    let question = &*without_small_marks(question).to_lowercase().replace("what i type", "the text i type").replace("whatever i type", "the text i type");
    if question.len() > 200 || question.contains(['`', '{', '=']) {
        return None;
    }
    let words = words_in(question);
    if words.len() > 36 || heard::is_no_order(&words) || has("stepper steppers strip neopixel neopixels ws2812 ws2812b matrix remote", &words) {
        return None;
    }
    let said = format!(" {} ", words.join(" "));
    let says = |ways: &[&str]| ways.iter().any(|way| said.contains(way));
    let found = |hand: Hand, more: &[&str]| {
        let is_known = |word: &String| number(word).is_some() || [ASK, SMALL, AROUND].iter().chain(more).any(|list| is_in(word, list));
        let strange: Vec<&String> = words.iter().filter(|word| !is_known(word)).collect();
        // A part that is named and is not in the program would be half of the wish.
        (strange.len() <= 2 && !strange.iter().any(|word| heard::is_a_part(word))).then_some(hand)
    };
    let on_digits = pieces().place.iter().position(|place| place.part == "TM1637" && is_said(&place.ways, &words));
    let place = on_digits.or_else(|| screens::place_in(&words));
    let has_a_servo = has("servo servos sg90 mg90s mg995 mg996r", &words);
    let buttons = many_of(&words, "button buttons pushbutton pushbuttons");
    let has_both_ways = says(&[" one button ", " another button ", " other button ", " 1 button and another ", " with one and "]) && has("other another second", &words) || buttons == 2;
    let servos = many_of(&words, "servo servos");
    // What is typed. "The serial monitor" beside "print" is where something is shown.
    let is_typed = (has("serial", &words) && !has("print prints", &words)) || (has("type types typed typing", &words) && has("i you", &words)) || says(&[" user input ", " based on characters ", " character from "]);
    // "The speed of a motor on the LCD with an encoder": pulses are counted.
    let is_measured = has("tachometer", &words) || (has("rpm", &words) && has("measure measuring measurement print display show counter sensor encoder hall", &words));
    let is_a_speed = is_measured || (has("speed", &words) && has("measure measuring measurement print display show", &words) && has("encoder hall", &words));
    if is_a_speed && has("motor motors fan wheel", &words) && !has("stepper potentiometer knob button", &words) {
        return found(Hand::TurnsAMinute { place }, &[DISPLAYS, SERVOS, "rpm tachometer speed measure measuring measurement dc fan wheel rotary encoder hall effect sensor magnet a3144 serial monitor revolutions per minute"]);
    }
    // "Send a number over serial and print it on the LCD": here "print" is what the display does.
    let comes_to_a_display = place.is_some() && has("serial", &words) && has("send sends sending sent receive receives receiving received incoming", &words) && !says(&[" and the serial monitor ", " and serial monitor ", " to the serial monitor ", " to serial monitor "]);
    let is_typed = is_typed || comes_to_a_display;
    if is_typed && !has("button buttons knob potentiometer joystick", &words) {
        let two = two_typed(&said);
        if let Some(place) = place {
            if let Some((one, other)) = two {
                return found(Hand::TypedTexts { place, one, other }, &[TYPES, DISPLAYS, "1 2"]);
            }
            // "Show the distance on the OLED and the serial monitor" shows a number, and nothing is typed.
            let is_what_comes = (has("type types typed typing incoming input inputs string strings receive received receives text message messages data sent send control controlling", &words) || comes_to_a_display) && !has("sensor sensors temperature humidity distance", &words) && (comes_to_a_display || !has("value values", &words));
            if pieces().place[place].part == "TM1637" {
                return found(Hand::TypedNumber { place }, &[TYPES, DISPLAYS, "user digit digits segment 7 4 tm1637 number numbers value values"]);
            }
            return is_what_comes.then(|| found(Hand::TypedText { place }, &[TYPES, DISPLAYS, "sending receiving number numbers integer integers value values port via over"])).flatten();
        }
        if has_a_servo {
            let two = two.or_else(|| has("character characters char letter letters", &words).then(|| ("a".to_string(), "b".to_string())))?;
            return found(Hand::TypedAngles { one: two.0, other: two.1 }, &[TYPES, SERVOS]);
        }
        const SWITCHED: [(&str, &str); 8] = [("relay relays", "relay"), ("pump", "pump"), ("fan", "fan"), ("valve solenoid", "valve"), ("heater", "heater"), ("buzzer", "buzzer"), ("motor", "motor"), (LAMPS, "light")];
        let thing = SWITCHED.iter().find(|(ways, _)| has(ways, &words)).map(|(_, thing)| *thing)?;
        // "Turn on the led when i type on" is a wish with one word, and `commands.rs` has it.
        let (one, other) = two.filter(|_| has("on", &words) && has("off", &words))?;
        // The first one that is typed goes with what was said first.
        let first_is_on = said.find(" on ").unwrap_or(usize::MAX) < said.find(" off ").unwrap_or(usize::MAX);
        let (on, off) = if first_is_on { (one, other) } else { (other, one) };
        return found(Hand::TypedSwitch { thing, on, off }, &[TYPES, LAMPS, "relay module pump fan valve solenoid heater buzzer motor start starts stop stops run runs"]);
    }
    if has("joystick", &words) {
        return (has_a_servo && servos >= 2 || says(&[" pan tilt ", " pan and tilt "])).then(|| found(Hand::StickAndServos, &[SERVOS, "joystick module x y axis pan tilt ps2"])).flatten();
    }
    if has("mpu6050 gyro accelerometer", &words) && has_a_servo && servos >= 2 {
        return found(Hand::TiltAndServos, &[SERVOS, "mpu6050 gyro accelerometer tilt x y axis sensor hand gesture"]);
    }
    // The sign for degrees is a letter like the others here.
    let writes_the_sign = question.contains(['\u{ba}', '\u{b0}']) && has("character sign symbol letter", &words);
    if let Some(place) = place.filter(|_| writes_the_sign || says(&[" degree sign ", " degree symbol ", " degrees sign ", " degrees symbol ", " sign for degrees "])) {
        let number = words.iter().find_map(|word| number(word)).filter(|number| (-50.0..=150.0).contains(number)).unwrap_or(23.0);
        return found(Hand::DegreeSign { place, number: number as i32 }, &[DISPLAYS, "degree degrees sign symbol c celsius character letter"]);
    }
    let knobs = many_of(&words, "knob knobs potentiometer potentiometers pot pots");
    if knobs > 0 && buttons == 0 {
        if has_a_servo && servos >= 2 && knobs >= 2 {
            return found(Hand::KnobsAndServos, &[SERVOS, KNOBS]);
        }
        if has("rgb", &words) && knobs == 2 {
            return found(Hand::KnobsAndColor, &[LAMPS, KNOBS, "color colors mix change set"]);
        }
        // "The text on the LCD changes with the knob": which one, the knob says.
        if let Some(place) = place.filter(|_| has("change changes changing text texts message messages menu select", &words) && has("text texts message messages menu", &words)) {
            return found(Hand::KnobAndTexts { place }, &[KNOBS, DISPLAYS, "change changes changing rotate rotating rotated turning turn menu select choose"]);
        }
        let has_places = has("setpoint setpoints presets preset", &words) || (has("certain specific", &words) && has("value values", &words));
        return (has_a_servo && has_places).then(|| found(Hand::KnobAndPlaces, &[SERVOS, KNOBS, "setpoint setpoints presets preset shows show control go goes get gets"])).flatten();
    }
    if buttons == 0 && !has("press presses pressed push", &words) {
        return None;
    }
    // A count, up or down, and where it is shown.
    let counts = has("count counts counting counter countdown", &words);
    if counts {
        const COUNTS: &str = "count counts counting counter countdown up down increase increases increment decrease decreases decrement number numbers start starting reset add subtract plus minus zero 000";
        let from = words.iter().enumerate().find(|(at, word)| number(word).is_some() && at.checked_sub(1).is_some_and(|before| is_in(&words[before], "from at starting"))).and_then(|(_, word)| number(word)).unwrap_or(0.0);
        let has_down = has("down decrease decreases decrement countdown minus subtract", &words);
        let has_up = has("up increase increases increment plus add", &words);
        let has_both = has_up && has_down;
        // Counting up with one button has its note, and on a display its program.
        let is_new = has_both || (has_down && from > 0.0);
        return (is_new && (0.0..=9999.0).contains(&from)).then(|| found(Hand::Count { from: from as i32, has_both, place }, &[COUNTS, BUTTONS, DISPLAYS, "digit digits segment 7 4 tm1637"])).flatten();
    }
    // "Display text on a press, and again to remove it": which display, nobody said, and the OLED stands for it.
    let place = place.or_else(|| {
        let is_shown = has("display show", &words) && has("text message", &words) && !has("serial", &words);
        is_shown.then(|| pieces().place.iter().position(|place| place.part.starts_with("OLED"))).flatten()
    });
    if let Some(place) = place {
        if (2..=4).contains(&buttons) && has("text texts message messages word words", &words) {
            return found(Hand::ButtonsAndTexts { many: buttons, place }, &[BUTTONS, DISPLAYS]);
        }
        let takes_it_away = says(&[" press again ", " push again ", " pressed again ", " again to ", " and again "]) || has("remove removes clear clears disappear disappears hide hides", &words);
        let is_a_text = has("text message word something hello", &words) || text_in(question).is_some();
        let is_one = takes_it_away && is_a_text && !has("sensor temperature humidity distance", &words);
        return is_one.then(|| found(Hand::ShownByAPress { place }, &[BUTTONS, DISPLAYS, "again once remove removes clear clears disappear disappears hide hides next hello something away"])).flatten();
    }
    if has_a_servo {
        if servos >= 2 {
            return (buttons == 2).then(|| found(Hand::ButtonsAndServos, &[SERVOS, BUTTONS])).flatten();
        }
        // "Button one" and "three buttons" count buttons, and the other numbers are angles.
        const COUNTED: &str = "button buttons servo servos push pushbutton pushbuttons";
        let before = |at: usize| at.checked_sub(1).map_or("", |before| words[before].as_str());
        let is_counted = |at: usize| (words.get(at + 1).is_some_and(|next| is_in(next, COUNTED)) && before(at) != "to") || is_in(before(at), "button servo");
        let angles: Vec<u32> = (0..words.len()).filter(|at| !is_counted(*at)).filter_map(|at| number(&words[at])).filter(|angle| (0.0..=180.0).contains(angle)).map(|angle| angle as u32).collect();
        // "Button one 45 to 90, button two 45 to 0": where it goes is the second number of each.
        let angles: Vec<u32> = if buttons >= 2 && angles.len() == 2 * buttons && said.matches(" to ").count() >= buttons { angles.into_iter().skip(1).step_by(2).collect() } else { angles };
        if has_both_ways && has("speed faster slower", &words) {
            return found(Hand::ServoSpeed, &[SERVOS, BUTTONS, "speed faster slower changer change changes increase decrease up down"]);
        }
        if buttons >= 2 && buttons <= 4 && angles.len() == buttons {
            return found(Hand::ButtonsAndAngles { angles }, &[SERVOS, BUTTONS, "go goes set sets"]);
        }
        let has_ways = has("left right direction directional directions clockwise anticlockwise counterclockwise forward backward increase decrease up down", &words);
        if buttons == 3 {
            return found(Hand::ButtonsAndAngles { angles: vec![0, 90, 180] }, &[SERVOS, BUTTONS, "go goes set sets"]);
        }
        return (has_both_ways && (has_ways || angles.is_empty())).then(|| found(Hand::LeftAndRight, &[SERVOS, BUTTONS, "left right direction directional directions clockwise anticlockwise counterclockwise counter forward backward increase decrease up down input inputs way"])).flatten();
    }
    let is_a_relay = has("relay relays", &words);
    let is_brightness = has("brightness brighter dimmer dim dims bright", &words) && has("led light lamp", &words) && !has("when fade strip", &words);
    if is_brightness && !is_a_relay && buttons == 1 && !has_both_ways {
        return found(Hand::BrighterByAPress, &[BUTTONS, LAMPS, "brightness brighter dimmer dim dims bright switching change changes changing level levels step steps pwm"]);
    }
    // "Blink an LED differently when I press the button". How a press changes the speed has a note of its own.
    let blinks = has("blink blinks blinking flash flashes flashing", &words);
    let blinks_otherwise = blinks && buttons <= 1 && !has_both_ways && (has("differently", &words) || says(&[" different way ", " different ways ", " different blink ", " different blinking ", " different flash "]));
    let has_ways_to_shine = has("effect effects pattern patterns sequence sequences mode modes order", &words) || blinks_otherwise;
    if has_ways_to_shine && (has(LAMPS, &words) || blinks) && !is_a_relay && buttons <= 2 {
        return found(Hand::WaysToShine, &[BUTTONS, LAMPS, "effect effects pattern patterns sequence sequences mode modes order change changes changing blink blinks blinking flash flashes flashing toggle next cycle differently different way ways each time"]);
    }
    let lamps = many_of(&words, if is_a_relay { "relay relays" } else { "led leds light lights lamp lamps" });
    let is_one_each = (2..=3).contains(&buttons) && lamps == buttons;
    (is_one_each && !has("rgb fade dim motor blink", &words)).then(|| found(Hand::ButtonsAndLights { many: buttons, is_a_relay }, &[BUTTONS, LAMPS, "relay relays toggle toggles turn turns switch module", COLOR])).flatten()
}

/// So many buttons, each from its pin to ground, and their names.
pub(super) fn buttons_taken(many: usize, draft: &mut Draft) -> Vec<&'static str> {
    const BUTTON_NAMES: [&str; 4] = ["first", "second", "third", "fourth"];
    let names = &BUTTON_NAMES[..many.clamp(1, 4)];
    for name in names {
        draft.take(&format!("let mut {name} = Button::at({{1}});"), "button", &format!("{name} button"), false);
    }
    names.to_vec()
}

/// Takes in what is switched, and says how it goes on and how it goes off.
pub(super) fn switched(thing: &str, draft: &mut Draft) -> (String, String) {
    if thing == "light" {
        return ("board.led.on()".into(), "board.led.off()".into());
    }
    draft.take(&format!("let mut {thing} = board.output({{1}});"), "relay module", "relay", false);
    let supply = if thing == "relay" { String::new() } else { format!("The {thing} hangs on a relay module, and has a supply of its own. ") };
    draft.say(&format!("{supply}Many relay modules switch on when IN is low: if yours does, swap high and low."));
    (format!("{thing}.high()"), format!("{thing}.low()"))
}

fn servos_taken(draft: &mut Draft) {
    draft.take("let mut one = Servo::new({1});", "servo", "one servo", false);
    draft.take("let mut other = Servo::new({1});", "servo", "other servo", false);
    draft.say("Two servos want a strong supply of 5 volts of their own, with its ground joined to the board.");
}

/// The lines that put a text on a display in the place of what was there.
fn put_there(text: &str, has_digits: bool) -> String {
    if has_digits { format!("digits.show_text({text});") } else { format!("screen.clear();\nscreen.go_to(0, 0);\nscreen.print({text});") }
}

pub(super) fn hand_made(hand: &Hand, draft: &mut Draft) -> Option<Made> {
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    let place_of = |at: usize| &pieces().place[at];
    let takes_a_display = |at: usize, draft: &mut Draft| -> Option<&'static str> {
        let place = place_of(at);
        // The four digits have no room for a text.
        (place.part.starts_with("LCD") || place.part.starts_with("OLED")).then(|| {
            draft.take(&place.setup, &place.part, &place.short, place.bus);
            place.name.as_str()
        })
    };
    let text = draft.text.clone().filter(|text| !text.is_empty() && !text.contains('"')).unwrap_or_else(|| "Hello".into());
    let (title, voice, lesson, code) = match hand {
        Hand::ButtonsAndLights { many, is_a_relay } => {
            let names = buttons_taken(*many, draft);
            let things: Vec<String> = names.iter().map(|name| format!("{name}_{}", if *is_a_relay { "relay" } else { "led" })).collect();
            for (name, thing) in names.iter().zip(&things) {
                let (setup, part) = if *is_a_relay { (format!("let mut {thing} = board.output({{1}});"), "relay module") } else { (format!("let mut {thing} = Light::at({{1}});"), "LED") };
                draft.take(&setup, part, &format!("{name} {}", if *is_a_relay { "relay" } else { "LED" }), false);
            }
            let pairs: Vec<String> = names.iter().zip(&things).map(|(name, thing)| format!("(&mut {name}, &mut {thing})")).collect();
            let what = if *is_a_relay { "relay" } else { "led" };
            let body = format!("for (button, {what}) in [{}] {{\n    if button.was_pressed() {{\n        {what}.toggle();\n    }}\n}}\nwait_ms(10);", pairs.join(", "));
            let many = ["Two", "Three", "Four"][names.len().clamp(2, 4) - 2];
            (format!("{many} buttons, each with {} of its own", if *is_a_relay { "a relay" } else { "an LED" }), "wish-moment", "the-button", looped(&body))
        }
        Hand::ButtonsAndServos => {
            buttons_taken(2, draft);
            servos_taken(draft);
            draft.say("90 degrees is open here, and 0 is shut: put in your own angles.");
            let press = |button: &str, servo: &str| format!("if {button}.was_pressed() {{\n    is_{servo}_open = !is_{servo}_open;\n    {servo}.turn_to(if is_{servo}_open {{ 90 }} else {{ 0 }}, 400);\n}}");
            let body = joined(&[press("first", "one"), press("second", "other"), "wait_ms(10);".into()]);
            ("Two buttons, each with a servo of its own".into(), "wish-moment", "a-servo", format!("let mut is_one_open = false;\nlet mut is_other_open = false;\n{}", looped(&body)))
        }
        Hand::ButtonsAndAngles { angles } => {
            let names = buttons_taken(angles.len(), draft);
            draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
            let pairs: Vec<String> = names.iter().zip(angles).map(|(name, angle)| format!("(&mut {name}, {angle})")).collect();
            let body = format!("for (button, angle) in [{}] {{\n    if button.was_pressed() {{\n        servo.turn_to(angle, 400);\n    }}\n}}\nwait_ms(10);", pairs.join(", "));
            let said: Vec<String> = angles.iter().map(u32::to_string).collect();
            (format!("A button for each angle of the servo: {} degrees", said.join(", ")), "wish-moment", "a-servo", looped(&body))
        }
        Hand::LeftAndRight => {
            draft.take("let mut left = Button::at({1});", "button", "left button", false);
            draft.take("let mut right = Button::at({1});", "button", "right button", false);
            draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
            let body = "if left.is_pressed() && angle > 0 {\n    angle -= 1;\n}\nif right.is_pressed() && angle < 180 {\n    angle += 1;\n}\nservo.turn_to(angle, 20);  // one degree every 20 ms while a button is held";
            ("One button turns the servo left, and the other one right".into(), "wish-state", "a-servo", format!("let mut angle = 90;\n{}", looped(body)))
        }
        Hand::ButtonsAndTexts { many, place } => {
            let names = buttons_taken(*many, draft);
            let there = takes_a_display(*place, draft)?;
            let pairs: Vec<String> = names.iter().map(|name| format!("    (&mut {name}, \"The {name} text\"),")).collect();
            let body = format!("for (button, text) in [\n{}\n] {{\n    if button.was_pressed() {{\n{}    }}\n}}\nwait_ms(10);", pairs.join("\n"), moved_in(&put_there("text", false), 2));
            let many = ["Two", "Three", "Four"][names.len().clamp(2, 4) - 2];
            (format!("{many} buttons, each with a text of its own {there}"), "wish-moment", "an-oled-display", looped(&body))
        }
        Hand::Count { from, has_both, place } => {
            let place = place.map(place_of);
            if place.is_some_and(|place| place.write.contains("write!(")) {
                draft.setup.insert(0, "use core::fmt::Write;  // for write!, which puts a number into the text".into());
            }
            if *has_both {
                draft.take("let mut up = Button::at({1});", "button", "first button", false);
                draft.take("let mut down = Button::at({1});", "button", "second button", false);
            } else {
                draft.say("The button is the one on the board.");
            }
            let write = match place {
                Some(place) => {
                    draft.take(&place.setup, &place.part, &place.short, place.bus);
                    place.write.replace("{text}", "{}").replace("{value}", "count").replace("{digits}", "count")
                }
                None => "println!(\"{}\", count);".to_string(),
            };
            let there = place.map_or("in the Serial tab", |place| place.name.as_str());
            let presses = if *has_both {
                "if up.was_pressed() {\n    count += 1;\n}\nif down.was_pressed() && count > 0 {\n    count -= 1;\n}"
            } else {
                "if board.button.was_pressed() && count > 0 {\n    count -= 1;\n}"
            };
            let body = format!("{presses}\nif count != shown {{  // only a new number is written\n    shown = count;\n{}}}\nwait_ms(10);", moved_in(&write, 1));
            let title = if *has_both { format!("One button counts up and the other one down, {there}") } else { format!("Each press counts down from {from}, {there}") };
            (title, "wish-moment", "the-button", format!("let mut count = {from};\nlet mut shown = -1;\n{}", looped(&body)))
        }
        Hand::KnobsAndServos | Hand::StickAndServos => {
            let is_a_stick = *hand == Hand::StickAndServos;
            if is_a_stick {
                let legs = ["VRx: ANALOG", "VRy: ANALOG_B", "+5V: 3V3", "GND: GND"].map(String::from);
                draft.take_with("let mut across = board.analog(ANALOG);\nlet mut along = board.analog(ANALOG_B);", "joystick", "joystick", false, &legs);
            } else {
                draft.take_with("let mut across = board.analog(ANALOG);\nlet mut along = board.analog(ANALOG_B);", "potentiometer", "", false, &["first knob, middle: ANALOG", "second knob, middle: ANALOG_B", "both, one end: 3V3", "both, other end: GND"].map(String::from));
            }
            servos_taken(draft);
            let body = "one.turn_to(across.kilo() * 180 / 1000, 20);  // from 0 to 1000 becomes 0 to 180 degrees\nother.turn_to(along.kilo() * 180 / 1000, 20);";
            let title = if is_a_stick { "The joystick moves two servos, one for each way" } else { "Two knobs, each with a servo of its own" };
            (title.into(), "wish-follow", "a-servo", looped(body))
        }
        Hand::TiltAndServos => {
            draft.take("let mut sensor = Mpu6050::new(&bus);", "MPU6050", "sensor", true);
            servos_taken(draft);
            let body = "let Some(motion) = sensor.read() else { continue };  // no answer: try again\n// Flat it pulls with 0, and on its edge with 1000 one way or the other.\nlet angle = |pull: i32| ((pull.clamp(-1000, 1000) + 1000) * 180 / 2000) as u32;\n\
                one.turn_to(angle(motion.pull[0]), 20);\nother.turn_to(angle(motion.pull[1]), 20);";
            ("The tilt of the MPU6050 moves two servos".into(), "wish-follow", "a-servo", looped(body))
        }
        Hand::KnobsAndColor => {
            draft.take_with("let mut for_red = board.analog(ANALOG);\nlet mut for_blue = board.analog(ANALOG_B);", "potentiometer", "", false, &["first knob, middle: ANALOG", "second knob, middle: ANALOG_B", "both, one end: 3V3", "both, other end: GND"].map(String::from));
            draft.say("The light is the one on the board. Where it has no colors, it only goes on.");
            let body = "let red = (for_red.kilo() * 255 / 1000) as u8;\nlet blue = (for_blue.kilo() * 255 / 1000) as u8;\nboard.led.color(red, 0, blue);\nwait_ms(20);";
            ("Two knobs mix the color of the light".into(), "wish-follow", "a-knob", looped(body))
        }
        Hand::KnobAndTexts { place } => {
            draft.wants_a_bus = true;
            draft.take("let mut knob = board.analog(ANALOG);", "potentiometer", "knob", false);
            let there = takes_a_display(*place, draft)?;
            let body = format!(
                "let text = match knob.kilo() {{\n    0..=333 => \"The first text\",\n    334..=666 => \"The second text\",\n    _ => \"The third text\",\n}};\nif text != shown {{  // only a new one is written\n    shown = text;\n{}}}\nwait_ms(50);",
                moved_in(&put_there("text", false), 1)
            );
            (format!("The knob chooses the text {there}"), "wish-follow", "a-knob", format!("let mut shown = \"\";\n{}", looped(&body)))
        }
        Hand::KnobAndPlaces => {
            draft.take("let mut knob = board.analog(ANALOG);", "potentiometer", "knob", false);
            draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
            draft.say("Three places stand here: put in your own numbers and angles.");
            let body = "let angle = match knob.kilo() {  // from 0 to 1000\n    0..=333 => 0,\n    334..=666 => 90,\n    _ => 180,\n};\nservo.turn_to(angle, 20);";
            ("The knob sends the servo to one of three places".into(), "wish-follow", "a-servo", looped(body))
        }
        Hand::ShownByAPress { place } => {
            let there = takes_a_display(*place, draft)?;
            draft.say("The button is the one on the board.");
            let body = format!("if board.button.was_pressed() {{\n    is_shown = !is_shown;\n    screen.clear();\n    if is_shown {{\n        screen.go_to(0, 0);\n        screen.print(\"{text}\");\n    }}\n}}\nwait_ms(10);");
            (format!("One press shows a text {there}, and the next one takes it away"), "wish-moment", "an-oled-display", format!("let mut is_shown = false;\n{}", looped(&body)))
        }
        Hand::TypedText { place } => {
            let there = takes_a_display(*place, draft)?;
            draft.say("Type a line in the Serial tab and press Enter.");
            let body = format!("if let Some(line) = heard() {{\n{}}}\nwait_ms(20);", moved_in(&put_there("line.text()", false), 1));
            (format!("What you type stands {there}"), "wish-moment", "the-board-listens", looped(&body))
        }
        Hand::TypedTexts { place, one, other } => {
            let there = takes_a_display(*place, draft)?;
            draft.say(&format!("Type {one} or {other} in the Serial tab and press Enter."));
            let body = format!(
                "if let Some(line) = heard() {{\n    let text = match line.text() {{\n        \"{one}\" => \"The first text\",\n        \"{other}\" => \"The second text\",\n        _ => \"{one} or {other}?\",\n    }};\n{}}}\nwait_ms(20);",
                moved_in(&put_there("text", false), 1)
            );
            (format!("A text {there} for {one}, and another one for {other}"), "wish-moment", "the-board-listens", looped(&body))
        }
        Hand::TypedNumber { place } => {
            let place = place_of(*place);
            draft.take(&place.setup, &place.part, &place.short, place.bus);
            draft.say("Type a number in the Serial tab and press Enter.");
            let body = format!("if let Some(number) = heard().and_then(|line| line.number()) {{\n{}}}\nwait_ms(20);", moved_in(&place.write.replace("{digits}", "number"), 1));
            (format!("The number you type stands {}", place.name), "wish-moment", "the-board-listens", looped(&body))
        }
        Hand::WaysToShine => {
            draft.say("The button and the light are those on the board.");
            let body = "if board.button.was_pressed() {\n    way = (way + 1) % 4;\n}\nlet now = milsec();\nmatch way {\n    0 => board.led.off(),\n    1 => board.led.on(),\n    2 => board.led.set(now / 500 % 2 == 0),  // it blinks slowly\n    _ => board.led.set(now / 100 % 2 == 0),  // and fast\n}\nwait_ms(5);";
            ("Each press goes on to the next way to shine".into(), "wish-moment", "the-button", format!("let mut way = 0;\n{}", looped(body)))
        }
        Hand::BrighterByAPress => {
            draft.say("The button and the light are those on the board.");
            let body = "if board.button.was_pressed() {\n    level = (level + 25) % 125;  // 0, 25, 50, 75, 100, and from the beginning\n    board.led.brightness(level);\n}\nwait_ms(10);";
            ("Each press makes the light brighter, and behind full it is dark again".into(), "wish-moment", "fading-an-led", format!("let mut level = 0;\n{}", looped(body)))
        }
        Hand::DegreeSign { place, number } => {
            let there = takes_a_display(*place, draft)?;
            draft.say("The sign is a letter like the others: copy it from here.");
            (format!("{number} \u{b0}C {there}"), "wish-set", "an-oled-display", format!("screen.go_to(0, 0);\nscreen.print(\"{number} \u{b0}C\");"))
        }
        Hand::ServoSpeed => {
            draft.take("let mut faster = Button::at({1});", "button", "first button", false);
            draft.take("let mut slower = Button::at({1});", "button", "second button", false);
            draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
            let body = "if faster.was_pressed() && step < 10 {\n    step += 1;\n}\nif slower.was_pressed() && step > 1 {\n    step -= 1;\n}\nangle += way * step;\nif angle >= 180 {\n    angle = 180;\n    way = -1;\n}\nif angle <= 0 {\n    angle = 0;\n    way = 1;\n}\nservo.turn_to(angle as u32, 20);";
            ("The servo goes to and fro, and two buttons make it faster and slower".into(), "wish-moment", "a-servo", format!("let mut step = 2;  // so many degrees every 20 ms\nlet mut angle = 0;\nlet mut way = 1;\n{}", looped(body)))
        }
        Hand::TurnsAMinute { place } => {
            let place = place.map(place_of);
            if place.is_some_and(|place| place.write.contains("write!(")) {
                draft.setup.insert(0, "use core::fmt::Write;  // for write!, which puts a number into the text".into());
            }
            draft.take("let sensor = board.input_pullup({1});  // one pulse for each turn", "hall sensor", "sensor", false);
            if let Some(place) = place {
                draft.take(&place.setup, &place.part, &place.short, place.bus);
            }
            draft.say("An encoder gives many pulses for a turn: divide by as many as yours has.");
            let write = place.map_or("println!(\"{} turns a minute\", a_minute);".to_string(), |place| place.write.replace("{text}", "{} turns a minute").replace("{value}", "a_minute").replace("{digits}", "a_minute"));
            let there = place.map_or("in the Serial tab", |place| place.name.as_str());
            let body = format!(
                "let begun = milsec();\nlet mut turns = 0;\nlet mut was_low = false;\nwhile milsec() - begun < 1000 {{\n    let is_low = sensor.is_low();\n    if is_low && !was_low {{\n        turns += 1;  // a new pulse has begun\n    }}\n    was_low = is_low;\n}}\nlet a_minute = turns * 60;  // it counted for a second\n{write}"
            );
            (format!("How many turns a minute the motor makes, {there}"), "wish-reading", "switches-of-other-kinds", looped(&body))
        }
        Hand::TypedSwitch { thing, on, off } => {
            let (is_on, is_off) = switched(thing, draft);
            draft.say(&format!("Type {on} or {off} in the Serial tab and press Enter."));
            let body = format!("if let Some(line) = heard() {{\n    match line.text() {{\n        \"{on}\" => {is_on},\n        \"{off}\" => {is_off},\n        _ => println!(\"{on} is on, and {off} is off\"),\n    }}\n}}\nwait_ms(20);");
            (format!("{on} switches the {thing} on, and {off} switches it off"), "wish-moment", "the-board-listens", looped(&body))
        }
        Hand::TypedAngles { one, other } => {
            draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
            draft.say(&format!("Type {one} or {other} in the Serial tab and press Enter. Put in your own two angles."));
            let body = format!("if let Some(line) = heard() {{\n    match line.text() {{\n        \"{one}\" => servo.turn_to(0, 400),\n        \"{other}\" => servo.turn_to(90, 400),\n        _ => println!(\"{one} or {other}?\"),\n    }}\n}}\nwait_ms(20);");
            (format!("{one} and {other} send the servo to two places"), "wish-moment", "the-board-listens", looped(&body))
        }
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Some(Made { title, voice, code: lines.join("\n"), lesson })
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let places: Vec<usize> = (0..pieces().place.len()).filter(|at| pieces().place[*at].part.starts_with("LCD") || pieces().place[*at].part.starts_with("OLED")).collect();
    let digits = (0..pieces().place.len()).find(|at| pieces().place[*at].part == "TM1637");
    let (one, other) = ("1".to_string(), "0".to_string());
    let mut hands = vec![
        Hand::ButtonsAndLights { many: 2, is_a_relay: false },
        Hand::ButtonsAndLights { many: 3, is_a_relay: false },
        Hand::ButtonsAndLights { many: 2, is_a_relay: true },
        Hand::ButtonsAndServos,
        Hand::ButtonsAndAngles { angles: vec![0, 90, 180] },
        Hand::LeftAndRight,
        Hand::Count { from: 0, has_both: true, place: None },
        Hand::Count { from: 500, has_both: false, place: digits },
        Hand::KnobsAndServos,
        Hand::StickAndServos,
        Hand::TiltAndServos,
        Hand::KnobsAndColor,
        Hand::KnobAndPlaces,
        Hand::TypedSwitch { thing: "relay", on: one.clone(), off: other.clone() },
        Hand::TypedSwitch { thing: "light", on: one.clone(), off: other.clone() },
        Hand::TypedAngles { one: "a".into(), other: "b".into() },
        Hand::WaysToShine,
        Hand::BrighterByAPress,
        Hand::ServoSpeed,
        Hand::TurnsAMinute { place: None },
        Hand::TurnsAMinute { place: digits },
    ];
    hands.extend(digits.map(|place| Hand::TypedNumber { place }));
    for place in places {
        hands.extend([
            Hand::ButtonsAndTexts { many: 4, place },
            Hand::Count { from: 0, has_both: true, place: Some(place) },
            Hand::Count { from: 500, has_both: false, place: Some(place) },
            Hand::KnobAndTexts { place },
            Hand::ShownByAPress { place },
            Hand::TurnsAMinute { place: Some(place) },
            Hand::DegreeSign { place, number: 23 },
            Hand::TypedText { place },
            Hand::TypedTexts { place, one: one.clone(), other: other.clone() },
        ]);
    }
    hands
        .iter()
        .filter_map(|hand| {
            let mut draft = Draft::on(on);
            let made = hand_made(hand, &mut draft)?;
            (!draft.is_crowded).then_some((format!("by hand: {}", made.title), made.code))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(question: &str) -> Option<String> {
        hand_made(&hand_in(question)?, &mut Draft::default()).map(|made| made.title)
    }

    #[test]
    fn several_of_the_same_by_hand_are_understood() {
        for (asked, wanted) in [
            ("control two servos with two potentiometers", "Two knobs, each with a servo of its own"),
            ("Control 2 servo motors with 2 buttons Arduino", "Two buttons, each with a servo of its own"),
            ("Servo Directional Control Using Two Button Inputs", "One button turns the servo left, and the other one right"),
            ("joystick to control 2 servos", "The joystick moves two servos, one for each way"),
            ("Arduino MPU6050 Control 2 Servo", "The tilt of the MPU6050 moves two servos"),
            ("LCD displaying 4 different texts when 4 different buttons are pressed", "Four buttons, each with a text of its own on the LCD"),
            ("push button down counter from 500 to 000", "Each press counts down from 500, in the Serial tab"),
            ("count up with one button and down with another on the lcd", "One button counts up and the other one down, on the LCD"),
            ("Arduino RGB LED Control from 2 pots", "Two knobs mix the color of the light"),
            ("three push buttons and a servo: button one 45 to 90, button two 45 to 0, button three 45 to 25", "A button for each angle of the servo: 90, 0, 25 degrees"),
            ("How do I press a button once to display text and again to remove it?", "One press shows a text on the OLED, and the next one takes it away"),
            ("LEDs effects changing with a button", "Each press goes on to the next way to shine"),
            ("Servo Speed Changer with Buttons", "The servo goes to and fro, and two buttons make it faster and slower"),
            ("two buttons and two leds", "Two buttons, each with an LED of its own"),
            ("print speed of a dc motor on lcd using encoder", "How many turns a minute the motor makes, on the LCD"),
            ("Arduino LED brightness switching using pushbutton", "Each press makes the light brighter, and behind full it is dark again"),
            ("show 23 ºC on the lcd with the degree sign", "23 °C on the LCD"),
            ("Display degree symbol in Arduino OLED", "23 °C on the OLED"),
        ] {
            assert_eq!(title(asked).as_deref(), Some(wanted), "{asked}");
        }
    }

    #[test]
    fn what_is_typed_is_understood() {
        for (asked, wanted) in [
            ("show what i type on the oled", "What you type stands on the OLED"),
            ("display one text on the LCD when i send '1' as serial data and another text if i send '2'", "A text on the LCD for 1, and another one for 2"),
            ("turn on the relay when i send 1 and off when i send 0 over serial", "1 switches the relay on, and 0 switches it off"),
            ("How to display user input values on TM1637 4 Digit Seven Segment display?", "The number you type stands on the four digits"),
        ] {
            assert_eq!(title(asked).as_deref(), Some(wanted), "{asked}");
        }
    }

    #[test]
    fn another_sentence_is_left_alone() {
        for asked in [
            "show the distance on the oled and the serial monitor",
            "turn on the light when the button is pressed",
            "why does my button count twice",
            "count the presses of the button",
            "servo with a button",
            "two buttons and a servo and an rfid reader",
            "control two servos from my phone",
            "what is a joystick",
        ] {
            assert!(title(asked).is_none(), "{asked}: {:?}", title(asked));
        }
    }
}
