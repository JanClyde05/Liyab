//! Two parts in one breath: "rfid and servo code", "keypad with a relay", "connect a button and a stepper".
//!
//! Round 25, 28 December 2026. So a class asks for its project, and nobody says what shall happen. Of 110 such pairs, written
//! for this, 61 got a question back or nothing. But most parts have one usual job beside another: a button sets something off, a servo turns, and a display shows
//! what a sensor reads. So the wish is put into words here, and `wishes.rs` makes its program as it does of every other wish.
//! What two parts are mostly joined for may stand in a note. And where there is neither, she shows both of them, each with its
//! wires and its lines, and says how the two come into one program.

use super::wires::{is_in, is_it, plain, Part};
use super::*;

/// What a part tells: when it sets something off, and what of it can be shown.
const TELLS: [(&str, &str, &str); 32] = [
    ("button", "the button is pressed", "the button state"),
    ("limit switch", "the switch is pressed", ""),
    ("touch sensor", "it is touched", ""),
    ("PIR sensor", "somebody moves", ""),
    ("HC-SR04", "something is nearer than 20 cm", "the distance"),
    ("IR obstacle sensor", "something is in front of the ir sensor", ""),
    ("vibration sensor", "it is shaken", ""),
    ("reed switch", "the door is open", ""),
    ("tilt switch", "it is tilted", ""),
    ("hall sensor", "a magnet is near", ""),
    ("DHT22", "it is hotter than 30 degrees", "the temperature and the humidity"),
    ("LDR", "it is dark", "the ldr"),
    ("gas sensor", "there is gas", "the gas level"),
    ("soil moisture sensor", "the soil is dry", "the soil moisture"),
    ("rain sensor", "it rains", ""),
    ("water level sensor", "the tank is low", "the water level"),
    ("flame sensor", "it sees a flame", ""),
    ("sound sensor", "it hears a clap", ""),
    ("IR receiver", "a key of the remote is pressed", "the key of the remote"),
    ("potentiometer", "the knob is above half", "the knob"),
    ("joystick", "the joystick is pushed up", "the joystick"),
    ("DS18B20", "", "the temperature of the ds18b20"),
    ("HX711", "the weight is above 500 grams", "the weight"),
    ("MPU6050", "the mpu6050 is tilted", "the mpu6050"),
    ("rotary encoder", "the encoder is turned", "the encoder"),
    ("keypad", "the keypad is pressed", "the keypad"),
    ("GPS module", "", "the gps"),
    ("DS3231", "", "the time"),
    ("BME280", "", "the weather"),
    ("BH1750", "", "the light in lux"),
    ("INA219", "", "the ina219"),
    ("microphone", "", "how loud it is"),
];

/// What a part does.
const DOES: [(&str, &str); 14] = [
    // "An LED" in a class is one on the breadboard, and not the light of the board.
    ("LED", "turn on the external led"),
    ("RGB LED", "turn the rgb led red"),
    ("WS2812 strip", "change the color of the led strip"),
    ("buzzer", "beep"),
    ("relay module", "turn on the relay"),
    ("servo", "turn the servo"),
    ("stepper motor", "turn the stepper"),
    ("water pump", "turn on the pump"),
    ("solenoid lock", "open the lock"),
    ("DC motor", "turn on the motor"),
    ("L298N", "turn on the motor"),
    ("DRV8833", "turn on the motor"),
    ("TB6612", "turn on the motor"),
    ("BTS7960", "turn on the motor"),
];

/// Round 30: when a part sets something off, in words that `wishes.rs` knows, for a sentence that names more than two.
pub(super) fn when_of(part: &str) -> Option<&'static str> {
    TELLS.iter().find(|(name, when, _)| *name == part && !when.is_empty()).map(|(_, when, _)| *when)
}

/// What a part does when something sets it off.
pub(super) fn deed_of(part: &str) -> Option<&'static str> {
    DOES.iter().find(|(name, _)| *name == part).map(|(_, deed)| *deed)
}

