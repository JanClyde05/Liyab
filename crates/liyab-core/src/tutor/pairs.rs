//! Two parts in one breath: "rfid and servo code", "keypad with a relay", "connect a button and a stepper".
//!
//! Round 25, 28 December 2026. So a class asks for its project, and nobody says what shall happen. Of 110 such pairs, written
//! for this, 61 got a question back or nothing. But most parts have one usual job beside another: a button sets something off, a servo turns, and a display shows
//! what a sensor reads. So the wish is put into words here, and `wishes.rs` makes its program as it does of every other wish.
//! What two parts are mostly joined for may stand in a note. And where there is neither, she shows both of them, each with its
//! wires and its lines, and says how the two come into one program.

use super::wires::{is_in, plain, Part};
use super::*;

/// What a part tells: when it sets something off, and what of it can be shown.
const TELLS: [(&str, &str, &str); 28] = [
    ("button", "the button is pressed", ""),
    ("limit switch", "the switch is pressed", ""),
    ("touch sensor", "it is touched", ""),
    ("PIR sensor", "somebody moves", ""),
    ("HC-SR04", "something is nearer than 20 cm", "the distance"),
    ("vibration sensor", "it is shaken", ""),
    ("reed switch", "the door is open", ""),
    ("hall sensor", "a magnet is near", ""),
    ("DHT22", "it is hotter than 30 degrees", "the temperature and the humidity"),
    ("LDR", "it is dark", "the ldr"),
    ("gas sensor", "there is gas", "the gas level"),
    ("soil moisture sensor", "the soil is dry", "the soil moisture"),
    ("rain sensor", "it rains", ""),
    ("water level sensor", "the tank is low", "the water level"),
    ("flame sensor", "it sees a flame", ""),
    ("sound sensor", "it hears a clap", ""),
    ("IR receiver", "a key of the remote is pressed", ""),
    ("potentiometer", "the knob is above 50", "the knob"),
    ("joystick", "", "the joystick"),
    ("DS18B20", "", "the temperature of the ds18b20"),
    ("HX711", "", "the weight"),
    ("MPU6050", "", "the mpu6050"),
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
    // No program is put together for these yet: half of one stands there, and says so.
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

/// Where something is shown.
const SHOWS: [(&str, &str); 3] = [("OLED display", "on the oled"), ("LCD 1602", "on the lcd"), ("TM1637", "on the four digits")];

/// What two parts are mostly joined for, where a note tells it, or one of the usual next questions. The last two say what its
/// lines switch, and for which parts that is what was asked: for another one she says so.
const NOTED: [(&str, &str, &str, &str, &str); 6] = [
    ("RC522|PN532|fingerprint sensor", "servo|relay module|solenoid lock|DC motor|stepper motor", "card-door", "a relay", "relay module|solenoid lock"),
    ("keypad", "servo|relay module|solenoid lock|DC motor|stepper motor", "door-code", "a relay", "relay module|solenoid lock"),
    ("HC-05", "LED|relay module|servo|DC motor|L298N|buzzer|WS2812 strip", "how-phone-switches", "the light of the board", "LED"),
    ("SD card module", "DHT22|DS18B20|LDR|HC-SR04|soil moisture sensor|BME280|BH1750|potentiometer|gas sensor|MPU6050|INA219|GPS module|DS3231|HX711", "data-logger", "", ""),
    ("DS3231", "LED|relay module|buzzer|servo|water pump|solenoid lock", "how-at-a-time", "a lamp on a pin", "LED|relay module|water pump|solenoid lock"),
    // An ESP32-CAM with a motion sensor: what the board for a camera needs, and that a motion sensor alone may be enough.
    ("camera module", "PIR sensor|HC-SR04|button", "camera", "", ""),
];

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
    let is_it = |said: &str, name: &str| said == name || said.strip_suffix('s') == Some(name);
    let place = |name: Vec<String>| words.windows(name.len().max(1)).position(|window| window.iter().zip(&name).all(|(said, word)| is_it(said, word)));
    part.names().map(plain).filter(|name| !name.is_empty()).filter_map(place).min().unwrap_or(usize::MAX)
}

