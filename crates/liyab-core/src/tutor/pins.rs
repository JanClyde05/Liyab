//! Round 21: what she knows of the pins of the board that is chosen.
//!
//! Of 20,589 questions that were gathered from people of every kind, one in twenty-five is about a pin:
//! "what is pin 5", "can i use pin 12 for the motor", "where is ground", "which pin for the button". A
//! note can only say how such a thing is found out. The board that is chosen knows it, so the answer is
//! read off the board and holds for that one: the same question gets GPIO5 of an ESP32-C3 and GP5 of a Pico.
//!
//! A question is taken only when every word of it is one that a question about a pin is made of. Whoever
//! writes that a sensor on pin 2 does not work, or asks how to tell the program which pin it is, asks for
//! something else, and the notes have it.

use super::*;
use std::borrow::Cow;
use crate::boards::{Family, Pin, PinKind, Wires};

/// A pin of a board: its name, what it is, and what there is to know of it.
struct Known {
    name: String,
    kind: PinKind,
    note: String,
}

/// Which pin a question names, or which of the wires for power.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Word {
    /// `pin 5`, `GPIO5`, `GP5`: a number.
    Number(u8),
    /// `PA5`, `PC13`: a pin of an STM32, by its letter and number.
    Lettered(String),
    Ground,
    ThreeVolts,
    FiveVolts,
    /// Any other word, in small letters.
    Plain(String),
}

/// What a question about one pin is made of, besides the pin.
const OF_ONE_PIN: &str = "what whats is are it its does do did for the a an my on of to this that board boards pin can could may should shall i we you use used using be put plug plugged connect connected connecting attach attached wire wired wires here ok okay fine good right correct safe allowed possible free available taken busy blocked occupied reserved special normal ordinary regular just or and only output input outputs inputs digital analog pwm adc which where please sir tell me by something else already at as in with out there any same thing one type about esp32 esp pico rp2040 rp2040zero stm32 c3 c6 s2 s3 zero mini supermini devkit blue black pill say yes no want need show find diagram map mean means tolerant";
/// The words that make "why" a question about the pin itself: "why is pin 15 special".
const HELD_BY_THE_BOARD: &str = "special busy taken reserved blocked occupied input";
/// What a question for a wire of the supply is made of.
const OF_POWER: &str = "where wheres is are the a my which what whats pin pins thing hole one ones for do does did i put connect connected plug plugged wire go goes can could you show me tell please find on this board of in to how know it locate see use sir say need want marked called pico esp32 esp stm32 c3 s3 blue black pill";
/// What a question for the pins that may be used is made of.
const OF_MANY: &str = "raspberry pi arduino which what whats list show give me every all any the a an of my this that board boards on pin pins can could may should i we you use used using usable for to as is are safe free available allowed good okay ok best left not no only output outputs input inputs digital analog adc pwm avoid never reserved special taken strapping tell please sir there have has do does support supports measure voltage gpio esp32 esp pico rp2040 stm32 c3 c6 s2 s3 zero mini supermini blue black pill things anything your see how know possible work works read reads \
    gpios map number numbers channel channels where check one";
/// What stands before the thing in "which pin for the pump".
const OF_A_PART: &str = "which what whats pin pins is are the a an my for do does did i we you should can could use used using to connect plug put wire attach goes go on with of best good one it its this that board please sir tell me esp32 esp pico stm32 c3 s3 mini supermini blue black pill recommend want need into in be better";
/// What a question for the two wires of the I2C bus is made of.
const OF_THE_BUS: &str = "arduino i2c i2c0 i2c1 sda scl bus pin pins pinout pinouts diagram map connection connections connect connecting port ports interface wire wires wiring setup set up please pls help sir where which what whats is are the for on of my to do i in how need want tell me show give use used using a an and r sensor sensors module board boards pico raspberry pi rp2040 rp2040zero esp32 esp c3 c6 s2 s3 zero mini supermini devkit stm32 blue black pill bluepill blackpill location here this that yes go goes put 2 two";
/// Words that tell of a fault or ask for something else than the pin.
const OTHER_MATTERS: &str = "not nothing broken error errors why how work works working wrong fix help moved move code program sketch crash stuck when if after before without because but";

fn is_one_of(word: &str, known: &str) -> bool {
    known.split_ascii_whitespace().any(|known| known == word)
}

/// The words of a question, with the pins and the voltages in it read as such.
fn read(question: &str, board: &Board) -> Vec<Word> {
    let lowered = question.to_ascii_lowercase();
    let raw: Vec<&str> = lowered
        .split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '.' || letter == '_'))
        .map(|word| word.trim_matches('.'))
        .filter(|word| !word.is_empty())
        .collect();
    let mut found: Vec<Word> = Vec::new();
    let mut at = 0;
    while at < raw.len() {
        let word = raw[at];
        let next = raw.get(at + 1).copied().unwrap_or("");
        let volts_follow = matches!(next, "v" | "volt" | "volts");
        at += 1;
        match word {
            "3v3" | "3.3v" | "3.3volt" | "3.3volts" | "vdd" => found.push(Word::ThreeVolts),
            "5v" | "5volt" | "5volts" | "vbus" | "vin" | "vsys" => found.push(Word::FiveVolts),
            "3.3" => {
                at += usize::from(volts_follow);
                found.push(Word::ThreeVolts);
            }
            "5" if volts_follow => {
                at += 1;
                found.push(Word::FiveVolts);
            }
            "ground" | "gnd" | "grounds" => found.push(Word::Ground),
            // "pin 5", "gpio no. 5", "gp 5"; and "pin 3.3v" is no pin 3.
            "pin" | "gpio" | "gp" | "io" => {
                let mut ahead = at;
                if matches!(raw.get(ahead).copied(), Some("no" | "number" | "nr")) {
                    ahead += 1;
                }
                let number = raw.get(ahead).and_then(|word| word.parse::<u8>().ok());
                let volts = matches!(raw.get(ahead + 1).copied(), Some("v" | "volt" | "volts"));
                match number.filter(|_| !volts) {
                    Some(number) => {
                        at = ahead + 1;
                        found.push(Word::Plain("pin".into()));
                        found.push(Word::Number(number));
                    }
                    None => found.push(Word::Plain("pin".into())),
                }
            }
            _ => {
                let after = |start: &str| word.strip_prefix(start).and_then(|rest| rest.parse::<u8>().ok());
                let lettered = board.family == Family::Stm32
                    && word.len() >= 3
                    && word.starts_with('p')
                    && matches!(word.as_bytes()[1], b'a'..=b'h')
                    && word[2..].bytes().all(|byte| byte.is_ascii_digit());
                if let Some(number) = after("gpio").or_else(|| after("gp")).or_else(|| after("pin")).or_else(|| after("io")) {
                    found.push(Word::Plain("pin".into()));
                    found.push(Word::Number(number));
                } else if lettered {
                    found.push(Word::Lettered(word.to_ascii_uppercase()));
                } else {
                    found.push(Word::Plain(word.to_string()));
                }
            }
        }
    }
    found
}

/// A pin that a table names by its number, in the way the board does.
pub(super) fn named(board: &Board, number: u8) -> String {
    match board.family {
        Family::Rp => format!("GP{number}"),
        Family::Stm32 => format!("P{}{}", char::from(b'A' + number / 16), number % 16),
        _ => format!("GPIO{number}"),
    }
}

