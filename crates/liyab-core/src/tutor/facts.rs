//! Round 22: what a chip and a board are and have.
//!
//! "How much RAM does the ESP32-C3 have?" "Is my board 5 V tolerant?" "Which board has Bluetooth?" Of 170 such questions
//! she answered 31, and some of them for another board than the one that was named. No note can say it, for there are a
//! dozen chips and two dozen things to know of each. So it is a table, `answers/chips.toml`, read from the datasheets, and
//! the rows of it that a question asks for are shown.
//!
//! Only a question that asks for the thing and nothing else is answered here. "How do I use Bluetooth on my ESP32" goes
//! to the notes, and so does "is it safe to touch the pins".

use super::syntax::belongs_to_another;
use super::wires::is_in;
use super::*;
use crate::boards::{Family, PinKind, Upload};
use serde::{Deserialize, Serialize};

/// A row of a small table under an answer: what it is, and what there is to say of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub name: String,
    pub value: String,
    pub sign: Sign,
}

/// What a row is, for whoever draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sign {
    Plain,
    /// It has that, and the next one has not.
    Yes,
    No,
    /// What a calculation comes to.
    Result,
}

impl Row {
    pub(super) fn plain(name: impl Into<String>, value: impl Into<String>) -> Self {
        Row { name: name.into(), value: value.into(), sign: Sign::Plain }
    }

    pub(super) fn result(name: impl Into<String>, value: impl Into<String>) -> Self {
        Row { name: name.into(), value: value.into(), sign: Sign::Result }
    }

    /// A row that says yes or no with its first word, or neither.
    pub(super) fn that_says(name: impl Into<String>, value: impl Into<String>) -> Self {
        let value = value.into();
        let sign = match value.split([' ', '.', ',', ':']).next() {
            Some("No" | "None") => Sign::No,
            Some("Yes") => Sign::Yes,
            _ => Sign::Plain,
        };
        Row { name: name.into(), value, sign }
    }
}

type Chips = BTreeMap<String, BTreeMap<String, String>>;

pub(super) fn chips() -> &'static Chips {
    static READ: OnceLock<Chips> = OnceLock::new();
    READ.get_or_init(|| toml::from_str(include_str!("../../answers/chips.toml")).unwrap_or_else(|problem| panic!("answers/chips.toml: {problem}")))
}

/// Something to know of a chip, and how people ask for it.
struct Kind {
    /// Its name in the table.
    key: &'static str,
    /// What stands before it in an answer.
    name: &'static str,
    /// The ways to name it, the longest first.
    said: &'static str,
    /// Words that may stand beside it and ask for nothing more.
    beside: &'static str,
    /// Whether "what is the ... of" asks how much of it there is. "What is I2C on an ESP32" asks what it is.
    is_a_size: bool,
    /// The notes that go on from there.
    see: &'static [&'static str],
}

const KINDS: &[Kind] = &[
    Kind { key: "flash", name: "Flash", said: "flash memory|flash storage|flash size|program memory|program storage|flash", beside: "memory storage size big large space kb mb megabytes kilobytes bytes program", is_a_size: true, see: &["flash-ram", "flash-overflow"] },
    Kind { key: "psram", name: "PSRAM", said: "psram|spiram|external ram", beside: "external memory size mb extra", is_a_size: true, see: &["flash-ram"] },
    Kind { key: "eeprom", name: "EEPROM", said: "eeprom", beside: "memory size bytes real", is_a_size: true, see: &["flash-wear"] },
    Kind { key: "ram", name: "RAM", said: "static ram|ram memory|working memory|sram|ram", beside: "memory size big large space kb kilobytes bytes free", is_a_size: true, see: &["flash-ram"] },
    Kind { key: "memory", name: "Memory", said: "memory size|memory|storage space|storage", beside: "size big large space kb mb kilobytes megabytes bytes", is_a_size: true, see: &["flash-ram"] },
    Kind { key: "clock", name: "Clock", said: "cpu clock speed|processor clock speed|clock speed|clock frequency|clock rate|cpu speed|cpu frequency|cpu clock|processor speed|processing speed|core speed|how fast|mhz|speed|frequency", beside: "run runs running go goes cpu processor core maximum max top highest mhz speed fast clock clocked at default", is_a_size: true, see: &["clock-speed", "clock"] },
    Kind { key: "cores", name: "Cores", said: "how many cores|number of cores|dual core|single core|multi core|dualcore|multicore|two cores|2 cores|cores|core", beside: "cpu processor two 2 one 1 single dual second", is_a_size: true, see: &["second-core"] },
    Kind { key: "range", name: "What the ADC measures", said: "analog input voltage range|adc input voltage range|analog voltage range|adc voltage range|analog input range|adc input range|adc measuring range|range of the adc|range of adc|analog range|adc range|maximum adc voltage|max adc voltage|adc maximum voltage|adc max voltage|adc input voltage|analog input voltage|adc pin limit|adc limit", beside: "voltage volts volt input pin pins max maximum min highest measure measures read full 3 3v 3v3 5 5v 1 1v", is_a_size: true, see: &["voltage-divider", "adc-bits"] },
    // Before the ADC, or "analog" of "analog outputs" is taken for an input.
    Kind { key: "dac", name: "DAC", said: "digital to analog converter|digital to analog|analog outputs|analog output|true analog|real analog|dacs|dac", beside: "channels channel pins pin output outputs true real converter audio voltage range resolution bits maximum max value", is_a_size: false, see: &["dac"] },
    Kind { key: "adc", name: "ADC", said: "analog to digital converters|analog to digital converter|analog to digital|adc resolution|analog inputs|analog input|analog channels|adc channels|adc inputs|adc pins|analog pins|adcs|adc|analog", beside: "channels channel inputs input pins pin resolution bits bit how many hardware measure voltage converter converters unit units 8 10 12 13 16 or vs different setting settings effective maximum max", is_a_size: true, see: &["adc", "adc-bits"] },
    Kind { key: "touch", name: "Touch", said: "capacitive touch pins|capacitive touch sensor|capacitive touch|touch sensing|touch pins|touch pin|touch sensors|touch sensor|touch inputs|touch input|touch buttons|touch", beside: "capacitive pins pin sensing inputs channels buttons", is_a_size: false, see: &["touch-pins"] },
    Kind { key: "pwm", name: "PWM", said: "pwm channels|pwm outputs|pwm pins|hardware pwm|pwm", beside: "channels channel pins pin outputs output ledc signals", is_a_size: false, see: &["pwm", "pwm-pins"] },
    Kind { key: "uart", name: "UART", said: "hardware serial ports|hardware serial|serial ports|serial port|uarts|uart|usart|usarts", beside: "hardware serial ports port interfaces interface peripherals controllers", is_a_size: false, see: &["uart"] },
    Kind { key: "i2c", name: "I2C", said: "i2c buses|i2c busses|i2c bus|i2c ports|i2c controllers|i2c", beside: "bus buses busses ports port controllers controller hardware interfaces interface peripherals", is_a_size: false, see: &["i2c-wiring"] },
    Kind { key: "spi", name: "SPI", said: "spi buses|spi busses|spi bus|spi ports|spi controllers|spi", beside: "bus buses busses ports port controllers controller hardware interfaces interface peripherals", is_a_size: false, see: &["spi"] },
    Kind { key: "can", name: "CAN bus", said: "can bus controller|can bus|canbus|twai|can controller|can interface", beside: "bus controller interface hardware", is_a_size: false, see: &["can-bus"] },
    Kind { key: "usb", name: "USB of its own", said: "native usb|usb otg|usb hid|usb device|usb host|usb keyboard|a keyboard|keyboard|game pad|gamepad|usb mouse|usb", beside: "native host device otg hid keyboard mouse drive be act as port hardware", is_a_size: false, see: &["usb", "usb-keyboard"] },
    Kind { key: "wifi", name: "Wi-Fi", said: "wi fi|wifi|wireless|wlan", beside: "internet 5ghz 5g 5 ghz 2 4 4ghz band network networks version connection connectivity capable capability capabilities compatible module antenna wireless connect connects router join", is_a_size: false, see: &["wifi", "wifi-lines"] },
    Kind { key: "bluetooth", name: "Bluetooth", said: "bluetooth low energy|bluetooth classic|classic bluetooth|bluetooth le|bluetooth|ble", beside: "classic low energy le version 5 connection connectivity capable compatible module ble connect connects phone", is_a_size: false, see: &["ble", "bluetooth-start"] },
    Kind { key: "zigbee", name: "Zigbee and Thread", said: "802 15 4|zigbee|thread and matter|matter and thread|thread support|matter support|thread radio|thread network|matter|thread", beside: "matter thread zigbee radio network networks protocol", is_a_size: false, see: &["thread-matter"] },
    Kind { key: "fpu", name: "Fractions in hardware", said: "floating point unit|hardware floating point|floating point|hardware float|float unit|fpu", beside: "hardware unit math numbers number", is_a_size: false, see: &["floats"] },
    Kind { key: "thermometer", name: "Thermometer inside", said: "internal temperature sensor|temperature sensor|chip temperature|internal temperature|thermometer|temperature", beside: "internal sensor measure read its", is_a_size: false, see: &["chip-temperature"] },
    Kind { key: "rtc", name: "Clock for the time", said: "real time clock|rtc|built in clock|builtin clock", beside: "time clock hardware battery", is_a_size: false, see: &["rtc"] },
    Kind { key: "pio", name: "PIO", said: "pio state machines|state machines|programmable io|pio", beside: "state machines blocks units", is_a_size: false, see: &["pio"] },
    Kind { key: "volts", name: "5 volts on a pin", said: "5v tolerant|5 v tolerant|5 volt tolerant|5 volts tolerant|5v safe|5v compatible|5v logic|logic level|logic voltage|operating voltage|tolerant|5v|5 volts|5 volt|voltage", beside: "pins pin gpio gpios input inputs safe ok okay take takes handle work 3v 3 3v 3v3 v volt volts level logic tolerant 5v put onto", is_a_size: true, see: &["levels"] },
    Kind { key: "led", name: "Light", said: "built in led|builtin led|onboard led|on board led|built in light|onboard light|led pin|status led|led|light", beside: "pin pins gpio number built in onboard connected to blue status which", is_a_size: true, see: &["active-low"] },
    Kind { key: "button", name: "Button", said: "built in button|boot button|user button|onboard button|button pin|button", beside: "pin pins gpio number built in onboard connected to boot user which", is_a_size: true, see: &["button"] },
    Kind { key: "pinout", name: "Pinout", said: "pinout diagram|pin diagram|pins diagram|pin layout|pin map|pin mapping|pin configuration|pin out|pinouts|pinout|pin names|pin numbers|pins description|pin description|pin functions|pin details|pins layout|pin chart|pins chart|pin guide|pins guide|pins explained|pins explanation|pins names|pins name|pins to use", beside: "diagram map picture pin pins layout gpio full image drawing see where names reference chart 30 36 38 40 44 devkit v1 wroom wroom32 guide", is_a_size: true, see: &["pin-map", "pins-by-name", "pin-check"] },
    Kind { key: "pins", name: "Pins", said: "how many pins|how many gpio pins|how many gpios|how many gpio|how many io pins|number of pins|number of gpio pins|number of gpio|gpio count|pin count|pins total|total pins|total number of pins|total gpio pins|pins number", beside: "gpio pins io digital usable free input output", is_a_size: true, see: &["pin-check"] },
    Kind { key: "processor", name: "Processor", said: "how many bits|how many bit|what chip|which chip|what processor|what cpu|what microcontroller|kind of chip|type of chip|instruction set|processor|cpu|architecture|risc v|riscv|cortex m0|cortex m3|cortex m4|cortex|arm|xtensa|avr|32 bit|64 bit|8 bit|bits", beside: "chip arm risc v xtensa 32 64 8 bit cortex based use uses core kind type inside", is_a_size: true, see: &["which-chip"] },
    Kind { key: "specs", name: "", said: "technical specifications|technical specs|full specs|specifications|specification|spec sheet|specs|spec|features", beside: "full technical main all", is_a_size: true, see: &["which-chip"] },
];

