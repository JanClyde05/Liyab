//! A wish in other words: "keep the temperature below 30 degrees" is a fan that runs when it is warmer, and "check the soil and
//! alert me" is a message when it is dry. Such a line is put into the words that `wishes.rs` knows, and goes its way from there.
//! What was understood stands in the title, so whoever meant something else sees it.
//!
//! Round 24, 27 December 2026.

use super::*;

/// The same wish in words that are known, where it is one of these.
pub(super) fn in_known_words(question: &str) -> Option<String> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';', '?']) {
        return None;
    }
    let short = without_its_tail(question);
    let question = short.as_deref().unwrap_or(question);
    // What is typed in shorthand gets its small words first, and then it is looked at like the rest.
    let plain = terse(question);
    let question = plain.as_deref().unwrap_or(question);
    to_tell_that(question).or_else(|| kept(question)).or_else(|| looked_and_told(question)).or_else(|| faded(question)).or_else(|| plain.clone()).or(short)
}

/// Round 30: what every rule would read wrong is put right before any of them reads it. The name of an Arduino library stands for its part, a
/// gear motor is a motor, a servo that presses a button is not set off by one, and "turn both off after 5 seconds" is how long they are on.
pub(super) fn as_it_is_meant(question: &str) -> Option<String> {
    if question.len() > 220 || !question.is_ascii() || question.contains(['`', '{', '=']) {
        return None;
    }
    let mut said = question.to_string();
    for better in [without_its_lead, by_usual_names, it_presses_a_button, off_again_after, on_and_off_so_often, between_two_angles] {
        if let Some(other) = better(&said) {
            said = other;
        }
    }
    (said != question).then_some(said)
}

/// "Turn the relay on and off 6 times" is on 6 times, and off behind each.
fn on_and_off_so_often(question: &str) -> Option<String> {
    const BOTH: &str = " on and off ";
    let small = question.to_ascii_lowercase();
    let at = small.find(BOTH)?;
    let behind: Vec<&str> = small[at + BOTH.len()..].split(|sign: char| !(sign.is_ascii_alphanumeric() || sign == '.')).filter(|word| !word.is_empty()).collect();
    let is_counted = behind.windows(2).any(|pair| number(pair[0]).is_some() && is_in(pair[1], "time times"));
    let has_its_pace = [" every ", " each ", " for ", " per "].iter().any(|way| small.contains(way));
    (is_counted && !has_its_pace).then(|| format!("{} on {}", &question[..at], &question[at + BOTH.len()..]))
}

/// "Move the servo between 10 and 45 degrees 5 times" is a sweep, and with "every 3 seconds" it rests at each end.
fn between_two_angles(question: &str) -> Option<String> {
    let small = question.trim_end_matches(['.', '!', '?', ' ']).to_ascii_lowercase();
    let words: Vec<&str> = small.split_whitespace().collect();
    let at = words.iter().position(|word| *word == "between").filter(|at| *at > 1)?;
    let is_a_servo = is_in(words[0], "move rotate turn swing") && words[1..at].iter().all(|word| is_in(word, "the a my servo motor")) && words[1..at].contains(&"servo");
    let [from, "and", to, unit, rest @ ..] = words.get(at + 1..)? else { return None };
    if !is_a_servo || number(from).is_none() || number(to).is_none() || !is_in(unit, "degree degrees") {
        return None;
    }
    match rest {
        [many, "times"] if number(many).is_some() => Some(format!("sweep the servo between {from} and {to} degrees {many} times")),
        ["every", many, unit] if number(many).is_some() && unit_of_time(unit, true).is_some() => {
            Some(format!("turn the servo to {from} degrees, wait {many} {unit}, turn it to {to} degrees, wait {many} {unit} and repeat"))
        }
        _ => None,
    }
}

/// "Looking to blink the entire strip", "I am trying to": the wish stands behind it, where nothing is said of a fault.
fn without_its_lead(question: &str) -> Option<String> {
    const LEADS: [&str; 12] = [
        "looking to ", "i am looking to ", "i'm looking to ", "im looking to ", "looking for a way to ", "trying to ", "i am trying to ", "i'm trying to ", "im trying to ", "attempting to ", "i am attempting to ",
        "i'm attempting to ",
    ];
    const FAULT: &str = "but not no wont won't cant can't cannot doesnt doesn't isnt isn't nothing error errors problem problems issue issues wrong why fail fails failed failing stuck weird random randomly however yet still only keeps";
    let small = question.to_ascii_lowercase();
    let lead = LEADS.iter().find(|lead| small.starts_with(*lead))?;
    let has_a_fault = small.split(|sign: char| !(sign.is_ascii_alphanumeric() || sign == '\'')).any(|word| is_in(word, FAULT));
    (!has_a_fault).then(|| question[lead.len()..].to_string())
}

