//! A part at a pin, and nothing that it shall do: "connect the light sensor to pin 34", "wire a buzzer to pin 15", "read the
//! button on pin 4". It gets the shortest program that shows whether the wires are right.
//!
//! Round 24, 27 December 2026. Such a line is read as the wish that tries the part out, and goes its way from there.

use super::*;

/// The words of a part, and the wish that tries it out. "#" stands for the pin.
const PARTS: [(&str, &str); 15] = [
    ("button pushbutton buttons", "tell me when the button on pin # is pressed"),
    ("motion pir", "detect motion with the pir sensor on pin #"),
    ("touch", "detect a touch with the touch sensor on pin #"),
    ("reed door", "tell me when the door sensor on pin # is open"),
    ("ldr photoresistor", "read the light sensor on pin #"),
    ("soil moisture", "read the soil moisture on pin #"),
    ("potentiometer knob pot", "read the knob on pin #"),
    ("dht dht11 dht22 temperature temp humidity", "read the dht22 on pin #"),
    ("buzzer beeper speaker", "beep on pin # at startup"),
    ("servo servos", "turn the servo on pin # to 90 degrees"),
    ("relay", "toggle the relay on pin # every 2 seconds"),
    ("led leds light lamp", "blink the led on pin # every second"),
    ("motor", "toggle the motor on pin # every 5 seconds"),
    ("fan", "toggle the fan on pin # every 5 seconds"),
    ("pump", "toggle the pump on pin # every 5 seconds"),
];

const WIRES: &str = "wire wires wiring connect connects connecting connected hook hooks attach attaches plug plugs put add adds setup install read use mount link join drive drives control controls \
    place solder";
/// Words that may stand beside the part and change nothing.
const BESIDE: &str = "small little big water cooling external push tactile digital analog output input signal data red green blue yellow white orange sensor sensors module motor micro sg90 hc sr501 \
    capacitive passive active own on to into onto at up in of from off for through with and project circuit breadboard one single value reading light diode resistor ground gnd leg \
    detector pwm by board esp32 pins pin here there correctly properly first";

/// The wish that tries a part out, where only the part and its pin are named.
pub(super) fn tried_out(question: &str) -> Option<String> {
    if question.len() > 120 || question.contains(['`', '{', '=', ';', '?']) {
        return None;
    }
    let words = words_in(question);
    let pins = pinned::all_in(&words);
    // "D2" is printed on many boards. Such a name goes along, and beside the program stands what it means here.
    let pin = match (pins.as_slice(), pinned::labels_in(question).as_slice()) {
        ([pin], []) => pin.to_string(),
        // The button of the board would answer for one at D2, so a note does.
        ([], [label]) if !has("button pushbutton buttons", &words) => label.to_lowercase(),
        _ => return None,
    };
    let is_no_order = has(REFUSED, &words) || has("when while every each then until startup", &words) || words.first().is_some_and(|first| is_in(first, "is are will was has my how can does do the it"));
    if is_no_order || !has(WIRES, &words) || words.len() > 16 {
        return None;
    }
    let plain: Vec<&String> = words.iter().filter(|word| !word.starts_with('@')).collect();
    let named: Vec<&(&str, &str)> = PARTS.iter().filter(|(names, _)| plain.iter().any(|word| is_in(word, names))).collect();
    // "A light sensor" is one part, and "the button and the led" are two. A servo is a motor, and a button may be a red one.
    let part = match named.as_slice() {
        [part] => part,
        [part, light] if light.0.starts_with("led") && !has("led leds", &words) && part.0 != "relay" => part,
        [part, motor] if part.0.starts_with("servo") && motor.0 == "motor" => part,
        // "A fan motor", "the motor of the pump".
        [motor, part] if motor.0 == "motor" && is_in(part.0, "fan pump") => part,
        _ => return None,
    };
    let is_known = plain.iter().all(|word| is_in(word, ASK) || is_in(word, WIRES) || is_in(word, BESIDE) || is_in(word, part.0));
    is_known.then(|| part.1.replace('#', &pin))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_at_a_pin_is_tried_out() {
        let on = |question: &str| answer(question, boards::find("esp32-devkit-v1").unwrap());
        for (question, title, piece) in [
            ("wire a push button to pin 4", "When the button is pressed, it tells the computer", "Button::at(4)"),
            ("read the push button on pin 4", "When the button is pressed, it tells the computer", "Button::at(4)"),
            ("wire the button to pin twenty seven", "When the button is pressed, it tells the computer", "Button::at(27)"),
            ("connect the light sensor to pin 34", "The light in the Serial tab", "board.analog(34)"),
            ("add a buzzer on pin d5", "At the start, it beeps", "Buzzer::new(PIN_A)"),
            ("connect the water pump to pin 15", "Every 5 seconds, the pump runs or stops", "board.output(15)"),
            ("wire a motion sensor to pin five", "When somebody moves, it tells the computer", "board.input(5)"),
            ("please wire a buzzer to pin 15", "At the start, it beeps", "Buzzer::new(15)"),
            ("connect the servo to pin fourteen", "The servo at 90 degrees", "Servo::new(14)"),
            ("drive a servo on pin 18 using pwm", "The servo at 90 degrees", "Servo::new(18)"),
            ("connect temp sensor to pin 13", "The temperature and the humidity in the Serial tab", "Dht::dht22(13)"),
            ("hook up a relay to pin 26", "Every 2 seconds, the relay goes on or off", "board.output(26)"),
            ("connect a red led to pin 25", "Every second, the LED blinks", "Light::at(25)"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            assert!(told.also.contains("whether the wires are right"), "{question}: {}", told.also);
        }
        for question in [
            "which pin do i connect the servo to",
            "how do i connect a servo to pin 9",
            "connect the button to the board",
            "wire the screen to pin 5",
            "my servo on pin 9 does not move",
        ] {
            assert!(on(question).is_none(), "{question}: {}", on(question).unwrap().title);
        }
    }
}