/// The rows of a whole board, in the order somebody reads them.
const SPECS: &[&str] = &[
    "processor", "clock", "ram", "flash", "psram", "wifi", "bluetooth", "zigbee", "pins", "adc", "dac", "touch", "pwm", "uart", "i2c", "spi", "can", "usb",
    "volts", "led", "button",
];
/// What two boards are held against each other by, where nothing else is asked.
const COMPARED: &[&str] = &["cores", "clock", "ram", "flash", "wifi", "bluetooth", "zigbee", "pins", "adc", "dac", "touch", "pwm", "usb", "fpu", "volts"];

/// What stands beside the thing and the board, and says nothing more.
const ASKS: &str = "how many much what whats which is are was the a an of on in inside for with and to do does did has have having had got get i we you it its \
    this that these my your our there here tell me please show give list say know want about can could will would actually really exactly total all any some \
    support supports supported supporting come comes built builtin integrated board boards chip chips microcontroller microcontrollers mcu controller \
    device module dev kit devkit available also even just version sir maam po pls plz use using used raspberry pi esp stm32 arduino nucleo when value values";
/// Words that ask whether there is any, or how many.
const WHETHER: &str = "has have having support supports supported supporting many number count there available come comes capable can compatible is does do are with included";
/// Words of a question that picks one board out of several.
const PICKING: &str = "best better good should get pick choose buy need most more fastest faster biggest bigger largest larger highest higher only without no one ones \
    each every have has than between or versus vs compare compared comparison difference differences different differ least fewest same alike";

/// The words of a question, each name of a chip in one shape: "ESP32C3", "esp32-c3" and "C3" are the same.
pub(super) fn words_in(question: &str) -> Vec<String> {
    let lowered = question.to_lowercase().replace(['\'', '\u{2019}'], "");
    let mut words: Vec<String> = Vec::new();
    for word in lowered.split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty()) {
        let parts: &[&str] = match word {
            "supermini" => &["super", "mini"],
            "bluepill" => &["blue", "pill"],
            "blackpill" => &["black", "pill"],
            "microbit" => &["micro", "bit"],
            "picow" => &["pico", "w"],
            "pico2" => &["pico", "2"],
            "pico2w" => &["pico", "2", "w"],
            "atmega328p" | "atmega328" => &["atmega328"],
            "attiny" => &["attiny85"],
            "mega2560" => &["mega", "2560"],
            _ => {
                let esp = word.strip_prefix("esp32").filter(|rest| rest.len() >= 2 && rest.starts_with(['c', 's', 'h', 'p']));
                let stm = word.strip_prefix("stm32").unwrap_or(word);
                if let Some(kind) = esp {
                    words.extend(["esp32".to_string(), kind[..2].to_string()]);
                } else if stm.starts_with("f103") || stm.starts_with("f411") {
                    words.extend(["stm32".to_string(), stm[..4].to_string()]);
                } else if let Some(rest) = word.strip_prefix("rp2040").filter(|rest| *rest == "zero") {
                    words.extend(["rp2040".to_string(), rest.to_string()]);
                } else {
                    words.push(word.to_string());
                }
                continue;
            }
        };
        words.extend(parts.iter().map(|part| part.to_string()));
    }
    words
}