/// Where a name stands by itself in a sentence, whatever its letters.
fn stands_at(small: &str, name: &str) -> Option<usize> {
    let is_free = |at: Option<u8>| at.is_none_or(|sign| !sign.is_ascii_alphanumeric() && sign != b'_');
    let signs = small.as_bytes();
    small.match_indices(name).map(|(at, _)| at).find(|at| is_free(at.checked_sub(1).map(|before| signs[before])) && is_free(signs.get(at + name.len()).copied()))
}

/// "Using NewPing", "a DC gear motor", "a seven segment LED": the name that the parts have here.
fn by_usual_names(question: &str) -> Option<String> {
    // A library, its part, and the words that name this part already.
    const LIBRARIES: [(&str, &str, &str); 11] = [
        ("accelstepper", "stepper", "stepper steppers"),
        ("newping", "ultrasonic sensor", "ultrasonic sonar sr04 hcsr04 hc"),
        ("liquidcrystal_i2c", "lcd", "lcd"),
        ("liquidcrystal", "lcd", "lcd"),
        ("irremote", "ir remote", "remote"),
        ("dallastemperature", "ds18b20", "ds18b20"),
        ("tm1637display", "tm1637", "tm1637"),
        ("adafruit_ssd1306", "oled", "oled"),
        ("u8g2", "oled", "oled"),
        ("u8glib", "oled", "oled"),
        ("bounce2", "button", "button buttons"),
    ];
    const NAMES: [(&str, &str); 24] = [
        ("dc gear motor", "dc motor"),
        ("dc geared motor", "dc motor"),
        ("geared dc motor", "dc motor"),
        ("gear dc motor", "dc motor"),
        ("geared motor", "dc motor"),
        ("gear motor", "dc motor"),
        ("gearmotor", "dc motor"),
        ("toy motor", "dc motor"),
        ("hobby motor", "dc motor"),
        ("tt motor", "dc motor"),
        ("n20 motor", "dc motor"),
        ("brushed motor", "dc motor"),
        ("vibrator motor", "vibration motor"),
        ("vibrating motor", "vibration motor"),
        ("seven segment led display", "7 segment display"),
        ("7 segment led display", "7 segment display"),
        ("7-segment led display", "7 segment display"),
        ("seven segment led", "7 segment display"),
        ("seven-segment led", "7 segment display"),
        ("7 segment led", "7 segment display"),
        ("7-segment led", "7 segment display"),
        ("anti-clockwise", "anticlockwise"),
        ("anti clockwise", "anticlockwise"),
        ("counter-clockwise", "counterclockwise"),
    ];
    let mut said = question.to_string();
    for (library, part, named) in LIBRARIES {
        let small = said.to_ascii_lowercase();
        let Some(at) = stands_at(&small, library) else { continue };
        let is_named = small.split(|sign: char| !sign.is_ascii_alphanumeric()).any(|word| is_in(word, named));
        said.replace_range(at..at + library.len(), if is_named { "" } else { part });
        // "Using to move a stepper": the word that led to the library goes with it.
        for left in ["using library to ", "using to ", "using the library to ", "with the library ", "using the library ", "using library "] {
            if let Some(at) = stands_at(&said.to_ascii_lowercase().replace("  ", " "), left.trim_end()).filter(|_| is_named) {
                said = said.replace("  ", " ");
                said.replace_range(at..(at + left.len()).min(said.len()), "");
            }
        }
        said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    // A question about the motor itself, and about its gears, keeps its name.
    for (name, usual) in NAMES {
        while let Some(at) = stands_at(&said.to_ascii_lowercase(), name) {
            said.replace_range(at..at + name.len(), usual);
        }
    }
    // A vibration motor whose speed is set is a motor like the others.
    if let Some(at) = stands_at(&said.to_ascii_lowercase(), "vibration motor").filter(|_| said.to_ascii_lowercase().contains("speed")) {
        said.replace_range(at..at + "vibration motor".len(), "dc motor");
    }
    (said != question).then_some(said)
}

/// "Make a servo push a button", "press a key with a servo": the button is what it pushes, and nothing that it waits for.
fn it_presses_a_button(question: &str) -> Option<String> {
    const SERVOS: &str = "servo servos sg90 mg90s mg995 mg996r";
    const PUSHES: &str = "push pushes pushing press presses pressing hit hits hitting tap taps tapping click clicks clicking";
    const THE: &str = "a an the my this that another its our";
    const KIND: &str = "real physical small wall keyboard elevator door mouse push big another toy remote other power";
    const BETWEEN: &str = "motor arm horn to that which can will would for so it";
    const BEFORE: &str = "how do i can you we please could would want need like get have make let use using tell code program sketch for a an the my to that is there way help me with build create write if possible arduino esp32 something servo motor one";
    let small = question.trim_end_matches(['.', '?', '!', ' ']).to_ascii_lowercase();
    let words: Vec<&str> = small.split_whitespace().collect();
    let pushes = words.iter().position(|word| is_in(word, PUSHES))?;
    // With "a" or "the" before it a button is a thing, and "a servo to push button" is a servo with a push button.
    words.get(pushes + 1).filter(|word| is_in(word, THE))?;
    let button = (pushes + 2..words.len()).find(|at| !is_in(words[*at], KIND))?;
    if !is_in(words[button].trim_end_matches(','), "button buttons key keys doorbell switch") {
        return None;
    }
    let before = words[..pushes].iter().rposition(|word| is_in(word, SERVOS));
    let (front, behind) = match before.filter(|servo| words[servo + 1..pushes].iter().all(|word| is_in(word, BETWEEN))) {
        Some(servo) => (&words[..servo], &words[button + 1..]),
        None => {
            let with = words.get(button + 1).filter(|word| is_in(word, "with using by")).map(|_| button + 2)?;
            let servo = (with..words.len()).find(|at| !is_in(words[*at], THE))?;
            if !is_in(words[servo], SERVOS) {
                return None;
            }
            let behind = servo + 1 + usize::from(words.get(servo + 1) == Some(&"motor"));
            (&words[..pushes], &words[behind..])
        }
    };
    let is_cause = |words: &[&str]| words.first().is_some_and(|first| is_in(first.trim_end_matches(','), "when if every after at once whenever while"));
    // What stands before it is a request, or what sets it off.
    let front = if front.iter().all(|word| is_in(word, BEFORE)) {
        String::new()
    } else if is_cause(front) {
        let end = front.len() - front.iter().rev().take_while(|word| is_in(word, "make let have use the a my an using")).count();
        format!("{} ", front[..end].join(" "))
    } else {
        return None;
    };
    let behind = if is_cause(behind) { format!(" {}", behind.join(" ")) } else { String::new() };
    Some(format!("{front}turn the servo to 90 degrees for 1 second and back to 0{behind}"))
}

/// "Turn on the fan and the light when I press the button, turn both off after 5 seconds": so long they are on.
fn off_again_after(question: &str) -> Option<String> {
    const OFF: [&str; 13] = [
        "turn both off after ", "turn them both off after ", "turn both of them off after ", "turn them off after ", "turn off both after ", "switch both off after ", "switch them off after ", "turn all off after ",
        "turn everything off after ", "turn them off again after ", "turn it off after ", "turn it off again after ", "switch it off after ",
    ];
    let said = question.trim_end_matches(['.', '?', '!', ' ']);
    let small = said.to_ascii_lowercase();
    let (at, long) = OFF.iter().find_map(|way| small.find(way).map(|at| (at, way.len())))?;
    let time: Vec<&str> = small[at + long..].split_whitespace().collect();
    let is_a_time = matches!(time.as_slice(), [many, unit] if number(many).is_some() && unit_of_time(unit, true).is_some());
    let mut front = said[..at].trim_end_matches([' ', ',', ';']);
    for joint in [" and then", " then", " and"] {
        front = front.strip_suffix(joint).unwrap_or(front).trim_end_matches([' ', ',', ';']);
    }
    let small = front.to_ascii_lowercase();
    // One that is over by itself has no end that could be said.
    if !is_a_time || front.is_empty() || small.contains(" for ") || small.contains(" after ") || small.contains(" every ") {
        return None;
    }
    let lasts = format!("for {}", time.join(" "));
    let middle = [" when ", " if ", " once ", " whenever "].iter().filter_map(|when| small.find(when)).min();
    Some(match middle {
        Some(when) => format!("{} {lasts}{}", &front[..when], &front[when..]),
        None => format!("{front} {lasts}"),
    })
}

/// Round 30: a wish whose sentence is built in another way: "temperature controlled fan", "a fan that starts at 30 degrees", "press the
/// button to turn on the light", "read the DHT22 and switch on a relay above 28 degrees". One such change may be followed by another.
pub(super) fn in_other_words(question: &str) -> Option<String> {
    if question.len() > 200 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut said = question.trim().trim_end_matches(['.', '!', '?']).to_string();
    let mut is_changed = false;
    for _ in 0..3 {
        let Some(other) = read_first(&said)
            .or_else(|| by_a_press(&said))
            .or_else(|| that_starts(&said))
            .or_else(|| controlled_by(&said))
            .or_else(|| without_a_when(&said))
            .or_else(|| a_thing_alone(&said))
            .or_else(|| strip_in_a_color(&said))
            .or_else(|| clock_on_a_display(&said))
        else {
            break;
        };
        said = other;
        is_changed = true;
    }
    is_changed.then_some(said)
}

/// A limit in the words of the number behind it: degrees belong to the temperature, and centimeters to the distance.
fn thing_of(unit: &str) -> Option<&'static str> {
    if is_in(unit, "degrees degree c celsius") {
        Some("temperature")
    } else if is_in(unit, "cm centimeter centimeters") {
        Some("distance")
    } else {
        None
    }
}

