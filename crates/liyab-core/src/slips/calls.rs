//! What is asked of a thing with a dot, and what the Liyab libraries call it.
//!
//! `lamp.turn_on()`, `relay.on()` and `door.read()` are good guesses: each names something the
//! thing can do, in the words of another library. What is meant is clear, so the line can be
//! written with the word that is used here.

use super::sketch::{arguments, bracketed, is_a_name};
use crate::kit_guide::{self, Kind, Word};

/// A word behind a dot: `turn_to(90, 500)` in `servo.turn_to(90, 500);`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Asked {
    pub word: String,
    /// What stands in its brackets. Nothing when it has none.
    pub inside: Option<String>,
    /// How many letters it takes, from the dot to the closing bracket.
    pub long: usize,
}

impl Asked {
    /// Reads what stands behind a name.
    pub(super) fn of(behind: &str) -> Option<Asked> {
        let rest = behind.strip_prefix('.')?;
        let word: String = rest
            .chars()
            .take_while(|letter| letter.is_alphanumeric() || *letter == '_')
            .collect();
        if !is_a_name(&word) {
            return None;
        }
        let letters = word.chars().count();
        let held = bracketed(rest.get(word.len()..)?).filter(|_| rest[word.len()..].starts_with('('));
        Some(Asked {
            long: 1 + letters + held.as_ref().map_or(0, |(_, taken)| *taken),
            inside: held.map(|(inside, _)| inside),
            word,
        })
    }
}

struct Call {
    of: &'static str,
    there: &'static [&'static str],
    /// The same here. `@` is what stood in the brackets.
    here: &'static str,
}