/// What people call a board, the longest first, and the board. "ESP32" alone and "STM32" alone are said of any of theirs.
const CALLED: &[(&str, &str)] = &[
    ("raspberry pi pico 2 w", "pico2"), ("pico 2 w", "pico2"), ("raspberry pi pico 2", "pico2"), ("pi pico 2", "pico2"), ("pico 2", "pico2"), ("rp2350", "pico2"),
    ("raspberry pi pico w", "pico-w"), ("pi pico w", "pico-w"), ("pico w", "pico-w"),
    ("raspberry pi pico", "pico"), ("pi pico", "pico"), ("pico", "pico"),
    ("esp32 c3 devkitm 1", "esp32-c3-devkitm-1"), ("esp32 c3 devkitm", "esp32-c3-devkitm-1"), ("c3 devkitm", "esp32-c3-devkitm-1"),
    ("esp32 c3 super mini", "esp32-c3-supermini"), ("c3 super mini", "esp32-c3-supermini"), ("esp32 c3 mini", "esp32-c3-supermini"), ("c3 mini", "esp32-c3-supermini"), ("esp32 c3", "esp32-c3-supermini"), ("c3", "esp32-c3-supermini"),
    ("esp32 c6 devkitc 1", "esp32-c6-devkitc-1"), ("esp32 c6 devkitc", "esp32-c6-devkitc-1"), ("esp32 c6", "esp32-c6-devkitc-1"), ("c6", "esp32-c6-devkitc-1"),
    ("esp32 s3 devkitc 1", "esp32-s3-devkitc-1"), ("esp32 s3 devkitc", "esp32-s3-devkitc-1"), ("esp32 s3", "esp32-s3-devkitc-1"), ("s3", "esp32-s3-devkitc-1"),
    ("esp32 s2 mini", "esp32-s2-mini"), ("s2 mini", "esp32-s2-mini"), ("esp32 s2", "esp32-s2-mini"), ("s2", "esp32-s2-mini"),
    ("esp32 devkit v1", "esp32-devkit-v1"), ("esp32 dev kit", "esp32-devkit-v1"), ("esp32 devkit", "esp32-devkit-v1"), ("esp32 wroom 32", "esp32-devkit-v1"), ("esp32 wroom", "esp32-devkit-v1"), ("wroom 32", "esp32-devkit-v1"),
    ("waveshare rp2040 zero", "rp2040-zero"), ("rp2040 zero", "rp2040-zero"), ("rp2040", "pico"),
    ("stm32 blue pill", "bluepill"), ("blue pill", "bluepill"), ("stm32 f103", "bluepill"), ("f103", "bluepill"),
    ("stm32 black pill", "blackpill-f411"), ("black pill", "blackpill-f411"), ("stm32 f411", "blackpill-f411"), ("f411", "blackpill-f411"),
    ("arduino uno r3", "arduino-uno"), ("arduino uno", "arduino-uno"), ("uno", "arduino-uno"), ("atmega328", "arduino-uno"),
    ("arduino nano", "arduino-nano"), ("nano", "arduino-nano"),
    ("arduino mega 2560", "arduino-mega2560"), ("arduino mega", "arduino-mega2560"), ("mega", "arduino-mega2560"), ("mega 2560", "arduino-mega2560"), ("atmega2560", "arduino-mega2560"),
    ("digispark", "digispark"), ("attiny85", "attiny85"),
    ("esp8266 nodemcu", "esp8266-nodemcu"), ("wemos d1 mini", "esp8266-nodemcu"), ("esp8266", "esp8266-nodemcu"), ("nodemcu", "esp8266-nodemcu"),
    ("bbc micro bit", "microbit-v2"), ("micro bit v2", "microbit-v2"), ("micro bit", "microbit-v2"), ("nrf52833", "microbit-v2"), ("nrf52840", "nrf52840-dk"),
];

/// The boards a question names, and what is left of its words. Where "ESP32" may mean the chosen board or the plain one,
/// both are given, the chosen one first.
pub(super) fn boards_in(question: &str, chosen: &'static Board) -> (Vec<&'static Board>, bool, Vec<String>) {
    let mut words = words_in(question);
    let mut found: Vec<(usize, &'static Board)> = Vec::new();
    for (name, id) in CALLED {
        let name: Vec<&str> = name.split(' ').collect();
        while let Some(at) = words.windows(name.len()).position(|window| window.iter().zip(&name).all(|(said, wanted)| said == wanted)) {
            let named = boards::find(id).expect("a board that people call by a name");
            // Two boards carry the same chip: the chosen one is meant.
            let board = if has_same_chip(named, chosen) && name.len() < 3 && *id != "rp2040-zero" && !name.contains(&"pico") { chosen } else { named };
            found.push((at, board));
            // Its place is kept, so that the order they were said in is.
            words.splice(at..at + name.len(), std::iter::once(String::new()).chain(name.iter().skip(1).map(|_| String::new())));
        }
    }
    found.sort_by_key(|(at, _)| *at);
    let mut boards: Vec<&'static Board> = Vec::new();
    for (_, board) in found {
        if !boards.iter().any(|seen| seen.id == board.id) {
            boards.push(board);
        }
    }
    let is_esp = |board: &Board| matches!(board.family, Family::EspRiscv | Family::EspXtensa);
    let says = |wanted: &str| words.iter().any(|word| word == wanted);
    let mut loosely = false;
    if says("esp32") {
        let plain = boards::find("esp32-devkit-v1").expect("the plain ESP32");
        if boards.is_empty() && is_esp(chosen) && chosen.id != plain.id {
            boards.push(chosen);
            loosely = true;
        }
        if !boards.iter().any(|seen| seen.id == plain.id) {
            boards.push(plain);
        }
    }
    if says("stm32") && !boards.iter().any(|board| board.family == Family::Stm32) {
        if chosen.family == Family::Stm32 {
            boards.push(chosen);
        } else {
            loosely = boards.is_empty();
            boards.extend(["bluepill", "blackpill-f411"].iter().filter_map(|id| boards::find(id)));
        }
    }
    if says("arduino") && boards.is_empty() {
        boards.extend(boards::find("arduino-uno"));
    }
    words.retain(|word| !word.is_empty() && word != "esp32" && word != "stm32" && word != "arduino");
    (boards, loosely, words)
}

fn has_same_chip(one: &Board, other: &Board) -> bool {
    !one.chip_name.is_empty() && one.chip_name == other.chip_name
}

/// What the table has of a chip or a board, or the board itself knows.
pub(super) fn fact(board: &Board, key: &str) -> Option<String> {
    let of_the_board = |board: &Board| -> Option<String> {
        match key {
            "flash" if board.flash_bytes > 0 => {
                let kilo = board.flash_bytes / 1024;
                let size = if kilo >= 1024 { format!("{} MB", kilo / 1024) } else { format!("{kilo} kB") };
                Some(match board.id {
                    "bluepill" => format!("{size}. Many have 128 kB and do not say so."),
                    _ if matches!(board.family, Family::Stm32) => format!("{size}, inside the chip."),
                    _ => format!("{size}, in a small chip beside it. Other boards with it have more or less."),
                })
            }
            "led" => board.led.map(|led| {
                let level = if led.lit_when_low { "low" } else { "high" };
                if led.on_board && led.pixel {
                    format!("On {}, a colored one that takes its color as data.", led.pin)
                } else if led.on_board {
                    format!("On {}, lit while the pin is {level}.", led.pin)
                } else {
                    format!("None that a pin simply switches. The examples use an LED of your own on {}.", led.pin)
                }
            }),
            "button" if board.can_build() => Some(match board.button {
                Some(pin) => format!("On {pin}. A sketch reads it as board.button."),
                None => "None that a sketch reads. The one on it is for loading a program.".to_string(),
            }),
            "pins" if board.has_pin_map() => {
                let at_the_edge = board.left.iter().chain(board.right).filter(|pin| boards::pin_number(pin.name).is_some()).count();
                chips().get(board.chip_name).and_then(|facts| facts.get("pins")).map(|of_the_chip| format!("{at_the_edge} at the edge of the board, {of_the_chip}"))
            }
            _ => None,
        }
    };
    let of = |name: &str| chips().get(name).and_then(|facts| facts.get(key)).cloned();
    of_the_board(board).or_else(|| of(board.id)).or_else(|| of(board.chip_name)).or_else(|| of(&board.chip.to_lowercase()))
}

/// The beginning of a sentence, for a table of several chips: "400 kB" of "400 kB, and 8 kB more that ...".
fn short(sentence: &str) -> &str {
    let ends = sentence.char_indices().find(|(at, letter)| {
        let after = sentence[at + letter.len_utf8()..].chars().next();
        matches!(letter, ',' | ':' | '.') && after.is_none_or(char::is_whitespace)
    });
    ends.map_or(sentence, |(at, _)| &sentence[..at])
}

/// How large a fact is, to put the largest first: "400 kB" before "264 kB", and "Two" before "One".
fn size(sentence: &str) -> f64 {
    let said = short(sentence);
    let mut words = said.split_whitespace();
    let value = words.find_map(|word| match word {
        "No" | "None" => Some(0.0),
        "Yes" | "One" | "Made" => Some(1.0),
        "Two" => Some(2.0),
        "Three" => Some(3.0),
        "Four" => Some(4.0),
        _ => word.parse::<f64>().ok(),
    });
    let unit = if said.contains(" MB") { 1024.0 } else if said.contains(" bytes") { 1.0 / 1024.0 } else { 1.0 };
    value.unwrap_or(0.5) * unit
}

/// A question that is one of these, read.
struct Asked {
    kinds: Vec<&'static Kind>,
    boards: Vec<&'static Board>,
    /// "ESP32" alone: the chosen board may be meant, and the plain one as well.
    loosely: bool,
    /// "Which board has": all of them, held against each other.
    picks: bool,
    /// Whether the board that is chosen was meant and not named.
    unnamed: bool,
}

/// What stands before a fact in an answer: "Wi-Fi" for `wifi`.
pub(super) fn name_of_a_kind(key: &str) -> Option<&'static str> {
    KINDS.iter().find(|kind| kind.key == key).map(|kind| kind.name)
}

