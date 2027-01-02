//! Lights, moves and displays that people ask for in a few words, and that are more than one part switched on and off: "SOS in LED blinks",
//! "fade the RGB LED from one color to the other", "two LEDs that blink at their own pace", "sweep the servo without delay", "a motor both ways
//! with two relays", "the relay stays on for 5 seconds after I let the button go", "the key of the keypad on the four digits", "a float on the LCD".
//!
//! Round 30, 2 January 2027, out of 210 titles from forums that she had no program for.

use super::*;

const LAMPS: &str = "led leds light lights lamp lamps bulb";
const SERVO: &str = "servo servos sg90 mg90s mg995 mg996r motor";
const SWITCHED: &str = "relay relays pump pumps fan fans valve valves solenoid heater motor motors buzzer module switch switches";
/// Words that join such a wish and say nothing of their own.
const AROUND: &str = "with using use uses by via from and then to on off in out of for at as if it its them their the a an is are each one two three own same single program code sketch make makes making do through simple basic elegantly \
    external built onboard user set sets setting control controls controlling start starts begin begins run runs running show shows display displays displaying turn turns turning again loop loops looping message messages i my when while \
    after before until press presses pressed pressing push pushed button pushbutton esp32 arduino way ways how";

/// Nobody is there any more.
const STILL: [&str; 17] = [
    " no motion ", " no movement ", " nobody ", " no one ", " noone ", " without motion ", " without movement ", " no person ", " no people ", " no activity ", " inactivity ", " no more motion ", " motion stops ", " movement stops ",
    " last motion ", " last movement ", " no presence ",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// A word in long and short flashes.
    Morse { text: String },
    /// Red, green and yellow in turn, by the clock.
    TrafficLight,
    /// The buzzer, high and low in turn.
    TwoTones,
    /// From one color to another, by their places among the colors.
    ColorToColor { from: usize, to: usize },
    ColorBlinks { color: usize, pause: u32 },
    /// One grows while the other fades.
    TwoFades,
    /// Each light blinks at its own pace.
    Apart { many: usize },
    BlinksAfter { after: u32, is_said: bool },
    StepperAndBlink,
    /// A sweep that leaves the loop free for something else.
    SweepOnTheSide,
    SweepAtAPress,
    SweepStops,
    /// A motor between two relays.
    TwoRelays,
    TimeByKnob { thing: &'static str, is_said: bool },
    /// It runs while the button is held, and for so long behind it.
    RunsOn { thing: &'static str, lasts: u32, is_said: bool },
    ServoByRemote { angle: u32 },
    KeyShown { place: usize },
    /// A number with a fraction on a display.
    Fraction { place: usize },
    Pictures { place: usize },
    /// Each press goes on to the next one: a page, or a text.
    Pages { place: usize, are_texts: bool },
    /// The display on and off by the button, with what stands on it.
    ScreenSwitch { place: usize },
    /// The time with AM and PM.
    ClockOfTwelve { place: usize },
    /// Two sensors, each with a line of its own.
    TwoReadings { place: usize },
    /// A text at any dot of the OLED, and not only on its lines.
    TextAtADot { place: usize, x: u32, y: u32 },
    /// On while somebody moves, and off once nobody has moved for so long.
    OffWhenStill { thing: &'static str, lasts: u32, is_said: bool },
    /// A servo for continuous rotation: a press lets it turn, and the next one stops it.
    RoundsByAPress,
    /// The same by the clock: one way, a stop, and the other way.
    Rounds,
    /// Two or more of a kind at once: for a while, by a press, or both.
    AllOfThem { thing: &'static str, many: usize, lasts: Option<u32>, by_a_press: bool },
    Backlight { place: usize },
    /// A deed of several lines that anything can set off: what it is, and the words of its cause.
    AtACause { deed: Long, cause: Vec<String> },
}

/// What takes more than one line, once for each time it is set off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Long {
    /// A servo there and back.
    Sweep,
    /// A servo to an angle, a degree at a time.
    Slowly { angle: u32 },
    /// A motor the other way round.
    Reverse,
    /// A motor faster and faster.
    SpeedUp,
}

/// "Sweep the servo when somebody moves", "when the switch is closed reverse the motor": the deed, and the words of what sets it off.
fn at_a_cause(words: &[String]) -> Option<Way> {
    const SERVO_WORDS: &str = "servo servos sg90 mg90s mg995 mg996r motor arm";
    const MOTOR_WORDS: &str = "motor motors dc direction of its turning";
    let at = words.iter().position(|word| is_in(word, "when if while whenever once"))?;
    let begins = |word: &String| is_in(word, "sweep reverse reverses move moves turn turns rotate change changes switch speed accelerate ramp");
    // "X when Y", or "when Y, X": the comma is gone, and the deed begins with its verb.
    let (deed, cause) = if words[..at].iter().any(begins) {
        (&words[..at], &words[at + 1..])
    } else {
        let cut = (at + 2..words.len()).find(|cut| begins(&words[*cut]))?;
        (&words[cut..], &words[at + 1..cut])
    };
    let knows = |more: &str| deed.iter().all(|word| number(word).is_some() || is_in(word, more) || is_in(word, ASK) || is_in(word, SMALL));
    let is_a_servo = has("servo servos sg90 mg90s mg995 mg996r", deed);
    let is_slow = has("slow slowly smoothly gently gradually", deed);
    let angle = deed.iter().filter_map(|word| number(word)).find(|angle| (1.0..=180.0).contains(angle));
    let found = if is_a_servo && has("sweep", deed) && knows(&format!("{SERVO_WORDS} sweep back and forth once from to degrees")) {
        Long::Sweep
    } else if is_a_servo && is_slow && knows(&format!("{SERVO_WORDS} move moves turn turns rotate slow slowly smoothly gently gradually to degrees position")) {
        Long::Slowly { angle: angle.unwrap_or(90.0) as u32 }
    } else if !is_a_servo && has("motor", deed) && !has("stepper", deed) && (has("reverse reverses", deed) || has("direction", deed)) && knows(&format!("{MOTOR_WORDS} reverse reverses change changes switch")) {
        Long::Reverse
    } else if !is_a_servo && has("motor", deed) && !has("stepper", deed) && (has("accelerate ramp", deed) || (has("speed", deed) && has("up", deed))) && knows(&format!("{MOTOR_WORDS} speed up accelerate ramp slowly gradually")) {
        Long::SpeedUp
    } else {
        return None;
    };
    // The button of the board has its own ways.
    cause_in(cause)?;
    Some(Way::AtACause { deed: found, cause: cause.to_vec() })
}

/// The words without the press of a button, which is no other cause here.
fn all_but_a_press(words: &[String]) -> Vec<String> {
    let has_a_press = has("button buttons press presses pressed", words);
    words.iter().filter(|word| !(has_a_press && is_in(word, "when while"))).cloned().collect()
}

/// The signs of a letter, as Samuel Morse's helpers set them down.
fn signs_of(letter: char) -> Option<&'static str> {
    const LETTERS: [&str; 26] = [
        ".-", "-...", "-.-.", "-..", ".", "..-.", "--.", "....", "..", ".---", "-.-", ".-..", "--", "-.", "---", ".--.", "--.-", ".-.", "...", "-", "..-", "...-", ".--", "-..-", "-.--", "--..",
    ];
    const DIGITS: [&str; 10] = ["-----", ".----", "..---", "...--", "....-", ".....", "-....", "--...", "---..", "----."];
    match letter {
        'A'..='Z' => Some(LETTERS[letter as usize - 'A' as usize]),
        '0'..='9' => Some(DIGITS[letter as usize - '0' as usize]),
        _ => None,
    }
}

/// The colors that are named, in their order.
fn colors_in(words: &[String]) -> Vec<usize> {
    let mut found = Vec::new();
    for word in words.iter().filter(|word| is_in(word, COLOR)) {
        if let Some(at) = pieces().color.iter().position(|color| color.name == *word) {
            if !found.contains(&at) {
                found.push(at);
            }
        }
    }
    found
}

pub(super) fn way_in(question: &str) -> Option<Way> {
    if question.len() > 190 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    // "Without delay" says how it is done, and refuses nothing. And how long a thing stays on is no question about a thing that one buys.
    let plain = [" without delays", " without delay", " without waiting", " without blocking", " with no delay"].iter().fold(question.to_lowercase(), |said, way| said.replace(way, " nonblocking")).replace("key-pad", "keypad").replace("key pad", "keypad");
    let mut words = words_in(&plain);
    // And "no motion" refuses nothing: it says when.
    let waits_for_nobody = { let said = format!(" {} ", words.join(" ")); STILL.iter().any(|way| said.contains(way)) };
    let asked: Vec<String> = words.iter().filter(|word| !is_in(word, "stays longer") && !(waits_for_nobody && is_in(word, "no without"))).cloned().collect();
    if words.len() > 30 || heard::is_no_order(&asked) {
        return None;
    }
    let all = words.clone();
    let said = format!(" {} ", words.join(" "));
    let says = |ways: &[&str]| ways.iter().any(|way| said.contains(way));
    let found = |way: Way, more: &[&str]| {
        let is_known = |word: &String| number(word).is_some() || [ASK, SMALL, AROUND].iter().chain(more).any(|list| is_in(word, list));
        let strange: Vec<&String> = all.iter().filter(|word| !is_known(word)).collect();
        (strange.len() <= 2 && !strange.iter().any(|word| heard::is_a_part(word))).then_some(way)
    };
    const BLINKS: &str = "blink blinks blinking flash flashes flashing blinker strobe";
    const FADES: &str = "fade fades fading crossfade blend blends blending smooth smoothly transition transitions transitioning gradually slowly change changes changing";
    let is_a_light = has(LAMPS, &words);
    let blinks = has(BLINKS, &words);
    let has_a_button = has("button buttons pushbutton pushbuttons press presses pressed", &words);
    let is_a_strip = has("strip strips neopixel neopixels ws2812 ws2812b fastled matrix", &words);

    // "Looping elegantly the message SOS in LED blinks", "sending a character 'A' through a blinking led".
    let sends_a_letter = blinks && is_a_light && has("sending send transmit transmitting", &words) && has("character letter word message", &words);
    let is_flashed = is_a_light || blinks || has("sos send sending signal flashlight", &words);
    if (has("morse sos", &words) && is_flashed || sends_a_letter) && !has_a_button && !is_a_strip && !has("decode decoder decoding read reading receive receiver translate translator buzzer sound speaker tone type typed serial lcd oled learn chart alphabet spacing speed history table", &words) {
        let quoted = question.split(['\'', '"', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}']).nth(1).map(str::to_uppercase);
        let is_text = |text: &String| (1..=12).contains(&text.len()) && text.chars().all(|letter| signs_of(letter).is_some());
        // "The letter a", "the word hi".
        let named = words.windows(2).find(|pair| is_in(&pair[0], "letter character word") && !is_in(&pair[1], "in by through with and using to from")).map(|pair| pair[1].to_uppercase());
        let text = quoted.filter(is_text).or_else(|| named.filter(is_text)).unwrap_or_else(|| "SOS".into());
        return found(Way::Morse { text }, &[LAMPS, BLINKS, "morse sos sending send transmit signal signals character letter word text by toggling toggle same way"]);
    }
    // A crossing with a button and a light that counts cars have cards of their own.
    let names_it = says(&[" traffic light ", " traffic lights ", " traffic signal ", " stop light ", " stoplight "]);
    if names_it && !has_a_button && !has("sensor sensors pedestrian pedestrians crossing intersection ultrasonic ir distance density smart 2 two 4 four way car cars lcd display segment countdown junction night remote plc 555 cardboard paper lego work works should rules driving history", &words) {
        return found(Way::TrafficLight, &[LAMPS, "traffic signal stop stoplight timer timers time timing timed sequence delay red green yellow simulation simulator model project simple system second seconds"]);
    }
    let sounds = has("buzzer speaker piezo tone tones", &words);
    let goes_high_and_low = (has("high", &words) && has("low", &words)) || has("oscillating oscillate", &words) || says(&[" two tones ", " 2 tones ", " two tone ", " 2 tone "]);
    if sounds && goes_high_and_low && !has_a_button && !has("frequency pin active passive trigger sensor led when melody song sound_level", &words) {
        return found(Way::TwoTones, &["buzzer speaker piezo passive tone tones high low oscillating oscillate beep beeps beeping sound sounds continuously continuous creating create alternately alternating attiny85 2"]);
    }
    // A servo for continuous rotation knows no angle: the same number is a speed there. The usual one turns half a round at most, so whoever lets
    // a servo turn continuously by a press has such a one.
    let is_one_servo = has("servo servos", &words) && by_hand::many_of(&words, "servo servos") <= 1;
    let is_called_so = says(&[" continuous rotation ", " continuous servo ", " continuous servos ", " 360 servo ", " 360 degree servo ", " 360 degrees servo ", " servo 360 ", " continuously rotating servo "]);
    let turns_on = has("continuously endlessly nonstop", &words) && has("rotate rotates rotating turn turns turning spin spins spinning", &words) && has_a_button && !has("back forth sweep", &words);
    const ROUNDS: &str = "continuous continuously endlessly nonstop rotation rotate rotates rotating turn turns turning spin spins spinning 360 degree degrees respond responds responding start starts stop stops move moves moving \
        forward forwards backward backwards clockwise counterclockwise anticlockwise direction directions both reverse drive run runs";
    if is_one_servo && (is_called_so || turns_on) && !has("knob potentiometer pot joystick remote serial sensor convert modify hack when while every calibrate calibration difference speed", &all_but_a_press(&words)) {
        if has_a_button {
            return found(Way::RoundsByAPress, &[SERVO, ROUNDS]);
        }
        let is_asked_for = has("turn turns rotate spin move drive control use program code run forward backward clockwise direction directions reverse make", &words);
        return is_asked_for.then(|| found(Way::Rounds, &[SERVO, ROUNDS])).flatten();
    }
    let has_no_display = !has("lcd oled tm1637 display screen strip stepper remote_control", &words);
    if let Some(way) = at_a_cause(&words).filter(|_| has_no_display && !(has_a_button && sweeps_or_stops(&words))) {
        return Some(way);
    }
    let times = take_times(&mut words)?;
    let place = pieces().place.iter().position(|place| place.part == "TM1637" && is_said(&place.ways, &words)).or_else(|| screens::place_in(&words));
    let is_digits = place.is_some_and(|at| pieces().place[at].part == "TM1637");

    // What stands on a display.
    const SHOWN: &str = "lcd oled display displays displaying screen ssd1306 1602 16x2 i2c inch print prints printing show shows showing value values variable variables number numbers output digit digits segment 7segment 4 7 on tm1637 module";
    if let Some(place) = place {
        // The shield with an LCD has five buttons on one pin, and is another part.
        let is_joined = has("with and on to show shows display displays displaying interface interfacing interfaced input inputs print prints printing type press using from", &words);
        if has("keypad keyboard", &words) && is_joined && !has("password pin code lock door rfid calculator menu game alarm security countdown shield pinout setup", &words) && !has_a_button {
            return found(Way::KeyShown { place }, &[SHOWN, "keypad keyboard key keys matrix interface interfacing interfaced 4x4 3x4 4x3 typed type pressed input inputs connect"]);
        }
        if has("float floats floating decimal decimals fraction fractions", &words) && !is_digits && !has("temperature humidity distance", &words) {
            return found(Way::Fraction { place }, &[SHOWN, "float floats floating decimal decimals fraction fractions point points place places two 2 different"]);
        }
        let is_an_oled = pieces().place[place].part.starts_with("OLED");
        if is_an_oled && has_a_button && has("image images picture pictures bitmap bitmaps icon icons drawing drawings", &words) {
            return found(Way::Pictures { place }, &[SHOWN, "image images picture pictures bitmap bitmaps icon icons drawing drawings different next change changes changing between cycle switch several"]);
        }
        if has_a_button && !is_digits && has("page pages screens menus", &words) {
            return found(Way::Pages { place, are_texts: false }, &[SHOWN, "page pages screens menu menus different next change changes changing between cycle switch several multiple"]);
        }
        // "Make one button print different sentences on the LCD".
        const TEXTS: &str = "text texts message messages sentence sentences word words quote quotes string strings line lines";
        let is_one_button = by_hand::many_of(&words, "button buttons pushbutton pushbuttons") <= 1;
        if has_a_button && is_one_button && !is_digits && has(TEXTS, &words) && has("different next another change changes changing several multiple new various", &words) && !has("knob potentiometer serial sensor scroll keypad", &words) {
            return found(Way::Pages { place, are_texts: true }, &[SHOWN, TEXTS, "different next another change changes changing several multiple new various time times each cycle between"]);
        }
        // "Turn the OLED on and off with a button": the display itself, and nothing that stands on it.
        let is_switched = has("turn turns turning switch switches switching toggle toggles toggling wake wakes", &words) && has("on off toggle toggles wake wakes", &words);
        let is_about_itself = !has(TEXTS, &words) && !has("print prints printing show shows showing displaying temperature humidity distance sensor value values number time clock count counter counts led leds light relay buzzer motor servo fan pump image picture knob backlight", &words);
        if is_an_oled && has_a_button && is_switched && is_about_itself && times == Times::default() {
            return found(Way::ScreenSwitch { place }, &[SHOWN, "turn turns turning switch switches switching toggle toggles toggling wake wakes pushing pressing state"]);
        }
        // "AM/PM on the LCD for the RTC", "a clock in 12 hour format".
        let is_of_twelve = (has("am", &words) && has("pm", &words)) || says(&[" 12 hour ", " 12 hours ", " 12hr ", " 12 hr ", " 12h "]);
        if is_of_twelve && !is_digits && !has_a_button && has("clock time rtc ds3231 ds1307 hour hours", &words) && !has("alarm ntp wifi internet", &words) {
            return found(Way::ClockOfTwelve { place }, &[SHOWN, "am pm hour hours hr 12 24 clock clocks time rtc ds3231 ds1307 digital format mode indicate indicates indicating indicator real module instead"]);
        }
        // "Print text at any Y-value on the OLED", "hello at x 20 y 30".
        let has_a_dot = has("x y coordinate coordinates pixel pixels", &words) && has("text print write display show word message string letters hello", &words);
        if is_an_oled && has_a_dot && !has_a_button && !has("draw line lines circle rectangle bitmap image game ball sensor temperature humidity graph plot joystick axis size mpu6050 gyro accelerometer resolution", &words) {
            let behind = |name: &str| words.windows(2).find(|pair| pair[0] == name).and_then(|pair| number(&pair[1])).filter(|dot| (0.0..=127.0).contains(dot)).map(|dot| dot as u32);
            let (x, y) = (behind("x").unwrap_or(10), behind("y").filter(|y| *y < 64).unwrap_or(27));
            return found(Way::TextAtADot { place, x, y }, &[SHOWN, "text print write word message string letters hello x y coordinate coordinates pixel pixels any position place certain specific exact dot dots cursor"]);
        }
        // "Two sensor values on one LCD", "sensor 1 and sensor 2".
        const READINGS: &str = "sensor sensors value values reading readings data input inputs variable variables potentiometer potentiometers knob knobs output outputs signal signals";
        let are_two = by_hand::many_of(&all, READINGS) == 2 && says(&[" 2 ", " two ", " both "]) || says(&[" sensor 1 and sensor 2 ", " sensor 1 and 2 ", " value 1 and value 2 ", " first and second sensor "]);
        if are_two && !is_digits && !has_a_button && !has("temperature humidity distance light soil moisture ultrasonic ldr dht dht11 dht22 serial keypad decimal decimals sum average compare graph", &words) {
            return found(Way::TwoReadings { place }, &[SHOWN, READINGS, "analog 2 both same single first second displayed different separate lines line 16x1 16x2 20x4"]);
        }
        let is_its_light = has("backlight", &words) || (says(&[" on and off ", " on off "]) && has("lcd", &words) && all.len() <= 12);
        if is_its_light && has("lcd", &words) && !has_a_button && !has("brightness dim pwm adjust contrast text when sensor temperature led keypad relay", &words) {
            return found(Way::Backlight { place }, &[SHOWN, "backlight hd44780 turn switch toggle set light behind"]);
        }
        return None;
    }

    // "Turn on two relays for 5 seconds", "relay 1 and relay 2 when I press the button": all of them at once.
    let are_relays = has("relay relays", &words);
    let (ways, name, thing) = if are_relays { ("relay relays", "relay", "relay") } else { ("led leds light lights lamp lamps", "led", "light") };
    let by_number = by_hand::numbered(&words, ways);
    let are_both = says(&[&format!(" both {name}s "), &format!(" both the {name}s ")]);
    let are_all = says(&[&format!(" all {name}s "), &format!(" all the {name}s "), &format!(" all my {name}s ")]);
    let are_numbered = by_number >= 2 || are_both || are_all;
    let many = match by_number {
        2.. => by_number,
        _ if are_both => 2,
        _ if are_all => 3,
        _ => by_hand::many_of(&all, ways),
    };
    let says_how_many = are_numbered || all.windows(2).any(|pair| number(&pair[0]).is_some() && is_in(&pair[1], ways)) || says(&[" 2 channel relay ", " 4 channel relay "]);
    let in_turn = says(&[" one by one ", " one after the other ", " one after another ", " in turn ", " at a time ", " each other "]);
    let go_on = has("on activate activates energize", &words) && !in_turn && !(has("off", &words) && times.lasts.is_none());
    const APART: &str = "alternate alternately alternating sequence order then each different independently separately after delay blink blinks blinking flash flashes flashing fade fades chase random toggle one_by_one sensor when_dark knob \
        potentiometer remote serial keypad motion dark temperature distance every while until rgb strip motor motors servo servos stepper pump fan buzzer neopixel red green blue yellow white";
    let is_by_hand = !has("when", &words) || has_a_button;
    if (2..=4).contains(&many) && says_how_many && go_on && is_by_hand && !has(APART, &words) && by_hand::many_of(&words, "button buttons pushbutton pushbuttons") <= 1 && times.every.is_none() && times.after.is_none() && times.count.is_none() && (are_relays || times.lasts.is_some() || has_a_button) {
        return found(Way::AllOfThem { thing, many, lasts: times.lasts, by_a_press: has_a_button }, &[LAMPS, SWITCHED, "both all activate activates energize channel same time together once simultaneously 1 2 3 4 off"]);
    }
    let is_a_servo = has("servo servos sg90 mg90s mg995 mg996r", &words);
    let is_a_stepper = has("stepper steppers 28byj 28byj48", &words);
    let sweeps = has("sweep sweeps sweeping", &words);
    if is_a_servo && !is_a_stepper {
        const MOVES: &str = "sweep sweeps sweeping move moves moving movement rotate rotates rotating position positions angle angles degree degrees back forth slowly continuously";
        let one = by_hand::many_of(&words, "servo servos") <= 1;
        if one && sweeps && !has_a_button && (has("nonblocking millis", &words) || (has("remove", &all) && has("delay delays", &words))) {
            return found(Way::SweepOnTheSide, &[SERVO, MOVES, "nonblocking delay delays waiting blocking millis remove"]);
        }
        let stops = has("stop stops stopping pause pauses halt halts", &words);
        if one && has_a_button && stops && times == Times::default() && !has("start starts", &words) {
            return found(Way::SweepStops, &[SERVO, MOVES, "stop stops stopping pause pauses halt halts resume it"]);
        }
        if one && has_a_button && sweeps && times == Times::default() {
            return found(Way::SweepAtAPress, &[SERVO, MOVES, "once"]);
        }
        // A remote has keys, and an infrared light beside an eye for it is a sensor.
        let is_by_remote = has("remote", &words) || (has("ir infrared", &words) && !has("led photodiode emitter obstacle sensor distance", &words));
        // "Sweep it when a key of the remote is pressed" is more than open and shut.
        if one && is_by_remote && !sweeps && times == Times::default() && !has("left right up down increase decrease speed slow slowly", &words) {
            let angle = words.iter().filter_map(|word| number(word)).find(|angle| (1.0..=180.0).contains(angle)).unwrap_or(90.0) as u32;
            return found(Way::ServoByRemote { angle }, &[SERVO, MOVES, "remote ir infrared receiver controller controlled toggle open opens close closes door tv key keys"]);
        }
        return None;
    }
    if is_a_stepper {
        let is_both = blinks && is_a_light && !has_a_button && !has("when while sensor every", &words) && times == Times::default();
        return is_both.then(|| found(Way::StepperAndBlink, &[LAMPS, BLINKS, "stepper steppers 28byj 28byj48 48 motor motors same time once together rotate spin move"])).flatten();
    }
    let relays = by_hand::many_of(&words, "relay relays");
    let goes_both_ways = has("direction directions reverse reversing forward backward polarity", &words) || says(&[" both ways ", " clockwise and "]);
    if relays == 2 && has("motor motors", &words) && goes_both_ways && !has_a_button && !has("sensor remote knob potentiometer", &words) {
        return found(Way::TwoRelays, &[SWITCHED, "dc both direction directions reverse reversing forward backward polarity clockwise counterclockwise anticlockwise change changing"]);
    }
    // "Turn off the light if no motion is detected for 30 seconds": the time begins anew with each move.
    let is_while_it_moves = has("motion movement pir moves moving", &all) && has("while", &all) && has("off", &all) && has("after", &all);
    const SWITCHED_ONES: [(&str, &str); 8] =
        [("relay relays", "relay"), ("pump pumps", "pump"), ("fan fans", "fan"), ("valve valves solenoid", "valve"), ("heater", "heater"), ("motor motors", "motor"), ("buzzer", "buzzer"), (LAMPS, "light")];
    let thing = SWITCHED_ONES.iter().find(|(ways, _)| has(ways, &words)).map(|(_, thing)| *thing);
    if let Some(thing) = thing {
        let goes_off = has("off stop stops shut", &words) || says(&[" last motion ", " last movement "]);
        if (says(&STILL) || is_while_it_moves) && goes_off && !has_a_button && !blinks && times.every.is_none() && thing != "buzzer" {
            let lasts = times.lasts.or(times.after);
            const MOVES: &str = "motion movement move moves moving moved pir no nobody noone person people presence activity inactivity detected detects detect detection more last without off if stop stops stay stays keep keeps automatically auto room there is anymore \
                sensor somebody someone leaves left empty seen sensed";
            return found(Way::OffWhenStill { thing, lasts: lasts.unwrap_or(30_000), is_said: lasts.is_some() }, &[SWITCHED, LAMPS, MOVES]);
        }
        // "The relay stays on for 5 seconds after I let the button go."
        let runs_on = says(&[" after switching off ", " after i release ", " after releasing ", " after release ", " after the button is released ", " after button is released ", " after button release ", " after i let go ", " after letting go ", " after i let the button go "]);
        if runs_on && times.every.is_none() && times.after.is_none() && !blinks {
            let lasts = times.lasts.unwrap_or(5000);
            return found(Way::RunsOn { thing, lasts, is_said: times.lasts.is_some() }, &[SWITCHED, LAMPS, "release released releasing let letting go goes few more seconds longer keep keeps stay stays few extra"]);
        }
        let has_a_knob = has("knob potentiometer pot dial", &words);
        let is_adjustable = has("adjustable variable", &words);
        let is_its_time = has("time timing timer delay interval duration", &words) || says(&[" how long "]);
        if (has_a_knob || is_adjustable) && is_its_time && times == Times::default() && !has_a_button && !is_a_strip && !blinks && !has("sensor", &words) {
            return found(Way::TimeByKnob { thing, is_said: has_a_knob }, &[SWITCHED, LAMPS, "knob potentiometer pot dial adjustable variable adjust adjusts time timing timer delay interval duration long stays stay implement"]);
        }
    }
    if !is_a_light || is_a_strip || has_a_button || has("when sensor knob potentiometer remote serial buzzer relay motor", &words) {
        return None;
    }
    let fades = has("fade fades fading crossfade blend transition", &words);
    let is_rgb = has("rgb", &words);
    let colors = colors_in(&words);
    let named = |name: &str| pieces().color.iter().position(|color| color.name == name).unwrap_or(0);
    let between_colors = colors.len() == 2 || says(&[" one color to the other ", " one color to another ", " between colors ", " between 2 colors ", " from color to color ", " color to color "]);
    if (is_rgb || !colors.is_empty()) && between_colors && (fades || has("gradually slowly smoothly smooth", &words)) && times == Times::default() {
        let (from, to) = if let [from, to] = colors[..] { (from, to) } else { (named("red"), named("blue")) };
        return found(Way::ColorToColor { from, to }, &[LAMPS, FADES, COLOR, "rgb color colors other another between"]);
    }
    if is_rgb && blinks && !fades && colors.len() <= 1 && times == Times::default() {
        let pause = if has("rapidly rapid fast quickly quick", &words) { 100 } else { 500 };
        return found(Way::ColorBlinks { color: colors.first().copied().unwrap_or_else(|| named("red")), pause }, &[LAMPS, BLINKS, COLOR, "rgb color colors rapidly rapid fast quickly quick"]);
    }
    let many = words.windows(2).find(|pair| is_in(&pair[1], "led leds light lights lamps different")).and_then(|pair| number(&pair[0])).filter(|many| (2.0..=4.0).contains(many)).map_or(2, |many| many as usize);
    let says_several = has("leds lights lamps", &words) || many > 2 || says(&[" 2 led ", " 2 light "]);
    if fades && says_several && many == 2 && !is_rgb && times == Times::default() && !has("sequence order turn one", &words) {
        return found(Way::TwoFades, &[LAMPS, FADES, "pwm values value different opposite alternately other up down 2"]);
    }
    let is_apart = has("unsynchronized unsynchronised asynchronously independently separately asynchronous", &words)
        || says(&[" different speeds ", " different speed ", " different rates ", " different rate ", " different intervals ", " different interval ", " different times ", " different frequencies ", " different timing ", " different timings ", " own pace ", " given times ", " various speeds "]);
    if blinks && is_apart && !is_rgb && !fades && (says_several || has("unsynchronized unsynchronised", &words)) {
        return found(Way::Apart { many }, &[LAMPS, BLINKS, "unsynchronized unsynchronised asynchronously independently separately asynchronous different various speed speeds rate rates interval intervals time times frequency frequencies timing timings pace given"]);
    }
    let begins = has("start starts begin begins starting", &words) && (times.after.is_some() || says(&[" at certain ", " at a certain ", " at some ", " at a specific ", " after a certain ", " after some ", " after a delay "]));
    if blinks && begins && !says_several && times.every.is_none() && times.lasts.is_none() && times.count.is_none() {
        return found(Way::BlinksAfter { after: times.after.unwrap_or(5000), is_said: times.after.is_some() }, &[LAMPS, BLINKS, "start starts begin begins starting certain some specific time times millis value delay moment"]);
    }
    None
}

/// A sweep that a press begins or ends has a program of its own.
fn sweeps_or_stops(words: &[String]) -> bool {
    has("servo servos", words) && has("sweep sweeps sweeping stop stops", words)
}

/// The program of a cause with a line that only prints, and the lines of the deed in its place.
fn at_a_cause_made(deed: Long, cause: &[String], draft: &mut Draft) -> Option<Made> {
    const MARK: &str = "here it is done";
    let (setup, part, short, does, said, lesson) = match deed {
        Long::Sweep => ("let mut servo = Servo::new({1});", "servo", "servo", "for angle in (0..=180).chain((0..180).rev()) {\n    servo.turn_to(angle, 20);  // one degree every 20 ms\n}".to_string(), "the servo sweeps once, there and back".to_string(), "a-servo"),
        Long::Slowly { angle } => (
            "let mut servo = Servo::new({1});",
            "servo",
            "servo",
            format!("for angle in 0..={angle} {{\n    servo.turn_to(angle, 20);  // one degree every 20 ms, so it goes slowly\n}}\nwait_ms(1000);\nservo.turn_to(0, 500);  // and back again"),
            format!("the servo goes slowly to {angle} degrees, and back"),
            "a-servo",
        ),
        Long::Reverse => (
            "let mut motor = Motor::new({1}, {2});\nlet mut way = 1;\nmotor.speed(way * 70);",
            "L298N",
            "driver",
            "motor.stop();\nwait_ms(300);  // it comes to rest before it turns round\nway = -way;\nmotor.speed(way * 70);".to_string(),
            "the motor turns the other way round".to_string(),
            "a-dc-motor",
        ),
        Long::SpeedUp => ("let mut motor = Motor::new({1}, {2});", "L298N", "driver", "motor.ramp_to(100, 3000);  // faster and faster, in 3 seconds\nwait_ms(2000);\nmotor.ramp_to(0, 1000);  // and out".to_string(), "the motor gets faster and faster".to_string(), "a-dc-motor"),
    };
    let caused = cause_in(cause)?;
    draft.take(setup, part, short, false);
    draft.text = Some(MARK.into());
    let wish = Wish { caused: Some(caused), deeds: vec![Deed::of(Thing::Print, Act::Once)], ..Wish::default() };
    let made = made(&wish, draft)?;
    let when = made.title.split_once(", ").map(|(when, _)| when.to_string())?;
    if draft.hears_lines || !made.code.contains(MARK) {
        return None;
    }
    let put_in = |line: &str| {
        let set_in = (line.len() - line.trim_start().len()) / 4;
        if line.contains(MARK) { moved_in(&does, set_in).trim_end().to_string() } else { line.to_string() }
    };
    let code = made.code.lines().map(put_in).collect::<Vec<_>>().join("\n");
    Some(Made { title: format!("{when}, {said}"), voice: made.voice, code, lesson })
}

pub(super) fn way_made(way: &Way, draft: &mut Draft) -> Option<Made> {
    if let Way::AtACause { deed, cause } = way {
        return at_a_cause_made(*deed, cause, draft);
    }
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    const SERVO_AT: &str = "let mut servo = Servo::new({1});";
    const THE_BUTTON: &str = "The button is the one on the board.";
    const WRITES: &str = "use core::fmt::Write;  // for write!, which puts a number into the text";
    const ITS_COLORS: &str = "The light is the one on the board. Where it has no colors, it only goes on.";
    let takes_a_display = |at: usize, draft: &mut Draft| {
        let place = &pieces().place[at];
        draft.take(&place.setup, &place.part, &place.short, place.bus);
        place.name.as_str()
    };
    let (title, voice, lesson, code) = match way {
        Way::Morse { text } => {
            let signs: Vec<String> = text.chars().filter_map(signs_of).map(|signs| format!("\"{signs}\"")).collect();
            let letters: Vec<String> = text.chars().map(String::from).collect();
            let setup = format!("const MESSAGE: [&str; {}] = [{}];  // {}\nconst SHORT: u32 = 200;  // a long flash is three times as long\n", signs.len(), signs.join(", "), letters.join(" "));
            let body = "for letter in MESSAGE {\n    for sign in letter.chars() {\n        board.led.on();\n        wait_ms(if sign == '-' { 3 * SHORT } else { SHORT });\n        board.led.off();\n        wait_ms(SHORT);\n    }\n    \
                wait_ms(2 * SHORT);  // the next letter\n}\nwait_ms(4 * SHORT);  // and from the beginning";
            (format!("The light sends {text} in Morse code"), "wish-time", "the-light", format!("{setup}{}", looped(body)))
        }
        Way::TrafficLight => {
            for name in ["red", "yellow", "green"] {
                draft.take(&format!("let mut {name} = Light::at({{1}});"), "LED", &format!("{name} LED"), false);
            }
            draft.say("The times are short, to see it change: put in your own.");
            let body = "red.on();\nwait_ms(5000);\nred.off();\ngreen.on();\nwait_ms(5000);\ngreen.off();\nyellow.on();\nwait_ms(2000);\nyellow.off();";
            ("A traffic light: red, green, yellow, and from the beginning".into(), "wish-time", "the-light", looped(body))
        }
        Way::TwoTones => {
            draft.take("let mut buzzer = Buzzer::new({1});", "buzzer", "buzzer", false);
            draft.say("It wants a passive buzzer: an active one has only the one tone that is built in.");
            let body = "buzzer.tone(1200, 400);  // high, for 400 ms\nbuzzer.tone(800, 400);  // and low";
            ("The buzzer sounds high and low in turn".into(), "wish-time", "a-buzzer", looped(body))
        }
        Way::ColorToColor { from, to } => {
            let (from, to) = (&pieces().color[*from], &pieces().color[*to]);
            draft.say(ITS_COLORS);
            let setup = format!("const FROM: [i32; 3] = [{}, {}, {}];  // {}\nconst TO: [i32; 3] = [{}, {}, {}];  // {}\n", from.red, from.green, from.blue, from.name, to.red, to.green, to.blue, to.name);
            let body = "for step in (0..=100).chain((0..100).rev()) {\n    let part = |at: usize| (FROM[at] + (TO[at] - FROM[at]) * step / 100) as u8;\n    board.led.color(part(0), part(1), part(2));\n    wait_ms(20);\n}";
            (format!("The light goes little by little from {} to {}, and back", from.name, to.name), "wish-time", "the-light", format!("{setup}{}", looped(body)))
        }
        Way::ColorBlinks { color, pause } => {
            let color = &pieces().color[*color];
            draft.say(ITS_COLORS);
            let body = format!("board.led.color({}, {}, {});  // {}\nwait_ms({pause});\nboard.led.off();\nwait_ms({pause});", color.red, color.green, color.blue, color.name);
            (format!("The light blinks {}{}", color.name, if *pause < 200 { ", fast" } else { "" }), "wish-time", "the-light", looped(&body))
        }
        Way::TwoFades => {
            draft.take("let mut one = board.pwm({1});", "LED", "one LED", false);
            draft.take("let mut other = board.pwm({1});", "LED", "other LED", false);
            let body = "for bright in (0..=100).chain((0..100).rev()) {\n    one.percent(bright);\n    other.percent(100 - bright);\n    wait_ms(15);\n}";
            ("Two LEDs: one grows brighter while the other one fades".into(), "wish-time", "fading-an-led", looped(body))
        }
        Way::Apart { many } => {
            let names = &["first", "second", "third", "fourth"][..(*many).clamp(2, 4)];
            for name in names {
                draft.take(&format!("let mut {name} = Light::at({{1}});"), "LED", &format!("{name} LED"), false);
            }
            draft.say("The milliseconds stand beside each light: put in your own.");
            let clocks: String = names.iter().zip([500, 700, 1100, 1700]).map(|(name, pause)| format!("let mut {name}_time = Every::ms({pause});\n")).collect();
            let body: Vec<String> = names.iter().map(|name| format!("if {name}_time.is_due() {{\n    {name}.toggle();\n}}")).collect();
            (format!("{} LEDs blink, each at a pace of its own", ["Two", "Three", "Four"][names.len() - 2]), "wish-time", "the-light", format!("{clocks}{}", looped(&body.join("\n"))))
        }
        Way::BlinksAfter { after, is_said } => {
            if !is_said {
                draft.say("After how long you did not say: 5 seconds stand here.");
            }
            (format!("After {}, the light begins to blink", as_said(*after)), "wish-time", "the-light", format!("{}\n{}", wait(*after), looped("board.led.toggle();\nwait_ms(500);")))
        }
        Way::StepperAndBlink => {
            draft.take("let mut stepper = Stepper::new([{1}, {2}, {3}, {4}]);", "stepper motor", "stepper", false);
            let body = "stepper.step(8, 1500);  // a few steps at a time, and the light gets its turn\nif blink.is_due() {\n    board.led.toggle();\n}";
            ("The stepper turns, and the light blinks meanwhile".into(), "wish-time", "a-stepper-motor", format!("let mut blink = Every::ms(500);\n{}", looped(body)))
        }
        Way::SweepOnTheSide | Way::SweepStops => {
            draft.take(SERVO_AT, "servo", "servo", false);
            let goes = "angle += way;\nif angle == 0 || angle == 180 {\n    way = -way;  // at the end it turns round\n}";
            let turn = "servo.turn_to(angle as u32, 20);";
            if *way == Way::SweepStops {
                draft.say(THE_BUTTON);
                let body = format!("if board.button.was_pressed() {{\n    is_on = !is_on;\n}}\nif is_on {{\n{}}}\n{turn}", moved_in(goes, 1));
                ("The servo sweeps, a press stops it, and the next one lets it go on".into(), "wish-moment", "a-servo", format!("let mut angle = 90;\nlet mut way = 1;\nlet mut is_on = true;\n{}", looped(&body)))
            } else {
                draft.say("One pulse of 20 ms moves it by a degree, and then the loop goes on. The line with the button shows that it does.");
                let body = format!("{goes}\n{turn}  // one pulse, and no longer wait\nif board.button.was_pressed() {{\n    board.led.toggle();  // here is room for the rest of your program\n}}");
                ("The servo sweeps, and the loop stays free for other things".into(), "wish-time", "a-servo", format!("let mut angle = 90;\nlet mut way = 1;\n{}", looped(&body)))
            }
        }
        Way::SweepAtAPress => {
            draft.take(SERVO_AT, "servo", "servo", false);
            draft.say(THE_BUTTON);
            let body = "if board.button.was_pressed() {\n    for angle in (0..=180).chain((0..180).rev()) {\n        servo.turn_to(angle, 20);  // one degree every 20 ms\n    }\n}\nwait_ms(10);";
            ("Each press lets the servo sweep once, there and back".into(), "wish-moment", "a-servo", looped(body))
        }
        Way::TwoRelays => {
            draft.take("let mut ahead = board.output({1});", "relay module", "first relay", false);
            draft.take("let mut back = board.output({1});", "relay module", "second relay", false);
            draft.say("One wire of the motor goes to COM of the first relay, and the other wire to COM of the second. On both of them NO goes to plus and NC to minus. Many modules switch on when IN is low: if yours do, swap high and low.");
            let body = "ahead.high();  // one way\nwait_ms(2000);\nahead.low();\nwait_ms(500);  // it comes to rest before it turns round\nback.high();  // the other way\nwait_ms(2000);\nback.low();\nwait_ms(500);";
            ("Two relays turn the motor one way and then the other".into(), "wish-time", "a-relay", looped(body))
        }
        Way::TimeByKnob { thing, is_said } => {
            draft.take("let mut knob = board.analog(ANALOG);", "potentiometer", "knob", false);
            let (is_on, is_off) = by_hand::switched(thing, draft);
            if !is_said {
                draft.say("With what it is set you did not say: a knob stands here.");
            }
            let body = format!("let pause = 500 + knob.kilo() * 10;  // from half a second to ten and a half\n{is_on};\nwait_ms(pause);\n{is_off};\nwait_ms(pause);");
            (format!("The knob sets how long the {thing} is on and off"), "wish-follow", "a-knob", looped(&body))
        }
        Way::RunsOn { thing, lasts, is_said } => {
            let (is_on, is_off) = by_hand::switched(thing, draft);
            draft.say(THE_BUTTON);
            if !is_said {
                draft.say("For how long you did not say: 5 seconds stand here.");
            }
            let body = format!("if board.button.is_pressed() {{\n    {is_on};\n    since = Some(milsec());\n}}\nif since.is_some_and(|since| milsec() - since >= {lasts}) {{\n    {is_off};\n    since = None;\n}}\nwait_ms(10);");
            (format!("The {thing} is on while the button is held, and {} longer", as_said(*lasts)), "wish-state", "the-button", format!("let mut since = None;\n{}", looped(&body)))
        }
        Way::ServoByRemote { angle } => {
            draft.take("let mut remote = IrRemote::new({1});", "IR receiver", "receiver", false);
            draft.take(SERVO_AT, "servo", "servo", false);
            draft.say(&format!("Any key does it. {angle} degrees is open here, and 0 is shut: put in your own two angles."));
            let body = format!("if remote.code(200).is_some() {{\n    is_open = !is_open;\n    servo.turn_to(if is_open {{ {angle} }} else {{ 0 }}, 500);\n}}");
            ("One press of the remote opens the servo, and the next one shuts it".into(), "wish-moment", "an-infrared-remote", format!("let mut is_open = false;\n{}", looped(&body)))
        }
        Way::KeyShown { place } => {
            let is_digits = pieces().place[*place].part == "TM1637";
            draft.wants_a_bus = pieces().place[*place].bus;
            if !is_digits {
                draft.setup.push(WRITES.into());
            }
            let there = takes_a_display(*place, draft);
            draft.take("let mut keys = Keypad::new([{1}, {2}, {3}, {4}], [{5}, {6}, {7}, {8}]);", "keypad", "keypad", false);
            if is_digits {
                draft.say("A key with a letter or a sign begins anew.");
                let body = "let key = keys.wait_for_key();\nnumber = match key.to_digit(10) {\n    Some(digit) => (number * 10 + digit as i32) % 10_000,  // one place to the left\n    None => 0,\n};\ndigits.show_number(number);";
                (format!("The keys you press stand {there}"), "wish-moment", "a-keypad", format!("let mut number = 0;\ndigits.show_number(number);\n{}", looped(body)))
            } else {
                (format!("The key you press stands {there}"), "wish-moment", "a-keypad", looped("let key = keys.wait_for_key();\nscreen.go_to(0, 0);\nlet _ = write!(screen, \"key {}\", key);"))
            }
        }
        Way::Fraction { place } => {
            draft.setup.push(WRITES.into());
            draft.wants_a_bus = pieces().place[*place].bus;
            draft.take("let mut knob = board.analog(ANALOG);", "potentiometer", "knob", false);
            let there = takes_a_display(*place, draft);
            draft.say("Two whole numbers make it: what stands before the point, and what stands behind it. What number it is you did not say: the volts at a knob stand in for it.");
            let body = "let millivolts = knob.milVolts();\nscreen.go_to(0, 0);\nlet _ = write!(screen, \"{}.{:02} V  \", millivolts / 1000, millivolts % 1000 / 10);\nwait_ms(200);";
            (format!("A number with a fraction {there}"), "wish-time", "analog-input", looped(body))
        }
        Way::Pictures { place } => {
            let there = takes_a_display(*place, draft);
            draft.say(THE_BUTTON);
            let body = "if board.button.was_pressed() {\n    which = (which + 1) % 3;\n}\nif which != shown {  // only a new one is drawn\n    shown = which;\n    picture.clear();\n    match which {\n        0 => picture.disc(64, 32, 20),\n        \
                1 => picture.rectangle(44, 12, 40, 40),\n        _ => picture.line(20, 54, 108, 10),\n    }\n    screen.show(&picture);\n}\nwait_ms(10);";
            (format!("Each press shows the next picture {there}"), "wish-moment", "an-oled-display", format!("let mut picture = Picture::new();\nlet mut which = 0;\nlet mut shown = 3;  // none of them yet\n{}", looped(body)))
        }
        Way::Pages { place, are_texts: true } => {
            let there = takes_a_display(*place, draft);
            draft.say(THE_BUTTON);
            let body = "if board.button.was_pressed() {\n    which = (which + 1) % TEXTS.len();\n}\nif which != shown {  // only a new one is written\n    shown = which;\n    screen.clear();\n    screen.go_to(0, 0);\n    screen.print(TEXTS[which]);\n}\nwait_ms(10);";
            (format!("Each press shows the next text {there}"), "wish-moment", "an-oled-display", format!("const TEXTS: [&str; 3] = [\"Hello\", \"How are you?\", \"Goodbye\"];\nlet mut which = 0;\nlet mut shown = TEXTS.len();  // none of them yet\n{}", looped(body)))
        }
        Way::ScreenSwitch { place } => {
            takes_a_display(*place, draft);
            draft.say(THE_BUTTON);
            draft.say("What stands on the display is kept while it is dark.");
            let body = "if board.button.was_pressed() {\n    is_on = !is_on;\n    if is_on {\n        screen.on();\n    } else {\n        screen.off();\n    }\n}\nwait_ms(10);";
            ("The button switches the OLED on and off".into(), "wish-moment", "an-oled-display", format!("screen.print(\"Hello\");\nlet mut is_on = true;\n{}", looped(body)))
        }
        Way::ClockOfTwelve { place } => {
            let clock = pieces().reading.iter().find(|reading| reading.name == "the time")?;
            draft.setup.push(WRITES.into());
            draft.wants_a_bus = pieces().place[*place].bus;
            draft.take_at(&clock.setup, &clock.part, &clock.short, clock.bus, &clock.legs, None);
            let there = takes_a_display(*place, draft);
            draft.say(&clock.told);
            let body = "wait_ms(1000);\nlet Some(time) = clock.time() else { continue };  // no answer: try again\nlet half = if time.hour < 12 { \"AM\" } else { \"PM\" };\nlet hour = (time.hour + 11) % 12 + 1;  // 0 and 12 are both twelve\nscreen.go_to(0, 0);\n\
                        let _ = write!(screen, \"{:2}:{:02}:{:02} {}\", hour, time.minute, time.second, half);";
            (format!("The time with AM and PM {there}"), "wish-time", "a-real-time-clock", looped(body))
        }
        Way::TwoReadings { place } => {
            draft.setup.push(WRITES.into());
            draft.wants_a_bus = pieces().place[*place].bus;
            let legs = ["first knob, middle: ANALOG", "second knob, middle: ANALOG_B", "both, one end: 3V3", "both, other end: GND"].map(String::from);
            draft.take_with("let mut first = board.analog(ANALOG);\nlet mut second = board.analog(ANALOG_B);", "potentiometer", "", false, &legs);
            let there = takes_a_display(*place, draft);
            draft.say("Which sensors you have you did not say, so two knobs stand in for them. Any part that gives a voltage goes to the same two pins.");
            let body = "screen.go_to(0, 0);\nlet _ = write!(screen, \"first  {}   \", first.kilo());  // from 0 to 1000\nscreen.go_to(0, 1);\nlet _ = write!(screen, \"second {}   \", second.kilo());\nwait_ms(200);";
            (format!("Two sensors {there}, each with its own line"), "wish-time", "analog-input", looped(body))
        }
        Way::TextAtADot { place, x, y } => {
            let there = takes_a_display(*place, draft);
            draft.say("The first number is how far from the left, from 0 to 127, and the second how far from the top, from 0 to 63. go_to of the screen knows only its eight lines, and a picture every dot.");
            let text = draft.text.clone().filter(|text| !text.contains(['"', '\\', '{', '}']) && text.len() <= 21).unwrap_or_else(|| "Hello".into());
            (format!("A text at any place {there}"), "wish-set", "an-oled-display", format!("let mut picture = Picture::new();\npicture.text({x}, {y}, \"{text}\");  // {x} dots from the left, {y} from the top\nscreen.show(&picture);"))
        }
        Way::OffWhenStill { thing, lasts, is_said } => {
            let motion = pieces().cause.iter().find(|cause| cause.name == "motion")?;
            draft.take(&motion.setup, &motion.part, &motion.short, false);
            draft.say(&motion.told);
            let (is_on, is_off) = by_hand::switched(thing, draft);
            if !is_said {
                draft.say("After how long you did not say: 30 seconds stand here.");
            }
            let body = format!("if motion.is_high() {{\n    {is_on};\n    since = milsec();  // somebody is there: the time begins anew\n}}\nif milsec() - since > {} {{\n    {is_off};\n}}\nwait_ms(50);", counted_out(*lasts));
            (format!("The {thing} is on while somebody moves, and off when nobody has moved for {}", as_said(*lasts)), "wish-state", "a-motion-sensor", format!("let mut since = milsec();\n{}", looped(&body)))
        }
        Way::RoundsByAPress | Way::Rounds => {
            draft.take(SERVO_AT, "servo", "servo", false);
            draft.say("It wants a servo for continuous rotation. There the number is no angle but a speed: 90 stands still, 180 is full speed one way, and 0 the other way. If it creeps at 90, try 88 or 92.");
            if *way == Way::RoundsByAPress {
                draft.say(THE_BUTTON);
                let body = "if board.button.was_pressed() {\n    turns = !turns;\n}\nservo.turn_to(if turns { 180 } else { 90 }, 20);  // 180 is full speed, and at 90 it stands still";
                ("A press lets the servo turn round and round, and the next one stops it".into(), "wish-moment", "a-servo", format!("let mut turns = false;\n{}", looped(body)))
            } else {
                let body = "servo.turn_to(180, 2000);  // one way, for 2 seconds\nservo.turn_to(90, 1000);  // it stands still\nservo.turn_to(0, 2000);  // the other way\nservo.turn_to(90, 1000);";
                ("The servo turns round and round, one way and then the other".into(), "wish-time", "a-servo", looped(body))
            }
        }
        Way::AllOfThem { thing, many, lasts, by_a_press } => {
            let names = &["first", "second", "third", "fourth"][..(*many).clamp(2, 4)];
            let is_a_light = *thing == "light";
            for name in names {
                if is_a_light {
                    draft.take(&format!("let mut {name} = Light::at({{1}});"), "LED", &format!("{name} LED"), false);
                } else {
                    draft.take(&format!("let mut {name} = board.output({{1}});"), "relay module", &format!("{name} relay"), false);
                }
            }
            if !is_a_light {
                draft.say("Many relay modules switch on when IN is low: if yours do, swap high and low.");
            }
            let each = |does: &str| names.iter().map(|name| format!("{name}.{does}();")).collect::<Vec<_>>().join("\n");
            let (on, off) = if is_a_light { (each("on"), each("off")) } else { (each("high"), each("low")) };
            let all = format!("{} {}", ["two", "three", "four"][names.len() - 2], if is_a_light { "LEDs" } else { "relays" });
            let for_a_while = lasts.map(|lasts| format!("{on}\n{}\n{off}", wait(lasts)));
            match (by_a_press, for_a_while, lasts) {
                (true, Some(body), Some(lasts)) => {
                    draft.say(THE_BUTTON);
                    let body = format!("if board.button.was_pressed() {{\n{}}}\nwait_ms(10);", moved_in(&body, 1));
                    (format!("When the button is pressed, {all} go on for {}", as_said(*lasts)), "wish-moment", "the-button", looped(&body))
                }
                (true, ..) => {
                    draft.say(THE_BUTTON);
                    let body = format!("if board.button.was_pressed() {{\n{}}}\nwait_ms(10);", moved_in(&each("toggle"), 1));
                    (format!("Each press switches {all} on or off"), "wish-moment", "the-button", looped(&body))
                }
                (false, Some(body), Some(lasts)) => (format!("{} go on for {}", capital(&all), as_said(*lasts)), "wish-time", "time-and-printing", body),
                _ => (format!("{} go on", capital(&all)), "wish-set", "pins-by-number", on),
            }
        }
        Way::Pages { place, .. } => {
            let there = takes_a_display(*place, draft);
            draft.say(THE_BUTTON);
            let body = "if board.button.was_pressed() {\n    page = (page + 1) % PAGES.len();\n}\nif page != shown {  // only a new one is written\n    shown = page;\n    screen.clear();\n    screen.go_to(0, 0);\n    screen.print(PAGES[page]);\n}\nwait_ms(10);";
            (format!("Each press shows the next page {there}"), "wish-moment", "an-oled-display", format!("const PAGES: [&str; 3] = [\"Page one\", \"Page two\", \"Page three\"];\nlet mut page = 0;\nlet mut shown = PAGES.len();  // none of them yet\n{}", looped(body)))
        }
        Way::AtACause { .. } => return None,
        Way::Backlight { place } => {
            takes_a_display(*place, draft);
            draft.say("The letters stay where they are, and without the light they are hard to read.");
            ("The light behind the LCD goes on and off".into(), "wish-time", "a-character-lcd", format!("screen.print(\"Hello\");\n{}", looped("screen.backlight(true);\nwait_ms(3000);\nscreen.backlight(false);\nwait_ms(3000);")))
        }
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Some(Made { title, voice, code: lines.join("\n"), lesson })
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let at = |part: &str| pieces().place.iter().position(|place| place.part.starts_with(part)).unwrap_or(0);
    let (oled, lcd, digits) = (at("OLED"), at("LCD"), at("TM1637"));
    let color = |name: &str| pieces().color.iter().position(|color| color.name == name).unwrap_or(0);
    let mut all = vec![
        Way::Morse { text: "SOS".into() },
        Way::Morse { text: "A".into() },
        Way::TrafficLight,
        Way::TwoTones,
        Way::ColorToColor { from: color("red"), to: color("blue") },
        Way::ColorBlinks { color: color("red"), pause: 100 },
        Way::TwoFades,
        Way::Apart { many: 2 },
        Way::Apart { many: 3 },
        Way::BlinksAfter { after: 5000, is_said: true },
        Way::StepperAndBlink,
        Way::SweepOnTheSide,
        Way::SweepAtAPress,
        Way::SweepStops,
        Way::TwoRelays,
        Way::ServoByRemote { angle: 90 },
        Way::KeyShown { place: oled },
        Way::KeyShown { place: lcd },
        Way::KeyShown { place: digits },
        Way::Fraction { place: oled },
        Way::Fraction { place: lcd },
        Way::Pictures { place: oled },
        Way::Pages { place: oled, are_texts: false },
        Way::Pages { place: lcd, are_texts: false },
        Way::Pages { place: lcd, are_texts: true },
        Way::Pages { place: oled, are_texts: true },
        Way::ScreenSwitch { place: oled },
        Way::ClockOfTwelve { place: lcd },
        Way::ClockOfTwelve { place: oled },
        Way::TwoReadings { place: lcd },
        Way::TwoReadings { place: oled },
        Way::RoundsByAPress,
        Way::Rounds,
        Way::TextAtADot { place: oled, x: 10, y: 27 },
        Way::OffWhenStill { thing: "light", lasts: 30_000, is_said: true },
        Way::OffWhenStill { thing: "relay", lasts: 300_000, is_said: true },
        Way::OffWhenStill { thing: "fan", lasts: 30_000, is_said: false },
        Way::AllOfThem { thing: "relay", many: 2, lasts: Some(5000), by_a_press: false },
        Way::AllOfThem { thing: "relay", many: 3, lasts: None, by_a_press: true },
        Way::AllOfThem { thing: "relay", many: 2, lasts: None, by_a_press: false },
        Way::AllOfThem { thing: "light", many: 3, lasts: Some(2000), by_a_press: false },
        Way::AllOfThem { thing: "light", many: 2, lasts: Some(3000), by_a_press: true },
        Way::AllOfThem { thing: "light", many: 2, lasts: None, by_a_press: true },
        Way::Backlight { place: lcd },
    ];
    for cause in ["the button is pressed", "somebody moves", "it is hotter than 30 degrees", "a key of the remote is pressed", "it is dark"] {
        all.extend([Long::Sweep, Long::Slowly { angle: 90 }, Long::Reverse, Long::SpeedUp].map(|deed| Way::AtACause { deed, cause: words_in(cause) }));
    }
    all.extend(["relay", "pump", "light"].into_iter().flat_map(|thing| [Way::TimeByKnob { thing, is_said: true }, Way::RunsOn { thing, lasts: 5000, is_said: true }]));
    all.iter()
        .filter_map(|way| {
            let mut draft = Draft::on(on);
            let made = way_made(way, &mut draft)?;
            (!draft.is_crowded).then_some((format!("more ways: {}", made.title), made.code))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(question: &str) -> Option<String> {
        way_made(&way_in(question)?, &mut Draft::default()).map(|made| made.title)
    }

    #[test]
    fn what_people_ask_in_a_few_words_is_understood() {
        for (asked, wanted) in [
            ("Looping elegantly the message SOS in Arduino LED blinks", "The light sends SOS in Morse code"),
            ("Sending a character 'A' through blinking led", "The light sends A in Morse code"),
            ("Morse Code Arduino by toggling the same LED light", "The light sends SOS in Morse code"),
            ("blink the letter a in morse", "The light sends A in Morse code"),
            ("Traffic lights using timer", "A traffic light: red, green, yellow, and from the beginning"),
            ("Buzzer Continuously beep HIGH then LOW", "The buzzer sounds high and low in turn"),
            ("the knob sets how long the relay stays on", "The knob sets how long the relay is on and off"),
            ("Fading Arduino RGB LED from one color to the other?", "The light goes little by little from red to blue, and back"),
            ("fade the led from green to yellow", "The light goes little by little from green to yellow, and back"),
            ("How to make RGB LED blink rapidly one color", "The light blinks red, fast"),
            ("Make two LEDs fade in and out with with different PWM values", "Two LEDs: one grows brighter while the other one fades"),
            ("Making three LED blink at given times", "Three LEDs blink, each at a pace of its own"),
            ("blink two leds at different speeds", "Two LEDs blink, each at a pace of its own"),
            ("Make one button print different sentences on LCD", "Each press shows the next text on the LCD"),
            ("Button Push turning on an OLED ESP32", "The button switches the OLED on and off"),
            ("Indicate AM/PM on LCD Display for RTC", "The time with AM and PM on the LCD"),
            ("digital clock on lcd with rtc in 12 hour format", "The time with AM and PM on the LCD"),
            ("Two data outputs to be displayed on one 16x1 lcd display", "Two sensors on the LCD, each with its own line"),
            ("Print text at any Y-value on SSD1306?", "A text at any place on the OLED"),
            ("continuous rotation servo responding to button press", "A press lets the servo turn round and round, and the next one stops it"),
            ("360 servo forward and backward", "The servo turns round and round, one way and then the other"),
            ("turn on two relays for 5 seconds", "Two relays go on for 5 seconds"),
            ("turn on relay 1, relay 2 and relay 3 when the button is pressed", "Each press switches three relays on or off"),
            ("turn on three LEDs for 2 seconds then off", "Three LEDs go on for 2 seconds"),
            ("turn off the light if no motion is detected for 30 seconds", "The light is on while somebody moves, and off when nobody has moved for 30 seconds"),
            ("relay off when no motion for 2 minutes", "The relay is on while somebody moves, and off when nobody has moved for 2 minutes"),
            ("light stays on while there is motion and turns off 10 seconds after", "The light is on while somebody moves, and off when nobody has moved for 10 seconds"),
            ("Start LED blink at certain millis() value", "After 5 seconds, the light begins to blink"),
            ("Stepper motor and blink LED", "The stepper turns, and the light blinks meanwhile"),
            ("sweep the servo without delay", "The servo sweeps, and the loop stays free for other things"),
            ("when i press the button the servo sweeps", "Each press lets the servo sweep once, there and back"),
            ("stop the servo when the button is pressed", "The servo sweeps, a press stops it, and the next one lets it go on"),
            ("Control DC motor in both directions with two relays", "Two relays turn the motor one way and then the other"),
            ("How to Implement User-Adjustable Timing for Relay Switches with Arduino?", "The knob sets how long the relay is on and off"),
            ("turn on the relay for 5 seconds after i let go of the button", "The relay is on while the button is held, and 5 seconds longer"),
            ("Making simple on/off IR servo movement.", "One press of the remote opens the servo, and the next one shuts it"),
            ("Interfacing key-pad with arduino with 7 segment display", "The keys you press stand on the four digits"),
            ("show the key of the keypad on the lcd", "The key you press stands on the LCD"),
            ("How to display float variables on oled display (0.96'')", "A number with a fraction on the OLED"),
            ("Display floating point numbers on an LCD", "A number with a fraction on the LCD"),
            ("Using one button to display different images on an oled display", "Each press shows the next picture on the OLED"),
            ("How to set 16x2 LCD I2C display backlight?", "The light behind the LCD goes on and off"),
            ("Sweep a servo when motion is detected", "When somebody moves, the servo sweeps once, there and back"),
            ("When it gets dark, reverse a DC motor", "When it is dark, the motor turns the other way round"),
            ("move the servo slowly to 45 degrees when somebody comes near", "When something is nearer than 20 cm, the servo goes slowly to 45 degrees, and back"),
        ] {
            assert_eq!(title(asked).as_deref(), Some(wanted), "{asked}");
        }
    }

    #[test]
    fn what_is_about_something_else_is_left_alone() {
        for asked in [
            "what is morse code",
            "define morse code",
            "what is am and pm",
            "how does a continuous rotation servo work",
            "why does my continuous servo not stop",
            "turn on 4 relays one by one",
            "difference between a continuous servo and a normal servo",
            "how to use a 4 channel relay",
            "why does nobody answer",
            "turn the oled text on and off with a button",
            "morse code spacing",
            "traffic light using cardboard",
            "how to program a traffic light on plc",
            "lcd keypad shield",
            "morse code decoder with a button",
            "why does my servo not stop when i press the button",
            "blink the led",
            "turn on the relay when i press the button",
            "the knob sets how bright the light is",
            "servo sweep",
            "two relays and two buttons",
            "lcd backlight not working",
            "floating pin",
            "what is a float",
            "keypad door lock with an lcd",
        ] {
            assert!(way_in(asked).is_none(), "{asked}: {:?}", way_in(asked));
        }
    }
}