/// "Above 28 degrees" somewhere in the words: its place, whether it is above, the number, and what has such a unit.
fn limit_in(words: &[String]) -> Option<(usize, &'static str, String, &'static str)> {
    words.windows(3).enumerate().find_map(|(at, three)| {
        let way = if is_in(&three[0], "above over at exceeds reaches past") {
            "above"
        } else if is_in(&three[0], "below under") {
            "below"
        } else {
            return None;
        };
        number(&three[1])?;
        Some((at, way, three[1].clone(), thing_of(&three[2])?))
    })
}

/// "Read the DHT22 and turn on a fan when it is above 30": that it reads the sensor goes without saying.
fn read_first(question: &str) -> Option<String> {
    const TO_READ: &str = "make makes create write build give me a an the program code sketch project that which to will can read reads reading get gets check checks measure measures monitor monitors from of sensor \
        value values data temperature humidity distance light i want need please using with my";
    let small = question.to_ascii_lowercase();
    let (at, joint) = [" and then ", " then ", " and "].iter().filter_map(|joint| small.find(joint).map(|at| (at, joint.len()))).min()?;
    let (first, second) = (&question[..at], &question[at + joint..]);
    let first_words = wires::plain(first);
    if !first_words.iter().any(|word| is_in(word, "read reads reading check checks measure measures monitor monitors")) {
        return None;
    }
    let (part, left, _) = wires::parts().named_in(&first_words)?;
    let second_words = words_in(second);
    let has_a_cause = has("when", &second_words) || limit_in(&second_words).is_some();
    if !has_a_cause || !left.iter().all(|word| is_in(word, TO_READ)) || has("show shows display displays print prints", &second_words[..1]) {
        return None;
    }
    // "When it is above 30": of a part with one number it is clear which.
    let thing = match part.name.as_str() {
        "DHT22" | "DS18B20" => "the temperature",
        "HC-SR04" => "the distance",
        "LDR" => "the light",
        "soil moisture sensor" => "the soil moisture",
        "gas sensor" => "the gas",
        "potentiometer" => "the knob",
        _ => "it",
    };
    Some(format!(" {second} ").replace(" when it is ", &format!(" when {thing} is ")).replace(" if it is ", &format!(" if {thing} is ")).trim().to_string())
}