/// The two parts of a question that names two, and asks for nothing but them, in the order they are named.
fn named(question: &str) -> Option<(&'static Part, &'static Part)> {
    const ASKS_FOR_MORE: &str = "what whats which why when where who whose is are was does did will vs versus or without instead";
    const TOGETHER: &str = "together both same time combine combined integrate integrated between interface interfacing interfaced project projects system work push motor";
    let mut words = plain(question);
    if words.len() > 16 || question.contains(['`', '{', '(', '=', ';']) || words.iter().any(|word| is_in(word, ASKS_FOR_MORE)) {
        return None;
    }
    // "A servo with bluetooth": in a class that is the small module, and the note tells of the one in the chip as well.
    if let Some(at) = words.iter().position(|word| word == "bluetooth").filter(|_| !question.to_lowercase().contains("hc")) {
        words.splice(at..=at, plain("bluetooth module"));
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
fn wish_of(tells: &Part, other: &Part) -> Option<String> {
    let (_, when, reading) = TELLS.iter().find(|(name, ..)| *name == tells.name)?;
    let place = SHOWS.iter().find(|(name, _)| *name == other.name).map(|(_, place)| place);
    if let Some(place) = place {
        return match (reading.is_empty(), when.is_empty()) {
            (false, _) => Some(format!("show {reading} {place}")),
            (true, false) if *place != "on the four digits" => Some(format!("when {when} show \"Hello\" {place}")),
            _ => None,
        };
    }
    let (_, deed) = DOES.iter().find(|(name, _)| *name == other.name)?;
    (!when.is_empty()).then(|| format!("when {when}, {deed}"))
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
    let wish = either_way.iter().find_map(|(one, other)| wish_of(one, other));
    if let Some(answer) = wish.as_ref().and_then(|wish| wishes::with_practice(wish, board)) {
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
        for (drivers, driven) in DRIVES {
            assert!(drivers.split('|').chain(driven.split('|')).all(|name| parts.find(name).is_some()), "{drivers}, {driven}");
        }
    }

    #[test]
    fn a_part_that_tells_and_one_that_does_are_a_program() {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        for (tells, when, reading) in TELLS {
            for other in DOES.iter().map(|(name, _)| *name).chain(SHOWS.iter().map(|(name, _)| *name)) {
                let (tells, other) = (wires::parts().find(tells).unwrap(), wires::parts().find(other).unwrap());
                let Some(wish) = wish_of(tells, other) else {
                    assert!(when.is_empty() || (reading.is_empty() && other.name == "TM1637"), "{}, {}", tells.name, other.name);
                    continue;
                };
                let is_whole = wishes::with_practice(&wish, board).is_some();
                // Four digits have no room for a place or for the weather: then she shows both cards.
                let is_half = ["stepper motor", "WS2812 strip", "RGB LED"].contains(&other.name.as_str()) && wishes::half_known(&wish, board).is_some();
                assert!(is_whole || is_half || other.name == "TM1637", "{wish}");
            }
        }
    }

    #[test]
    fn the_lines_of_a_note_that_switch_another_part_say_so() {
        let keypad_servo = on("keypad and servo");
        assert!(keypad_servo.title == "A lock that opens with a code" && keypad_servo.also.contains("switch a relay. For the servo"), "{:?}", keypad_servo.also);
        assert!(!on("keypad and relay").also.contains("The lines here switch"));
        assert!(on("servo with bluetooth").also.contains("switch the light of the board"));
        assert!(on("rfid and servo").also.contains("told for a relay. For the servo"));
    }

    #[test]
    fn two_parts_are_understood_in_the_words_of_a_class() {
        for (question, title) in [
            ("servo and button code", "When the button is pressed, the servo"),
            ("stepper motor with ultrasonic sensor", "When something is nearer than 20 cm: turn the stepper"),
            ("servo with bluetooth", "A light from the phone"),
            ("how do i connect the hx711 and an lcd", "The weight on the LCD"),
            ("rfid and servo code", "A card that opens a door"),
            ("keypad with relay", "A lock that opens with a code"),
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
