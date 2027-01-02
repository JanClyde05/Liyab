//! What is told from the computer: "control an LED with the serial monitor", "the relay over the serial port", "a strip whose color I type",
//! "the light as bright as the number I type".
//!
//! Round 30, 2 January 2027. Seven of 113 titles that nobody had read before ask for a part to be told from the serial monitor, and one of them
//! got its program. Where the words are named that are typed ("when I send 1"), `commands.rs` and `by_hand.rs` have it.

use super::*;

const LAMPS: &str = "led leds light lights lamp lamps bulb";
const STRIPS: &str = "strip strips neopixel neopixels ws2812 ws2812b fastled";
/// The computer, what is typed there, and what a part does.
const AROUND: &str = "serial monitor port input inputs command commands communication communications com console terminal computer computers pc laptop keyboard keyboards type types typed typing enter enters entered entering \
    send sends sent sending receive received receives receiving get gets with by using use uses via through over from on off in of and or then to at when after for into an a the is are control controls controlling controlled controller \
    change changes changing set sets setting adjust adjusting turn turns turning switch switches switching toggle toggles toggling number numbers value values user users led rgb module pin external my i your its data letter letters \
    character characters char key based depending state leave leaves leaving keep keeps stay stays lit program code sketch single simple basic dc small gear whatever what";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Told {
    /// 1 switches it on, and 0 off.
    Switch { thing: &'static str },
    /// 1, 2 and 3 are a light each.
    Each { many: usize },
    /// It blinks as often as the number says.
    Blinks,
    Brightness { is_a_strip: bool },
    Color { is_a_strip: bool },
    /// The servo goes to the angle.
    Angle,
    /// The motor turns as fast as the number says.
    Speed,
    /// A servo and a motor: the word before the number says which.
    AngleAndSpeed,
}

pub(super) fn told_in(question: &str) -> Option<Told> {
    if question.len() > 170 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let words = words_in(question);
    if words.len() > 26 || heard::is_no_order(&words) || commands::command_in(question).is_some() {
        return None;
    }
    let said = format!(" {} ", words.join(" "));
    let says = |ways: &[&str]| ways.iter().any(|way| said.contains(way));
    // "Toggle it when I type t", "when I type something": a word is named, or any word does it, and `wishes.rs` has that.
    if has("when", &words) && has("type types typed", &words) {
        return None;
    }
    let is_typed = has("type types typed typing", &words) && has("i you user number", &words);
    let comes_from_there = has("serial", &words) || is_typed || says(&[" user input ", " from the computer ", " from my computer ", " from a computer ", " from pc ", " from the pc ", " from my pc ", " computer keyboard ", " pc keyboard "]);
    // What the board says to the computer, a port between two boards, and a second part that sets something off are other wishes.
    const ELSE: &str = "print prints printing printed show shows showing display displays displaying plot plots plotter log logs logging sensor sensors software hardware uart rs485 rs232 modbus arduinos esp32s boards stepper steppers \
        button buttons knob potentiometer pot joystick keypad remote text texts message messages string strings lcd oled tm1637 segment matrix rfid baud rate buffer parse array available multiple always";
    if !comes_from_there || has(ELSE, &words) || has("press presses pressed click", &words) || says(&[" serial number ", " serial numbers "]) {
        return None;
    }
    let found = |told: Told, more: &[&str]| {
        let is_known = |word: &String| number(word).is_some() || [ASK, SMALL, AROUND].iter().chain(more).any(|list| is_in(word, list));
        let strange: Vec<&String> = words.iter().filter(|word| !is_known(word)).collect();
        (strange.len() <= 2 && !strange.iter().any(|word| heard::is_a_part(word))).then_some(told)
    };
    let is_bright = has("brightness bright brighter dim dims dimmer dimming fade fades fading pwm", &words);
    let names_a_color = has("color colors rgb", &words) || has(COLOR, &words);
    const SHINES: &str = "brightness bright brighter dim dims dimmer dimming pwm color colors level percent";
    if has(STRIPS, &words) {
        let told = if is_bright { Told::Brightness { is_a_strip: true } } else { Told::Color { is_a_strip: true } };
        return found(told, &[LAMPS, STRIPS, SHINES, COLOR]);
    }
    // "The motor and the servo over serial": a motor that stands apart from the word servo is another one.
    let is_another_motor = words.iter().enumerate().any(|(at, word)| is_in(word, "motor motors") && !at.checked_sub(1).is_some_and(|before| is_in(&words[before], "servo servos stepper")));
    if has("servo servos", &words) && is_another_motor {
        return (by_hand::many_of(&words, "servo servos") <= 1).then(|| found(Told::AngleAndSpeed, &["servo motor motors angle speed position degrees percent both l298n driver"])).flatten();
    }
    if has("servo servos sg90 mg90s mg995 mg996r", &words) {
        return (by_hand::many_of(&words, "servo servos") <= 1).then(|| found(Told::Angle, &["servo sg90 mg90s mg995 mg996r motor angle angles degree degrees position positions move moves moving rotate rotates go goes"])).flatten();
    }
    const SWITCHED: [(&str, &str); 7] = [
        ("relay relays", "relay"),
        ("pump pumps", "pump"),
        ("fan fans", "fan"),
        ("valve valves solenoid solenoids", "valve"),
        ("heater heaters", "heater"),
        ("lock locks", "lock"),
        ("buzzer buzzers", "buzzer"),
    ];
    if let Some((ways, thing)) = SWITCHED.iter().find(|(ways, _)| has(ways, &words)) {
        return (!has("speed times tone", &words)).then(|| found(Told::Switch { thing }, &[ways, "module channel water"])).flatten();
    }
    if has("motor motors", &words) {
        return found(Told::Speed, &["motor motors speed fast faster slower l298n l298 l293d driver direction start starts stop stops run runs forward backward"]);
    }
    if !has(LAMPS, &words) {
        return None;
    }
    let many = words.windows(2).find(|pair| is_in(&pair[1], "led leds lights lamps different")).and_then(|pair| number(&pair[0])).filter(|many| (2.0..=4.0).contains(many)).map(|many| many as usize);
    let told = if let Some(many) = many {
        Told::Each { many }
    } else if names_a_color {
        Told::Color { is_a_strip: false }
    } else if is_bright {
        Told::Brightness { is_a_strip: false }
    } else if has("blink blinks blinking flash flashes flashing", &words) {
        Told::Blinks
    } else {
        Told::Switch { thing: "light" }
    };
    found(told, &[LAMPS, SHINES, COLOR, "blink blinks blinking flash flashes flashing times often different fast"])
}

/// The lines that hear a number between two ends, and what is done with it.
fn with_a_number(name: &str, ends: (i32, i32), does: &str) -> String {
    format!("if let Some({name}) = heard().and_then(|line| line.number()) {{\n    let {name} = {name}.clamp({}, {}) as u32;\n{}}}\nwait_ms(20);", ends.0, ends.1, moved_in(does, 1))
}

pub(super) fn told_made(told: Told, draft: &mut Draft) -> Option<Made> {
    const STRIP: &str = "const LIGHTS: usize = 8;  // how many lights your strip has\nlet mut strip = Strip::new({1}, LIGHTS);";
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    let (title, code) = match told {
        Told::Switch { thing } => {
            draft.say("The words you did not say: 1 and 0 stand here.");
            return by_hand::hand_made(&by_hand::Hand::TypedSwitch { thing, on: "1".into(), off: "0".into() }, draft);
        }
        Told::Angle => return Some(turns::turn_made(&turns::Turn::Typed, None, draft)),
        Told::Speed => return Some(motors::goal_made(motors::Goal::Typed, draft)),
        Told::AngleAndSpeed => {
            draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
            draft.take("let mut motor = Motor::new({1}, {2});", "L298N", "driver", false);
            draft.say("Type servo 90 or motor 50 in the Serial tab and press Enter. The speed goes from -100 to 100, and below 0 it turns the other way.");
            let body = "if let Some(line) = heard() {\n    if let Some(angle) = line.number_after(\"servo\") {\n        servo.turn_to(angle.clamp(0, 180) as u32, 500);\n        println!(\"the servo is at {}\", angle.clamp(0, 180));\n    } \
                        else if let Some(percent) = line.number_after(\"motor\") {\n        motor.speed(percent.clamp(-100, 100));\n        println!(\"the motor runs at {}\", percent.clamp(-100, 100));\n    } else {\n        println!(\"type servo 90, or motor 50\");\n    }\n}\nwait_ms(10);";
            ("You type an angle for the servo, or a speed for the motor".to_string(), looped(body))
        }
        Told::Each { many } => {
            let names = &["first", "second", "third", "fourth"][..many.clamp(2, 4)];
            for name in names {
                draft.take(&format!("let mut {name} = Light::at({{1}});"), "LED", &format!("{name} LED"), false);
            }
            draft.say("Type the number of a light in the Serial tab and press Enter.");
            let arms: String = names.iter().enumerate().map(|(at, name)| format!("        {} => {name}.toggle(),\n", at + 1)).collect();
            let body = format!("if let Some(number) = heard().and_then(|line| line.number()) {{\n    match number {{\n{arms}        _ => println!(\"a number from 1 to {}\"),\n    }}\n}}\nwait_ms(20);", names.len());
            (format!("You type a number from 1 to {}, and that light goes on or off", names.len()), looped(&body))
        }
        Told::Blinks => {
            draft.say("Type a number in the Serial tab and press Enter.");
            let body = with_a_number("times", (0, 50), "for _ in 0..times {\n    board.led.on();\n    wait_ms(200);\n    board.led.off();\n    wait_ms(200);\n}");
            ("The light blinks as often as the number you type".to_string(), looped(&body))
        }
        Told::Brightness { is_a_strip } => {
            draft.say("Type a number from 0 to 100 in the Serial tab and press Enter.");
            let does = if is_a_strip { "strip.brightness(percent);\nstrip.show();" } else { "board.led.brightness(percent);" };
            let body = looped(&with_a_number("percent", (0, 100), &format!("{does}\nprintln!(\"{{}} percent\", percent);")));
            if is_a_strip {
                draft.take(STRIP, "WS2812 strip", "strip", false);
                ("The strip is as bright as the number you type".to_string(), format!("strip.fill(255, 150, 60);  // warm white\nstrip.brightness(20);\nstrip.show();\n{body}"))
            } else {
                ("The light is as bright as the number you type".to_string(), body)
            }
        }
        Told::Color { is_a_strip } => {
            draft.say("Type red, green, blue, white or off in the Serial tab and press Enter.");
            let does = if is_a_strip { "strip.fill(red, green, blue);\nstrip.show();" } else { "board.led.color(red, green, blue);" };
            let body = format!(
                "if let Some(line) = heard() {{\n    let (red, green, blue) = match line.text() {{\n        \"red\" => (255, 0, 0),\n        \"green\" => (0, 255, 0),\n        \"blue\" => (0, 0, 255),\n        \"white\" => (255, 255, 255),\n        \
                 \"off\" => (0, 0, 0),\n        _ => {{\n            println!(\"red, green, blue, white or off?\");\n            continue;\n        }}\n    }};\n{}}}\nwait_ms(20);",
                moved_in(does, 1)
            );
            if is_a_strip {
                draft.take(STRIP, "WS2812 strip", "strip", false);
                ("The strip takes the color you type".to_string(), format!("strip.brightness(20);  // of 100: they are strong lights\n{}", looped(&body)))
            } else {
                draft.say("The light is the one on the board. Where it has no colors, it only goes on.");
                ("The light takes the color you type".to_string(), looped(&body))
            }
        }
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Some(Made { title, voice: "wish-moment", code: lines.join("\n"), lesson: "the-board-listens" })
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let mut all = vec![
        Told::Each { many: 2 },
        Told::Each { many: 3 },
        Told::Blinks,
        Told::Brightness { is_a_strip: false },
        Told::Brightness { is_a_strip: true },
        Told::Color { is_a_strip: false },
        Told::Color { is_a_strip: true },
        Told::AngleAndSpeed,
    ];
    all.extend(["relay", "pump", "fan", "valve", "buzzer", "light"].map(|thing| Told::Switch { thing }));
    all.into_iter()
        .filter_map(|told| {
            let mut draft = Draft::on(on);
            let made = told_made(told, &mut draft)?;
            (!draft.is_crowded).then_some((format!("typed: {}", made.title), made.code))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_told_from_the_computer_is_understood() {
        for (asked, told) in [
            ("How can I toggle an LED on and off using the arduino serial monitor", Told::Switch { thing: "light" }),
            ("Controlling LED using serial port", Told::Switch { thing: "light" }),
            ("To control LED using serial monitor arduino", Told::Switch { thing: "light" }),
            ("Leaving an LED on after a serial command", Told::Switch { thing: "light" }),
            ("Controlling Relay Using Serial Monitor", Told::Switch { thing: "relay" }),
            ("turn on the pump from the serial monitor", Told::Switch { thing: "pump" }),
            ("Control LED strip via serial monitor", Told::Color { is_a_strip: true }),
            ("set the color of the rgb led over serial", Told::Color { is_a_strip: false }),
            ("controlling servo via serial in Arduino", Told::Angle),
            ("the servo goes to the angle i type", Told::Angle),
            ("control a dc motor from the serial monitor", Told::Speed),
            ("LED blink with Serial Port", Told::Blinks),
            ("Blinking 2 LED having input from serial monitor", Told::Each { many: 2 }),
            ("set the brightness of the led with the serial monitor", Told::Brightness { is_a_strip: false }),
            ("the led is as bright as the number i type", Told::Brightness { is_a_strip: false }),
        ] {
            assert_eq!(told_in(asked), Some(told), "{asked}");
        }
    }

    #[test]
    fn what_the_board_says_to_the_computer_is_another_thing() {
        for asked in [
            "print the distance to the serial monitor",
            "why does my led blink when i open the serial monitor",
            "show the temperature on the lcd and the serial monitor",
            "what is a serial port",
            "serial communication between two arduinos with led",
            "the led goes on when i press the button and it prints to serial",
            "turn on the led with the button and the serial monitor",
            "led strip serial number",
            "led on the serial port is always on",
        ] {
            assert!(told_in(asked).is_none(), "{asked}: {:?}", told_in(asked));
        }
    }
}