/// "Press the button to turn on the light."
fn by_a_press(question: &str) -> Option<String> {
    let small = question.to_ascii_lowercase();
    const PRESSES: [&str; 8] = ["press the button to ", "press a button to ", "press button to ", "push the button to ", "push a button to ", "push button to ", "pressing the button to ", "click the button to "];
    let press = PRESSES.iter().find(|press| small.starts_with(**press))?;
    (!small.contains(" again") && !small.contains(" when ")).then(|| format!("{} when the button is pressed", &question[press.len()..]))
}

/// "A fan that starts at 30 degrees", "the relay that turns on below 18 degrees".
fn that_starts(question: &str) -> Option<String> {
    let words = words_in(question);
    let at = words.iter().position(|word| is_in(word, "that which"))?;
    let thing: Vec<&str> = words[..at].iter().filter(|word| !is_in(word, ASK)).map(String::as_str).collect();
    let behind = &words[at + 1..];
    let (limit, way, value, what) = limit_in(behind)?;
    let starts = behind[..limit].iter().all(|word| is_in(word, "starts start turns turn switches goes runs comes on up when it is activates spins")) && !behind[..limit].is_empty();
    let is_a_thing = (1..=2).contains(&thing.len()) && thing.iter().any(|word| is_in(word, SWITCHED) || is_in(word, LIGHT) || is_in(word, "servo buzzer"));
    (starts && is_a_thing && behind.len() == limit + 3).then(|| format!("turn on the {} when the {what} is {way} {value}", thing.join(" ")))
}