/// Whether a part can be what a keypad opens with a code.
pub(super) fn hangs_on_a_lock(part: &Part) -> bool {
    is_one_of(part, LOCKS)
}

/// Where something is shown.
const SHOWS: [(&str, &str); 4] =
    [("OLED display", "on the oled"), ("LCD 1602", "on the lcd"), ("TM1637", "on the four digits"), ("7 segment display", "on the four digits")];

/// Round 30: what gives a number that goes up and down, and what can be set to more and less. Of two such parts the one sets the other.
const SETS: [(&str, &str); 4] = [("potentiometer", "the knob"), ("joystick", "the joystick"), ("rotary encoder", "the encoder"), ("MPU6050", "the mpu6050")];
const IS_SET: [(&str, &str); 10] = [
    ("servo", "the servo"),
    ("stepper motor", "the stepper"),
    ("DC motor", "the speed of the motor"),
    ("L298N", "the speed of the motor"),
    ("DRV8833", "the speed of the motor"),
    ("TB6612", "the speed of the motor"),
    ("BTS7960", "the speed of the motor"),
    ("WS2812 strip", "the strip"),
    ("LED", "the brightness of the led"),
    ("RGB LED", "the color of the rgb led"),
];

/// What hangs on a lock: a keypad opens it with a code, and with one key everything else.
const LOCKS: &str = "servo|relay module|solenoid lock|DC motor|stepper motor|L298N|DRV8833|TB6612|BTS7960";

/// What two parts are mostly joined for, where a note tells it, or one of the usual next questions. The last two say what its
/// lines switch, and for which parts that is what was asked: for another one she says so.
const NOTED: [(&str, &str, &str, &str, &str); 5] = [
    ("RC522|PN532|fingerprint sensor", "servo|relay module|solenoid lock|DC motor|stepper motor", "card-door", "a relay", "relay module|solenoid lock"),
    ("HC-05", "LED|relay module|servo|DC motor|L298N|buzzer|WS2812 strip", "how-phone-switches", "the light of the board", "LED"),
    ("SD card module", "DHT22|DS18B20|LDR|HC-SR04|soil moisture sensor|BME280|BH1750|potentiometer|gas sensor|MPU6050|INA219|GPS module|DS3231|HX711", "data-logger", "", ""),
    ("DS3231", "LED|relay module|buzzer|servo|water pump|solenoid lock", "how-at-a-time", "a lamp on a pin", "LED|relay module|water pump|solenoid lock"),
    // An ESP32-CAM with a motion sensor: what the board for a camera needs, and that a motion sensor alone may be enough.
    ("camera module", "PIR sensor|HC-SR04|button", "camera", "", ""),
];

/// What two parts are joined for before anything else, where a program that is put together would do something that nobody wants: a switch
/// at the end of its way tells a stepper where zero is, and does not start it.
const FIRST_OF_ALL: [(&str, &str, &str); 1] = [("limit switch", "stepper motor", "stepper-zero")];

/// The part that stands between a pin and the other one: its card has the wires of both.
const DRIVES: [(&str, &str); 5] = [
    ("L298N|DRV8833|TB6612|BTS7960", "DC motor"),
    ("A4988", "stepper motor"),
    ("PCA9685", "servo|LED"),
    ("MOSFET|transistor", "LED|relay module|DC motor|water pump|buzzer|12 volt LED strip|solenoid lock"),
    ("shift register", "LED"),
];

