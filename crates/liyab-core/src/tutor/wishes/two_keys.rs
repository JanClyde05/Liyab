//! Two keys for one thing: "one button turns the LED on and another one turns it off", "two keys of the remote for brighter and darker", "two
//! touch sensors move one servo", "the relay goes on when any of three sensors is touched".
//!
//! Round 30, 2 January 2027, out of the titles that she had no program for. The two ways of a motor and of a stepper, and its speed with two
//! buttons, stand in `motors.rs` and `steppers.rs`.

use super::*;

const LAMPS: &str = "led leds light lights lamp lamps bulb";
const MORE_AND_LESS: &str = "increase increases increasing decrease decreases decreasing raise lower higher more less up down gradually plus minus adjust adjusts adjusting change changes changing control controls controlling set vary";
const BRIGHT: &str = "brightness bright brighter dim dims dimmer dimming dimmed dark darker intensity";
const QUICK_OR_SLOW: &str = "speed speeds fast faster slow slower rate duration durations frequency interval intervals period delay time times pace";
const PRESSED: &str = "button buttons pushbutton pushbuttons push press presses pressed pressing key keys click hold holds held switch touch touches touched sensor sensors ttp223 pad pads capacitive remote ir infrared receiver tv";
const AROUND: &str = "with using use uses by from and then to at on off in of for when while if it its them their the a an each every one two three four another other second first both same single input inputs code program sketch make \
    simple via through turn turns turned turning switch switches toggle toggles toggling different start starts stop stops run runs move moves moving goes go is are any either activate activated integrating integrate combine multiple several push \
    module dc ac arduino esp32 own separate lit";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Keys {
    Buttons,
    Pads,
    Remote,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Level {
    Light,
    Strip,
    Motor,
    /// How fast it blinks.
    Pace,
    /// Where a servo stands.
    Angle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pair {
    /// One switches it on, and the other one off.
    OnAndOff { thing: &'static str, keys: Keys },
    /// One makes it more, and the other one less.
    MoreAndLess { level: Level, keys: Keys },
    /// Any of them does it.
    AnyOf { many: usize, keys: Keys, thing: &'static str },
    /// Each of them lights it for a time of its own.
    Times { many: usize },
}

/// What is switched, by its words.
fn switched_in(words: &[String]) -> Option<&'static str> {
    const SWITCHED: [(&str, &str); 7] = [
        ("relay relays", "relay"),
        ("pump", "pump"),
        ("fan", "fan"),
        ("valve solenoid", "valve"),
        ("heater", "heater"),
        ("motor motors", "motor"),
        ("led leds light lights lamp lamps bulb", "light"),
    ];
    let mut found: Vec<&'static str> = SWITCHED.iter().filter(|(ways, _)| has(ways, words)).map(|(_, thing)| *thing).collect();
    // A relay has something behind it: "the relay of the pump".
    if found.contains(&"relay") {
        found = vec!["relay"];
    }
    (found.len() == 1).then(|| found.remove(0))
}

pub(super) fn pair_in(question: &str) -> Option<Pair> {
    if question.len() > 190 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let words = words_in(question);
    if words.len() > 32 || heard::is_no_order(&words) || has("matrix joystick keypad encoder knob potentiometer pot serial lcd oled display screen stepper steppers rfid count counter counts rgb type typed", &words) {
        return None;
    }
    let said = format!(" {} ", words.join(" "));
    let says = |ways: &[&str]| ways.iter().any(|way| said.contains(way));
    let found = |pair: Pair, more: &[&str]| {
        let is_known = |word: &String| number(word).is_some() || [ASK, SMALL, AROUND, PRESSED].iter().chain(more).any(|list| is_in(word, list));
        let strange: Vec<&String> = words.iter().filter(|word| !is_known(word)).collect();
        (strange.len() <= 2 && !strange.iter().any(|word| heard::is_a_part(word))).then_some(pair)
    };
    let one_and_another = says(&[" one button ", " another button ", " other button ", " 1 button and another ", " one key ", " another key ", " other key ", " one touch sensor "]) && has("other another second", &words);
    let buttons = if one_and_another { 2 } else { by_hand::many_of(&words, "button buttons pushbutton pushbuttons") };
    let pads = if has("touch ttp223", &words) { if one_and_another { 2 } else { by_hand::many_of(&words, "touch ttp223 sensors pads").max(1) } } else { 0 };
    let is_remote = has("remote", &words) || (has("ir infrared", &words) && has("receiver control controlled", &words));
    let (keys, many) = if pads > 0 {
        (Keys::Pads, pads)
    } else if is_remote && !has("pushbutton pushbuttons push", &words) && (buttons <= 1 || says(&[" of the remote ", " of my remote ", " on the remote ", " on my remote ", " of a remote "])) {
        (Keys::Remote, 2)
    } else {
        (Keys::Buttons, buttons)
    };
    if many < 2 {
        return None;
    }
    let is_a_light = has(LAMPS, &words);
    let is_a_strip = has("strip strips neopixel neopixels ws2812 ws2812b", &words);
    let is_a_servo = has("servo servos sg90 mg90s mg995 mg996r", &words);
    let is_a_motor = has("motor motors", &words) && !is_a_servo;
    // "Relay turn on by any of 3 touch sensors".
    if says(&[" any of ", " any one of ", " either ", " any button ", " any one "]) && keys != Keys::Remote && !is_a_servo && !is_a_strip {
        let thing = switched_in(&words)?;
        return found(Pair::AnyOf { many: many.min(4), keys, thing }, &[LAMPS, "relay relays pump fan valve solenoid heater motor motors"]);
    }
    if is_a_servo {
        // Two buttons for a servo stand in `by_hand.rs`.
        let has_ways = has("left right up down increase increases decrease decreases further angle direction directions clockwise counterclockwise", &words);
        let is_it = keys == Keys::Pads || (keys == Keys::Remote && has_ways);
        let is_one = by_hand::many_of(&words, "servo servos") == 1 && !(0..words.len()).any(|at| number(&words[at]).is_some_and(|number| number > 4.0));
        return (is_it && is_one).then(|| found(Pair::MoreAndLess { level: Level::Angle, keys }, &[MORE_AND_LESS, "servo sg90 mg90s mg995 mg996r motor left right further angle degree degrees direction directions clockwise counterclockwise counter position rotate rotates"])).flatten();
    }
    let blinks = has("blink blinks blinking flash flashes flashing", &words);
    // "Blink it 3 times" counts, and says nothing of how fast.
    let counts = words.windows(2).any(|pair| number(&pair[0]).is_some() && is_in(&pair[1], "time times"));
    if blinks && is_a_light && !is_a_strip && !counts && has(QUICK_OR_SLOW, &words) {
        return found(Pair::MoreAndLess { level: Level::Pace, keys }, &[LAMPS, MORE_AND_LESS, QUICK_OR_SLOW, "blink blinks blinking flash flashes flashing"]);
    }
    if has(BRIGHT, &words) && (is_a_light || is_a_strip) && !blinks && !is_a_motor {
        let level = if is_a_strip { Level::Strip } else { Level::Light };
        return found(Pair::MoreAndLess { level, keys }, &[LAMPS, MORE_AND_LESS, BRIGHT, "strip neopixel neopixels ws2812 ws2812b level levels pwm"]);
    }
    if keys == Keys::Remote {
        let is_its_speed = is_a_motor && has("speed faster slower", &words);
        return is_its_speed.then(|| found(Pair::MoreAndLess { level: Level::Motor, keys }, &[MORE_AND_LESS, QUICK_OR_SLOW, "motor motors pwm l298n driver"])).flatten();
    }
    if is_a_strip || blinks {
        return None;
    }
    let thing = switched_in(&words)?;
    // "Multiple buttons to control the same LED for different on off times".
    let is_timed = keys == Keys::Buttons && thing == "light" && has("different", &words) && has("time times duration durations seconds", &words) && by_hand::many_of(&words, "led leds light lights") == 1;
    if is_timed {
        return found(Pair::Times { many: many.min(3) }, &[LAMPS, "time times duration durations seconds long"]);
    }
    let things = by_hand::many_of(&words, if thing == "light" { "led leds light lights lamp lamps" } else { "relay relays motor motors pump pumps fan fans" });
    let is_switched = (has("on", &words) && has("off", &words)) || (has("start starts", &words) && has("stop stops", &words)) || has("latch latching", &words) || (thing == "light" && has("toggle toggles control", &words));
    (things == 1 && many == 2 && is_switched && !has("direction directions reverse forward backward speed faster slower left right", &words))
        .then(|| found(Pair::OnAndOff { thing, keys }, &[LAMPS, "relay motor pump fan valve solenoid heater latch latching sr flip flop set reset"]))
        .flatten()
}

/// Takes the two keys in, and says what each of them asks.
fn keys_taken(keys: Keys, names: (&str, &str), draft: &mut Draft) -> (String, String) {
    let (one, other) = names;
    match keys {
        Keys::Buttons => {
            draft.take(&format!("let mut {one} = Button::at({{1}});"), "button", "first button", false);
            draft.take(&format!("let mut {other} = Button::at({{1}});"), "button", "second button", false);
            (format!("{one}.was_pressed()"), format!("{other}.was_pressed()"))
        }
        Keys::Pads => {
            draft.take(&format!("let {one} = board.input({{1}});"), "touch sensor", "first pad", false);
            draft.take(&format!("let {other} = board.input({{1}});"), "touch sensor", "second pad", false);
            (format!("{one}.is_high()"), format!("{other}.is_high()"))
        }
        Keys::Remote => {
            let (one, other) = (one.to_uppercase(), other.to_uppercase());
            draft.take(&format!("const {one}: u8 = 21;  // the numbers of two keys of your remote\nconst {other}: u8 = 7;\nlet mut remote = IrRemote::new({{1}});"), "IR receiver", "receiver", false);
            draft.say("Each remote has numbers of its own: press a key, read its number in the Serial tab, and put it in above.");
            (format!("code.command == {one}"), format!("code.command == {other}"))
        }
    }
}

pub(super) fn pair_made(pair: Pair, draft: &mut Draft) -> Option<Made> {
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    // How she calls the two in a title, and how a round of the loop begins and ends.
    let called = |keys: Keys| match keys {
        Keys::Buttons => ("One button", "the other one"),
        Keys::Pads => ("One touch", "the other pad"),
        Keys::Remote => ("One key of the remote", "another one"),
    };
    const LOOKS: &str = "let Some(code) = remote.code(200) else { continue };  // no key: look again\nprintln!(\"key {}\", code.command);";
    let round = |keys: Keys, body: String, pause: &str| {
        let parts = if keys == Keys::Remote { vec![LOOKS.to_string(), body] } else { vec![body, pause.to_string()] };
        looped(&joined(&parts))
    };
    let (title, voice, lesson, code) = match pair {
        Pair::OnAndOff { thing, keys } => {
            let (one, other) = keys_taken(keys, ("start", "stop"), draft);
            let (is_on, is_off) = by_hand::switched(thing, draft);
            let (first, second) = called(keys);
            let body = format!("if {one} {{\n    {is_on};\n}}\nif {other} {{\n    {is_off};\n}}");
            (format!("{first} switches the {thing} on, and {second} switches it off"), "wish-moment", "the-button", round(keys, body, "wait_ms(10);"))
        }
        Pair::MoreAndLess { level, keys } => {
            let (first, second) = called(keys);
            let pause = if keys == Keys::Pads { "wait_ms(100);" } else { "wait_ms(10);" };
            match level {
                Level::Light | Level::Strip => {
                    let (one, other) = keys_taken(keys, ("brighter", "darker"), draft);
                    let (before, shows, what) = if level == Level::Strip {
                        draft.take("const LIGHTS: usize = 8;  // how many lights your strip has\nlet mut strip = Strip::new({1}, LIGHTS);", "WS2812 strip", "strip", false);
                        ("strip.fill(255, 150, 60);  // warm white\n", "strip.brightness(percent);\nstrip.show();", "strip")
                    } else {
                        ("", "board.led.brightness(percent);", "light")
                    };
                    let body = format!("if {one} && percent < 100 {{\n    percent += 10;\n}}\nif {other} && percent > 0 {{\n    percent -= 10;\n}}\n{shows}");
                    (format!("{first} makes the {what} brighter, and {second} darker"), "wish-moment", "fading-an-led", format!("{before}let mut percent = 50;\n{shows}\n{}", round(keys, body, pause)))
                }
                Level::Motor => {
                    let (one, other) = keys_taken(keys, ("faster", "slower"), draft);
                    draft.take("let mut motor = Motor::new({1}, {2});", "L298N", "driver", false);
                    draft.say("A small motor only begins to turn at 30 or so.");
                    let body = format!("if {one} && speed < 100 {{\n    speed += 10;\n}}\nif {other} && speed > 0 {{\n    speed -= 10;\n}}\nmotor.speed(speed);");
                    (format!("{first} makes the motor faster, and {second} slower"), "wish-moment", "a-dc-motor", format!("let mut speed = 0;\n{}", round(keys, body, pause)))
                }
                Level::Pace => {
                    let (one, other) = keys_taken(keys, ("faster", "slower"), draft);
                    // It has to go on blinking while it waits for a key.
                    let presses = format!("if {one} && pause > 100 {{\n    pause -= 100;\n    blink.set_ms(pause);\n}}\nif {other} && pause < 2000 {{\n    pause += 100;\n    blink.set_ms(pause);\n}}");
                    let blinks = "if blink.is_due() {\n    board.led.toggle();\n}";
                    let body = if keys == Keys::Remote {
                        joined(&[blinks.into(), format!("if let Some(code) = remote.code(20) {{\n    println!(\"key {{}}\", code.command);\n{}}}", moved_in(&presses, 1))])
                    } else {
                        joined(&[presses, blinks.into(), pause.into()])
                    };
                    (format!("{first} makes the light blink faster, and {second} slower"), "wish-moment", "the-light", format!("let mut pause = 500;\nlet mut blink = Every::ms(pause);\n{}", looped(&body)))
                }
                Level::Angle => {
                    let (one, other) = keys_taken(keys, ("further", "back"), draft);
                    draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
                    let step = if keys == Keys::Remote { 10 } else { 1 };
                    let body = format!("if {one} && angle < 180 {{\n    angle += {step};\n}}\nif {other} && angle > 0 {{\n    angle -= {step};\n}}");
                    let turn = if keys == Keys::Remote { "servo.turn_to(angle, 200);" } else { "servo.turn_to(angle, 20);  // one degree every 20 ms while it is touched" };
                    let code = if keys == Keys::Remote { round(keys, joined(&[body, turn.into()]), "") } else { looped(&joined(&[body, turn.into()])) };
                    (format!("{first} turns the servo further, and {second} turns it back"), "wish-state", "a-servo", format!("let mut angle = 90;\n{code}"))
                }
            }
        }
        Pair::AnyOf { many, keys, thing } => {
            let many = many.clamp(2, 4);
            let called = ["Two", "Three", "Four"][many - 2].to_lowercase();
            if keys == Keys::Pads {
                let names = &["first", "second", "third", "fourth"][..many];
                for name in names {
                    draft.take(&format!("let {name} = board.input({{1}});"), "touch sensor", &format!("{name} pad"), false);
                }
                let (is_on, is_off) = by_hand::switched(thing, draft);
                let any: Vec<String> = names.iter().map(|name| format!("{name}.is_high()")).collect();
                let body = format!("if {} {{\n    {is_on};\n}} else {{\n    {is_off};\n}}\nwait_ms(20);", any.join(" || "));
                (format!("The {thing} is on while any of the {called} pads is touched"), "wish-state", "the-button", looped(&body))
            } else {
                let names = by_hand::buttons_taken(many, draft);
                let (is_on, is_off) = by_hand::switched(thing, draft);
                let any: Vec<String> = names.iter().map(|name| format!("{name}.is_pressed()")).collect();
                let body = format!("if {} {{\n    {is_on};\n}} else {{\n    {is_off};\n}}\nwait_ms(20);", any.join(" || "));
                (format!("The {thing} is on while any of the {called} buttons is held"), "wish-state", "the-button", looped(&body))
            }
        }
        Pair::Times { many } => {
            let names = by_hand::buttons_taken(many.clamp(2, 3), draft);
            let pairs: Vec<String> = names.iter().zip([1, 3, 10]).map(|(name, seconds)| format!("(&mut {name}, {seconds})")).collect();
            draft.say("The seconds stand beside each button: put in your own.");
            let body = format!("for (button, seconds) in [{}] {{\n    if button.was_pressed() {{\n        board.led.on();\n        wait_ms(seconds * 1000);\n        board.led.off();\n    }}\n}}\nwait_ms(10);", pairs.join(", "));
            (format!("{} buttons, each lights it for a time of its own", ["Two", "Three"][names.len().clamp(2, 3) - 2]), "wish-moment", "the-button", looped(&body))
        }
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Some(Made { title, voice, code: lines.join("\n"), lesson })
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let mut all = vec![Pair::Times { many: 2 }, Pair::Times { many: 3 }];
    for keys in [Keys::Buttons, Keys::Pads] {
        all.extend(["light", "relay", "motor", "pump"].map(|thing| Pair::OnAndOff { thing, keys }));
        all.extend([Pair::AnyOf { many: 2, keys, thing: "light" }, Pair::AnyOf { many: 3, keys, thing: "relay" }]);
    }
    for keys in [Keys::Buttons, Keys::Pads, Keys::Remote] {
        all.extend([Level::Light, Level::Strip, Level::Motor, Level::Pace, Level::Angle].map(|level| Pair::MoreAndLess { level, keys }));
    }
    all.into_iter()
        .filter_map(|pair| {
            let mut draft = Draft::on(on);
            let made = pair_made(pair, &mut draft)?;
            (!draft.is_crowded).then_some((format!("two keys: {}", made.title), made.code))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_keys_for_one_thing_are_understood() {
        for (asked, pair) in [
            ("SR latch with two push buttons and one LED (Arduino)", Pair::OnAndOff { thing: "light", keys: Keys::Buttons }),
            ("Integrating 2 push buttons to toggle the LED ON and OFF", Pair::OnAndOff { thing: "light", keys: Keys::Buttons }),
            ("one button turns the motor on and another turns it off", Pair::OnAndOff { thing: "motor", keys: Keys::Buttons }),
            ("one button to start the pump and another button to stop it", Pair::OnAndOff { thing: "pump", keys: Keys::Buttons }),
            ("Changing blinking duration of LED by using 2 pushbuttons and arduino", Pair::MoreAndLess { level: Level::Pace, keys: Keys::Buttons }),
            ("one button makes the led brighter and the other darker", Pair::MoreAndLess { level: Level::Light, keys: Keys::Buttons }),
            ("Arduino LED dimmer with IR remote control", Pair::MoreAndLess { level: Level::Light, keys: Keys::Remote }),
            ("How to gradually increase and decrease the speed of a motor using IR remote", Pair::MoreAndLess { level: Level::Motor, keys: Keys::Remote }),
            ("How to make 2 touch sensors move one servo?", Pair::MoreAndLess { level: Level::Angle, keys: Keys::Pads }),
            ("Relay turn on by any of 3 touch sensors", Pair::AnyOf { many: 3, keys: Keys::Pads, thing: "relay" }),
            ("Make relay be turned on by any of 3 touch sensors", Pair::AnyOf { many: 3, keys: Keys::Pads, thing: "relay" }),
            ("Multiple Buttons to control the same led for different on off times", Pair::Times { many: 2 }),
            ("one key of the remote makes the led brighter and another darker", Pair::MoreAndLess { level: Level::Light, keys: Keys::Remote }),
        ] {
            assert_eq!(pair_in(asked), Some(pair), "{asked}");
        }
    }

    #[test]
    fn one_key_and_other_things_are_left_alone() {
        for asked in [
            "turn on the led when i press the button",
            "toggle the relay with the remote",
            "two buttons and two leds",
            "why do my two buttons not work",
            "count up with one button and down with the other on the lcd",
            "turn the stepper left with one button and right with the other",
            "control led with a button",
            "which pins for two buttons and an led",
            "led light switch with two switches wiring",
        ] {
            assert!(pair_in(asked).is_none(), "{asked}: {:?}", pair_in(asked));
        }
    }
}
