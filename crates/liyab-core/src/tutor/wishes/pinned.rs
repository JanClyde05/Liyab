//! A pin that the wish names: "sound a buzzer on pin 14 when the tank is empty".
//!
//! Round 23, 27 December 2026. Of 2,479 wishes 43 name a pin by its number, and whoever does has his wire there already. The
//! number stays with the part it stands beside. Where the board cannot do it she says so, and takes the pin of the examples.

use super::*;

/// What an Arduino prints beside its pins: "A0" at the first that measures, "D2" at one that is high or low. Which pin of this
/// board that is, nobody can tell.
fn is_a_label(words: &[String], at: usize) -> bool {
    let counted = |letter: char, most: u8| words[at].strip_prefix(letter).and_then(|rest| rest.parse::<u8>().ok()).is_some_and(|pin| pin <= most);
    let is_beside = |list: &str| {
        let before = at.checked_sub(1).and_then(|before| words.get(before));
        before.is_some_and(|word| is_in(word, list)) || words.get(at + 1).is_some_and(|next| next == "pin")
    };
    (counted('a', 7) && is_beside("pin analog adc on from at to read gpio")) || (counted('d', 13) && is_beside("pin digital on at to gpio"))
}

/// Such labels in a wish, in capital letters as they are printed.
pub(super) fn labels_in(question: &str) -> Vec<String> {
    let said = question.to_lowercase();
    let words: Vec<String> = said.split(|letter: char| !letter.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_string).collect();
    (0..words.len()).filter(|at| is_a_label(&words, *at)).map(|at| words[at].to_uppercase()).collect()
}

/// "On pin 14" is one word from here on, "@14", and goes wherever the words around it go. Where no such word leads to it, as
/// in "toggle pin 6", the pin is the thing itself, and its name stays: "toggle pin @6".
pub(super) fn with_marks(words: &[String]) -> Vec<String> {
    const LEADS: &str = "on to at from of using with in via into through";
    const BESIDE: &str = "the my an a adc analog digital pwm input output board";
    let small = |value: f64| (value.fract() == 0.0 && (0.0..=48.0).contains(&value)).then_some(value as u8);
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    while at < words.len() {
        // A label goes with the words that lead to it, and what measures stays something that measures.
        if is_a_label(words, at) {
            let lead = out.iter().rposition(|word| !is_in(word, BESIDE) && !is_in(word, "pin gpio")).filter(|lead| is_in(&out[*lead], LEADS));
            let is_analog = words[at].starts_with('a') || out[lead.unwrap_or(out.len())..].iter().any(|word| is_in(word, "analog adc"));
            out.truncate(lead.unwrap_or(out.len()));
            out.extend(is_analog.then(|| "analog".to_string()));
            at += 1 + usize::from(lead.is_some() && words.get(at + 1).is_some_and(|next| next == "pin"));
            continue;
        }
        let glued = ["gpio", "gp", "pin", "io"].iter().find_map(|kind| words[at].strip_prefix(kind)?.parse::<u8>().ok());
        let behind = at + 1 + usize::from(words.get(at + 1).is_some_and(|next| is_in(next, "number no")));
        let apart = || words.get(behind).filter(|_| is_in(&words[at], "pin gpio gp io")).and_then(|next| small(number(next)?));
        let (pin, next) = match (glued, glued.is_none().then(apart).flatten()) {
            (Some(pin), _) => (pin, at + 1),
            (_, Some(pin)) => (pin, behind + 1),
            _ => {
                out.push(words[at].clone());
                at += 1;
                continue;
            }
        };
        let lead = out.iter().rposition(|word| !is_in(word, BESIDE)).filter(|lead| is_in(&out[*lead], LEADS));
        match lead {
            Some(lead) => {
                // What measures a voltage is another sensor than one that sends its numbers: that word stays.
                let is_analog = out[lead..].iter().any(|word| is_in(word, "analog adc"));
                out.truncate(lead);
                out.extend(is_analog.then(|| "analog".to_string()));
            }
            None => out.push("pin".into()),
        }
        out.push(format!("@{pin}"));
        at = next;
    }
    out
}