/// "Control a relay with Wi-Fi", "DHT11 and a web server": a part and the network, and nothing else. What it is, and the note for it.
fn over_the_network(question: &str) -> Option<(&'static Part, &'static str)> {
    const NETWORK: &str = "wifi web webserver website webpage browser internet iot phone cellphone smartphone app";
    const BESIDE_IT: &str = "wifi web webserver website webpage browser internet iot phone cellphone smartphone app page server mobile online android remotely over through connection network \
        turn switch on off send monitor monitoring show display see together project";
    const ASKS_FOR_MORE: &str = "what whats which why where who is are was does did will vs versus or without instead when if";
    let words = plain(&question.to_lowercase().replace("wi-fi", "wifi"));
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    if words.len() > 16 || question.contains(['`', '{', '(', '=', ';']) || !says(NETWORK) || says(ASKS_FOR_MORE) {
        return None;
    }
    let (part, rest, _) = wires::parts().named_in(&words)?;
    if !rest.iter().all(|word| is_in(word, BESIDE_IT) || wires::may_stand_beside(word, part)) {
        return None;
    }
    let is_switched = DOES.iter().any(|(name, _)| *name == part.name);
    let is_read = TELLS.iter().any(|(name, ..)| *name == part.name);
    (is_switched || is_read).then_some((part, if is_switched { "web-server" } else { "see-on-phone" }))
}

/// Where the name of a part stands in some words.
fn place_of(part: &Part, words: &[String]) -> usize {
    let place = |name: Vec<String>| words.windows(name.len().max(1)).position(|window| window.iter().zip(&name).all(|(said, word)| is_it(said, word)));
    part.names().map(plain).filter(|name| !name.is_empty()).filter_map(place).min().unwrap_or(usize::MAX)
}

/// The two parts of a question that names two, and asks for nothing but them, in the order they are named.
fn named(question: &str) -> Option<(&'static Part, &'static Part)> {
    const ASKS_FOR_MORE: &str = "what whats which why when where who whose is are was does did will vs versus or without instead";
    const TOGETHER: &str = "controlled activated operated triggered based driven together both same time combine combined integrate integrated between interface interfacing interfaced project projects system work push motor \
        display displays displaying show shows showing value values state reading readings";
    let mut words = plain(question);
    if words.len() > 16 || question.contains(['`', '{', '(', '=', ';']) || words.iter().any(|word| is_in(word, ASKS_FOR_MORE)) {
        return None;
    }
    // "A servo with bluetooth": in a class that is the small module, and the note tells of the one in the chip as well.
    if let Some(at) = words.iter().position(|word| word == "bluetooth").filter(|_| !question.to_lowercase().contains("hc")) {
        words.splice(at..=at, plain("bluetooth module"));
    }
    // Round 30: "a temperature sensor and an LCD": which one is not said, and most have a DHT.
    if let Some(at) = words.windows(2).position(|pair| is_in(&pair[0], "temperature temp humidity") && is_in(&pair[1], "sensor sensors")) {
        words.splice(at..at + 2, ["dht22".to_string()]);
    }
    // "An LED strip with a switch": any switch that stays where it is put. "Switch on the strip" is a deed, and where it switches a relay
    // or a lamp `wishes/heard.rs` has it.
    let is_a_switch = |at: usize| {
        let before = at.checked_sub(1).map_or("", |before| words[before].as_str());
        let after = words.get(at + 1).map_or("", String::as_str);
        is_in(before, "a an the with using by and dip toggle slide rocker my") || is_in(after, "controlled activated operated and")
    };
    let has_no_other_way = words.iter().any(|word| is_in(word, "strip neopixel neopixels ws2812 ws2812b rgb lcd oled segment tm1637"));
    let is_of_a_kind = words.iter().any(|word| is_in(word, "limit reed magnetic light wall float tilt"));
    if let Some(at) = words.iter().position(|word| word == "switch").filter(|at| has_no_other_way && !is_of_a_kind && is_a_switch(*at)) {
        words.splice(at..=at, plain("limit switch"));
    }
    let (first, mut rest, _) = wires::parts().named_in(&words)?;
    // "The first WS2812 LED": the word LED belongs to the strip, and is no second part.
    if is_one_of(first, "WS2812 strip|RGB LED|12 volt LED strip|LED matrix|7 segment display") {
        rest.retain(|word| word != "led" && word != "leds");
    }
    let (second, rest, _) = wires::parts().named_in(&rest)?;
    let may_stand = |word: &String| is_in(word, TOGETHER) || wires::may_stand_beside(word, first) || wires::may_stand_beside(word, second);
    let is_one_of_them = first.name != second.name && rest.iter().all(may_stand);
    let is_in_order = place_of(first, &words) <= place_of(second, &words);
    is_one_of_them.then_some(if is_in_order { (first, second) } else { (second, first) })
}