/// Every pin of a board that a program can name. Where a map of the board is drawn they are the pins on
/// it. For the others they are the pins of the chip, with what its datasheet and the cautions of the board
/// say of them: where on the board each is found, she does not say there.
fn all_of(board: &Board) -> Vec<Known> {
    if board.has_pin_map() {
        return board
            .left
            .iter()
            .chain(board.right)
            .filter(|pin| crate::boards::pin_number(pin.name).is_some())
            .map(|pin| Known { name: pin.name.to_string(), kind: pin.kind, note: pin.note.to_string() })
            .collect();
    }
    const STARTS: &str = "It has a say in how the chip starts: nothing may pull it the wrong way while the board gets power.";
    const FLASH: &str = "The flash memory of the board hangs on it.";
    const USB: &str = "It is a line of the USB.";
    const MEASURES: &str = "It can measure a voltage.";
    let of = |number: u8| -> Option<(PinKind, &'static str)> {
        Some(match (board.chip_name, number) {
            ("esp32c3", 2) => (PinKind::Careful, STARTS),
            ("esp32c3", 8) => (PinKind::Careful, "The color light of the board is on it, and it has a say in how the chip starts."),
            ("esp32c3", 9) => (PinKind::Careful, "The BOOT button is on it, and it has a say in how the chip starts."),
            ("esp32c3", 0 | 1 | 3 | 4) => (PinKind::Io, MEASURES),
            ("esp32c3", 20 | 21) => (PinKind::Taken, "It goes to the chip that carries the serial port over USB."),
            ("esp32c3", 5..=7 | 10 | 18 | 19) => (PinKind::Io, ""),
            ("esp32", 0) => (PinKind::Careful, "The BOOT button is on it, and it has a say in how the chip starts."),
            ("esp32", 2) => (PinKind::Careful, "The blue light of the board is on it, and it has a say in how the chip starts."),
            ("esp32", 12) => (PinKind::Careful, "Held high while the board gets power, it stops the chip from starting at all."),
            ("esp32", 5 | 15) => (PinKind::Careful, STARTS),
            ("esp32", 1 | 3) => (PinKind::Taken, "The serial monitor speaks over it."),
            ("esp32", 6..=11) => (PinKind::Taken, FLASH),
            ("esp32", 34 | 35 | 36 | 39) => (PinKind::InputOnly, "It can measure a voltage, also while Wi-Fi is on. It has no pull-up inside."),
            ("esp32", 32 | 33) => (PinKind::Io, "It can measure a voltage, also while Wi-Fi is on."),
            ("esp32", 4 | 13 | 14 | 25..=27) => (PinKind::Io, "It can measure a voltage, but not while Wi-Fi is on."),
            ("esp32", 16..=19 | 21..=23) => (PinKind::Io, ""),
            ("esp32s2", 0) => (PinKind::Careful, "The button marked 0 is on it, and it has a say in how the chip starts."),
            ("esp32s2", 15) => (PinKind::Careful, "The light of the board is on it."),
            ("esp32s2", 1..=10) => (PinKind::Io, MEASURES),
            ("esp32s2", 11..=14 | 16..=18 | 21 | 33..=40) => (PinKind::Io, ""),
            ("rp2040", 16) => (PinKind::Taken, "The colored light of the board is on it. The Liyab libraries drive it as board.led."),
            ("rp2040", 26..=29) => (PinKind::Io, MEASURES),
            ("rp2040", 0..=15) => (PinKind::Io, ""),
            ("rp2040", 17..=25) => (PinKind::Io, "It is a small pad under the board, and wants soldering."),
            ("stm32f103c8" | "stm32f411ce", 9 | 10) => (PinKind::Taken, "What a sketch prints and hears goes over it."),
            ("stm32f103c8" | "stm32f411ce", 11 | 12) => (PinKind::Taken, USB),
            ("stm32f103c8" | "stm32f411ce", 13 | 14) => (PinKind::Taken, "The ST-Link needs it."),
            ("stm32f103c8", 15 | 19 | 20) => (PinKind::Careful, "It belongs to the debugger when the chip starts, and the Liyab libraries leave it alone."),
            ("stm32f103c8" | "stm32f411ce", 0) => (PinKind::Io, "It can measure a voltage. The Liyab libraries read it as board.button."),
            ("stm32f103c8" | "stm32f411ce", 1..=7 | 16 | 17) => (PinKind::Io, MEASURES),
            ("stm32f103c8" | "stm32f411ce", 18) => (PinKind::Careful, "It is joined to one of the two BOOT jumpers or read when the chip starts."),
            ("stm32f411ce", 27) => return None,
            ("stm32f103c8" | "stm32f411ce", 8 | 15 | 19..=31) => (PinKind::Io, ""),
            ("stm32f103c8" | "stm32f411ce", 45) => (PinKind::Careful, "The light of the board is on it. It gives very little current: enough for that light and no more."),
            ("stm32f103c8" | "stm32f411ce", 46 | 47) => (PinKind::Careful, "The small crystal of the clock hangs on it."),
            _ => return None,
        })
    };
    (0..=63)
        .filter_map(|number| {
            of(number).map(|(kind, note)| Known { name: named(board, number), kind, note: note.to_string() })
        })
        .collect()
}

/// "The third from the USB socket, on the left": where a pin of the map is, for the places named.
fn place(board: &Board, is_it: impl Fn(&Pin) -> bool) -> Vec<(String, &'static str)> {
    const COUNTED: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    let mut found = Vec::new();
    for (side, pins) in [("left", board.left), ("right", board.right)] {
        for (at, pin) in pins.iter().enumerate().filter(|(_, pin)| is_it(pin)) {
            let from_below = pins.len() - at;
            let where_it_is = if at < COUNTED.len() {
                format!("the {} from the top on the {side}", COUNTED[at])
            } else {
                format!("the {} from the bottom on the {side}", COUNTED[(from_below - 1).min(9)])
            };
            found.push((where_it_is, pin.name));
        }
    }
    found
}

/// A list as it is said: "a, b and c".
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The names the Liyab libraries have for a pin of this board: `PIN_A`, `SDA`.
fn names_in_the_kit(wires: Option<&Wires>, pin: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (job, name) in wires.map(|wires| wires.list()).into_iter().flatten() {
        // What shares a pin on a small board is no name to give it: SCK is SDA there.
        if name == pin && !matches!(job, "SCK" | "MOSI" | "MISO" | "CS") {
            names.push(job.to_string());
        }
    }
    names
}

/// The parts people ask a pin for.
const PARTS: &str = "sensor sensors button switch servo motor pump fan relay buzzer bell speaker light lights led lamp strip siren camera trigger shutter temperature temp humidity distance motion door probe thermometer dht22 dht11 dht ds18b20 hx711 weight scale balance load cell water pad pads valve lock solenoid heater";
/// Things that want more current than a pin has.
const HUNGRY: &str = "motor motors pump pumps fan fans relay relays heater strip strips solenoid valve lock siren servo servos bulb lamp";
/// Things that hang on the I2C bus, on an analog pin.
const ON_THE_BUS: &str = "i2c display screen oled lcd bme280 bmp280 mpu6050 ds3231 rtc ina219 bh1750 vl53l0x aht20 pcf8574";
const MEASURED: &str = "analog adc knob potentiometer pot moisture soil ldr gas mq2 mq135 thermistor battery";