/// The kinds that these words name, in the order of the table (Round 27, for the boards that Liyab does not list).
pub(super) fn kinds_named(words: &[String]) -> Vec<&'static str> {
    KINDS.iter().filter(|kind| without(words, kind.said).is_some()).map(|kind| kind.key).take(3).collect()
}

/// Whether the words ask for these kinds and for nothing else.
pub(super) fn are_only_about(words: &[String], keys: &[&str]) -> bool {
    let of_these: Vec<&Kind> = KINDS.iter().filter(|kind| keys.contains(&kind.key)).collect();
    let mut rest = words.to_vec();
    for kind in &of_these {
        while let Some(left) = without(&rest, kind.said) {
            rest = left;
        }
    }
    rest.iter().all(|word| is_in(word, ASKS) || of_these.iter().any(|kind| is_in(word, kind.beside)))
}

fn says_any(words: &[String], known: &str) -> bool {
    words.iter().any(|word| is_in(word, known))
}

/// Takes the ways to name a thing out of a question. Nothing when none of them is there.
fn without(words: &[String], said: &str) -> Option<Vec<String>> {
    said.split('|').find_map(|way| {
        let way: Vec<&str> = way.split(' ').collect();
        let at = words.windows(way.len()).position(|window| window.iter().zip(&way).all(|(said, wanted)| said == wanted))?;
        let mut rest = words.to_vec();
        rest.drain(at..at + way.len());
        Some(rest)
    })
}