const fn call(of: &'static str, there: &'static [&'static str], here: &'static str) -> Call {
    Call { of, there, here }
}

/// The words of other libraries, thing by thing. Where one word is meant with something in its
/// brackets and without, it stands twice.
const CALLS: &[Call] = &[
    call(
        "Board",
        &["gpio", "get_pin", "digital", "digital_pin", "take_pin"],
        "pin(@)",
    ),
    call(
        "Board",
        &["digital_output", "output_pin", "as_output", "make_output", "set_output"],
        "output(@)",
    ),
    call(
        "Board",
        &["digital_input", "input_pin", "as_input", "make_input", "set_input"],
        "input(@)",
    ),
    call(
        "Board",
        &["input_pull_up", "pullup", "pull_up", "inputPullup"],
        "input_pullup(@)",
    ),
    call(
        "Board",
        &[
            "adc",
            "analog_input",
            "analog_pin",
            "analog_in",
            "analogRead",
            "analog_read",
        ],
        "analog(@)",
    ),
    call(
        "Board",
        &["pwm_pin", "pwm_output", "pwm_out", "analog_output", "analog_out", "dimmer", "ledc_pin"],
        "pwm(@)",
    ),
    call(
        "Board",
        &["uart", "serial_port", "usart", "open_serial", "software_serial"],
        "serial(@)",
    ),
    call(
        "Pwm",
        &[
            "set_duty",
            "duty",
            "set_percent",
            "set_brightness",
            "brightness",
            "dim",
            "set",
            "write",
            "analog_write",
            "analogWrite",
            "set_power",
            "speed",
        ],
        "percent(@)",
    ),
    call(
        "Pwm",
        &["frequency", "set_frequency", "freq", "set_freq", "hz", "set_hz"],
        "hertz(@)",
    ),
    call(
        "Pwm",
        &["pulse", "set_pulse", "pulse_width", "microseconds", "writeMicroseconds", "write_us"],
        "pulse_us(@)",
    ),
    call("Pwm", &["on", "high", "turn_on", "full"], "percent(100)"),
    call("Pwm", &["stop", "low", "turn_off", "disable"], "off()"),
    call("Serial", &["read_byte", "get", "receive", "recv"], "read()"),
    call("Serial", &["available", "in_waiting", "count", "len"], "waiting()"),
    call(
        "Serial",
        &["read_line", "readline", "readString", "read_string", "read_until", "line", "hear"],
        "heard()",
    ),
    call("Serial", &["send_line", "write_line", "writeln", "send"], "println(@)"),
    call("Serial", &["write_str", "send_text", "write_text"], "print(@)"),
    call("Serial", &["send_bytes", "write_bytes", "write_all"], "write(@)"),
    call("Serial", &["read_exact", "read_into", "read_bytes"], "fill(@)"),
    call("Serial", &["flush", "empty", "reset"], "clear()"),
    call(
        "Gps",
        &["read", "location", "position", "get", "get_position", "get_location", "fix", "where"],
        "place()",
    ),
    call(
        "Motor",
        &["set_speed", "setSpeed", "run", "set", "power", "set_power", "drive", "forward", "ahead"],
        "speed(@)",
    ),
    call("Motor", &["off", "halt", "release", "coast"], "stop()"),
    call("Motor", &["hold", "lock"], "brake()"),
    call(
        "Light",
        &[
            "turn_on",
            "turnOn",
            "switch_on",
            "set_on",
            "enable",
            "high",
            "set_high",
            "light",
            "activate",
            "light_on",
        ],
        "on()",
    ),
    call(
        "Light",
        &[
            "turn_off",
            "turnOff",
            "switch_off",
            "set_off",
            "disable",
            "low",
            "set_low",
            "deactivate",
            "light_off",
        ],
        "off()",
    ),
    call("Light", &["flip", "invert", "switch"], "toggle()"),
    call(
        "Light",
        &[
            "set_color",
            "setColor",
            "setColour",
            "set_colour",
            "rgb",
            "set_rgb",
            "setRGB",
            "colour",
        ],
        "color(@)",
    ),
    call("Light", &["write", "set_level", "set_state", "set_value"], "set(@)"),
    call("Light", &["is_lit", "is_high", "is_set_high", "state"], "is_on()"),
    call(
        "Pin",
        &["on", "set_high", "setHigh", "turn_on", "switch_on", "enable"],
        "high()",
    ),
    call(
        "Pin",
        &["off", "set_low", "setLow", "turn_off", "switch_off", "disable"],
        "low()",
    ),
    call(
        "Pin",
        &[
            "write",
            "set_level",
            "set_state",
            "set_value",
            "digital_write",
            "digitalWrite",
            "value",
        ],
        "set(@)",
    ),
    call(
        "Pin",
        &[
            "read",
            "get",
            "value",
            "is_set_high",
            "is_on",
            "state",
            "get_level",
            "digital_read",
            "digitalRead",
        ],
        "is_high()",
    ),
    call("Pin", &["is_set_low", "is_off"], "is_low()"),
    call("Pin", &["flip", "invert", "switch"], "toggle()"),
    call(
        "Button",
        &[
            "pressed",
            "isPressed",
            "is_down",
            "is_low",
            "is_held",
            "is_set_low",
            "read",
            "get",
            "getState",
            "get_state",
            "state",
            "down",
        ],
        "is_pressed()",
    ),
    call(
        "Button",
        &[
            "was_clicked",
            "clicked",
            "is_clicked",
            "just_pressed",
            "wasPressed",
            "got_pressed",
        ],
        "was_pressed()",
    ),
    call(
        "Button",
        &["wait", "wait_press", "waitForPress", "wait_until_pressed"],
        "wait_for_press()",
    ),
    call(
        "Analog",
        &[
            "read",
            "get",
            "getValue",
            "get_value",
            "value",
            "read_value",
            "raw",
            "analog_read",
            "analogRead",
            "read_analog",
            "readAnalog",
            "adc_read",
        ],
        "kilo()",
    ),
    call(
        "Analog",
        &[
            "voltage",
            "read_voltage",
            "millivolts",
            "milli_volts",
            "milivolts",
            "mv",
            "read_mv",
            "volts",
        ],
        "milVolts()",
    ),
    call(
        "Every",
        &[
            "ready",
            "is_ready",
            "due",
            "elapsed",
            "has_elapsed",
            "expired",
            "is_expired",
            "passed",
            "check",
            "is_done",
        ],
        "is_due()",
    ),
    call("Line", &["as_str", "to_str", "as_text", "content", "trim"], "text()"),
    call("Line", &["equals", "eq", "matches", "is_equal"], "is(@)"),
    call(
        "Line",
        &["parse", "to_int", "toInt", "as_number", "to_number"],
        "number()",
    ),
    call(
        "Ultrasonic",
        &[
            "distance",
            "get_distance",
            "read",
            "measure",
            "ping",
            "ping_cm",
            "read_distance",
            "cm",
        ],
        "distance_cm()",
    ),
    call("Dht", &["measure", "get", "read_sensor", "read_data"], "read()"),
    call(
        "Ds18b20",
        &[
            "temperature",
            "read_temperature",
            "get_temperature",
            "measure",
            "getTempC",
            "get",
        ],
        "read()",
    ),
    call(
        "Lm75",
        &["temperature", "read_temperature", "get_temperature", "measure", "get"],
        "read()",
    ),
    call("Bme280", &["measure", "get", "read_sensor", "read_data"], "read()"),
    call("Sht31", &["measure", "get", "read_sensor", "read_data"], "read()"),
    call("Aht20", &["measure", "get", "read_sensor", "read_data"], "read()"),
    call(
        "Mpu6050",
        &["measure", "get", "read_sensor", "read_data", "motion"],
        "read()",
    ),
    call(
        "Bh1750",
        &[
            "read",
            "light",
            "read_light",
            "read_lux",
            "get_lux",
            "measure",
            "readLightLevel",
            "illuminance",
        ],
        "lux()",
    ),
    call("Ds3231", &["now", "get_time", "read_time", "read"], "time()"),
    call("Ds3231", &["get_date", "read_date", "today"], "date()"),
    call(
        "Lcd",
        &["setCursor", "set_cursor", "move_to", "goto", "cursor"],
        "go_to(@)",
    ),
    call(
        "Lcd",
        &[
            "write",
            "println",
            "show",
            "text",
            "write_str",
            "print_text",
            "write_text",
        ],
        "print(@)",
    ),
    call("Lcd", &["cls", "clearDisplay", "clear_display", "erase"], "clear()"),
    call(
        "Oled",
        &[
            "write",
            "println",
            "show",
            "text",
            "write_str",
            "print_text",
            "write_text",
        ],
        "print(@)",
    ),
    call("Oled", &["cls", "clearDisplay", "clear_display", "erase"], "clear()"),
    call(
        "Servo",
        &[
            "write",
            "set_angle",
            "setAngle",
            "angle",
            "set_position",
            "turn",
            "move_to",
            "go_to",
            "rotate",
            "turn_to",
            "goto",
        ],
        "turn_to(@, 500)",
    ),
    call("Buzzer", &["play", "play_tone", "sound", "playTone", "note"], "tone(@)"),
    call("Buzzer", &["buzz", "sound", "play", "on"], "beep()"),
    call("Stepper", &["rotate", "turn_by", "move_by", "turn_to"], "turn(@)"),
    call("Stepper", &["off", "stop", "disable"], "release()"),
    call(
        "RotaryEncoder",
        &["value", "read", "count", "get", "get_position"],
        "position()",
    ),
    call("Keypad", &["get_key", "getKey", "read", "scan", "pressed"], "key()"),
    call("Keypad", &["wait_key", "waitForKey", "wait"], "wait_for_key()"),
    call(
        "Tm1637",
        &["print", "show", "display", "write", "number", "set_number"],
        "show_number(@)",
    ),
    call("Tm1637", &["set_brightness", "setBrightness"], "brightness(@)"),
    call("Tm1637", &["cls", "off"], "clear()"),
    call(
        "Strip",
        &[
            "set_pixel",
            "setPixel",
            "set_pixel_color",
            "setPixelColor",
            "setPixelColour",
            "set_color",
            "setColor",
            "set_colour",
            "colour",
            "set_led",
            "set_light",
            "light",
            "pixel",
            "set",
            "rgb",
        ],
        "color(@)",
    ),
    call("Strip", &["set_all", "all", "fill_solid", "set_color", "colour", "rgb"], "fill(@)"),
    call("Strip", &["set_brightness", "setBrightness", "dim", "percent"], "brightness(@)"),
    call("Strip", &["off", "turn_off", "all_off", "black", "reset"], "clear()"),
    call(
        "Strip",
        &["write", "update", "refresh", "send", "flush", "display", "draw", "render"],
        "show()",
    ),
    call("Strip", &["count", "num_pixels", "numPixels", "size", "length"], "len()"),
    call("Strip", &["rotate", "shift", "scroll", "move_on"], "turn()"),
    call("Max7219", &["set_row", "setRow", "write_row"], "row(@)"),
    call(
        "Max7219",
        &["set_brightness", "setIntensity", "intensity"],
        "brightness(@)",
    ),
    call("Hx711", &["zero", "set_zero"], "tare()"),
    call("Hx711", &["weight", "get_grams", "get_units", "read_grams"], "grams(@)"),
    call(
        "ShiftRegister",
        &["shift_out", "shiftOut", "send", "set", "output"],
        "write(@)",
    ),
    call("Pcf8574", &["set", "send", "output"], "write(@)"),
    call("I2c", &["probe", "ping", "found", "exists", "has"], "is_there(@)"),
    call(
        "I2c",
        &["read_register", "read_reg", "readRegister", "read_byte"],
        "register(@)",
    ),
    call(
        "I2c",
        &["write_register", "write_reg", "writeRegister", "write_byte"],
        "set_register(@)",
    ),
    call("I2c", &["send"], "write(@)"),
];

/// What a thing of the Liyab libraries can do under this name.
pub(super) fn does(owner: &str, word: &str) -> Option<&'static Word> {
    kit_guide::named(word)
        .into_iter()
        .find(|known| known.owner == owner && known.kind == Kind::Does)
}