fn of_one_pin(words: &[Word], board: &Board) -> Option<Answer> {
    let mut pins = words.iter().filter(|word| matches!(word, Word::Number(_) | Word::Lettered(_)));
    let pin = pins.next()?;
    if pins.next().is_some() {
        return None;
    }
    let plain: Vec<&str> = words.iter().filter_map(|word| if let Word::Plain(word) = word { Some(word.as_str()) } else { None }).collect();
    let says = |known: &str| plain.iter().any(|word| is_one_of(word, known));
    // Behind "for" stands what it is to be used for, in any words but those of another matter.
    let purpose_from = plain.iter().position(|word| *word == "for").map_or(plain.len(), |at| at + 1);
    let (before, purpose) = plain.split_at(purpose_from);
    let why = before.contains(&"why");
    if why && !says(HELD_BY_THE_BOARD) {
        return None;
    }
    let may_stand = |word: &str| [OF_ONE_PIN, PARTS, HUNGRY, ON_THE_BUS, MEASURED].iter().any(|known| is_one_of(word, known));
    if before.iter().any(|word| *word != "why" && !may_stand(word)) {
        return None;
    }
    if purpose.len() > 6 || purpose.iter().any(|word| is_one_of(word, OTHER_MATTERS)) {
        return None;
    }
    // "Pin 5" and nothing else is a question too. "My sensor is on pin 5" is said by somebody who goes on.
    let asks = plain.len() == 1
        || matches!(before.first(), Some(&"is") | Some(&"can") | Some(&"may"))
        || says("what which where can could may should does ok okay fine good right correct safe allowed possible free available taken busy blocked occupied reserved special output input outputs inputs digital analog pwm adc tolerant mean means")
        || words.iter().any(|word| matches!(word, Word::ThreeVolts | Word::FiveVolts));
    if !asks {
        return None;
    }
    let known = all_of(board);
    if known.is_empty() {
        return None;
    }
    let wanted = match pin {
        Word::Number(number) => (0..=63).map(|at| named(board, at)).nth(*number as usize)?,
        Word::Lettered(name) => name.clone(),
        _ => return None,
    };
    // An STM32 has no pin 5: it has PA5 and PB5.
    if board.family == Family::Stm32 && matches!(pin, Word::Number(_)) {
        return None;
    }
    let wires = board.wires();
    let mut told: Vec<String> = Vec::new();
    let Some(it) = known.iter().find(|known| known.name == wanted) else {
        let free: Vec<String> = free_pins(&known).into_iter().take(8).collect();
        let mut answer = begun(format!("{wanted} on the {}", board.name), "pin-not-there").in_the_manner(Manner::Chip);
        answer.also = format!("The {} brings no {wanted} out. Free on it are, among others: {}.", board.name, listed(&free));
        if let Some((other, it)) = on_another_board(board, &wanted) {
            let note = if it.note.is_empty() { String::new() } else { format!(" {}", it.note) };
            answer.also.push_str(&format!(" The {} has it.{note} If that is your board, choose it at the top.", other.name));
        }
        answer.show_board = true;
        return Some(answer);
    };
    let voice = match it.kind {
        PinKind::Io => "pin-free",
        PinKind::InputOnly => "pin-only-reads",
        PinKind::Taken => "pin-taken",
        _ => "pin-careful",
    };
    if !it.note.is_empty() {
        told.push(it.note.clone());
    }
    let asks_volts = words.iter().any(|word| matches!(word, Word::FiveVolts | Word::ThreeVolts)) || says("tolerant");
    if asks_volts {
        told.push("Its level is 3.3 volts, going out and coming in. Treat 5 volts on it as too much.".to_string());
    }
    let measures = it.note.to_ascii_lowercase().contains("measure a voltage");
    if says("analog adc") || purpose.iter().any(|word| is_one_of(word, MEASURED)) {
        if !measures {
            let measuring: Vec<String> = known
                .iter()
                .filter(|known| known.note.to_ascii_lowercase().contains("measure a voltage"))
                .map(|known| known.name.clone())
                .collect();
            told.push(format!("It cannot measure a voltage. These can: {}.", listed(&measuring)));
        }
    } else if says("pwm") && matches!(it.kind, PinKind::Io | PinKind::Careful) {
        told.push(match board.family {
            Family::Stm32 => "On an STM32 only the pins of a timer give PWM: the datasheet names them.".to_string(),
            _ => "PWM comes out of any pin of this chip that can be an output.".to_string(),
        });
    } else if says("output") && it.kind == PinKind::Io {
        told.push("It can be an output.".to_string());
    } else if says("input") && it.kind == PinKind::Io {
        told.push("It can be an input, and an output as well.".to_string());
    }
    if let Some(wires) = wires.filter(|_| purpose.iter().chain(before).any(|word| is_one_of(word, ON_THE_BUS))) {
        told.push(format!("The Liyab libraries have the two wires of the bus on {} for SDA and {} for SCL: parts for the bus go there.", wires.sda, wires.scl));
    }
    if let Some(hungry) = purpose.iter().find(|word| is_one_of(word, HUNGRY)) {
        told.push(format!("The pin gives the signal only. The current for a {hungry} comes from a supply of its own, through a driver, a transistor or a module."));
    }
    let names = names_in_the_kit(wires, &it.name);
    if !names.is_empty() && it.kind == PinKind::Io {
        told.push(format!("In a sketch it is {} as well.", listed(&names)));
    }
    let places = place(board, |pin| pin.name == it.name);
    if let Some((where_it_is, _)) = places.first() {
        told.push(format!("With the USB socket at the top it is {where_it_is}."));
    }
    // A Pico is often read by counting its legs, and leg 5 is another pin than GP5.
    if board.id == "pico" {
        if let Word::Number(number) = pin {
            let at = usize::from(*number);
            let leg = if (1..=20).contains(&at) { board.left.get(at - 1) } else { at.checked_sub(21).and_then(|down| board.right.iter().rev().nth(down)) };
            if let Some(leg) = leg {
                told.push(format!("Counted as a leg of the board, number {number} is {}.", leg.name));
            }
        }
    }
    let mut answer = begun(format!("{} on the {}", it.name, board.name), voice).in_the_manner(Manner::Chip);
    answer.also = told.join(" ");
    answer.show_board = true;
    answer.pins = known_names(board, &[it.name.as_str()]);
    Some(answer)
}

/// Round 23: a light or a button on a pin that a question names.
#[derive(Clone, Debug)]
pub(super) struct OnAPin {
    pub is_button: bool,
    /// Whether it is the light or the button of the board itself.
    pub is_the_boards: bool,
    /// The pin as a sketch writes it: `5`, and `PB5` on an STM32.
    pub written: String,
    /// What there is to know of the pin: a sentence that begins with a space, or nothing.
    pub note: String,
}

/// Round 23: "blink the led on pin 5 when the button on pin 4 is pressed" names two pins, and what is on each.
/// Where a pin can be no light, what there is to say of it comes back in place of the pins.
pub(super) fn lights_and_buttons(question: &str, board: &Board) -> Result<Vec<OnAPin>, Box<Answer>> {
    const BUTTON: &str = "button buttons switch pushbutton key";
    const LIGHT: &str = "led leds light lights lamp lamps bulb diode";
    let words = read(question, board);
    let known = all_of(board);
    let is_a_pin = |word: &&Word| matches!(word, Word::Number(_) | Word::Lettered(_));
    let role = |word: &Word| match word {
        Word::Plain(word) if is_one_of(word, BUTTON) => Some(true),
        Word::Plain(word) if is_one_of(word, LIGHT) => Some(false),
        _ => None,
    };
    let mut found = Vec::new();
    for (at, pin) in words.iter().enumerate().filter(|(_, word)| is_a_pin(word)) {
        let before = words[..at].iter().rev().take(5).take_while(|word| !is_a_pin(word)).find_map(role);
        // "Pin 4 is the button": it stands behind the pin at once, or with one of these between.
        let after = || words[at + 1..].iter().find(|word| !matches!(word, Word::Plain(word) if is_one_of(word, "as for is the a my to"))).and_then(role);
        let is_button = before.or_else(after).unwrap_or(false);
        let (wanted, said) = match pin {
            Word::Number(number) if board.family == Family::Stm32 => {
                let pin_a = board.wires().map_or("", |wires| wires.pin_a);
                let note = format!(" An STM32 has no pin {number}: its pins have a letter as well, like PA{number} and PB{number}. PIN_A is {pin_a}.");
                found.push(OnAPin { is_button, is_the_boards: false, written: if is_button { "PIN_B" } else { "PIN_A" }.into(), note });
                continue;
            }
            Word::Number(number) => (named(board, *number), number.to_string()),
            Word::Lettered(name) => (name.clone(), name.clone()),
            _ => continue,
        };
        let number = crate::boards::pin_number(&wanted);
        let is_at = |name: Option<&str>| name.is_some_and(|name| crate::boards::pin_number(name) == number);
        let (of_the_light, of_the_button) = (is_at(board.led.map(|led| led.pin)), is_at(board.button));
        if of_the_light && !is_button {
            let note = format!(" Pin {said} is the light of the board, which is board.led in a sketch.");
            found.push(OnAPin { is_button, is_the_boards: true, written: said, note });
            continue;
        }
        if of_the_button && is_button {
            let note = format!(" Pin {said} is the button of the board, which is board.button in a sketch.");
            found.push(OnAPin { is_button, is_the_boards: true, written: said, note });
            continue;
        }
        let known_pin = known.iter().find(|known| known.name == wanted);
        if known_pin.is_none() && matches!(pin, Word::Number(13)) && board.led.is_some() {
            let note = " Pin 13 is the light of an Arduino Uno. Here the light of the board is board.led, whatever its pin.".to_string();
            found.push(OnAPin { is_button, is_the_boards: !is_button, written: said, note });
            continue;
        }
        if of_the_light || of_the_button {
            let what = if of_the_light { "board.led" } else { "board.button" };
            let mut answer = begun(format!("{wanted} on the {}", board.name), "pin-taken").in_the_manner(Manner::Chip);
            let free: Vec<String> = free_pins(&known).into_iter().take(6).collect();
            answer.also = format!("It is {what} in a sketch, and one pin can be one thing only. Free are, among others: {}.", listed(&free));
            answer.show_board = true;
            return Err(Box::new(answer));
        }
        match known_pin {
            Some(known) if known.kind == PinKind::Io || known.kind == PinKind::Careful || is_button && known.kind == PinKind::InputOnly => {
                let is_worth_saying = known.kind != PinKind::Io;
                let note = if is_worth_saying { format!(" {}", known.note) } else { String::new() };
                found.push(OnAPin { is_button, is_the_boards: false, written: said, note });
            }
            _ => {
                let answer = of_one_pin(&[Word::Plain("pin".into()), pin.clone()], board);
                return answer.map_or(Ok(Vec::new()), |answer| Err(Box::new(answer)));
            }
        }
    }
    Ok(found)
}