/// "Temperature controlled fan", "motion activated light".
fn controlled_by(question: &str) -> Option<String> {
    const SETS_IT_OFF: [(&str, &str); 10] = [
        ("temperature temp heat thermal", "it is hot"),
        ("light ldr dark", "it is dark"),
        ("motion movement pir", "somebody moves"),
        ("clap sound noise", "it hears a clap"),
        ("touch", "it is touched"),
        ("soil moisture", "the soil is dry"),
        ("humidity", "it is humid"),
        ("distance ultrasonic proximity", "something is near"),
        ("rain", "it rains"),
        ("gas smoke", "there is gas"),
    ];
    let words = words_in(&question.replace('-', " "));
    let at = words.iter().position(|word| is_in(word, "controlled activated operated triggered actuated based"))?;
    let (_, cause) = SETS_IT_OFF.iter().find(|(ways, _)| at.checked_sub(1).is_some_and(|before| is_in(&words[before], ways)))?;
    let thing: Vec<&str> = words[at + 1..].iter().take_while(|word| !is_in(word, "with using and system project")).map(String::as_str).collect();
    let is_plain = (1..=2).contains(&thing.len()) && at + 1 + thing.len() == words.len() && words[..at - 1].iter().all(|word| is_in(word, ASK));
    let is_a_thing = thing.iter().any(|word| is_in(word, SWITCHED) || is_in(word, LIGHT) || is_in(word, "servo buzzer alarm door gate"));
    (is_plain && is_a_thing).then(|| format!("turn on the {} when {cause}", thing.join(" ")))
}

/// "Switch on a relay above 28 degrees", "heater on below 18 degrees": a limit without its "when".
fn without_a_when(question: &str) -> Option<String> {
    let words = words_in(question);
    if has("when while until between", &words) || has(SHOWS, &words[..words.len().min(1)]) {
        return None;
    }
    let (at, way, value, what) = limit_in(&words)?;
    // "Set the servo at 90 degrees" is no limit.
    let is_a_deed = words[..at].iter().any(|word| is_in(word, SWITCHED) || is_in(word, LIGHT) || is_in(word, SOUNDS)) && !has("servo stepper set sets", &words[..at]);
    (is_a_deed && at > 0 && at + 3 == words.len()).then(|| format!("{} when the {what} is {way} {value}", words[..at].join(" ")))
}

/// "A red led when it is hotter than 32": a thing alone is switched on.
fn a_thing_alone(question: &str) -> Option<String> {
    let small = question.to_ascii_lowercase();
    let (at, _) = [" when ", " if "].iter().filter_map(|when| small.find(when).map(|at| (at, when.len()))).min()?;
    let words = words_in(&question[..at]);
    let is_a_thing = |word: &String| is_in(word, SWITCHED) || is_in(word, LIGHT) || is_in(word, COLOR);
    let is_alone = words.iter().any(|word| is_in(word, SWITCHED) || is_in(word, LIGHT)) && words.iter().all(|word| is_a_thing(word) || is_in(word, "a an the my external"));
    is_alone.then(|| format!("turn on {}{}", words.join(" "), &question[at..]))
}