/// How many values a word takes, as its own line says it.
pub(super) fn takes(word: &Word) -> usize {
    word.written
        .find('(')
        .and_then(|at| bracketed(&word.written[at..]))
        .map_or(0, |(inside, _)| arguments(&inside).len())
}

/// The name this thing has for a word of another library: `on` for `turn_on`.
pub(super) fn known_here_as(owner: &str, word: &str) -> Option<&'static str> {
    let call = CALLS
        .iter()
        .find(|call| call.of == owner && call.there.contains(&word) && !call.here.starts_with(&format!("{word}(")))?;
    call.here.split('(').next()
}

/// What is asked, in the words of the thing it is asked of: `on()` for `turn_on()`, and
/// `turn_to(90, 500)` for `write(90)`. Nothing when the thing has no such word, or when what
/// stands in the brackets is not what it takes.
pub(super) fn in_its_words(owner: &str, asked: &Asked) -> Option<String> {
    let inside = asked.inside.as_deref().unwrap_or("").trim();
    let fits = |written: &str| {
        let (word, rest) = written.split_once('(')?;
        let handed = arguments(rest.strip_suffix(')')?).len();
        (takes(does(owner, word)?) == handed).then(|| written.to_string())
    };
    let own = fits(&format!("{}({inside})", asked.word));
    own.or_else(|| {
        CALLS
            .iter()
            .filter(|call| call.of == owner && call.there.contains(&asked.word.as_str()))
            .filter(|call| call.here.contains('@') != inside.is_empty())
            .find_map(|call| {
                let inside = if call.here == "set(@)" { level(inside)? } else { inside };
                let word = call.here.split('(').next()?;
                // `turn(90, 100)` brings all that `turn_to(@, 500)` would only begin with.
                fits(&call.here.replace('@', inside)).or_else(|| fits(&format!("{word}({inside})")))
            })
    })
}