fn of_a_mark(word: &str) -> Option<u8> {
    word.strip_prefix('@')?.parse().ok()
}

/// The pins that some words name.
pub(super) fn all_in(words: &[String]) -> Vec<u8> {
    words.iter().filter_map(|word| of_a_mark(word)).collect()
}

/// The words without the pin that stands among them, and the pin. Nothing where there are two: which is for what?
pub(super) fn apart(words: &[String]) -> Option<(Vec<String>, Option<u8>)> {
    let pins = all_in(words);
    (pins.len() <= 1).then(|| (words.iter().filter(|word| of_a_mark(word).is_none()).cloned().collect(), pins.first().copied()))
}

/// Gives a deed the pin that stands beside it. A line to the computer has none.
pub(super) fn of_a_deed(mut deed: Deed, pin: Option<u8>) -> Option<Deed> {
    if pin.is_some() {
        match &mut deed.thing {
            Thing::Light { is_own } | Thing::Blink { is_own, .. } | Thing::Fade { is_own } | Thing::Dim { is_own, .. } => *is_own = true,
            Thing::Print | Thing::Restart | Thing::Shown { .. } | Thing::Color { .. } | Thing::Unnamed => return None,
            _ => {}
        }
        deed.pin = pin;
    }
    Some(deed)
}

/// Whether a pin can be named for a piece at all: it wants one pin, or one that measures. A display has two, and a sensor
/// on the bus has its place.
pub(super) fn has_room_for_one(setup: &str) -> bool {
    let measures = setup.contains("(ANALOG)") && !setup.contains("ANALOG_B");
    !setup.contains("{2}") && (setup.contains("{1}") != measures)
}