fn read(question: &str, chosen: &'static Board) -> Option<Asked> {
    if question.len() > 110 {
        return None;
    }
    let (mut boards, loosely, words) = boards_in(question, chosen);
    // "How do I use it" asks for steps, and "how much of it is there" for a number.
    let how_of_a_size = |after: &String| matches!(after.as_str(), "many" | "much" | "fast" | "big" | "large" | "high" | "small");
    if words.iter().enumerate().any(|(at, word)| word == "how" && !words.get(at + 1).is_some_and(how_of_a_size)) {
        return None;
    }
    let mut rest = words.clone();
    let mut kinds: Vec<&'static Kind> = Vec::new();
    let mut allowed: Vec<&'static str> = vec![ASKS];
    for kind in KINDS {
        while let Some(left) = without(&rest, kind.said) {
            rest = left;
            if !kinds.iter().any(|seen| seen.key == kind.key) {
                kinds.push(kind);
                allowed.push(kind.beside);
                // What belongs to this one is no second thing: "flash memory size", "CPU clock speed".
                rest.retain(|word| !is_in(word, kind.beside) || is_in(word, ASKS));
            }
        }
    }
    let pointed_at = words.windows(2).any(|pair| {
        matches!(pair[0].as_str(), "my" | "this" | "the" | "our" | "your") && matches!(pair[1].as_str(), "board" | "chip" | "microcontroller" | "mcu" | "controller" | "device" | "devkit")
    }) || words.windows(2).any(|pair| matches!((pair[0].as_str(), pair[1].as_str()), ("do", "i") | ("i", "have" | "got")));
    let of_several = words.windows(2).any(|pair| {
        matches!(pair[0].as_str(), "which" | "what" | "each" | "every" | "any" | "all") && matches!(pair[1].as_str(), "board" | "boards" | "chip" | "chips" | "microcontroller" | "microcontrollers" | "one" | "ones")
    });
    let compares = says_any(&words, "vs versus or than compare compared comparison difference differences between differ better same alike");
    let picks = of_several && !pointed_at && (boards.is_empty() || kinds.iter().any(|kind| kind.key != "processor")) && boards.len() != 1;
    if picks || boards.len() >= 2 && compares {
        allowed.push(PICKING);
    }
    if rest.iter().any(|word| !allowed.iter().any(|known| is_in(word, known))) || kinds.len() > 3 {
        return None;
    }
    if picks && boards.is_empty() {
        // "What chip" alone names the processor of one board.
        kinds.retain(|kind| kind.key != "processor" || says_any(&words, "arm cortex xtensa avr architecture cpu processor bit riscv"));
        // "Which board should I flash" and "does it matter which board I use" name nothing of a board.
        let kinds_known = kinds.iter().all(|kind| match kind.key {
            "specs" | "led" | "button" | "pinout" => false,
            "flash" => says_any(&words, "memory size storage much big most more has have largest biggest"),
            "zigbee" => !says_any(&words, "it"),
            _ => true,
        });
        return (!kinds.is_empty() && kinds_known).then_some(Asked { kinds, boards, loosely: false, picks: true, unnamed: false });
    }
    let unnamed = boards.is_empty();
    if unnamed {
        if !pointed_at {
            return None;
        }
        boards.push(chosen);
    }
    // Two boards and nothing of them: what they differ in.
    if kinds.is_empty() {
        let asks_which_it_is = question.trim_start().to_lowercase().starts_with("is ") && says_any(&words, "this my it these") || question.to_lowercase().contains("is my ");
        return (boards.len() == 2 && compares && !loosely && !asks_which_it_is).then_some(Asked { kinds, boards, loosely, picks: false, unnamed });
    }
    let whether = says_any(&words, WHETHER) && !words.windows(2).any(|pair| pair[0] == "what" && matches!(pair[1].as_str(), "is" | "are"));
    let is_asked = kinds.iter().all(|kind| match kind.key {
        // "Can I touch the board" and "does it matter" are other questions.
        "touch" => !words.windows(2).any(|pair| pair[0] == "i" && pair[1] == "touch") && says_any(&words, "has have support supports many pins sensor sensors sensing capacitive"),
        "zigbee" => says_any(&words, "zigbee support supports supported radio 802 thread") && !says_any(&words, "it"),
        // "Can I flash the Blue Pill" is a deed, and "my board will not flash" a trouble.
        // Round 27: and "what is flash memory in Arduino" what that is, where "what is the flash memory of an Uno" wants the number.
        "flash" | "ram" | "memory" if words.windows(2).any(|pair| pair[0] == "is" && matches!(pair[1].as_str(), "flash" | "ram" | "sram" | "memory")) && !says_any(&words, "size much many big large kb mb") => false,
        "flash" => says_any(&words, "memory size storage much big large space capacity kb mb megabytes") || says_any(&words, "has have") && says_any(&words, "how"),
        // "ESP32 analog output range" asks for what it has, and "ESP32 analog output" how it is done.
        "dac" => whether || says_any(&words, "voltage range resolution bits maximum max many"),
        "rtc" | "thermometer" => whether,
        "led" => !unnamed || boards[0].id != chosen.id,
        // What the BOOT button is for is a note's.
        "button" => says_any(&words, "pin which where has have number gpio connected there") && !says_any(&words, "for"),
        // "Can I use two cores" asks how that is done, and "ESP32 ADC pin" which ones are good.
        "cores" => says_any(&words, "many number has have does is single how what") && !says_any(&words, "use"),
        "adc" => says_any(&words, "resolution bits bit many channels") || whether && !says_any(&words, "use"),
        "pwm" | "uart" | "i2c" | "spi" => whether && !(says_any(&words, "use using") && !says_any(&words, "many")),
        "volts" => says_any(&words, "5v 5 tolerant") || says_any(&words, "voltage level") && says_any(&words, "pin pins logic safe max maximum"),
        "usb" => whether && !words.windows(2).any(|pair| pair[0] == "usb" && pair[1] == "chip"),
        // Round 26: "what is EEPROM in Arduino" asks what that is, and "how much EEPROM has the Uno" for the number.
        "eeprom" => !question.trim_start().to_lowercase().starts_with("what is") || says_any(&words, "size much many big large bytes kb"),
        _ => kind.is_a_size || whether,
    });
    // "What does PIO do on a Pico" asks for the thing, and "is this a Pico or a Nano" which one lies there.
    let asks_what_it_does = says_any(&words, "what") && says_any(&words, "do does") && !says_any(&words, "have has support supports many come");
    let asks_which_it_is = question.trim_start().to_lowercase().starts_with("is ") && says_any(&words, "this my it these") && boards.len() > 1 && !loosely;
    if asks_which_it_is || asks_what_it_does && kinds.iter().any(|kind| !kind.is_a_size) {
        return None;
    }
    // Which pins do a thing is what the board itself knows best.
    let asks_which_pin = says_any(&words, "pin pins gpio") && says_any(&words, "which what where show list") && !says_any(&words, "many");
    let has_own_words = kinds.iter().any(|kind| matches!(kind.key, "led" | "button" | "touch" | "volts" | "pins"));
    // Of an Uno no map is drawn here, and its line in the table names the pins.
    let has_no_map = boards.iter().all(|board| !board.has_pin_map());
    if !is_asked || asks_which_pin && !has_own_words && !has_no_map || words.iter().any(|word| word == "or") && kinds.len() > 1 && !whether {
        return None;
    }
    // All there is to know, and every pin, is asked of one board.
    if loosely && kinds.iter().any(|kind| matches!(kind.key, "specs" | "pinout")) {
        boards.truncate(1);
    }
    Some(Asked { kinds, boards, loosely, picks: false, unnamed })
}

/// The name of a board in a row: what is printed on it, without the brackets behind.
pub(super) fn called(board: &Board) -> &str {
    board.name.split(" (").next().unwrap_or(board.name)
}

/// What the pins of a board are for: the ones that the examples use, by their jobs, and the ones to be careful with.
fn pinout_of(board: &Board) -> Vec<Row> {
    let Some(wires) = board.wires() else { return Vec::new() };
    let of_kind = |kind: PinKind| pins::of_kind(board, kind);
    let mut rows = vec![
        Row::plain("I2C", format!("SDA {}, SCL {}", wires.sda, wires.scl)),
        Row::plain("SPI", format!("SCK {}, MOSI {}, MISO {}, CS {}", wires.sck, wires.mosi, wires.miso, wires.cs)),
        Row::plain("UART", format!("RX {}, TX {}", wires.rx, wires.tx)),
        Row::plain("Analog", format!("{} and {}", wires.analog, wires.analog_b)),
        Row::plain("For anything", format!("PIN_A {}, PIN_B {}, PIN_C {}, PIN_D {}", wires.pin_a, wires.pin_b, wires.pin_c, wires.pin_d)),
    ];
    rows.extend(["led", "button"].iter().filter_map(|key| {
        let name = KINDS.iter().find(|kind| kind.key == *key)?.name;
        fact(board, key).map(|value| Row::plain(name, value))
    }));
    for (name, kind) in [("Only read", PinKind::InputOnly), ("With care", PinKind::Careful), ("Leave alone", PinKind::Taken)] {
        let names = of_kind(kind);
        if !names.is_empty() {
            rows.push(Row::plain(name, names.join(", ")));
        }
    }
    rows
}

/// What a board is called where several stand below each other: its chip says it for an ESP32, and the short name for
/// the others.
fn nick(board: &Board) -> &str {
    if matches!(board.family, Family::EspRiscv | Family::EspXtensa) {
        return board.chip;
    }
    ["STM32 ", "Raspberry Pi ", "Waveshare ", "BBC "].iter().fold(called(board), |name, maker| name.strip_prefix(maker).unwrap_or(name))
}

/// The rows of a kind for one board. "Memory" is two of them, and the specs are all.
fn rows_of(board: &Board, kind: &Kind) -> Vec<Row> {
    if kind.key == "pinout" {
        return pinout_of(board);
    }
    let keys: Vec<&str> = match kind.key {
        "memory" => vec!["ram", "flash"],
        "specs" => SPECS.to_vec(),
        key => vec![key],
    };
    keys.into_iter()
        .filter_map(|key| {
            let name = KINDS.iter().find(|kind| kind.key == key)?.name;
            fact(board, key).map(|value| Row::that_says(name, value))
        })
        .collect()
}

/// The note that tells two boards apart, where there is one: the table goes below it.
fn note_beside(one: &Board, other: &Board) -> Option<&'static Note> {
    let both = |first: &str, second: &str| one.id == first && other.id == second || one.id == second && other.id == first;
    let is_esp = |board: &Board| matches!(board.family, Family::EspRiscv | Family::EspXtensa);
    let id = if both("bluepill", "blackpill-f411") {
        "black-pill"
    } else if both("pico", "pico2") {
        "pico-two"
    } else if both("pico", "pico-w") {
        "pico-w"
    } else if is_esp(one) && is_esp(other) {
        "esp32-kinds"
    } else if one.can_build() && other.can_build() && one.family != other.family {
        "which-chip"
    } else {
        return None;
    };
    answers::find(id)
}