/// "Neopixel strip all blue", "ws2812 strip red".
fn strip_in_a_color(question: &str) -> Option<String> {
    let words = words_in(question);
    const STRIPS: &str = "strip strips neopixel neopixels ws2812 ws2812b";
    let colors: Vec<&String> = words.iter().filter(|word| is_in(word, COLOR)).collect();
    let is_plain = words.iter().all(|word| is_in(word, STRIPS) || is_in(word, COLOR) || is_in(word, "led leds light lights rgb all in the whole full a my code for"));
    let [color] = colors.as_slice() else { return None };
    (is_plain && has(STRIPS, &words)).then(|| format!("light up the led strip in {color}"))
}

/// "Make an OLED clock", "clock on the LCD".
fn clock_on_a_display(question: &str) -> Option<String> {
    let words = words_in(question);
    let is_plain = words.iter().all(|word| is_in(word, ASK) || is_in(word, "clock digital oled ssd1306 lcd display screen ds3231 rtc on module time a an real"));
    let there = if has("lcd", &words) { "lcd" } else if has("oled ssd1306", &words) { "oled" } else { return None };
    (is_plain && has("clock", &words) && !has("show shows display displays", &words[..1])).then(|| format!("show the time on the {there}"))
}

/// The question without what stands at its end and changes nothing: "for safety", "to save power", "tonight".
fn without_its_tail(question: &str) -> Option<String> {
    const TAILS: [&str; 32] = [
        " together",
        " with debounce", " with debouncing", " debounced", " send serial text", " as serial text", " using a timer", " with a timer", " using hardware timer",
        " for safety", " for fun", " for now", " for status", " for testing", " for a test", " for practice", " for my project", " for my class", " for school", " for my thesis",
        " tonight", " real quick", " really quick", " one time only", " to save power", " to save energy", " to save battery", " to save the battery", " to save electricity",
        " to save some power", " as a test", " for a while now",
    ];
    let said = question.trim_end_matches(['.', '!', ' ']);
    let small = said.to_ascii_lowercase();
    let tail = TAILS.iter().find(|tail| small.ends_with(*tail)).map(|tail| small.len() - tail.len());
    // "To show the system is active."
    let shows = small.rfind(" to show ").filter(|at| {
        const THAT_IT_RUNS: &str = "that the my it its system board power program device robot is on active alive running working ready online powered still";
        small[at + 9..].split_ascii_whitespace().all(|word| is_in(word, THAT_IT_RUNS))
    });
    let end = tail.or(shows)?;
    (small[..end].split_ascii_whitespace().count() >= 3).then(|| said[..end].to_string())
}

/// "Blink the led to tell me when the door is open": what it tells is what sets it off.
fn to_tell_that(question: &str) -> Option<String> {
    const TELLS: [&str; 8] = [" to tell me when ", " to tell me if ", " to show me when ", " to show when ", " to show if ", " to let me know when ", " to let me know if ", " to warn me when "];
    let small = question.to_ascii_lowercase();
    let (at, long) = TELLS.iter().find_map(|tells| small.find(tells).map(|at| (at, tells.len())))?;
    (small[..at].split_ascii_whitespace().count() >= 2).then(|| format!("{} when {}", &question[..at], &question[at + long..]))
}

/// "Keep the temperature below 30 degrees", "keep the room cool", "keep the soil wet": a machine is switched on when it is not so.
fn kept(question: &str) -> Option<String> {
    let words = words_in(question);
    let from = words.iter().position(|word| !is_in(word, ASK))?;
    if !is_in(&words[from], "keep maintain hold") {
        return None;
    }
    let rest = &words[from + 1..];
    let limits: Vec<f64> = rest.iter().filter_map(|word| number(word)).collect();
    let knows = |lists: &[&str]| {
        const BESIDE: &str = "degrees degree c celsius percent level value inside fan heater when dry";
        rest.iter().all(|word| number(word).is_some() || [ASK, BESIDE, BELOW, ABOVE].iter().chain(lists).any(|list| is_in(word, list)))
    };
    const PLACES: &str = "room house home box bedroom kitchen office greenhouse terrarium incubator aquarium tank water air cage coop computer case server";
    let (is_below, is_above) = (has(BELOW, rest), has(ABOVE, rest));
    let is_warmth = has("temperature temp heat", rest) && knows(&["temperature temp heat", PLACES]);
    let is_damp = has("humidity hum", rest) && knows(&["humidity hum", PLACES]);
    if let [limit] = limits.as_slice() {
        return match (is_warmth, is_damp, is_below, is_above) {
            (true, false, true, false) => Some(format!("turn on the fan when the temperature is above {limit} degrees")),
            (true, false, false, true) => Some(format!("turn on the heater when the temperature is below {limit} degrees")),
            (false, true, true, false) => Some(format!("turn on the fan when the humidity is above {limit} percent")),
            (false, true, false, true) => Some(format!("turn on the humidifier when the humidity is below {limit} percent")),
            _ => None,
        };
    }
    if !limits.is_empty() {
        return None;
    }
    const WET: &str = "wet moist damp watered";
    if has("soil plant plants garden", rest) && has(WET, rest) && knows(&[WET, "soil plant plants garden flower flowers"]) {
        return Some("turn on the pump when the soil is dry".into());
    }
    if !knows(&[PLACES, "cool cold warm hot"]) || !has(PLACES, rest) {
        return None;
    }
    if has("cool cold", rest) {
        Some("turn on the fan when it is hot".into())
    } else if has("warm hot", rest) {
        Some("turn on the heater when it is cold".into())
    } else {
        None
    }
}