/// Round 23: a pin that a wish names for one of its parts. What there is to know of it, or why it cannot be that.
pub(super) fn for_a_named_part(number: u8, board: &Board, drives: bool, measures: bool) -> Result<String, String> {
    let name = named(board, number);
    if board.family == Family::Stm32 {
        return Err(format!("An STM32 has no pin {number}: its pins have a letter as well, like PA{} and PB{}.", number % 16, number % 16));
    }
    let is_at = |name: Option<&str>| name.and_then(crate::boards::pin_number) == Some(number);
    if is_at(board.led.map(|led| led.pin)) || is_at(board.button) {
        return Err(format!("{name} is {} of the board.", if is_at(board.button) { "the button" } else { "the light" }));
    }
    let Some(known) = all_of(board).into_iter().find(|known| known.name == name) else {
        return Err(format!("The {} has no {name}.", board.name));
    };
    let measuring = known.note.to_ascii_lowercase().contains("measure a voltage");
    match known.kind {
        PinKind::InputOnly if drives => Err(format!("{name} only reads, and has no pull-up inside.")),
        PinKind::Io | PinKind::InputOnly | PinKind::Careful if measures && !measuring => Err(format!("{name} cannot measure a voltage.")),
        PinKind::Io | PinKind::InputOnly if !measures => Ok(String::new()),
        PinKind::Io | PinKind::InputOnly | PinKind::Careful => Ok(format!("{name}: {}", known.note)),
        _ => Err(format!("{name} is not free. {}", known.note)),
    }
}

/// Round 22: which other board has a pin of that name, when this one lacks it. Whoever asks for GPIO34 holds an
/// ESP32 in his hand, whatever is chosen at the top of the window: the first of them is by far the commonest.
fn on_another_board(board: &Board, wanted: &str) -> Option<(&'static Board, Known)> {
    let mut others: Vec<&'static Board> =
        boards::all().iter().filter(|other| other.id != board.id && other.can_build() && named(other, 0) == named(board, 0)).collect();
    others.sort_by_key(|other| other.id != "esp32-devkit-v1");
    others.into_iter().find_map(|other| all_of(other).into_iter().find(|known| known.name == wanted).map(|known| (other, known)))
}

/// The names of the map for some pins: what the Board tab lights.
fn known_names(board: &Board, wanted: &[&str]) -> Vec<&'static str> {
    board.left.iter().chain(board.right).filter(|pin| wanted.contains(&pin.name)).map(|pin| pin.name).collect()
}

/// The pins of a board that are of one kind, by their names.
pub(super) fn of_kind(board: &Board, kind: PinKind) -> Vec<String> {
    all_of(board).into_iter().filter(|known| known.kind == kind).map(|known| known.name).collect()
}

/// Those of some pins that stand on the map of a board.
pub(super) fn on_the_map(board: &Board, wanted: &[String]) -> Vec<&'static str> {
    known_names(board, &wanted.iter().map(String::as_str).collect::<Vec<_>>())
}

/// The pins nobody needs, the four that have a name for it first.
fn free_pins(known: &[Known]) -> Vec<String> {
    known.iter().filter(|known| known.kind == PinKind::Io).map(|known| known.name.clone()).collect()
}

fn of_power(words: &[Word], board: &Board) -> Option<Answer> {
    let mut wanted: Vec<&Word> = words.iter().filter(|word| matches!(word, Word::Ground | Word::ThreeVolts | Word::FiveVolts)).collect();
    wanted.dedup();
    let is_vcc = words.iter().any(|word| matches!(word, Word::Plain(word) if word == "vcc"));
    if wanted.len() > 1 || (wanted.is_empty() && !is_vcc) {
        return None;
    }
    let plain: Vec<&str> = words
        .iter()
        .filter_map(|word| match word {
            Word::Plain(word) if word != "vcc" => Some(word.as_str()),
            Word::Number(_) | Word::Lettered(_) => Some("?"),
            _ => None,
        })
        .collect();
    let purpose_from = plain.iter().position(|word| *word == "for").map_or(plain.len(), |at| at + 1);
    let (before, purpose) = plain.split_at(purpose_from);
    let asks_where = before.iter().any(|word| matches!(*word, "where" | "wheres" | "which" | "find" | "locate" | "show"))
        || before.windows(2).any(|pair| pair == ["what", "pin"])
        // "What is the ground pin", "ground pin please": the wire itself is asked for. "What is ground" is a note's.
        || before.contains(&"pin") && (before.iter().any(|word| matches!(*word, "what" | "whats" | "need")) || before.len() <= 2);
    if !asks_where
        || before.iter().any(|word| !is_one_of(word, OF_POWER))
        || purpose.len() > 6
        || purpose.iter().any(|word| is_one_of(word, OTHER_MATTERS))
        || !board.has_pin_map()
    {
        return None;
    }
    let is_it = |pin: &Pin| match wanted.first() {
        Some(Word::Ground) => pin.kind == PinKind::Ground,
        Some(Word::ThreeVolts) => pin.name == "3V3",
        Some(Word::FiveVolts) => matches!(pin.name, "5V" | "VBUS"),
        _ => matches!(pin.name, "3V3" | "5V" | "VBUS"),
    };
    let places = place(board, is_it);
    if places.is_empty() {
        return None;
    }
    let mut told: Vec<String> = Vec::new();
    let names: BTreeSet<&str> = places.iter().map(|(_, name)| *name).collect();
    for name in &names {
        let spots: Vec<String> = places.iter().filter(|(_, own)| own == name).map(|(spot, _)| spot.clone()).collect();
        told.push(format!("{name} is {}.", listed(&spots)));
    }
    if matches!(wanted.first(), Some(Word::Ground)) && before.iter().any(|word| matches!(*word, "what" | "whats")) {
        told.push("Ground is the zero from which every voltage is measured.".to_string());
    }
    told.push(match wanted.first() {
        Some(Word::Ground) if places.len() > 1 => "They are all the same: take the one that is nearest. The ground of every part goes there.".to_string(),
        Some(Word::Ground) => "The ground of every part goes there: with more than one, join them on a rail of the breadboard.".to_string(),
        Some(Word::ThreeVolts) => "It feeds sensors and small parts. A motor, a pump or a relay is too much for it.".to_string(),
        Some(Word::FiveVolts) => "It comes straight from the USB cable. Never put it on a pin that a program reads: those take 3.3 volts.".to_string(),
        _ => "VCC is the plus of a part. Most sensors want 3.3 volts there: look at what is printed on yours.".to_string(),
    });
    let title = match wanted.first() {
        Some(Word::Ground) => "Ground",
        Some(Word::ThreeVolts) => "3.3 volts",
        Some(Word::FiveVolts) => "5 volts",
        _ => "VCC",
    };
    let mut answer = begun(format!("{title} on the {}", board.name), "pin-where").in_the_manner(Manner::Chip);
    answer.also = told.join(" ");
    answer.show_board = true;
    answer.pins = known_names(board, &names.into_iter().collect::<Vec<_>>());
    Some(answer)
}