/// "How do I upload to the Blue Pill": how a program gets onto that board, where the question asks for nothing more.
fn how_to_upload(question: &str, chosen: &'static Board) -> Option<Answer> {
    const BESIDE: &str = "how do i we can you to my a the this code sketch sketches program programs firmware it on onto into board with using via usb over cable help please show me steps up an for one \
        load loading put get raspberry pi esp rust project app from liyab";
    let (boards, loosely, words) = boards_in(question, chosen);
    let board = *boards.first().filter(|_| boards.len() == 1 || loosely)?;
    let is_a_deed = says_any(&words, "upload uploading flash flashing") || says_any(&words, "load put get") && says_any(&words, "onto on into") && says_any(&words, "program sketch code firmware");
    if question.len() > 90 || !is_a_deed || !says_any(&words, "how can") || !words.iter().all(|word| is_in(word, BESIDE) || is_in(word, "upload uploading flash flashing")) {
        return None;
    }
    // "Can I upload Arduino code with Liyab" asks about the code, and names no board.
    if ["arduino code", "arduino sketch", "arduino program"].iter().any(|what| question.to_lowercase().contains(what)) {
        return None;
    }
    if belongs_to_another(question, "", &[]) {
        return None;
    }
    let (note, rows) = match board.upload {
        _ if !board.can_build() => {
            let note = answers::find("boards-supported")?;
            (note, vec![Row::plain(called(board), "Liyab cannot build for it yet. The list at the top says how far it is with each board.")])
        }
        Upload::Uf2 => {
            let button = if board.id == "rp2040-zero" { "BOOT" } else { "BOOTSEL" };
            (
                answers::find("upload")?,
                vec![
                    Row::plain("The first time", format!("Hold {button} while you plug the cable in, and let go. The board shows up as a drive, and Upload copies the program onto it.")),
                    Row::plain("After that", format!("Liyab asks the board by itself. Hold {button} again only when a program does not answer.")),
                ],
            )
        }
        Upload::ProbeRs(_) => (
            answers::find("st-link")?,
            vec![
                Row::plain("In Liyab", "Press Verify. It leaves the program as a file that ends in .elf, and one that ends in .bin."),
                Row::plain("With an ST-Link", "STM32CubeProgrammer or probe-rs puts the .elf on the board. The .bin belongs at 0x08000000."),
            ],
        ),
        _ => (
            answers::find("upload")?,
            vec![
                Row::plain("The cable", "Take one that carries data. Many only carry power, and then no port shows up."),
                Row::plain("If it waits", "Hold BOOT while you plug the board in, let go, and press Upload again."),
            ],
        ),
    };
    let mut answer = note_answer(note);
    answer.title = format!("Upload to the {}", called(board));
    answer.rows = rows;
    if board.id != chosen.id {
        answer.also = format!("Choose this board at the top first: the {} stands there now.", chosen.name);
    }
    answer.related = ["upload-fails", "choose-port", "boot-mode"].iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect();
    Some(answer)
}