/// What is wished, when the first of the two tells and the second does or shows.
fn wishes_of(tells: &Part, other: &Part) -> Vec<String> {
    // Round 30: a knob sets how far a servo turns, and not whether it does.
    let set_by = |list: &[(&str, &'static str)], part: &Part| list.iter().find(|(name, _)| *name == part.name).map(|(_, said)| *said);
    if let (Some(input), Some(output)) = (set_by(&SETS, tells), set_by(&IS_SET, other)) {
        return vec![format!("control {output} with {input}")];
    }
    let Some((_, when, reading)) = TELLS.iter().find(|(name, ..)| *name == tells.name) else { return Vec::new() };
    let when = if tells.name == "keypad" && is_one_of(other, LOCKS) { "the right code is typed on the keypad" } else { when };
    let place = SHOWS.iter().find(|(name, _)| *name == other.name).map(|(_, place)| place);
    if let Some(place) = place {
        // Round 30: four digits have no letters, so they count what happens.
        let shown = Some(format!("show {reading} {place}")).filter(|_| !reading.is_empty());
        let told = if *place == "on the four digits" { format!("count how many times {when} {place}") } else { format!("when {when} show \"Hello\" {place}") };
        return shown.into_iter().chain(Some(told).filter(|_| !when.is_empty())).collect();
    }
    // With what is pressed each press shows the next color. With a sensor it is red as long as that is so.
    let is_pressed = is_one_of(tells, "button|touch sensor|IR receiver|keypad|limit switch|rotary encoder");
    let deed = DOES.iter().find(|(name, _)| *name == other.name).map(|(_, deed)| if other.name == "RGB LED" && is_pressed { &"change the color of the rgb led" } else { deed });
    deed.filter(|_| !when.is_empty()).map(|deed| format!("when {when}, {deed}")).into_iter().collect()
}

/// The cards of the two stand first among what goes on from it, and nothing stands there twice.
fn with_both_cards(mut answer: Answer, cards: [(String, String); 2]) -> Answer {
    answer.related.retain(|(title, _)| cards.iter().all(|(card, _)| card != title));
    answer.related.splice(0..0, cards).for_each(drop);
    answer.related.truncate(4);
    answer
}

fn is_one_of(part: &Part, names: &str) -> bool {
    names.split('|').any(|name| name == part.name)
}

/// Round 30: two parts that are named and lines that are asked for: one program with both of them. It comes before a note on one of the two,
/// which had been the answer to "how to display the gas sensor value on the LCD".
pub(super) fn with_code(question: &str, board: &Board) -> Option<Answer> {
    const ASKS: &str = "code codes coding sketch program programs example examples sample control controls controlled controlling make makes show shows display displays print read \
        reading use using with drive run move turn";
    if !plain(question).iter().any(|word| is_in(word, ASKS)) {
        return None;
    }
    let (first, second) = named(question)?;
    let told = joined_for(first, second).or_else(|| in_one_program(first, second, question, board))?;
    Some(super::wishes::read_again::with_what_is_missing(question, told))
}

/// What tells what the two are joined for, by its name.
pub(super) fn what_joins(first: &Part, second: &Part) -> Option<&'static str> {
    let fits = |one: &Part, other: &Part| FIRST_OF_ALL.iter().find(|(some, others, _)| is_one_of(one, some) && is_one_of(other, others));
    fits(first, second).or_else(|| fits(second, first)).map(|(.., id)| *id)
}

/// The note or the row that tells it, and has the lines for it.
fn joined_for(first: &Part, second: &Part) -> Option<Answer> {
    let id = what_joins(first, second)?;
    answers::find(id).map(note_answer).or_else(|| next::by_id(id))
}

/// The program that two parts are usually joined for, the one that tells first.
fn in_one_program(first: &'static Part, second: &'static Part, question: &str, board: &Board) -> Option<Answer> {
    // A fan is a small motor in the list of the parts, and who says fan reads fan.
    let said = plain(question);
    let is_a_fan = said.iter().any(|word| is_in(word, "fan fans")) && !said.iter().any(|word| is_in(word, "motor motors"));
    let as_said = |wish: String| if is_a_fan { wish.replace("the motor", "the fan") } else { wish };
    let (wishes_here, tells, other) = [(first, second), (second, first)].iter().map(|(one, other)| (wishes_of(one, other), *one, *other)).find(|(wishes, ..)| !wishes.is_empty())?;
    // A strip that is to take another color at each press stays red for as long as something lasts.
    let in_red = |wish: &String| wishes::with_practice(&wish.replace("change the color of the led strip", "light up the led strip in red"), board).filter(|_| other.name == "WS2812 strip");
    let wishes_here: Vec<String> = wishes_here.into_iter().map(as_said).collect();
    let mut answer = wishes_here.iter().find_map(|wish| wishes::with_practice(wish, board).or_else(|| in_red(wish)))?;
    if let Some(lock) = answers::find("door-code").filter(|_| tells.name == "keypad" && is_one_of(other, LOCKS)) {
        answer.related.insert(0, (lock.title.clone(), lock.title.clone()));
        answer.related.truncate(4);
    }
    if other.name == "7 segment display" {
        let told = "This is for the kind with four digits and a TM1637 chip, which takes two pins. A bare one takes a pin for each of its eight lights.";
        answer.also = format!("{told} {}", answer.also).trim().to_string();
    }
    Some(answer)
}

/// What she says to two parts, where no note is sure and no wish was read.
pub(super) fn answer(question: &str, board: &Board) -> Option<Answer> {
    if let Some((part, note)) = over_the_network(question) {
        let mut answer = note_answer(answers::find(note)?);
        answer.related.insert(0, (wires::title_of(part), part.asked_for()));
        answer.related.truncate(4);
        return Some(answer);
    }
    let (first, second) = named(question)?;
    let either_way = [(first, second), (second, first)];
    if let Some((driver, _)) = either_way.iter().find(|(one, other)| DRIVES.iter().any(|(drivers, driven)| is_one_of(one, drivers) && is_one_of(other, driven))) {
        return Some(wires::shown(driver, question, board));
    }
    let cards = || [first, second].map(|part| (wires::title_of(part), part.asked_for()));
    let wish = either_way.iter().find_map(|(one, other)| wishes_of(one, other).into_iter().next());
    if let Some(answer) = joined_for(first, second).or_else(|| in_one_program(first, second, question, board)) {
        return Some(answer);
    }
    // A stepper takes four pins, and no program is put together for it: then half of it stands there, and the place for its lines.
    if let Some(answer) = wish.and_then(|wish| wishes::half_known(&wish, board)) {
        return Some(with_both_cards(answer, cards()));
    }
    let noted = either_way.iter().find_map(|(one, other)| {
        NOTED.iter().find(|(some, others, ..)| is_one_of(one, some) && is_one_of(other, others)).map(|entry| (entry, *other))
    });
    if let Some(((_, _, id, switches, as_asked), other)) = noted {
        let mut answer = answers::find(id).map(note_answer).or_else(|| next::by_id(id))?;
        // "Keypad and servo": the lock of the note is a relay, and that is said, with the card of the servo below.
        if !switches.is_empty() && !is_one_of(other, as_asked) {
            let told = if answer.more.is_empty() {
                format!("That is told for {switches}. For the {}, take its card below in that place.", other.name)
            } else {
                format!("The lines here switch {switches}. For the {}, put the lines of its card below in their place.", other.name)
            };
            answer.also = [answer.also.as_str(), told.as_str()].iter().filter(|said| !said.is_empty()).copied().collect::<Vec<_>>().join(" ");
        }
        return Some(with_both_cards(answer, cards()));
    }
    let mut related = cards().to_vec();
    related.extend(["two-examples", "millis-pattern"].iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())));
    let lesson = second.lesson.as_deref().or(first.lesson.as_deref());
    let title = format!("{} and {}", wires::name_of(first), second.name);
    Some(Answer { related, lesson, ..begun(title, "two-parts").in_the_manner(Manner::Wire) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Answer {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        answer(question, board).unwrap_or_else(|| panic!("{question}: nothing"))
    }

    #[test]
    fn every_name_in_the_tables_is_a_part_and_every_note_is_there() {
        let parts = wires::parts();
        for name in TELLS.iter().map(|(name, ..)| *name).chain(DOES.iter().map(|(name, _)| *name)).chain(SHOWS.iter().map(|(name, _)| *name)) {
            assert!(parts.find(name).is_some(), "{name}");
        }
        for (some, others, id, switches, as_asked) in NOTED {
            assert!(some.split('|').chain(others.split('|')).all(|name| parts.find(name).is_some()), "{some}, {others}");
            assert!(answers::find(id).is_some() || next::by_id(id).is_some(), "{id}");
            assert!(switches.is_empty() == as_asked.is_empty() && as_asked.split('|').filter(|name| !name.is_empty()).all(|name| others.split('|').any(|other| other == name)), "{id}");
        }
        for (some, others, id) in FIRST_OF_ALL {
            assert!(some.split('|').chain(others.split('|')).all(|name| parts.find(name).is_some()), "{some}, {others}");
            let told = joined_for(parts.find(some).unwrap(), parts.find(others).unwrap()).unwrap_or_else(|| panic!("{id}"));
            assert!(!told.more.is_empty(), "{id}");
        }
        for (drivers, driven) in DRIVES {
            assert!(drivers.split('|').chain(driven.split('|')).all(|name| parts.find(name).is_some()), "{drivers}, {driven}");
        }
    }

    #[test]
    fn what_two_parts_are_joined_for_goes_before_a_program_that_nobody_wants() {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        for question in ["stepper motor with a limit switch", "code for a stepper and a limit switch"] {
            let told = with_code(question, board).or_else(|| answer(question, board)).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, "Finding the zero of a stepper", "{question}");
            assert!(wishes::in_detail(question, board).is_none(), "{question}");
        }
        // Two of them stand at the two ends, and it goes from the one to the other.
        let both = wishes::in_detail("stepper motor with limit switches", board).expect("it is understood");
        assert_eq!(both.title, "The stepper goes from one limit switch to the other and back");
    }

    #[test]
    fn a_part_that_tells_and_one_that_does_are_a_program() {
        // Round 30: on a chip of every kind, for a keypad and a stepper want more pins than the four spare ones, and two jobs of a small board
        // share one.
        let mut missing = Vec::new();
        for id in ["esp32-c3-supermini", "esp32-devkit-v1", "esp32-s3-devkitc-1", "rp2040-zero", "bluepill"] {
            let board = crate::boards::find(id).unwrap();
            for (tells, when, _) in TELLS {
                for other in DOES.iter().map(|(name, _)| *name).chain(SHOWS.iter().map(|(name, _)| *name)) {
                    let (tells, other) = (wires::parts().find(tells).unwrap(), wires::parts().find(other).unwrap());
                    let Some(wish) = wishes_of(tells, other).into_iter().next() else {
                        assert!(when.is_empty(), "{}, {}", tells.name, other.name);
                        continue;
                    };
                    let Some(answer) = in_one_program(tells, other, "", board) else {
                        // No program is put together for an RGB LED yet. Four digits have no room for a place or for the weather. And the eight
                        // wires of a keypad with the four of a stepper, or with a display, are more than a small board has.
                        let is_half = other.name == "RGB LED" && (wishes::half_known(&wish, board).is_some() || tells.name == "keypad");
                        let is_too_long = ["GPS module", "BME280"].contains(&tells.name.as_str()) && SHOWS.iter().any(|(name, _)| *name == other.name);
                        if !is_half && !is_too_long {
                            missing.push(format!("{id}: {wish}"));
                        }
                        continue;
                    };
                    // No two wires go to the same pin, but for the two of the bus and those of the power.
                    let mut pins = BTreeSet::new();
                    for wire in answer.wires.iter().filter(|wire| wire.carries == Carries::Signal && !wire.beside.contains("SDA") && !wire.beside.contains("SCL")) {
                        assert!(pins.insert(wire.to.clone()), "{id}: {wish}: {} twice in {:?}", wire.to, answer.wires);
                    }
                }
            }
        }
        assert!(missing.len() <= 12, "{} without a program: {missing:#?}", missing.len());
    }

    #[test]
    fn the_lines_of_a_note_that_switch_another_part_say_so() {
        // Round 30: a keypad with what it opens is one program now, and the note stands first below it.
        let keypad_servo = on("keypad and servo");
        assert!(keypad_servo.more.contains("Keypad::new") && keypad_servo.more.contains("Servo::new"), "{}", keypad_servo.more);
        assert_eq!(keypad_servo.related[0].0, "A lock that opens with a code");
        assert!(on("servo with bluetooth").also.contains("switch the light of the board"));
        assert!(on("rfid and servo").also.contains("told for a relay. For the servo"));
    }

    #[test]
    fn two_parts_are_understood_in_the_words_of_a_class() {
        for (question, title) in [
            ("servo and button code", "When the button is pressed, the servo"),
            ("stepper motor with ultrasonic sensor", "When something is nearer than 20 cm, the stepper turns"),
            ("servo with bluetooth", "A light from the phone"),
            ("how do i connect the hx711 and an lcd", "The weight on the LCD"),
            ("rfid and servo code", "A card that opens a door"),
            ("keypad with relay", "When the right code is typed on the keypad, the relay goes on"),
            ("control servo with rotary encoder", "The encoder sets where the servo stands"),
            ("mpu6050 and servo", "The tilt sets where the servo stands"),
            ("joystick and stepper motor code", "The joystick turns the stepper, either way"),
            ("load cell and buzzer", "When more than 500 grams lie on the scale, it beeps"),
            ("temperature sensor and lcd", "The temperature and the humidity on the LCD"),
            ("keypad and oled", "The key you press stands on the OLED"),
            ("Controlling relay using a potentiometer", "When the knob is above 500, the relay goes on"),
            ("how to display button value on oled", "The button on the OLED"),
            ("ir remote and oled", "The key of the remote on the OLED"),
            ("control a relay with bluetooth", "A light from the phone"),
            ("dc motor and l298n", "L298N: wires and code"),
            ("relay and buzzer", "Relay module and buzzer"),
            ("ldr and led", "When it is dark, the LED goes on"),
            ("connect an esp32 cam with a pir sensor", "A camera on a board"),
            ("control a servo with wifi", "A web server on the board"),
            ("dht11 and a web server", "Seeing it on the phone"),
        ] {
            let answer = on(question);
            assert!(answer.title.starts_with(title), "{question}: {}", answer.title);
        }
        for question in [
            "servo or stepper motor",
            "what is the difference between a servo and a stepper",
            "why does the servo shake when the relay switches",
            "two servos and a joystick",
            "servo code",
            "first ws2812 led lights up green",
            "use a servo without a library",
        ] {
            assert!(named(question).is_none(), "{question}");
        }
    }
}