/// `true` or `false` for the ways a level is written elsewhere. A name or a comparison stays.
fn level(inside: &str) -> Option<&str> {
    match inside {
        "1" | "HIGH" | "ON" | "High" | "On" | "Level::High" => Some("true"),
        "0" | "LOW" | "OFF" | "Low" | "Off" | "Level::Low" => Some("false"),
        number if number.starts_with(|letter: char| letter.is_ascii_digit()) => None,
        other => Some(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(behind: &str) -> Asked {
        Asked::of(behind).expect("a word stands behind the dot")
    }

    #[test]
    fn a_word_is_read_with_its_brackets() {
        let turned = asked(".turn_to(90, 500);");
        assert_eq!(turned.word, "turn_to");
        assert_eq!(turned.inside.as_deref(), Some("90, 500"));
        assert_eq!(turned.long, ".turn_to(90, 500)".len());
        let part = asked(".led.on();");
        assert_eq!((part.word.as_str(), part.inside, part.long), ("led", None, 4));
        assert_eq!(Asked::of(" + 1"), None);
        assert_eq!(Asked::of(".0 * 2.0"), None);
        assert_eq!(Asked::of("..10"), None);
        // An open bracket is no bracket yet.
        assert_eq!(asked(".turn_to(90").inside, None);
    }

    #[test]
    fn every_word_of_the_table_is_one_the_thing_has() {
        for call in CALLS {
            let (word, inside) = call.here.split_once('(').expect("each is a call");
            let known = does(call.of, word).unwrap_or_else(|| panic!("{} has no {word}", call.of));
            let handed = arguments(inside.trim_end_matches(')')).len();
            // `@` may stand for more than one value.
            assert!(
                takes(known) == handed || call.here.contains('@') && takes(known) > handed,
                "{}: {} takes {}",
                call.of,
                call.here,
                known.written
            );
            for there in call.there {
                assert!(is_a_name(there), "{there}");
                // `strip.set_color` with four values is another word than with three.
                let taken = |call: &Call| does(call.of, call.here.split('(').next()?).map(takes);
                let twice = CALLS
                    .iter()
                    .filter(|other| other.of == call.of && other.there.contains(there))
                    .filter(|other| other.here.contains('@') == call.here.contains('@') && taken(other) == taken(call))
                    .count();
                assert_eq!(twice, 1, "{} {there}", call.of);
            }
        }
    }

    #[test]
    fn a_word_from_elsewhere_becomes_the_word_used_here() {
        let becomes = |owner: &str, behind: &str| in_its_words(owner, &asked(behind));
        assert_eq!(becomes("Light", ".turn_on()").as_deref(), Some("on()"));
        assert_eq!(becomes("Light", ".on()").as_deref(), Some("on()"));
        assert_eq!(
            becomes("Light", ".set_color(255, 0, 0)").as_deref(),
            Some("color(255, 0, 0)")
        );
        assert_eq!(becomes("Light", ".write(HIGH)").as_deref(), Some("set(true)"));
        assert_eq!(becomes("Light", ".write(count > 3)").as_deref(), Some("set(count > 3)"));
        assert_eq!(becomes("Pin", ".on()").as_deref(), Some("high()"));
        assert_eq!(becomes("Pin", ".value()").as_deref(), Some("is_high()"));
        assert_eq!(becomes("Pin", ".value(1)").as_deref(), Some("set(true)"));
        assert_eq!(becomes("Servo", ".write(90)").as_deref(), Some("turn_to(90, 500)"));
        assert_eq!(becomes("Servo", ".turn_to(90)").as_deref(), Some("turn_to(90, 500)"));
        assert_eq!(becomes("Servo", ".write(90, 100)").as_deref(), Some("turn_to(90, 100)"));
        assert_eq!(becomes("Servo", ".write(90, 100, 1)"), None);
        assert_eq!(becomes("Lcd", ".setCursor(0, 1)").as_deref(), Some("go_to(0, 1)"));
        assert_eq!(becomes("Strip", ".setPixelColor(0, 9, 0, 0)").as_deref(), Some("color(0, 9, 0, 0)"));
        assert_eq!(becomes("Strip", ".setBrightness(50)").as_deref(), Some("brightness(50)"));
        assert_eq!(becomes("Strip", ".numPixels()").as_deref(), Some("len()"));
        assert_eq!(becomes("Strip", ".update()").as_deref(), Some("show()"));
        // One color for one light, or for all of them: how many values there are says which.
        assert_eq!(becomes("Strip", ".set_color(9, 0, 0)").as_deref(), Some("fill(9, 0, 0)"));
        for held in [
            "pressed",
            "isPressed",
            "is_down",
            "is_low",
            "is_held",
            "read",
            "get",
            "state",
            "down",
        ] {
            assert_eq!(
                becomes("Button", &format!(".{held}()")).as_deref(),
                Some("is_pressed()"),
                "{held}"
            );
        }
        for since in [
            "was_clicked",
            "clicked",
            "is_clicked",
            "just_pressed",
            "wasPressed",
            "got_pressed",
        ] {
            assert_eq!(
                becomes("Button", &format!(".{since}()")).as_deref(),
                Some("was_pressed()"),
                "{since}"
            );
        }
        assert_eq!(
            becomes("Button", ".waitForPress()").as_deref(),
            Some("wait_for_press()")
        );
        // What does not fit is left to the person.
        assert_eq!(becomes("Button", ".high()"), None);
        assert_eq!(becomes("Light", ".set_color(255)"), None);
        assert_eq!(becomes("Light", ".write(128)"), None);
        assert_eq!(becomes("Servo", ".write()"), None);
        assert_eq!(becomes("Light", ".explode()"), None);
        assert_eq!(known_here_as("Light", "turn_on"), Some("on"));
        assert_eq!(known_here_as("Servo", "turn_to"), None);
    }
}