/// "Button press toggle relay output", "drive buzzer short beep on motion", "log temperature as csv over serial": as somebody types who
/// has written many programs. The same with its small words is a wish that is known.
fn terse(question: &str) -> Option<String> {
    const SAID: [(&str, &str); 14] = [
        (" on button press ", " when the button is pressed "),
        (" on motion ", " when somebody moves "),
        (" on movement ", " when somebody moves "),
        (" on touch ", " when it is touched "),
        (" on input ", " when the pin is high "),
        (" drive led blink ", " blink the led "),
        (" drive buzzer ", " "),
        (" drive relay ", " turn on the relay "),
        (" as csv over serial ", " to a csv file "),
        (" as csv ", " to a csv file "),
        (" led pwm fade ", " fade the led "),
        (" relay output ", " relay "),
        (" pir motion ", " motion "),
        (" using gpio ", " "),
    ];
    const PRESSES: [&str; 5] = [" button press ", " on press ", " button pressed ", " button push ", " button click "];
    const DOES: &str = "toggle toggles turn switch start stop beep play blink flash open close run send print light ring";
    let small = format!(" {} ", question.trim_end_matches(['.', '!', ' ']).to_ascii_lowercase());
    let mut said = SAID.iter().fold(small.clone(), |said, (short, long)| said.replace(short, long));
    // "Button press toggle relay": what sets it off stands in front, and a verb right behind it.
    if let Some(press) = PRESSES.iter().find(|press| said.starts_with(*press)) {
        let rest = said[press.len()..].trim_start_matches("to ").trim_start_matches("then ");
        if rest.split_ascii_whitespace().next().is_some_and(|first| is_in(first, DOES)) {
            said = format!(" when the button is pressed {rest}");
        }
    }
    (said != small).then(|| said.trim().to_string())
}

/// "Brighten the white led bit by bit": it fades in.
fn faded(question: &str) -> Option<String> {
    const SLOWLY: [&str; 5] = [" bit by bit", " little by little", " step by step", " gradually", " slowly"];
    const TURNS: [(&str, &str); 3] = [("brighten ", "fade in "), ("light up ", "fade in "), ("dim ", "fade out ")];
    let small = question.to_ascii_lowercase();
    let slowly = SLOWLY.iter().find(|slowly| small.contains(*slowly))?;
    let rest = small.replace(slowly, "");
    let (turns, fades) = TURNS.iter().find(|(turns, _)| rest.starts_with(turns) || rest.contains(&format!("please {turns}")))?;
    Some(format!("{} slowly", rest.replacen(turns, fades, 1)))
}