fn of_many(words: &[Word], board: &Board) -> Option<Answer> {
    let plain: Vec<&str> = words.iter().map(|word| if let Word::Plain(word) = word { word.as_str() } else { "?" }).collect();
    let says = |known: &str| plain.iter().any(|word| is_one_of(word, known));
    // "Pico gpio for adc", "where is the adc channel pin on pico": a chip has several that measure. "ADC pin not work" is a trouble.
    let of_measuring = says("adc") && says("pin gpio gpios") && !says("not no work works read reads voltage");
    // "What is an ADC pin" asks what that is, and "which pin is the analog one" has one name for an answer.
    let asks_what_it_is = matches!(plain.as_slice(), ["what" | "whats", "a" | "an", ..] | ["what", "is", "a" | "an", ..]);
    let is_that_one = says("one") && !plain.windows(2).any(|pair| pair == ["which", "one"]);
    if asks_what_it_is || is_that_one {
        return None;
    }
    let of_several = says("pins") || of_measuring || plain.windows(2).any(|pair| matches!(pair, ["which" | "any", "pin"]));
    // "Pico adc pins" and "pins for pwm" are as clear as a whole question.
    let in_short = (says("pins") || of_measuring) && says("adc analog pwm free safe") && plain.len() <= 6;
    if !of_several || !(in_short || of_measuring && says("where") || says("which what list show give any are")) || plain.iter().any(|word| !is_one_of(word, OF_MANY)) {
        return None;
    }
    // "What are pins" and "show me the pins" ask for no list of free ones.
    let asks_use = says("use used using usable safe free available allowed output outputs input inputs avoid never reserved special taken strapping analog adc pwm digital left best good measure");
    // An analog output is made with PWM or a DAC, and is no matter of the pins that measure.
    if !asks_use || says("analog") && says("output outputs") {
        return None;
    }
    let known = all_of(board);
    if known.is_empty() {
        return None;
    }
    let names = |is_it: &dyn Fn(&Known) -> bool| -> Vec<String> { known.iter().filter(|known| is_it(known)).map(|known| known.name.clone()).collect() };
    let measuring = |known: &Known| known.note.to_ascii_lowercase().contains("measure a voltage");
    let careful = names(&|known| known.kind == PinKind::Careful);
    let taken = names(&|known| known.kind == PinKind::Taken);
    let (title, voice, lit, mut told) = if says("analog adc measure") {
        let lit = names(&|known| measuring(known));
        let told = format!("These can measure a voltage: {}.", listed(&lit));
        ("Pins that can measure", "pins-to-use", lit, told)
    } else if says("avoid never reserved special taken strapping") || (says("not") && !says("free")) {
        let mut lit = careful.clone();
        lit.extend(taken.clone());
        let mut told = String::new();
        if !careful.is_empty() {
            told = format!("Read the note of these first, most of them have a say in how the chip starts: {}.", listed(&careful));
        }
        if !taken.is_empty() {
            told = format!("{told} Leave these alone: {}.", listed(&taken)).trim().to_string();
        }
        ("Pins to leave alone", "pins-to-leave", lit, told)
    } else if says("only") && says("input inputs read reads") {
        let lit = names(&|known| known.kind == PinKind::InputOnly);
        let told = if lit.is_empty() {
            "This board has none that only read: every free pin can be an input or an output.".to_string()
        } else {
            format!("These only read: {}.", listed(&lit))
        };
        ("Pins that only read", "pins-to-use", lit, told)
    } else {
        let lit = free_pins(&known);
        let told = format!("Free to use, as an input or as an output: {}.", listed(&lit));
        ("Pins you may use", "pins-to-use", lit, told)
    };
    if let Some(wires) = board.wires().filter(|_| voice == "pins-to-use") {
        told = format!(
            "{told} The Liyab libraries call {} PIN_A, {} PIN_B, {} PIN_C and {} PIN_D.",
            wires.pin_a, wires.pin_b, wires.pin_c, wires.pin_d
        );
    }
    let mut answer = begun(format!("{title} on the {}", board.name), voice).in_the_manner(Manner::Chip);
    answer.also = told;
    answer.show_board = true;
    answer.pins = known_names(board, &lit.iter().map(String::as_str).collect::<Vec<_>>());
    Some(answer)
}

/// A bus of the board: its name, the words that mean it, its wires by their jobs, what there is to say of them, and its notes.
struct Bus {
    name: &'static str,
    said: &'static str,
    wires: &'static [&'static str],
    told: &'static str,
    notes: [&'static str; 2],
}

const BUSES: [Bus; 3] = [
    Bus {
        name: "I2C",
        said: "i2c i2c0 i2c1 sda scl",
        wires: &["SDA", "SCL"],
        told: "VCC of the part goes to 3V3 and its GND to ground. In a sketch: let bus = board.i2c(SDA, SCL);",
        notes: ["i2c-wiring", "i2c-scan"],
    },
    Bus {
        name: "SPI",
        said: "spi spi0 spi1 spi2 vspi hspi sck mosi miso",
        wires: &["SCK", "MOSI", "MISO", "CS"],
        told: "Several parts share the first three, and each has a CS of its own, on any free pin.",
        notes: ["use-spi", "spi-many"],
    },
    Bus {
        name: "The serial port",
        said: "uart uart0 uart1 uart2 usart rx tx serial1 serial2",
        wires: &["RX", "TX"],
        told: "They cross: TX of the part goes to RX here, and RX of the part to TX. In a sketch: let mut module = board.serial(RX, TX, 9600);",
        notes: ["how-serial-module", "uart"],
    },
];

/// "Pico i2c pins", "where is sda and scl on this board": Round 22, 84 of the plainest questions there are, and
/// she asked back which note was meant. Round 26: "esp32 spi pins" and "esp32 uart pinout" are the same question.
fn of_the_bus(words: &[Word], board: &Board, is_named: bool) -> Option<Answer> {
    let plain: Vec<&str> = words.iter().map(|word| if let Word::Plain(word) = word { word.as_str() } else { "?" }).collect();
    let says = |known: &str| plain.iter().any(|word| is_one_of(word, known));
    let mut named = BUSES.iter().filter(|bus| says(bus.said));
    let bus = named.next().filter(|_| named.next().is_none())?;
    // "What is sda" asks for the thing, and "i2c setup" for the steps. Here a place is asked for. "Esp32 spi" names the bus alone,
    // and I2C has been answered by its pins since Round 22.
    let of_a_place = "pin pins pinout pinouts diagram map connection connections where which location";
    let asks_for_a_place = says(of_a_place) || (bus.name == "I2C" && (is_named || says("port ports")));
    if !asks_for_a_place || plain.iter().any(|word| !is_one_of(word, OF_THE_BUS) && !is_one_of(word, bus.said)) {
        return None;
    }
    let jobs = board.wires()?.list();
    let pin_of = |job: &&str| jobs.iter().find(|(known, _)| known == job).map(|(_, pin)| *pin);
    let pins: Vec<&str> = bus.wires.iter().filter_map(pin_of).collect();
    let each: Vec<String> = bus.wires.iter().zip(&pins).map(|(job, pin)| format!("{job} is {pin}")).collect();
    let mut answer = begun(format!("{} on the {}", bus.name, board.name), "pin-for-this").in_the_manner(Manner::Wire);
    answer.also = format!("{}, as the Liyab libraries and every example wire it. {}", listed(&each), bus.told);
    answer.show_board = true;
    answer.pins = known_names(board, &pins);
    for note in bus.notes.iter().filter_map(|id| answers::find(id)) {
        answer.related.push((note.title.clone(), note.title.clone()));
    }
    Some(answer)
}