/// The answer to a question for a fact of a chip or a board.
pub(super) fn answer(question: &str, chosen: &Board) -> Option<Answer> {
    let chosen = boards::find(chosen.id)?;
    if let Some(answer) = how_to_upload(question, chosen) {
        return Some(answer);
    }
    let asked = read(question, chosen)?;
    if belongs_to_another(question, "", &asked.kinds.iter().flat_map(|kind| kind.see.iter().map(|id| id.to_string())).collect::<Vec<_>>()) {
        return None;
    }
    let mut answer = begun(String::new(), if asked.picks || asked.boards.len() > 1 { "chips-beside" } else { "chip-facts" }).in_the_manner(Manner::Chip);
    let of_each = |boards: &[&'static Board], kind: &Kind| -> Vec<Row> {
        let keys: &[&str] = if kind.key == "memory" { &["ram", "flash"] } else { std::slice::from_ref(&kind.key) };
        boards
            .iter()
            .filter_map(|board| {
                let values: Vec<String> = keys.iter().filter_map(|key| fact(board, key)).collect();
                match values.as_slice() {
                    [] => None,
                    [one] => Some(Row::that_says(nick(board), one.clone())),
                    several => Some(Row::plain(nick(board), format!("RAM {}, flash {}.", short(&several[0]), short(&several[1])))),
                }
            })
            .collect()
    };
    if asked.picks {
        // One board for each chip that Liyab builds for, and what has the most of it first.
        let mut seen: Vec<&str> = Vec::new();
        let mut each: Vec<&'static Board> = boards::all().iter().filter(|board| board.can_build()).collect();
        each.sort_by_key(|board| (board.id != chosen.id, board.id != "pico"));
        each.retain(|board| {
            let is_new = !seen.contains(&board.chip_name);
            seen.push(board.chip_name);
            is_new
        });
        let first = asked.kinds[0];
        let key = if first.key == "memory" { "ram" } else { first.key };
        each.sort_by(|one, other| {
            let of = |board: &Board| fact(board, key).map_or(0.0, |value| size(&value));
            of(other).total_cmp(&of(one))
        });
        answer.title = format!("{} of the boards", first.name);
        answer.rows = of_each(&each, first);
        for row in &mut answer.rows {
            row.value = format!("{}.", short(&row.value));
        }
    } else if asked.kinds.is_empty() {
        // Where the two differ, and nothing else. The note that tells them apart is said before it.
        let [one, other] = [asked.boards[0], asked.boards[1]];
        let rows: Vec<Row> = COMPARED
            .iter()
            .filter_map(|key| {
                let name = KINDS.iter().find(|kind| kind.key == *key)?.name;
                let [first, second] = [fact(one, key)?, fact(other, key)?];
                (short(&first) != short(&second)).then(|| Row::plain(name, format!("{}: {}.\n{}: {}.", nick(one), short(&first), nick(other), short(&second))))
            })
            .collect();
        if rows.is_empty() {
            return None;
        }
        if let Some(note) = note_beside(one, other) {
            answer = note_answer(note);
        }
        answer.title = format!("{} and {}", called(one), called(other));
        answer.rows = rows;
    } else if asked.boards.len() > 1 {
        if asked.kinds.iter().any(|kind| matches!(kind.key, "specs" | "pinout")) {
            return None;
        }
        answer.title = asked.kinds.iter().map(|kind| kind.name).collect::<Vec<_>>().join(", ");
        if let [kind] = asked.kinds.as_slice() {
            answer.rows = of_each(&asked.boards, kind);
        } else {
            answer.rows = asked
                .boards
                .iter()
                .map(|board| {
                    let values = asked.kinds.iter().flat_map(|kind| rows_of(board, kind)).map(|row| format!("{}: {}.", row.name, short(&row.value)));
                    Row::plain(nick(board), values.collect::<Vec<_>>().join("\n"))
                })
                .collect();
        }
    } else {
        let board = asked.boards[0];
        answer.title = board.name.to_string();
        for kind in &asked.kinds {
            for row in rows_of(board, kind) {
                if !answer.rows.contains(&row) {
                    answer.rows.push(row);
                }
            }
        }
        answer.show_board = board.id == chosen.id;
        if asked.kinds.iter().any(|kind| kind.key == "pinout") {
            answer = Answer { rows: answer.rows, show_board: answer.show_board, ..begun(board.name, "board-pins").in_the_manner(Manner::Chip) };
            if answer.show_board {
                // The drawing of it, with the pins lit that are free for anything.
                answer.pins = pins::on_the_map(board, &pins::of_kind(board, PinKind::Io));
            }
        }
    }
    if answer.rows.is_empty() {
        return None;
    }
    let is_another = !asked.unnamed && !asked.picks && asked.boards.iter().all(|board| board.id != chosen.id);
    if is_another {
        answer.also = format!("The board that is chosen at the top is the {}.", chosen.name);
        if let Some(board) = asked.boards.iter().find(|board| !board.can_build()) {
            answer.also = format!("Liyab cannot build for the {} yet. {}", called(board), answer.also);
        }
    }
    if asked.loosely && asked.boards.len() == 1 {
        answer.also = "The first ESP32 is another chip: ask for the ESP32 DevKit V1, if that is yours.".to_string();
    }
    let mut notes: Vec<&Note> = asked.kinds.iter().flat_map(|kind| kind.see).filter_map(|id| answers::find(id)).collect();
    if asked.kinds.is_empty() {
        notes.extend(["which-chip", "board-for-project"].iter().filter_map(|id| answers::find(id)));
    }
    notes.dedup_by_key(|note| note.id.as_str());
    answer.related = notes.into_iter().take(3).map(|note| (note.title.clone(), note.title.clone())).collect();
    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(board: &str, question: &str) -> Option<Answer> {
        answer(question, boards::find(board).unwrap())
    }

    /// The rows of an answer as one line, for a test that looks for a word in them.
    fn told(board: &str, question: &str) -> String {
        on(board, question).map(|answer| answer.rows.iter().map(|row| format!("{}: {}", row.name, row.value)).collect::<Vec<_>>().join(" | ")).unwrap_or_default()
    }

    #[test]
    fn what_a_chip_has_is_known() {
        for (question, wanted) in [
            ("how much ram does the ESP32-C3 have", "RAM: 400 kB"),
            ("How much RAM does the RP2040 have?", "RAM: 264 kB"),
            ("how much ram is in the blue pill?", "RAM: 20 kB"),
            ("how much flash does the STM32F411 have", "Flash: 512 kB"),
            ("how much flash memory does the uno have", "Flash: 32 kB"),
            ("ATtiny85 flash size?", "Flash: 8 kB"),
            ("how many cores does the ESP32-S3 have", "Cores: Two"),
            ("what is the clock speed of the Raspberry Pi Pico", "Clock: Up to 133 MHz"),
            ("how fast is the pico", "Clock: Up to 133 MHz"),
            ("does the RP2040 have wifi", "Wi-Fi: No"),
            ("does the pico w have wifi", "Wi-Fi: Yes"),
            ("can i use wifi on pico", "Wi-Fi: No"),
            ("does the ESP32-S2 have bluetooth", "Bluetooth: No"),
            ("how many gpio pins does the ESP32-C3 have", "Pins: 13 at the edge of the board, 22 on the chip"),
            ("how many adc channels does the ESP32-C6 have", "ADC: 7 inputs"),
            ("how many bits is the adc on this board", "ADC: 6 inputs with 12 bits"),
            // Round 24: "Check the board" was all she said to the first of these.
            ("pico adc range 3.3v", "What the ADC measures: From 0 to 3.3 volts"),
            ("what is the adc range for my pico", "What the ADC measures: From 0 to 3.3 volts"),
            ("adc range of the esp32-s3", "What the ADC measures: From 0 to about 2.9 volts"),
            ("pico adc pin limit", "What the ADC measures: From 0 to 3.3 volts"),
            ("pico adc resolution 16 bit or 12", "ADC: 4 inputs with 12 bits"),
            ("pico adc resolution 12 vs 16 bits", "ADC: 4 inputs with 12 bits"),
            ("adc resolution settings for pico", "ADC: 4 inputs with 12 bits"),
            ("is the pico adc 12 bit", "ADC: 4 inputs with 12 bits"),
            ("how many uarts does the STM32F103 have", "UART: 3"),
            ("how many pwm channels does the ESP32-S3 have", "PWM: 8 channels"),
            ("does the Blue Pill have a dac", "DAC: None"),
            ("is the Blue Pill 5v tolerant", "5 volts on a pin: Most of its pins do"),
            ("is 5v safe for the pico", "5 volts on a pin: No"),
            ("what processor is in the RP2040-Zero", "Processor: Two 32-bit ARM Cortex-M0+"),
            ("what chip is in the pico", "Processor: Two 32-bit ARM Cortex-M0+"),
            ("which pin is the led on the Raspberry Pi Pico", "Light: On GP25"),
            ("boot button pin esp32-c3", "Button: On GPIO9"),
            ("does the esp32-s3 have psram", "PSRAM: On many boards"),
            ("does my board have a dac", "DAC: None"),
            ("does arduino have analog outputs", "DAC: None"),
            ("arduino analog output voltage", "DAC: None"),
            ("which arduino uno pins are pwm", "PWM: 6 pins: 3, 5, 6, 9, 10 and 11"),
            ("can this board do wifi", "Wi-Fi: Yes"),
            ("can the pico be a keyboard", "USB of its own: Yes"),
            ("How many state machines does a RP2040 have?", "PIO: Yes: two of them"),
            ("is zigbee supported on c6", "Zigbee and Thread: Yes"),
            ("is the arduino uno 5v tolerant", "5 volts on a pin: Yes"),
        ] {
            assert!(told("esp32-c3-supermini", question).starts_with(wanted), "{question}: {}", told("esp32-c3-supermini", question));
        }
        // The same words are asked of the board that is chosen.
        assert!(told("pico", "how much memory does my board have").starts_with("RAM: 264 kB. | Flash: 2 MB"));
        assert!(told("esp32-s3-devkitc-1", "how much memory does my board have").contains("Flash: 8 MB"));
        // One of its kind that is chosen is meant by the name of the chip.
        assert_eq!(on("rp2040-zero", "how much ram does the rp2040 have").unwrap().title, "Waveshare RP2040-Zero");
        assert_eq!(on("esp32-c3-devkitm-1", "esp32-c3 specs").unwrap().title, "ESP32-C3-DevKitM-1");
    }

    /// Whoever says "ESP32" may hold the plain one or one of its kin, so both are told.
    #[test]
    fn an_esp32_is_the_chosen_one_or_the_plain_one() {
        let both = on("esp32-c3-supermini", "how much ram does the esp32 have").unwrap();
        assert_eq!(both.rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(), ["ESP32-C3", "ESP32"]);
        assert!(told("esp32-c3-supermini", "which pin is the led on the ESP32").contains("GPIO8") && told("esp32-c3-supermini", "which pin is the led on the ESP32").contains("GPIO2"));
        assert_eq!(on("esp32-devkit-v1", "how much ram does the esp32 have").unwrap().title, "ESP32 DevKit V1 (WROOM-32)");
        assert_eq!(on("pico", "how much ram does the esp32 have").unwrap().title, "ESP32 DevKit V1 (WROOM-32)");
        let specs = on("esp32-c3-supermini", "esp32 specs").unwrap();
        assert!(specs.title.starts_with("ESP32-C3") && specs.also.contains("DevKit V1") && specs.rows.len() > 15, "{specs:?}");
        let two = on("esp32-c3-supermini", "does the esp32 have wifi and bluetooth").unwrap();
        assert!(two.rows.len() == 2 && two.rows[1].value == "Wi-Fi: Yes.\nBluetooth: Yes.", "{two:?}");
    }

    #[test]
    fn boards_are_held_against_each_other() {
        let first = |question: &str| on("esp32-c3-supermini", question).map(|answer| (answer.rows[0].name.clone(), answer.rows[0].sign, answer.rows.len())).unwrap();
        assert_eq!(first("which board has the most ram").0, "ESP32");
        assert_eq!(first("which boards have a dac"), ("ESP32".to_string(), Sign::Plain, 8));
        assert_eq!(first("which chip is best for thread and zigbee"), ("ESP32-C6".to_string(), Sign::Yes, 8));
        assert_eq!(first("which board has bluetooth"), ("ESP32-C3".to_string(), Sign::Yes, 8));
        // Two that are named, by one thing or by all that they differ in, below the note that tells them apart.
        assert_eq!(on("pico", "esp32-c3 vs pico ram").unwrap().rows.len(), 2);
        for (question, voice) in [
            ("blue pill vs black pill", "ask/black-pill"),
            ("what is the difference between pico and pico 2", "ask/pico-two"),
            ("pico vs pico w difference", "ask/pico-w"),
            ("esp32-c3 vs s3", "ask/esp32-kinds"),
            ("raspberry pi pico vs esp32-s3", "ask/which-chip"),
            ("arduino uno vs mega", "ask/chips-beside"),
        ] {
            let answer = on("esp32-c3-supermini", question).unwrap_or_else(|| panic!("{question}"));
            assert!(answer.voice.as_deref() == Some(voice) && !answer.rows.is_empty(), "{question}: {:?}", answer.voice);
        }
    }

    #[test]
    fn the_pins_of_a_board_and_the_way_onto_it() {
        let pins = on("esp32-c3-supermini", "pinout of my board").unwrap();
        assert_eq!(pins.voice.as_deref(), Some("ask/board-pins"));
        assert!(pins.show_board && pins.pins.contains(&"GPIO5") && !pins.pins.contains(&"GPIO8"), "{:?}", pins.pins);
        assert!(told("esp32-c3-supermini", "pico pinout").contains("SDA GP4, SCL GP5"));
        assert!(told("esp32-c3-supermini", "stm32f103 pinout").contains("SDA PB7"));
        assert!(!on("esp32-c3-supermini", "pico pinout").unwrap().show_board);
        for (question, voice, wanted) in [
            ("how do i upload to the ESP32-C3", "ask/upload", "Hold BOOT"),
            ("how do i flash the pico", "ask/upload", "BOOTSEL"),
            ("how to upload program to rp2040-zero", "ask/upload", "Hold BOOT while"),
            ("how do i put my code on the blue pill", "ask/st-link", "0x08000000"),
            ("how flash attiny85", "ask/boards-supported", "cannot build for it yet"),
        ] {
            let answer = on("esp32-c3-supermini", question).unwrap_or_else(|| panic!("{question}"));
            assert_eq!(answer.voice.as_deref(), Some(voice), "{question}");
            assert!(told("esp32-c3-supermini", question).contains(wanted), "{question}: {}", told("esp32-c3-supermini", question));
        }
    }

    /// Questions of strangers that are made of the same words and ask for something else.
    #[test]
    fn what_asks_for_something_else_is_left_alone() {
        for question in [
            "can i touch the board",
            "is my board too hot to touch",
            "is it safe to touch the pins",
            "does it matter which board i use",
            "it not flash to the board",
            "my board will not flash",
            "can i flash my board over wifi",
            "how do i use wifi on the pico",
            "how do i read the adc on my esp32",
            "can i use two cores on the pico",
            "pico two cores",
            "what is i2c on the esp32",
            "pico pio what it do",
            "what is the boot button on the pico for",
            "pico button",
            "Which USB chip is on this board",
            "is 3.3v safe for esp32 input",
            "does this board have 3.3v",
            "how much voltage does the esp32 need vs the pico",
            "is this a pico or a nano",
            "is this a pico or esp32",
            "is my esp32 or pico",
            "how much ram",
            "what is flash memory",
            "what is eeprom in arduino",
            "what is eeprom used for in arduino",
            "why is my esp32 so slow",
            "is the memory address valid for this chip",
            "esp32 memory map",
            "pico i2c pins",
            "pico w wifi connection fail",
            "is my chip too slow for this",
            "arduino ide for esp32",
            "does the led need a resistor",
            "how do i connect a keyboard to my esp32",
            "",
        ] {
            assert!(on("esp32-c3-supermini", question).is_none(), "{question}: {}", told("esp32-c3-supermini", question));
        }
    }

    #[test]
    fn every_chip_says_everything() {
        let of_a_chip: Vec<&str> = KINDS.iter().map(|kind| kind.key).filter(|key| !matches!(*key, "memory" | "led" | "button" | "pinout" | "specs" | "flash")).collect();
        for (chip, facts) in chips() {
            // Round 27: a board has a table for what its chip does not say, how large it is and when it came out, and what Liyab does not
            // list has one with the names that people call it by.
            let is_no_chip = boards::find(chip).is_some() || facts.contains_key("called");
            assert!(is_no_chip || of_a_chip.iter().all(|key| facts.contains_key(*key)), "{chip}: {:?}", of_a_chip.iter().filter(|key| !facts.contains_key(**key)).collect::<Vec<_>>());
            for (key, sentence) in facts.iter().filter(|(key, _)| !matches!(key.as_str(), "called" | "title")) {
                assert!(KINDS.iter().any(|kind| kind.key == key) || boards_asked::is_more(key), "{chip}: {key}");
                assert!(sentence.ends_with('.') && sentence.len() < 230 && !sentence.contains([';', '\u{2014}']), "{chip} {key}: {sentence}");
            }
        }
        // Every board has its chip in the table, but the ones that no Rust is for.
        for board in boards::all() {
            let is_known = fact(board, "ram").is_some();
            assert!(is_known || matches!(board.family, Family::Pic32 | Family::NoRust), "{}", board.id);
            assert!(!board.can_build() || SPECS.iter().filter(|key| fact(board, key).is_some()).count() == SPECS.len(), "{}", board.id);
        }
        for (name, id) in CALLED {
            assert!(boards::find(id).is_some(), "{name}: {id}");
        }
        for kind in KINDS {
            assert!(kind.see.iter().all(|id| answers::find(id).is_some()), "{}: {:?}", kind.key, kind.see);
        }
    }

    #[test]
    fn a_table_puts_the_largest_first() {
        assert_eq!(short("400 kB, and 8 kB more."), "400 kB");
        assert_eq!(short("Yes: Wi-Fi 4 (b/g/n)."), "Yes");
        assert_eq!(short("4 on a micro:bit: the logo."), "4 on a micro:bit");
        assert!(size("8 MB.") > size("512 kB.") && size("512 kB.") > size("512 bytes.") && size("Two, both.") > size("One, a small."));
        assert!(size("None.") < size("Yes.") && size("Most of its pins do, as an input.") > size("No."));
    }

    /// What a note says of itself that it answers stays with that note, unless the table leads there as well.
    #[test]
    fn a_fact_gives_way_to_a_note_that_declares_the_question() {
        let mut given_up = Vec::new();
        for (owner, question) in crate::tutor::declared_texts().into_iter().filter(|(owner, _)| !owner.contains('/')) {
            let chosen = boards::find("esp32-c3-supermini").unwrap();
            let Some(asked) = read(&question, chosen) else { continue };
            if on(chosen.id, &question).is_none() {
                given_up.push(format!("{question}: {} and not {owner}", asked.kinds.iter().map(|kind| kind.key).collect::<Vec<_>>().join(", ")));
            }
        }
        assert!(given_up.len() <= 60, "{} given up:\n{}", given_up.len(), given_up.join("\n"));
    }
}