/// "Check the soil and alert me", "detect motion on the sensor pin and print an alert": what is looked for stands in front of the
/// "and", and behind it what is done when it is found.
fn looked_and_told(question: &str) -> Option<String> {
    let words = words_in(question);
    let from = words.iter().position(|word| !is_in(word, ASK) || is_in(word, "check checking"))?;
    if !is_in(&words[from], "check checking monitor watch detect sense track read poll") || has(REFUSED, &words) || has("when while every until", &words) {
        return None;
    }
    let cut = words.iter().position(|word| is_in(word, "and then")).filter(|at| *at > from + 1)?;
    let looks = &words[from + 1..cut];
    let does: Vec<String> = words[cut + 1..].iter().skip_while(|word| *word == "then").cloned().collect();
    // What is found, and what it is when somebody wants to hear of it. "The door" keeps its name.
    const FOUND: [(&str, &str); 9] = [
        ("rain raindrop raindrops", "it rains"),
        ("motion movement pir", "somebody moves"),
        ("gas smoke", "there is gas"),
        ("leak leaks flood", "there is a leak"),
        ("flame fire", "there is fire"),
        ("soil", "the soil is dry"),
        ("temperature temp heat", "it is hot"),
        ("vibration", "it is shaken"),
        ("clap", "it hears a clap"),
    ];
    let opened = looks.iter().find(|word| is_in(word, "door window gate fridge drawer"));
    let (names, cause) = match opened {
        Some(thing) => (thing.as_str(), format!("the {thing} is open")),
        None => FOUND.iter().find(|(names, _)| has(names, looks)).map(|(names, cause)| (*names, cause.to_string()))?,
    };
    let is_known = |word: &String| is_in(word, ASK) || is_in(word, names) || is_in(word, "sensor sensors detector module pin on level input moisture value reading status");
    const WARNS: &str = "alert alerts warning warn warns notify notification signal alarm message text";
    let is_told = has(WARNS, &does) && does.iter().all(|word| is_in(word, ASK) || is_in(word, WARNS) || is_in(word, "send print trigger sound show"));
    // "Check the temperature and show it" is no such wish: a number is shown, whatever it is.
    let names_a_deed = is_told || has("turn switch blink beep open close start stop run sound light flash", &does);
    if !looks.iter().all(is_known) || does.is_empty() || has("and", &does) || !names_a_deed {
        return None;
    }
    let deed = if is_told && !has("alarm sound", &does) { "send me an alert".to_string() } else { does.join(" ") };
    Some(format!("{deed} when {cause}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<String> {
        answer(question, boards::find("esp32-c3-supermini").unwrap()).map(|told| told.title)
    }

    #[test]
    fn a_wish_in_other_words_gets_the_same_program() {
        for (question, title) in [
            ("keep the temperature below 30 degrees", "When it is hotter than 30 degrees, the fan runs"),
            ("keep the temperature above 20 degrees", "When it is colder than 20 degrees, the heater goes on"),
            ("keep the humidity below fifty percent", "When the humidity is above 50 %, the fan runs"),
            ("keep the room cool", "When it is hotter than 30 degrees, the fan runs"),
            ("keep the soil moist", "When the soil is dry, the pump runs"),
            ("check the soil and alert me", "When the soil is dry, it tells the computer"),
            ("monitor rain sensor and send alert", "When it rains, it tells the computer"),
            ("detect motion on the sensor pin and print alert", "When somebody moves, it tells the computer"),
            ("blink the led to tell me when the door is open", "When the door is open, the light blinks"),
            ("reboot once every hour for safety", "Every hour, the board restarts"),
            ("strobe the red led very fast tonight", "The LED blinks fast"),
            ("brighten the white led bit by bit", "The LED fades in"),
            ("button press toggle relay output", "When the button is pressed, the relay goes on or off"),
            ("drive buzzer short beep on motion", "When somebody moves, it beeps"),
            ("read pir motion then drive led blink", "When somebody moves, the light blinks"),
            ("log temperature as csv over serial", "The temperature into a file"),
            ("read temp sensor send serial text", "The temperature in the Serial tab"),
            ("sample temp from ds18b20 every sec", "The temperature in the Serial tab, every second"),
            ("toggle the led on button press with debounce", "When the button is pressed, the light goes on or off"),
            ("make the buzzer beep for second", "It beeps for 1 second"),
            ("set an alarm for ten minutes", "After 10 minutes, it beeps"),
            ("please make the alarm sound for five seconds", "It beeps for 5 seconds"),
            ("spin the motor to the left for two seconds", "The motor at 70 percent backwards for 2 seconds"),
            ("make the screen print the heat", "The temperature on the OLED"),
            ("check if the value is over ten", "When the reading is above 10, it tells the computer"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told, title, "{question}");
        }
        for question in [
            "keep the temperature between 20 and 30 degrees",
            "check the temperature and show it",
            "keep track of the temperature",
            "keep the count in memory",
        ] {
            let told = on(question);
            assert!(!told.as_ref().is_some_and(|title| title.starts_with("When")), "{question}: {told:?}");
        }
    }
}