/// "Which pin for the pump": which one to take, by what hangs on it.
fn for_a_part(words: &[Word], board: &Board) -> Option<Answer> {
    let plain: Vec<&str> = words.iter().map(|word| if let Word::Plain(word) = word { word.as_str() } else { "?" }).collect();
    let asks = plain.windows(2).any(|pair| matches!(pair[0], "which" | "what") && matches!(pair[1], "pin" | "pins"));
    // Round 22: "where do i plug the led" asks for a pin as well. The light on the board had answered it. A
    // battery is plugged in somewhere too, and not into a pin: that is a note's.
    let where_to = plain.first() == Some(&"where")
        && plain.iter().any(|word| is_one_of(word, "plug connect attach wire hook"))
        && !plain.iter().any(|word| is_one_of(word, "battery wires pin pins ground"));
    if !(asks || where_to) || plain.contains(&"?") || plain.iter().any(|word| is_one_of(word, OTHER_MATTERS)) {
        return None;
    }
    // Round 22: the plus of a motor goes to its supply and into no pin that a program drives, and the red wire of
    // a part is its plus. A display on SPI has other wires than one on I2C.
    let is_a_supply = plain.iter().any(|word| is_one_of(word, "power powered supply vcc adapter spi"))
        || plain.windows(2).any(|pair| matches!(pair, ["red" | "black", "wire" | "cable" | "lead"]));
    if is_a_supply || plain.contains(&"analog") && plain.contains(&"output") {
        return None;
    }
    let thing: Vec<&str> = plain
        .iter()
        .copied()
        .filter(|word| !is_one_of(word, OF_A_PART) && !(where_to && is_one_of(word, "where hook up")))
        .collect();
    if thing.is_empty() || thing.len() > 3 {
        return None;
    }
    let wires = board.wires()?;
    let is_about = |known: &str| thing.iter().any(|word| is_one_of(word, known));
    // The wires of a bus by their own names, and the light and the button of the board, are asked for as such.
    let bus = wires.list().into_iter().find(|(job, _)| thing.len() == 1 && job.eq_ignore_ascii_case(thing[0]));
    if let Some((job, pin)) = bus {
        let mut answer = begun(format!("{job} on the {}", board.name), "pin-for-this").in_the_manner(Manner::Chip);
        answer.also = format!("{job} is {pin} here, as the Liyab libraries and every example wire it.");
        answer.show_board = true;
        answer.pins = known_names(board, &[pin]);
        return Some(answer);
    }
    if !is_about(PARTS) && !is_about(ON_THE_BUS) && !is_about(MEASURED) {
        return None;
    }
    if !where_to && is_about("led light") && plain.iter().any(|word| matches!(*word, "is" | "on")) && !plain.contains(&"for") {
        // "Which pin is the led on" asks for the light of the board.
        return None;
    }
    let (pins, mut told): (Vec<&str>, String) = if is_about(ON_THE_BUS) {
        (
            vec![wires.sda, wires.scl],
            format!("A part on the I2C bus has two wires for it: SDA goes to {} and SCL to {}. Its VCC goes to 3V3 and its GND to ground.", wires.sda, wires.scl),
        )
    } else if is_about(MEASURED) {
        (
            vec![wires.analog],
            format!("It gives a voltage, so it wants a pin that measures: take {}, which the Liyab libraries call ANALOG.", wires.analog),
        )
    } else {
        (
            vec![wires.pin_a, wires.pin_b],
            format!("Take {}, which the Liyab libraries call PIN_A. For a second one take {}, PIN_B.", wires.pin_a, wires.pin_b),
        )
    };
    if let Some(hungry) = thing.iter().find(|word| is_one_of(word, HUNGRY)) {
        told.push_str(&format!(" The pin gives the signal only: the current for a {hungry} comes from a supply of its own, through a driver, a transistor or a module, with the grounds joined."));
    } else if is_about("button switch door") {
        told.push_str(" The other leg goes to ground, and the pin holds itself high with its pull-up: closed reads low.");
    } else if is_about("led light lights") {
        told.push_str(" The light that is on the board already needs no pin from you: it is board.led.");
    }
    told.push_str(" Then write that pin where the sketch makes the part.");
    let mut answer = begun(format!("A pin for it on the {}", board.name), "pin-for-this").in_the_manner(Manner::Wire);
    answer.also = told;
    answer.show_board = true;
    answer.pins = known_names(board, &pins);
    for id in ["pin-check", "pins-by-name"] {
        if let Some(note) = answers::find(id) {
            answer.related.push((note.title.clone(), note.title.clone()));
        }
    }
    Some(answer)
}

/// Which board a question about pins is asked of.
#[derive(Clone, Copy, Debug)]
pub(super) enum Named {
    /// It names none, and the one that is chosen is meant.
    Nothing,
    /// "Which pin is ground on pico" is asked of a Pico, whatever stands at the top of the window.
    Known(&'static Board),
    /// A board she has no map of. What is true of the chosen one is wrong there.
    Unknown,
}

/// Whether a question speaks of a board or a chip by its name.
pub(super) fn names_a_board(question: &str) -> bool {
    const NAMES: &str = "esp32 esp32c3 esp32s3 esp32c6 esp32s2 pico rp2040 stm32 bluepill blackpill arduino esp8266 attiny85 supermini";
    words_of(question).iter().any(|word| NAMES.split_ascii_whitespace().any(|name| name == word))
}

/// The board that is meant: "beep on my pico" is about the pins of that one, whatever stands at the top of the window. It is
/// the chosen one where none is named, or one she can build nothing for.
pub(super) fn meant<'a>(question: &str, chosen: &'a Board) -> &'a Board {
    match named_board(question, chosen) {
        Named::Known(named) if named.can_build() && named.wires().is_some() => named,
        _ => chosen,
    }
}

/// "The Blue Pill" is a board, and no light in blue.
pub(super) fn with_names_in_one(text: &str) -> std::borrow::Cow<'_, str> {
    let lowered = text.to_ascii_lowercase();
    let Some(at) = ["blue pill", "black pill"].iter().find_map(|name| lowered.find(name)) else {
        return text.into();
    };
    let gap = at + lowered[at..].find(' ').unwrap_or(0);
    format!("{}{}", &text[..gap], &text[gap + 1..]).into()
}

/// What stands beside a program, with a word on the board where another one is named than the one that is chosen. What has
/// to be chosen first stands last, for it is done last. That nothing can be built stands before everything else.
pub(super) fn with_a_word_on_the_board(also: &str, question: &str, chosen: &Board) -> String {
    let board = meant(question, chosen);
    let said = if board.id != chosen.id {
        format!("{also} You named the {}: choose it at the top before you build this.", board.name)
    } else if let Some(first) = standing::not_built(question, chosen) {
        format!("{first} {also}")
    } else if matches!(named_board(question, chosen), Named::Unknown) {
        format!(
            "{also} You named another board, and the {} is chosen at the top. The lines are the same on every board that Liyab builds for: choose yours there, if it is in the list.",
            chosen.name
        )
    } else {
        also.to_string()
    };
    said.trim().to_string()
}

pub(super) fn named_board(question: &str, chosen: &Board) -> Named {
    let words = words_of(question);
    let has = |word: &str| words.iter().any(|said| said == word);
    let begins = |with: &str| words.iter().any(|said| said.starts_with(with));
    let is_esp = matches!(chosen.family, Family::EspRiscv | Family::EspXtensa);
    // A Pico W and a Pico 2 are other boards than a Pico.
    if ["pico w", "pico 2"].iter().any(|phrase| says_phrase(&words, phrase)) || has("pico2") || has("picow") || has("rp2350") {
        return Named::Unknown;
    }
    let id = if has("pico") {
        "pico"
    } else if says_phrase(&words, "blue pill") || has("bluepill") {
        "bluepill"
    } else if says_phrase(&words, "black pill") || has("blackpill") {
        "blackpill-f411"
    } else if says_phrase(&words, "rp2040 zero") {
        "rp2040-zero"
    } else if has("s3") || has("esp32s3") {
        "esp32-s3-devkitc-1"
    } else if has("s2") || has("esp32s2") {
        "esp32-s2-mini"
    } else if has("c6") || has("esp32c6") {
        "esp32-c6-devkitc-1"
    } else if says_phrase(&words, "esp32 c3") || has("esp32c3") || says_phrase(&words, "c3 supermini") || says_phrase(&words, "c3 super mini") {
        // Two boards carry that chip, and the one that is chosen may be the other one.
        if chosen.chip_name == "esp32c3" {
            return Named::Nothing;
        }
        "esp32-c3-supermini"
    } else if has("esp32") && !is_esp {
        // The plain one, where the chosen board is none of its kind.
        "esp32-devkit-v1"
    } else {
        // Round 22: "stm32 adc pins" was answered with the pins of the ESP32-C3 that was chosen.
        let is_other = (begins("stm32") || has("nucleo")) && chosen.family != Family::Stm32
            || (has("arduino") || has("uno") || has("nano") || begins("attiny") || begins("atmega")) && chosen.family != Family::Avr
            || has("raspberry") && chosen.family != Family::Rp
            || (begins("nrf5") || has("microbit")) && chosen.family != Family::Nrf
            || ["esp8266", "nodemcu", "wemos", "teensy", "esp32h2", "esp32p4", "esp32c5"].iter().any(|other| has(other))
            || says_phrase(&words, "esp32 h2");
        return if is_other { Named::Unknown } else { Named::Nothing };
    };
    boards::find(id).map_or(Named::Unknown, Named::Known)
}