/// The light and the button of the board are what they are, also when somebody calls them by their pins.
pub(super) fn at_home(wish: &mut Wish, board: &Board) {
    let is_at = |name: Option<&str>, pin: Option<u8>| pin.is_some() && name.and_then(crate::boards::pin_number) == pin;
    for deed in &mut wish.deeds {
        if let Thing::Light { is_own } | Thing::Blink { is_own, .. } | Thing::Fade { is_own } | Thing::Dim { is_own, .. } = &mut deed.thing {
            if is_at(board.led.map(|led| led.pin), deed.pin) {
                *is_own = false;
                deed.pin = None;
            }
        }
    }
    if let Some(caused) = &mut wish.caused {
        if is_at(board.button, caused.pin) && matches!(caused.cause.name.as_str(), "press" | "held") {
            caused.pin = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pin_goes_with_the_words_it_stands_beside() {
        for (question, marked) in [
            ("sound a buzzer on pin 14 when the tank is empty", "sound a buzzer @14 when the tank is empty"),
            ("read the light level with a photoresistor on gpio34", "read the light level with a photoresistor @34"),
            ("make a beep when pin 12 goes high", "make a beep when pin @12 goes high"),
            ("toggle pin six every second", "toggle pin @6 every second"),
            ("read the voltage from the analog pin 26", "read the voltage analog @26"),
            ("print the value of pin number 3", "print the value @3"),
            ("blink the led on pin fifteen three times", "blink the led @15 three times"),
            // What a maker prints on his board is no number of the chip: which pin it is, the answer says.
            ("read the value from pin a0", "read the value analog"),
            ("print the analog value of a0 pin", "print the analog value analog"),
            ("turn on the led on pin d5 when the button is pressed", "turn on the led when the button is pressed"),
        ] {
            assert_eq!(words_in(question).join(" "), marked, "{question}");
        }
        for (question, label) in [
            ("read the value from pin a0", "A0"),
            ("Turn on the led on pin D5", "D5"),
            ("connect the knob to a0 and the light sensor to a1", "A0 A1"),
            ("a 2 second beep", ""),
            ("read a potentiometer", ""),
            ("play the note a4", ""),
        ] {
            assert_eq!(labels_in(question).join(" "), label, "{question}");
        }
    }

    #[test]
    fn a_part_stands_where_the_wish_says() {
        let on = |board: &str, question: &str| answer(question, boards::find(board).unwrap()).unwrap_or_else(|| panic!("{question}: nothing"));
        let to = |told: &Answer, leg: &str| told.wires.iter().find(|wire| wire.leg.contains(leg)).unwrap_or_else(|| panic!("{leg}: {:?}", told.wires)).to.clone();
        let tank = on("esp32-devkit-v1", "sound a buzzer on pin 14 when the water tank is empty");
        assert!(tank.more.contains("Buzzer::new(14)") && tank.more.contains("board.analog(ANALOG)"), "{}", tank.more);
        assert!(tank.wires.iter().any(|wire| wire.to == "GPIO14"), "{:?}", tank.wires);
        let pump = on("esp32-devkit-v1", "i want to turn on a water pump on pin 25 when the soil is dry");
        assert!(pump.more.contains("let mut pump = board.output(25);"), "{}", pump.more);
        assert_eq!(to(&pump, "IN"), "GPIO25");
        let light = on("esp32-devkit-v1", "read the light level with a photoresistor on pin 34");
        assert!(light.more.contains("board.analog(34)"), "{}", light.more);
        let beep = on("esp32-devkit-v1", "make a beep when pin 27 goes high");
        assert!(beep.more.contains("board.input(27)") && beep.more.contains("Buzzer::new(PIN_"), "{}", beep.more);
        let asked = on("esp32-devkit-v1", "how to check if pin 14 is high");
        assert!(asked.more.contains("board.input(14)") && asked.more.contains("println!(\"the pin is high\");"), "{}", asked.more);
        let pulse = on("esp32-devkit-v1", "toggle pin 27 every 2 seconds");
        assert!(pulse.more.contains("let mut output = board.output(27);") && pulse.more.contains("wait_ms(2000);"), "{}", pulse.more);
        assert_eq!(pulse.title, "Every 2 seconds, the pin changes");
        let button = on("esp32-devkit-v1", "turn on the relay when the button on pin 27 is pressed");
        assert!(button.more.contains("Button::at(27)") && button.more.contains("if button.was_pressed()"), "{}", button.more);
        // Two parts never get the same pin: PIN_A of the Super Mini is GPIO5.
        let door = on("esp32-c3-supermini", "beep on pin 5 when the door opens");
        assert!(door.more.contains("Buzzer::new(5)") && door.more.contains("input_pullup(PIN_B)"), "{}", door.more);
        // What the board cannot do is said, and the pin of the examples stands there.
        let none = on("esp32-c3-supermini", "read the light level with a photoresistor on pin 34");
        assert!(none.more.contains("board.analog(ANALOG)") && none.also.contains("no GPIO34"), "{}", none.also);
        let reads = on("esp32-devkit-v1", "sound a buzzer on pin 34 when the door opens");
        assert!(reads.more.contains("Buzzer::new(PIN_") && reads.also.contains("GPIO34 only reads"), "{}", reads.also);
        let letters = on("bluepill", "sound a buzzer on pin 14 when the door opens");
        assert!(letters.also.contains("a letter as well"), "{}", letters.also);
        // The light of the board by its number is the light of the board.
        let own = on("esp32-devkit-v1", "turn on the light on pin 2 when it is dark");
        assert!(own.more.contains("board.led.on();"), "{}", own.more);
        // Two pins in one half, or one for a part that has two: the notes are asked.
        // And a temperature that is a voltage is none of the sensors she has the lines of.
        for question in ["beep on pin 4 and pin 5 every second", "show the distance with an hc-sr04 on pin 5", "plot the temperature from adc pin 34"] {
            assert!(answer(question, boards::find("esp32-devkit-v1").unwrap()).is_none(), "{question}");
        }
    }
}