/// Words before the question itself that change nothing about it. Who asks to be helped to find a pin asks where it is.
fn without_a_beginning(question: &str) -> Cow<'_, str> {
    const BEGINNINGS: &[&str] = &[
        "how do i know ", "how to know ", "how can i know ", "how do i tell ", "i am not sure ", "im not sure ", "i forgot ",
        "please tell me ", "tell me ", "can you tell me ", "can you show me ", "please say ", "do you know ", "i want to know ",
        "i dont know ", "i don't know ", "i do not know ",
    ];
    const FINDING: &[&str] = &[
        "please help me find ", "help me find ", "can you help me find ", "i cant find ", "i can't find ", "i cannot find ", "please find ",
    ];
    const ASKING: &[&str] = &["where ", "which ", "what "];
    let trimmed = question.trim_start();
    let lowered = trimmed.to_ascii_lowercase();
    let after = |beginnings: &[&str]| beginnings.iter().find(|beginning| lowered.starts_with(*beginning)).map(|beginning| beginning.len());
    if let Some(at) = after(FINDING) {
        let rest = &trimmed[at..];
        if ASKING.iter().any(|asking| lowered[at..].starts_with(asking)) {
            return Cow::Borrowed(rest);
        }
        return Cow::Owned(format!("where is {rest}"));
    }
    Cow::Borrowed(after(BEGINNINGS).map_or(trimmed, |at| &trimmed[at..]))
}

/// What the board itself answers of a question about its pins, and `None` for every other question.
pub(super) fn answer(question: &str, chosen: &Board) -> Option<Answer> {
    if question.chars().count() > 160 {
        return None;
    }
    // Only on a Pico, and on what is made with its chip, is a pin called GP26.
    let called_gp = chosen.family != Family::Rp
        && words_of(question).iter().any(|word| word.strip_prefix("gp").is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())));
    let board = match named_board(question, chosen) {
        Named::Known(board) => board,
        Named::Unknown => return None,
        Named::Nothing => boards::find("pico").filter(|_| called_gp).unwrap_or(chosen),
    };
    if !board.can_build() {
        return None;
    }
    let words = read(&without_a_beginning(question), board);
    let is_named = matches!(named_board(question, chosen), Named::Known(_));
    let mut answer = of_one_pin(&words, board)
        .or_else(|| of_power(&words, board))
        .or_else(|| of_many(&words, board))
        .or_else(|| of_the_bus(&words, board, is_named))
        .or_else(|| for_a_part(&words, board))?;
    if board.id != chosen.id {
        // The Board tab shows the one that is chosen, and its map would be the wrong one.
        answer.show_board = false;
        answer.pins.clear();
        answer.also.push_str(&format!(" The board that is chosen at the top is the {}.", chosen.name));
    }
    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(board: &str, question: &str) -> Option<Answer> {
        answer(question, boards::find(board).unwrap())
    }

    fn voice(board: &str, question: &str) -> String {
        on(board, question).and_then(|answer| answer.voice).unwrap_or_default()
    }

    /// Round 22: 1,100 questions of strangers that these rules answer were read, and these had a wrong answer.
    #[test]
    fn round22_what_strangers_were_told_wrongly() {
        // Another board has the pin, and "GP26" is said of a Pico.
        let there = on("esp32-c3-supermini", "is gpio34 input only").unwrap();
        assert_eq!(there.voice.as_deref(), Some("ask/pin-not-there"));
        assert!(there.also.contains("ESP32 DevKit V1") && there.also.contains("choose it at the top"), "{}", there.also);
        let there = on("esp32-c3-supermini", "is gp26 an analog pin").unwrap();
        assert!(there.title.contains("Raspberry Pi Pico") && there.also.contains("measure"), "{there:?}");
        assert!(on("pico", "can i use gp16 for pwm").unwrap().title.starts_with("GP16 on the Raspberry Pi Pico"));
        // A supply goes into no pin that a program drives, and an analog output is not measured.
        for question in [
            "which pins for motor power",
            "Where to plug motor supply",
            "Where do I plug in the external power for the lights",
            "where does the red wire go from the led",
            "What pin do I plug the display to for spi?",
            "Which pins for analog output.",
        ] {
            assert_eq!(voice("esp32-c3-supermini", question), "", "{question}");
        }
        assert_eq!(voice("esp32-c3-supermini", "which pin for the red led"), "ask/pin-for-this");
        for question in [
            "pico adc pins",
            "pins for adc on pico",
            "pico gpio for adc",
            "where is the adc channel pin on pico",
            "pico adc pin map",
            "pico adc pin numbers",
            "Pico adc pin which one",
        ] {
            let told = on("esp32-c3-supermini", question).unwrap_or_else(|| panic!("{question}"));
            assert_eq!(told.title, "Pins that can measure on the Raspberry Pi Pico", "{question}");
        }
        assert_eq!(voice("esp32-c3-supermini", "my adc pin does not work"), "");
        assert_eq!(voice("esp32-c3-supermini", "what is an adc pin"), "");
        assert_eq!(voice("esp32-c3-supermini", "which pin is the analog one"), "ask/pin-for-this");
        assert!(on("pico", "adc pins of the esp32-c3").unwrap().title.contains("ESP32-C3 Super Mini"));
        assert!(on("esp32-c3-devkitm-1", "adc pins of the esp32-c3").unwrap().title.contains("ESP32-C3-DevKitM-1"));
        assert_eq!(voice("esp32-c3-supermini", "pins for pwm"), "ask/pins-to-use");
        // A board she has no map of: the pins of the chosen one are wrong there.
        for question in [
            "stm32 adc pins",
            "which pin for sda on stm32",
            "which pin is for the led on the attiny",
            "which pin is ground on the pico w",
            "analog pins on arduino uno",
        ] {
            assert_eq!(voice("esp32-c3-supermini", question), "", "{question}");
        }
        assert_eq!(voice("bluepill", "stm32 adc pins"), "ask/pins-to-use");
        // The two wires of the bus, on the board that is named or on the one that is chosen.
        for question in ["i2c connection pins pico", "pico i2c scl sda", "i2c on pico", "where is i2c on my pico", "how to connect i2c to pico"] {
            let told = on("esp32-c3-supermini", question).unwrap_or_else(|| panic!("{question}"));
            assert!(told.title.contains("Pico") && told.also.contains("SDA is GP4") && told.also.contains("SCL is GP5"), "{question}: {told:?}");
        }
        assert!(on("esp32-c3-supermini", "where are the i2c pins").unwrap().also.contains("GPIO6"));
        for question in ["what is sda", "i2c setup", "i2c not working on pico", "pico i2c bug", "what is i2c"] {
            assert_eq!(voice("esp32-c3-supermini", question), "", "{question}");
        }
        for question in ["what is the ground pin", "ground pin please", "what is ground pin", "need ground pin"] {
            assert_eq!(voice("esp32-c3-supermini", question), "ask/pin-where", "{question}");
        }
        assert_eq!(voice("esp32-c3-supermini", "what is ground"), "");
        assert!(on("esp32-c3-supermini", "is pin 2 on the pico safe").unwrap().title.contains("Pico"));
        assert!(on("pico", "esp32 analog pins").unwrap().title.contains("ESP32 DevKit V1"));
        assert!(on("esp32-c3-supermini", "esp32 analog pins").unwrap().title.contains("C3"));
    }

    #[test]
    fn a_pin_is_answered_for_the_board_that_is_chosen() {
        let five = on("esp32-c3-supermini", "what is pin 5").unwrap();
        assert_eq!(five.title, "GPIO5 on the ESP32-C3 Super Mini");
        assert_eq!(five.voice.as_deref(), Some("ask/pin-free"));
        assert!(five.also.contains("PIN_A") && five.also.contains("the first from the top on the left"), "{}", five.also);
        assert_eq!(five.pins, ["GPIO5"]);
        // The same words on a Pico are another pin, and its fifth leg is a third one.
        let five = on("pico", "what is pin 5").unwrap();
        assert!(five.title.starts_with("GP5 ") && five.also.contains("number 5 is GP3"), "{five:?}");
        // The light and the button of the board, what the chip starts by, what only reads, what is taken.
        assert_eq!(voice("esp32-c3-supermini", "can i use gpio8"), "ask/pin-careful");
        assert_eq!(voice("esp32-devkit-v1", "is gpio34 input only"), "ask/pin-only-reads");
        assert_eq!(voice("esp32-devkit-v1", "can I use pin 7"), "ask/pin-taken");
        assert_eq!(voice("esp32-devkit-v1", "why is pin 15 special"), "ask/pin-careful");
        assert_eq!(voice("rp2040-zero", "is pin 16 taken"), "ask/pin-taken");
        assert_eq!(voice("bluepill", "can i use PA5"), "ask/pin-free");
        // There is none of that number.
        let none = on("esp32-c3-supermini", "can i use pin 25 for the button").unwrap();
        assert_eq!(none.voice.as_deref(), Some("ask/pin-not-there"));
        assert!(none.also.contains("no GPIO25") && none.also.contains("GPIO5"), "{}", none.also);
    }

    /// A note is offered by its title, and a press asks for it in those words: it has to come. Only which
    /// pins are safe is answered from the board, which can name them.
    #[test]
    fn the_titles_of_the_notes_stay_with_the_notes() {
        for board in ["esp32-c3-supermini", "pico", "bluepill"] {
            let cx = || Context { board: boards::find(board).unwrap(), source: "", help: None, problem: None, lesson: None };
            for note in answers::all().iter().filter(|note| note.title.to_ascii_lowercase().contains("pin")) {
                let answer = ask(&note.title, cx());
                let is_the_note = answer.voice.as_deref() == Some(format!("ask/{}", note.id).as_str());
                let is_the_board = answer.voice.as_deref() == Some("ask/pins-to-use");
                let safe = note.title == "Which pins are safe to use";
                assert!(if safe { is_the_board } else { is_the_note }, "{board}: {} gives {:?}", note.title, answer.voice);
            }
        }
    }

    #[test]
    fn what_it_is_for_is_answered_as_well() {
        let motor = on("esp32-devkit-v1", "can i use pin 25 for the motor").unwrap();
        assert!(motor.also.contains("The current for a motor comes from a supply of its own"), "{}", motor.also);
        let knob = on("esp32-c3-supermini", "is pin 5 ok for analog").unwrap();
        assert!(knob.also.contains("cannot measure") && knob.also.contains("GPIO3"), "{}", knob.also);
        let volts = on("esp32-c3-supermini", "Is pin 4 3.3v or 5v tolerant").unwrap();
        assert!(volts.also.contains("3.3 volts"), "{}", volts.also);
        let bus = on("esp32-c3-supermini", "can i use pin 2 for i2c").unwrap();
        assert!(bus.also.contains("GPIO6 for SDA"), "{}", bus.also);
        assert_eq!(voice("esp32-c3-supermini", "Can I put the sensor on pin 5."), "ask/pin-free");
        assert_eq!(voice("esp32-c3-supermini", "i want to use gpio 21 is it safe"), "ask/pin-free");
    }

    #[test]
    fn where_the_supply_is_and_which_pins_are_free() {
        let ground = on("esp32-c3-supermini", "which pin is ground").unwrap();
        assert!(ground.also.contains("GND is the second from the top on the right"), "{}", ground.also);
        assert_eq!(voice("esp32-c3-supermini", "where is the 3.3v pin on this board"), "ask/pin-where");
        assert_eq!(voice("esp32-c3-supermini", "how do i know which pin is gnd"), "ask/pin-where");
        assert_eq!(voice("esp32-c3-supermini", "i dont know which pin is gnd on this esp32 board"), "ask/pin-where");
        assert_eq!(voice("esp32-c3-supermini", "please help me find ground pin"), "ask/pin-where");
        assert_eq!(voice("esp32-c3-supermini", "where do i plug the ground wire for the fan"), "ask/pin-where");
        // Asked of a Pico while another board is chosen.
        let pico = on("esp32-c3-supermini", "which pin is ground on pico").unwrap();
        assert!(pico.title.contains("Raspberry Pi Pico") && pico.also.contains("ESP32-C3 Super Mini"), "{pico:?}");
        assert!(pico.pins.is_empty() && !pico.show_board);

        let free = on("esp32-c3-supermini", "which pins can i use for output").unwrap();
        assert!(free.also.contains("GPIO10") && !free.also.contains("GPIO8"), "{}", free.also);
        let measuring = on("pico", "what pins can i use for analog input on pico").unwrap();
        assert!(measuring.also.contains("GP28, GP27 and GP26"), "{}", measuring.also);
        let avoid = on("esp32-devkit-v1", "Are there any pins I should not use.").unwrap();
        assert!(avoid.also.contains("GPIO12") && avoid.also.contains("GPIO6"), "{}", avoid.also);
        assert_eq!(voice("esp32-devkit-v1", "which pins are input only"), "ask/pins-to-use");
    }

    #[test]
    fn which_pin_for_a_part() {
        let servo = on("esp32-c3-supermini", "which pin for the servo").unwrap();
        assert!(servo.also.contains("GPIO5") && servo.also.contains("supply of its own"), "{}", servo.also);
        let screen = on("esp32-c3-supermini", "what pins should i use for the oled display").unwrap();
        assert!(screen.also.contains("GPIO6") && screen.also.contains("GPIO7"), "{}", screen.also);
        let soil = on("esp32-c3-supermini", "what pin for moisture").unwrap();
        assert!(soil.also.contains("GPIO3") && soil.also.contains("ANALOG"), "{}", soil.also);
        assert!(on("esp32-c3-supermini", "what pin is sda").unwrap().also.contains("GPIO6"));
        assert_eq!(voice("esp32-c3-supermini", "Which pin should I use for the water pump relay"), "ask/pin-for-this");
        // Round 22: the same question without the word "pin". A battery, a cable and the board itself go into none.
        let led = on("esp32-c3-supermini", "where do i plug the led").unwrap();
        assert!(led.also.contains("PIN_A") && led.also.contains("board.led"), "{}", led.also);
        assert_eq!(voice("esp32-c3-supermini", "where do I connect the screen"), "ask/pin-for-this");
        assert_eq!(voice("esp32-c3-supermini", "where should i hook up the servo"), "ask/pin-for-this");
        for asked in ["where do i connect the battery", "where do i plug in the board", "where do i plug the usb cable", "where does the light go when it is off"] {
            assert_eq!(voice("esp32-c3-supermini", asked), "", "{asked}");
        }
    }

    /// A question that asks for something else than the pin goes on to the notes.
    #[test]
    fn a_fault_and_a_how_are_left_to_the_notes() {
        for asked in [
            "the sensor on pin 2 isnt working",
            "Why is my pin 13 always high even when I tell it to be low?",
            "How do I tell the code that the button is on pin 12",
            "my led is on pin 25 but it wont blink",
            "my sensor is on pin 4",
            "how to read pin 5",
            "what is a digital pin",
            "what are pins",
            "what does this pin do",
            "is my ground wire correct",
            "What is a ground",
            "which pin is the led on",
            "error use of moved value pin 5",
            "what happens if i write to a pin that is already taken",
            "can i use gpio 6 to 11 for my display",
            "what is the borrow checker",
            "which wire goes to the ground pin of the regulator when it breaks",
            "how do I blink an LED",
        ] {
            let given = on("esp32-c3-supermini", asked);
            assert!(given.is_none(), "{asked}: {given:?}");
        }
    }

    /// The pins of every board, against what `boards.rs` says of the board in other places.
    #[test]
    fn every_board_has_its_light_its_button_and_its_wires() {
        for board in boards::all().iter().filter(|board| board.can_build()) {
            let known = all_of(board);
            assert!(known.len() >= 11, "{}: {}", board.name, known.len());
            let find = |name: &str| known.iter().find(|known| known.name == name);
            if let Some(wires) = board.wires() {
                for (job, name) in wires.list() {
                    let pin = find(name).unwrap_or_else(|| panic!("{}: {job} is {name}, which is not there", board.name));
                    assert_ne!(pin.kind, PinKind::Taken, "{}: {job} on {name}", board.name);
                }
                for name in [wires.analog, wires.analog_b] {
                    assert!(find(name).unwrap().note.to_ascii_lowercase().contains("measure a voltage"), "{}: {name}", board.name);
                }
                for name in [wires.pin_a, wires.pin_b, wires.pin_c, wires.pin_d] {
                    assert_eq!(find(name).unwrap().kind, PinKind::Io, "{}: {name}", board.name);
                }
            }
            if let Some(button) = board.button {
                assert!(find(button).is_some(), "{}: the button on {button}", board.name);
            }
            // Every sentence ends as one, and no name of a pin is given twice.
            let names: BTreeSet<&str> = known.iter().map(|known| known.name.as_str()).collect();
            assert_eq!(names.len(), known.len(), "{}", board.name);
            for pin in &known {
                assert!(pin.note.is_empty() || pin.note.ends_with('.'), "{}: {}", board.name, pin.note);
            }
        }
    }
}
