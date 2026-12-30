//! What people ask of a board besides what its chip has: "can an Arduino Uno handle 12 V", "how long can an ESP32 run on a battery",
//! "what is a Raspberry Pi Pico", "how do I program an STM32", "why is my ESP32 getting hot".
//!
//! Round 27, 29 December 2026. Of 736 such questions out of a search box she answered four in ten: the table of the chips has their
//! memory and their radio, and nothing of the supply, the battery, the company or the year. Those stand in `answers/chips.toml` now,
//! with four boards that are asked about and that Liyab does not build for. The rest are a few forms, each with the note that answers.

use super::facts::{self, Row};
use super::wires::is_in;
use super::*;
use crate::boards::Family;

/// Something to know of a board, and how people ask for it.
struct More {
    key: &'static str,
    name: &'static str,
    /// The ways to name it, the longest first.
    said: &'static str,
    /// Words that may stand beside it and ask for nothing more.
    beside: &'static str,
    /// One of these has to be there, or the words mean something else.
    needs: &'static str,
}

const MORE: &[More] = &[
    More {
        key: "lasts",
        name: "On a battery",
        said: "9v battery|9 volt battery|18650 battery|lipo battery|aa batteries|aa battery|coin cell|power bank|battery life|battery power|18650|batteries|battery|lipo",
        beside: "long last lasts run runs running on hours days life mah 2000mah 3000mah 1000mah 5000mah with powered power alone continuously",
        needs: "long life hours days last lasts",
    },
    More {
        key: "supply",
        name: "Supply",
        said: "power supply voltage|input voltage range|supply voltage|input voltage|voltage range|power supply|12 volts|12 volt|12v|9 volts|9 volt|9v|24v|7v|6v|3 7v|3 7 v|5 volts|5 volt|5v|3 3v|3 3 v|3v|vin pin|vin|voltage|volts|\
            usb power|battery power|battery|lipo|power",
        beside: "handle handles take takes accept accepts run runs running on input work works operate operates with use used uses power powered powering supply supplied from directly direct range \
            maximum max minimum min need needs require requires feed battery batteries adapter lithium volts v volt at up to safely safe pin external through usb connect how power",
        needs: "can handle take accept run runs running what which how many maximum max minimum min range does need needs power powered input supply",
    },
    More { key: "os", name: "Linux or Windows", said: "operating system|linux|windows|android|doom|klipper|ubuntu|debian|an os|os", beside: "run runs running full real tiny small have has need on it", needs: "" },
    More {
        key: "ide",
        name: "Arduino IDE",
        said: "ide|platformio|vs code|vscode|arduino code|cpp|c|micropython|python|programming language|language",
        beside: "programmed program programmable programming with work works use used uses code be coded in language which what written run runs supports make add install set up setup connect select",
        needs: "can does is how work works use used uses which what be programmed",
    },
    More { key: "sms", name: "SMS", said: "text messages|text message|sms|phone calls|phone call", beside: "send sends receive make a without sim", needs: "" },
    More { key: "store", name: "Keeping data", said: "store data|save data|keep data|store values|data storage|store information|save values", beside: "permanently after power off without", needs: "" },
    More {
        key: "start",
        name: "From power to work",
        said: "take to connect to wifi|take to connect|take to boot up|take to boot|take to start up|take to start|boot up time|boot time|startup time|start up time|boot up|booting",
        beside: "long time wifi fast quick quickly",
        needs: "",
    },
    More {
        key: "draw",
        name: "What it draws",
        said: "current consumption|power consumption|current draw|current usage|power usage|power draw|milliamps|current|draw|consume|consumption",
        beside: "much many use uses used draw draws consume consumes power need needs take takes milliamps amps ma current in deep sleep wifi active idle average maximum",
        needs: "much many what",
    },
    More { key: "life", name: "How long it lives", said: "run continuously|running continuously|lifespan|life span|lifetime|last forever|last|lasts|24 7", beside: "long years life day days all time always on be left", needs: "long what can 24 lifespan lifetime" },
    More { key: "size", name: "Size", said: "how long is|how wide is|how big is|far apart are|dimensions|dimension|measurements|physical size|pin spacing|pin pitch|size", beside: "long wide big mm cm inches pins pin far apart small width length", needs: "" },
    More { key: "age", name: "When it came out", said: "release date|released|launch date|launched|introduced|invented|history|come out|came out|been around|how old|year", beside: "when long was did first old short brief date of", needs: "" },
    More { key: "made", name: "Who makes it", said: "manufactured|produced|producer|manufacturer|manufacture|made by|made in|made|who makes|which company makes|which company|what company|who invented|invented by|company|come from|comes from|based in|based|from", beside: "where who which what company country chips by in owns it", needs: "where who which what company manufacturer producer" },
    More {
        key: "rails",
        name: "Its power pins",
        said: "5v pin current|3 3v pin current|3 3 v pin current|3v3 pin current|5v output|3 3v output|3 3 v output|3 3v output pin|3 3 v pin|3 3v pin|3v3 pin|5v pin|5v|3 3 v|3 3v|3v3|vbus|vsys|power pins|power pin|power output",
        beside: "current pin pins output outputs out in input or max maximum voltage volt volts amps milliamps ma where located give gives supply supplies provide provides source limit ground gnd",
        needs: "",
    },
    More {
        key: "heat",
        name: "How cold and how warm",
        said: "operating temperature range|operating temperature|temperature range|maximum temperature|max temperature|temperature limit|temperature rating",
        beside: "operating range maximum max minimum min hot cold outside sun",
        needs: "",
    },
    More {
        key: "plug",
        name: "Its plug",
        said: "usb type c|type c usb|type c|usb c|usb cable type|type of usb|kind of usb|usb cable|which cable|what cable|usb connector|usb port|usb plug|micro usb|mini usb",
        beside: "port cable plug connector socket type kind use uses need needs take takes charge power data or c",
        needs: "",
    },
    More {
        key: "card",
        name: "Card slot",
        said: "micro sd card slot|sd card slot|micro sd slot|sd slot|card slot|memory card slot|sd card reader|micro sd card|sd card",
        beside: "slot built in micro reader",
        needs: "have has slot built is there",
    },
    More {
        key: "alone",
        name: "Without a PC or a net",
        said: "without a computer|without computer|without a pc|without pc|without a laptop|without laptop|without usb|without wifi|without internet|without wi fi|without a network|\
            without an internet connection|standalone|stand alone|offline|by itself|on its own",
        beside: "work works run runs running operate used use connected connection from after upload uploading program be being",
        needs: "can does do will how work works run runs",
    },
    More {
        key: "kinds",
        name: "How many there are",
        said: "how many different types|how many different|how many types|how many kinds|how many models|how many versions|how many|different types|different kinds|all types|all models|all versions|types|kinds|models|versions",
        beside: "of are there different exist many all types kinds models versions in the world list s",
        needs: "many types kinds models versions",
    },
    More { key: "name", name: "Its name", said: "stand for|stands for|full form|full name|abbreviation|acronym|meaning|mean|means|refer to", beside: "what short long form name", needs: "what full" },
];

/// Whether the table of the chips may have a line with this name (its test asks).
#[cfg(test)]
pub(super) fn is_more(key: &str) -> bool {
    MORE.iter().any(|more| more.key == key)
}

/// Words that may stand beside a board and say nothing more.
const ASKS: &str = "how many much what whats which is are was the a an of on in inside for with and to do does did has have having had got i we you it its this that these my your our there here tell me \
    please show give list know want about can could will would should actually really exactly total all any some even just be board boards chip chips microcontroller microcontrollers mcu controller \
    module dev kit devkit device raspberry pi esp stm32 esp32 arduino r3 v1 mini zero wroom development";

fn says(words: &[String], known: &str) -> bool {
    words.iter().any(|word| is_in(word, known))
}

/// Takes the first of the ways that is there out of the words.
fn without(words: &[String], said: &str) -> Option<Vec<String>> {
    said.split('|').find_map(|way| {
        let way: Vec<&str> = way.split(' ').collect();
        let at = words.windows(way.len()).position(|window| window.iter().zip(&way).all(|(said, wanted)| said == wanted))?;
        let mut rest = words.to_vec();
        rest.drain(at..at + way.len());
        Some(rest)
    })
}

/// A board that Liyab does not list and knows of all the same: its table, and the words that are left.
fn an_unlisted_one(question: &str) -> Option<(&'static BTreeMap<String, String>, Vec<String>)> {
    static NAMES: OnceLock<Vec<(Vec<String>, &'static BTreeMap<String, String>)>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let mut names: Vec<_> = facts::chips()
            .values()
            .filter_map(|table| Some((table.get("called")?, table)))
            .flat_map(|(called, table)| called.split('|').map(move |name| (facts::words_in(name), table)))
            .collect();
        names.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
        names
    });
    let words = facts::words_in(question);
    names.iter().find_map(|(name, table)| {
        let at = words.windows(name.len()).position(|window| window == name.as_slice())?;
        // The Pico is made by the same people and is no such computer.
        if words.get(at + name.len()).is_some_and(|next| is_in(next, "pico foundation hat camera")) {
            return None;
        }
        let rest = words[..at].iter().chain(&words[at + name.len()..]).cloned().collect();
        Some((*table, rest))
    })
}

/// Which of the things in `MORE` a question asks for, when it asks for nothing else.
fn wanted(words: &[String]) -> Option<&'static More> {
    // "Without Wi-Fi", "instead of an Arduino" and "at the same time" are other questions, and "how to power an ESP32" asks for steps.
    let asks_for_steps = words.windows(2).any(|pair| pair[0] == "how" && matches!(pair[1].as_str(), "to" | "do" | "can" | "i"));
    let is_another = asks_for_steps || says(words, "without instead vs versus or same while because after before not wont cant dont doesnt isnt");
    // "How to make ESP32 work on Arduino IDE": the way to it stands in the same line that says whether it goes.
    let asks_for_the_ide = asks_for_steps && says(words, "ide") && !says(words, "without instead vs versus or same not wont cant dont doesnt isnt");
    MORE.iter().filter(|more| !is_another || more.key == "alone" || more.key == "ide" && asks_for_the_ide).find(|more| {
        without(words, more.said).is_some_and(|rest| {
            (more.needs.is_empty() || says(words, more.needs)) && rest.iter().all(|word| is_in(word, ASKS) || is_in(word, more.beside)) && !(more.key == "ide" && says(words, "online offline free download"))
        })
    })
}

/// What a whole card has of a board: who types its name wants to know what it is.
const CARD: &[(&str, &str)] = &[
    ("processor", "Processor"), ("clock", "Clock"), ("ram", "RAM"), ("flash", "Flash"), ("wifi", "Wi-Fi"), ("bluetooth", "Bluetooth"), ("pins", "Pins"), ("adc", "ADC"), ("usb", "USB of its own"),
    ("os", "Linux or Windows"), ("supply", "Supply"), ("age", "When it came out"), ("made", "Who makes it"),
];

/// A form of question about a board, and the note that answers it for each family.
struct Form {
    /// Every word besides the board is one of these.
    words: &'static str,
    /// And one of these is there.
    needs: &'static str,
    /// And one of these as well, where there are any: "how does it work", and not "will it work".
    with: &'static str,
    /// The notes: for the ESP32 family, the Pico family, an STM32, what Liyab does not build for, and a microcontroller as such. A
    /// dash is none, and what begins with "say:" is a line of hers.
    notes: [&'static str; 5],
    /// What is shown of the board below it.
    keys: &'static [&'static str],
}

const FORMS: &[Form] = &[
    // Round 27: "can Arduino explode", "is ESP32 dangerous".
    Form {
        words: "can could does do is are it a the you me i my get be shock electrocute kill hurt harm explode explodes catch fire burn burns down dangerous safe to touch while running on electric",
        needs: "electrocute shock kill hurt harm explode explodes fire dangerous safe",
        with: "can could is are does do",
        notes: ["safe-to-touch", "safe-to-touch", "safe-to-touch", "safe-to-touch", "safe-to-touch"],
        keys: &[],
    },
    Form {
        words: "is are a an the microcontroller microcontrollers microprocessor microprocessors computer motherboard cpu processor chip pc embedded system controller or and just only really technically ic \
            considered called same as what difference between",
        needs: "microprocessor microprocessors microcontroller microcontrollers computer motherboard cpu processor chip pc embedded ic",
        with: "",
        notes: ["say:board-and-chip", "say:board-and-chip", "say:board-and-chip", "say:board-and-chip", "microcontroller"],
        keys: &["processor", "clock", "ram"],
    },
    Form {
        words: "how does do a an the work works it operate function what is and",
        needs: "work works operate function",
        with: "how",
        notes: ["microcontroller", "microcontroller", "microcontroller", "microcontroller", "microcontroller"],
        keys: &["processor", "clock", "ram", "flash"],
    },
    Form {
        words: "how to do i you can factory reset resetting the button where is hard soft erase completely fully press pin circuit what does do function functions work works used use purpose",
        needs: "reset resetting erase",
        with: "",
        notes: ["en-pin", "wipe-board", "en-pin", "en-pin", "en-pin"],
        keys: &[],
    },
    Form {
        words: "what are the main parts components part of where is located on in and their functions function reset button microcontroller chip processor led power plug usb labeled diagram layout",
        needs: "parts components part located button microcontroller plug",
        with: "",
        notes: ["say:parts-of-a-board", "say:parts-of-a-board", "say:parts-of-a-board", "say:parts-of-a-board", "say:parts-of-a-board"],
        keys: &["processor", "led", "button", "size"],
    },
    Form {
        words: "why is my does it getting get gets so too very hot heating up overheating overheat heat heats warm burning temperature run runs running be should are do keep keeps",
        needs: "hot heating overheating overheat heat heats warm burning",
        with: "",
        notes: ["warm-board", "warm-board", "warm-board", "warm-board", "warm-board"],
        keys: &["supply"],
    },
    Form {
        words: "why does my is keep keeps disconnecting disconnects disconnected disconnect dropping drops losing loses lost connection from wifi usb computer pc randomly suddenly the it and off",
        needs: "disconnecting disconnects disconnected disconnect dropping drops losing loses lost",
        with: "",
        notes: ["connection-drops", "ports", "ports", "ports", "ports"],
        keys: &["supply"],
    },
    Form {
        words: "why what is my the does do keep keeps blinking blink blinks flashing flash led leds light lights red blue green yellow orange fast slow slowly continuously constantly rapidly mean means it on and off when plugged in",
        needs: "blinking blink blinks flashing",
        with: "why what",
        notes: ["blinks-alone", "blinks-alone", "blinks-alone", "blinks-alone", "blinks-alone"],
        keys: &["led"],
    },
    Form {
        words: "can could i you we use used program programmed programming code coding be work working run without ide software how to do does need needed",
        needs: "without",
        with: "",
        notes: ["liyab-or-arduino", "liyab-or-arduino", "liyab-or-arduino", "liyab-or-arduino", "liyab-or-arduino"],
        keys: &["ide"],
    },
    Form {
        words: "why does my is keep keeps rebooting reboot reboots restarting restart restarts resetting crashing randomly suddenly loop boot looping itself by turning turns off turn on shutting shuts shut down and it does",
        needs: "rebooting reboot reboots restarting restart restarts resetting crashing off down",
        with: "why keep keeps my itself randomly suddenly",
        notes: ["reset", "reset", "reset", "reset", "reset"],
        keys: &["supply"],
    },
    Form {
        words: "why is my code not uploading upload wont cant uploading program sketch to from does isnt",
        needs: "uploading upload",
        with: "",
        notes: ["upload-fails", "upload-fails", "upload-fails", "upload-fails", "upload-fails"],
        keys: &[],
    },
    Form {
        words: "why is my not connecting connected connect to computer pc laptop my the port found showing show up detected recognized recognised usb com does wont isnt says ide windows appear appearing seen it by",
        needs: "connecting connected connect port showing show detected recognized recognised appear appearing seen",
        with: "",
        notes: ["ports", "ports", "st-link", "ports", "ports"],
        keys: &[],
    },
    Form {
        words: "why is my not working work turning on turn lighting up light starting start powering power does wont isnt responding dead damaged broken how to know if do i burnt burned tell find out check test whether bricked it anymore led",
        needs: "working work turning turn lighting starting start powering responding dead damaged broken burnt burned bricked test check",
        // "How to turn on an led arduino" tells of no fault.
        with: "not why wont doesnt isnt dead damaged broken burnt burned bricked know tell find check test whether if anymore",
        notes: ["board-broken", "board-broken", "board-broken", "board-broken", "board-broken"],
        keys: &["supply"],
    },
    Form {
        words: "how to do i you can power powering with battery batteries from external on up a should supply solar safely best way what is the",
        needs: "power powering",
        with: "",
        notes: ["regulator", "regulator", "regulator", "regulator", "regulator"],
        keys: &["supply", "lasts"],
    },
    Form {
        words: "what do i need for to program programming start starting with use things materials components tools required requirements a first project projects buy",
        needs: "need required requirements tools materials components",
        with: "",
        notes: ["parts-list", "parts-list", "st-link", "parts-list", "parts-list"],
        keys: &[],
    },
    Form {
        words: "how to make making your own my i can a at home from scratch build diy design homemade create do the pcb custom",
        needs: "make making own build diy design homemade create scratch custom",
        with: "",
        notes: ["pcb", "pcb", "pcb", "pcb", "pcb"],
        keys: &["processor"],
    },
    Form {
        words: "how much is are a does do cost costs price prices of the 1 one kit board expensive cheap why so in",
        needs: "much cost costs price prices expensive cheap",
        with: "",
        notes: ["project-cost", "project-cost", "project-cost", "project-cost", "project-cost"],
        keys: &[],
    },
    Form {
        words: "which do i have board my is this what one type version of identify how to know find out",
        needs: "have identify version",
        with: "",
        notes: ["board-info", "board-info", "board-info", "board-info", "board-info"],
        keys: &[],
    },
    Form {
        words: "which what should i use buy get is the best good for beginner beginners to start with learn one learning better choose board students powerful most first",
        needs: "best beginner beginners buy better choose should powerful",
        with: "",
        notes: ["esp32-kinds", "beginner-board", "stm32-first", "beginner-board", "beginner-board"],
        keys: &["processor", "wifi", "bluetooth"],
    },
    Form {
        words: "project projects idea ideas with code codes for beginners beginner kids kid students student engineering school college simple easy basic advanced good best cool fun first some using use used iot internet of things \
            based and the a list examples example how to do what can i you are there is girlfriend home at diy small mini free pdf",
        needs: "project projects idea ideas",
        with: "",
        notes: ["project-ideas", "project-ideas", "project-ideas", "project-ideas", "project-ideas"],
        keys: &[],
    },
    Form {
        words: "how to do i you can program programming code coding flash flashing use using start starting started get getting with set setup up learn learning connect connecting to the a an first time project projects make begin \
            way ways method methods different other \
            beginners beginner guide tutorial it on from scratch simple basic is programmed code hard easy difficult long take in rust and embedded",
        needs: "program programming programmed code coding flash flashing use using start starting started setup set learn learning connect connecting project projects begin guide tutorial rust",
        with: "",
        notes: ["first-steps", "pico-first", "stm32-first", "boards-supported", "first-steps"],
        keys: &["ide", "supply"],
    },
    Form {
        words: "what whats is are the a an can could do does i you with used use uses useful for good purpose where why when we need to of in applications application real life popular important so and it its how works simple words \
            explain about definition introduction intro overview main function features advantages benefits example examples meaning best should who uses today iot industry people much worth still",
        needs: "what whats where why when explain uses use used applications application advantages benefits definition introduction overview features purpose good worth",
        with: "",
        notes: ["esp32-good-for", "pico-good-for", "-", "-", "microcontroller"],
        keys: &["processor", "clock", "ram", "flash", "wifi", "bluetooth", "pins", "supply", "ide", "age", "made"],
    },
    // A question that was cut off: "how to esp32", "can raspberry pi pico". What to do first is what such a one wants most.
    Form {
        words: "how to do does can i a an the",
        needs: "how can",
        with: "",
        notes: ["first-steps", "pico-first", "stm32-first", "boards-supported", "first-steps"],
        keys: &["ide", "supply"],
    },
];

/// The rows of a board that is listed, or of one that is not.
enum Table {
    Listed(&'static Board),
    Another(&'static BTreeMap<String, String>),
}

impl Table {
    fn fact(&self, key: &str) -> Option<String> {
        match self {
            Table::Listed(board) => facts::fact(board, key),
            Table::Another(table) => table.get(key).cloned(),
        }
    }

    fn name(&self) -> &'static str {
        match *self {
            Table::Listed(board) => facts::called(board),
            Table::Another(table) => table.get("title").map_or("", String::as_str),
        }
    }

    fn row(&self, key: &str) -> Option<Row> {
        let name = MORE.iter().find(|more| more.key == key).map(|more| more.name).or_else(|| facts::name_of_a_kind(key))?;
        self.fact(key).map(|value| Row::that_says(name, value))
    }

    /// Its place among the notes of a form.
    fn family(&self) -> usize {
        match self {
            Table::Listed(board) if !board.can_build() => 3,
            Table::Listed(board) => match board.family {
                Family::EspRiscv | Family::EspXtensa => 0,
                Family::Rp => 1,
                Family::Stm32 => 2,
                _ => 3,
            },
            Table::Another(table) => match table.get("title").map_or("", String::as_str) {
                title if title.starts_with("ESP32") => 0,
                "Microcontroller" => 4,
                _ => 3,
            },
        }
    }
}

/// The answer to a question about a board that asks for one of the things here and for nothing else.
pub(super) fn answer(question: &str, chosen: &Board) -> Option<Answer> {
    if question.len() > 110 || syntax::belongs_to_another(question, "", &[]) {
        return None;
    }
    let chosen = boards::find(chosen.id)?;
    let (boards, loosely, words_beside) = facts::boards_in(question, chosen);
    // "How does the Arduino IDE work" is asked of the program on the PC, and "can I use the Arduino IDE for an ESP32" of a board.
    let is_the_ide = facts::words_in(question).windows(2).any(|pair| pair[0] == "arduino" && pair[1] == "ide");
    if is_the_ide && boards.iter().all(|board| board.id == "arduino-uno") && an_unlisted_one(question).is_none() {
        return None;
    }
    // "Is an Arduino Uno a microcontroller" is asked of the Uno, and an "Arduino Uno R4" is no Uno.
    let another = an_unlisted_one(question).filter(|(table, _)| table.get("title").is_none_or(|title| title != "Microcontroller") || boards.is_empty());
    let (table, words) = if let Some((table, words)) = another {
        (Table::Another(table), words)
    } else {
        let board = *boards.first().filter(|_| boards.len() == 1 || loosely)?;
        (Table::Listed(board), words_beside)
    };
    let is_listed = matches!(table, Table::Listed(_));
    // "Does ESP32-CAM work with Arduino" is asked of the program that writes sketches, for no board works with another one.
    let line = facts::words_in(question).join(" ");
    // "Input or output" is one thing that is asked, and no choice between two boards.
    let words: Vec<String> = if line.contains("input or output") || line.contains("output or input") { words.into_iter().filter(|word| word != "or").collect() } else { words };
    let is_with_arduino = ["with arduino", "in arduino", "on arduino", "using arduino"].iter().any(|end| line.ends_with(end));
    let words = if is_with_arduino && !matches!(table, Table::Listed(board) if board.id.starts_with("arduino")) && says(&words, "work works use used program programmed run") {
        words.into_iter().chain(["ide".to_string()]).collect()
    } else {
        words
    };
    // "ESP32" and "STM32" alone are chips, and whole families of them.
    let words_name_a_family = is_listed && loosely;
    let mut answer = begun(table.name(), "chip-facts").in_the_manner(Manner::Chip);
    if let Some(more) = wanted(&words) {
        answer.rows.push(table.row(more.key)?);
        // What it draws and what it may be fed with belong together, and so do a battery and what it draws.
        let beside = match more.key {
            "lasts" => &["draw", "supply"][..],
            "supply" | "draw" => &["lasts"][..],
            "age" => &["made"][..],
            "made" | "name" => &["age"][..],
            _ => &[][..],
        };
        answer.rows.extend(beside.iter().filter_map(|key| table.row(key)));
        let see = match more.key {
            "lasts" | "draw" => &["battery-life", "battery"][..],
            "supply" => &["regulator", "battery-where"][..],
            "ide" => &["liyab-or-arduino", "back-to-arduino"][..],
            "sms" => &["phone-message"][..],
            "store" => &["how-keep-number", "flash-files"][..],
            "os" => &["raspberry-computer"][..],
            _ => &["which-chip"][..],
        };
        answer.related = titled(see);
        answer.show_board = matches!(table, Table::Listed(board) if board.id == chosen.id);
        return Some(answer);
    }
    // What a chip has stands in the table of the chips, and for a board that is not listed in its own.
    if !is_listed {
        let asked: Vec<&str> = facts::kinds_named(&words);
        if !asked.is_empty() && facts::are_only_about(&words, &asked) {
            answer.rows = asked.iter().filter_map(|key| table.row(key)).collect();
            return (!answer.rows.is_empty()).then_some(answer);
        }
    }
    // "How much is an Arduino microcontroller" asks for a price, and of a chip nobody can say that it is a board.
    let asks_how_much = words.windows(2).any(|pair| pair[0] == "how" && matches!(pair[1].as_str(), "much" | "many" | "to" | "do"));
    let is_a_chip_alone = matches!(table.name(), "8051" | "PIC") || words_name_a_family;
    // And the parts of a board are asked for by that name: "what is an STM32 microcontroller" asks for none.
    let asks_for_its_parts = says(&words, "parts components part located where button plug");
    let gives_way = |form: &Form| match form.notes[0] {
        "say:board-and-chip" => asks_how_much || is_a_chip_alone && !says(&words, "microprocessor microprocessors or"),
        "say:parts-of-a-board" => !asks_for_its_parts,
        _ => false,
    };
    let is_of_the_form = |form: &&Form| !gives_way(form) && says(&words, form.needs) && (form.with.is_empty() || says(&words, form.with)) && words.iter().all(|word| is_in(word, form.words) || is_in(word, ASKS));
    let form = FORMS.iter().find(is_of_the_form)?;
    // Whoever has an ESP32-CAM wants to know of its camera and of its missing plug.
    let of_the_family = form.notes[table.family()];
    let is_of_stm32 = words_name_a_family && matches!(&table, Table::Listed(board) if board.family == Family::Stm32);
    let name = match (table.name(), of_the_family) {
        ("ESP32-CAM", "first-steps" | "esp32-good-for") => "camera",
        ("8051" | "PIC", "say:board-and-chip") => "-",
        (_, "-" | "say:board-and-chip") if is_of_stm32 => "say:stm32-family",
        (_, name) => name,
    };
    let note = answers::find(name);
    if let Some(note) = note {
        answer = note_answer(note);
    } else if let Some(line) = name.strip_prefix("say:") {
        answer = begun(table.name(), line).in_the_manner(Manner::Chip);
    }
    let keys: Vec<&str> = if name == "-" { CARD.iter().map(|(key, _)| *key).collect() } else { form.keys.to_vec() };
    answer.rows = keys.iter().filter_map(|key| table.row(key)).collect();
    if name == "say:stm32-family" {
        answer.title = "STM32".to_string();
        let of = |id: &str| boards::find(id).and_then(|board| Some(Row::plain(facts::called(board).trim_start_matches("STM32 "), format!("{} {}", facts::fact(board, "processor")?, facts::fact(board, "clock")?))));
        answer.rows = ["bluepill", "blackpill-f411"].iter().filter_map(|id| of(id)).chain(["kinds", "made", "ide"].iter().filter_map(|key| table.row(key))).collect();
    }
    if let (Table::Listed(board), "-") = (&table, name) {
        answer.rows.insert(0, Row::plain("What it is", board.about));
        answer.rows.push(Row::that_says("In Liyab", standing::today(board)));
    }
    if note.is_none() {
        answer.related = titled(&["which-chip", "boards-supported"]);
        answer.show_board = matches!(table, Table::Listed(board) if board.id == chosen.id);
    } else if !answer.rows.is_empty() {
        answer.also = format!("Below stands what the {} has.", table.name());
    }
    (name != "-" || !answer.rows.is_empty()).then_some(answer)
}

/// "Why does my Arduino IDE keep crashing": the program is another one, and what helps a crash of a sketch does not help it.
fn of_another_ide(question: &str) -> Option<Answer> {
    const ITS_TROUBLES: &str = "crash crashes crashing crashed open opening opens start starting starts slow slowly load loading loads install installed installing uninstall download downloading update updating \
        freeze freezes freezing frozen stuck hangs hanging dark theme font";
    let words = facts::words_in(question);
    let is_the_ide = words.windows(2).any(|pair| pair[0] == "arduino" && pair[1] == "ide");
    let is_of_a_board = says(&words, "port ports com board boards esp32 esp8266 stm32 pico upload uploading liyab rust");
    (is_the_ide && words.len() <= 12 && says(&words, ITS_TROUBLES) && !is_of_a_board).then(|| {
        let mut answer = begun("The Arduino IDE", "another-ide").in_the_manner(Manner::Unknown);
        answer.related = titled(&["liyab-or-arduino", "back-to-arduino"]);
        answer
    })
}

/// What is asked of the board itself, and not whether Liyab can use it: "what is an Arduino Uno used for", "is an Arduino Uno a
/// microcontroller", "how does an Arduino work". This goes before how far Liyab is with a board.
pub(super) fn of_the_board(question: &str, chosen: &Board) -> Option<Answer> {
    if let Some(answer) = of_another_ide(question) {
        return Some(answer);
    }
    let words = facts::boards_in(question, boards::find(chosen.id)?).2;
    let first = words.first()?.as_str();
    let is_of_liyab = says(&words, "liyab rust support supports supported compatible program programming programmed");
    let asks_that = is_in(first, "what whats where who when")
        || is_in(first, "is are") && says(&words, "microcontroller microprocessor computer chip processor")
        || first == "how" && says(&words, "work works used") && !says(&words, "to i can");
    let asks_that = asks_that && !is_of_liyab;
    asks_that.then(|| answer(question, chosen)).flatten()
}

fn titled(ids: &[&str]) -> Vec<(String, String)> {
    ids.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(question: &str) -> String {
        answer(question, boards::find("esp32-c3-supermini").unwrap())
            .map(|answer| format!("{} | {}", answer.title, answer.rows.iter().map(|row| format!("{}: {}", row.name, row.value)).collect::<Vec<_>>().join(" | ")))
            .unwrap_or_default()
    }

    #[test]
    fn what_is_asked_of_a_board_stands_first() {
        for (question, wanted) in [
            ("can arduino uno handle 12v", "Arduino Uno | Supply: 7 to 12 volts"),
            ("can arduino run on 9v", "Arduino Uno | Supply: 7 to 12 volts"),
            ("how long can esp32 run on 18650", "On a battery: With Wi-Fi on all the time about a day"),
            ("how long does arduino last on 9v battery", "On a battery: About 8 to 10 hours"),
            ("can esp32 run linux", "Linux or Windows: No."),
            ("can raspberry pi pico run windows", "Linux or Windows: No."),
            ("can arduino uno q run linux", "Arduino Uno Q | Linux or Windows: Yes"),
            ("does arduino uno r4 have wifi", "Arduino Uno R4 | Wi-Fi: Yes on the R4 WiFi"),
            ("does esp32 cam have bluetooth", "ESP32-CAM | Bluetooth: Yes"),
            ("can esp32 send sms", "SMS: Not by itself."),
            ("esp32 release date", "When it came out: "),
            ("what does stm32 stand for", "Its name: ST is the company"),
            ("where is esp32 manufactured", "Who makes it: Espressif"),
            ("where is stm32 produced", "Who makes it: "),
            ("how long does esp32 take to boot", "From power to work: About a third"),
            ("how much current does arduino uno draw", "What it draws: About 50"),
            ("can stm32 use arduino ide", "Arduino IDE: Yes."),
            ("how to program stm32 with arduino ide", "Arduino IDE: Yes."),
            ("how to make esp32 work on arduino ide", "Arduino IDE: Yes."),
            ("does esp32 cam work with arduino", "Arduino IDE: Yes"),
            ("esp32 5v pin input or output", "Its power pins: 5V"),
            ("can microcontroller run os", "Microcontroller | Linux or Windows: No."),
            ("is arduino uno a microcontroller or microprocessor", "Arduino Uno | Processor: "),
            ("what are the components of arduino uno", "Arduino Uno | Processor: "),
            ("is arduino uno a microcontroller", "Arduino Uno | Processor: "),
            ("what is arduino uno used for", "Arduino Uno | What it is: "),
            ("what is arduino uno", "In Liyab: Not yet."),
            ("can esp32 work without wifi", "Without a PC or a net: Yes."),
            ("how to run arduino without computer", "Without a PC or a net: Yes."),
            ("how many arduino types are there", "How many there are: Of the Uno there are"),
            ("how many different microcontrollers are there", "Microcontroller | How many there are: There are tens of thousands"),
            ("does raspberry pi pico have sd card slot", "Card slot: None."),
            ("is raspberry pi pico 2 usb c", "Its plug: Micro USB."),
            ("esp32 5v pin current", "Its power pins: 5V"),
            ("arduino 3.3v output pin", "and 3.3V only 50"),
            ("can esp32 run on 5v", "Supply: 5 volts"),
            ("esp32 temperature range", "How cold and how warm: From -40"),
            ("where is 8051 microcontroller used", "8051 | Processor: One 8-bit core"),
            ("what is microcontroller 8051", "8051 | Processor: One 8-bit core"),
            ("where is pic microcontroller used", "PIC | Processor: "),
            ("what is stm32 microcontroller", "STM32 | "),
            ("is esp32 a microcontroller or microprocessor", " | Processor: "),
            ("how many pins 8051 microcontroller have", "Pins: 40 on the usual one"),
        ] {
            assert!(told(question).contains(wanted), "{question}: {}", told(question));
        }
    }

    #[test]
    fn a_form_leads_to_its_note() {
        let titled = |question: &str| answer(question, boards::find("esp32-c3-supermini").unwrap()).map(|answer| answer.title).unwrap_or_default();
        for (question, note) in [
            ("why is my esp32 getting hot", "warm-board"),
            ("why does my esp32 keep rebooting", "reset"),
            ("why does my arduino turn off", "reset"),
            ("why does my esp32 keep disconnecting", "connection-drops"),
            ("ways to program esp32", "first-steps"),
            ("how much is arduino microcontroller", "project-cost"),
            ("how do you program a stm32", "stm32-first"),
            ("how to code raspberry pi pico", "pico-first"),
            ("what is raspberry pi pico good for", "pico-good-for"),
            ("where is esp32 used", "esp32-good-for"),
            ("how does esp32 work", "microcontroller"),
            ("how to power esp32", "regulator"),
            ("how to know if arduino uno is damaged", "board-broken"),
            ("why is my arduino not turning on", "board-broken"),
            ("esp32 led not turning on anymore", "board-broken"),
            ("how much is esp32 cam", "project-cost"),
            ("which arduino uno do i have", "board-info"),
            ("how to program microcontroller", "first-steps"),
            ("is microcontroller a chip", "microcontroller"),
            ("arduino project with code", "project-ideas"),
            ("why does my arduino keep blinking", "blinks-alone"),
            ("can i use esp32 without arduino", "liyab-or-arduino"),
            ("raspberry pi pico with rust", "pico-first"),
            ("how to esp32 arduino", "first-steps"),
            ("where is reset button on arduino uno", "en-pin"),
            ("arduino reset button function", "en-pin"),
            ("can arduino electrocute you", "safe-to-touch"),
            ("can raspberry pi pico", "pico-first"),
            ("is the raspberry pi pico good", "pico-good-for"),
            ("esp32 projects for engineering students", "project-ideas"),
            ("simple iot project using esp32", "project-ideas"),
            ("where is microcontroller used", "microcontroller"),
        ] {
            assert_eq!(titled(question), answers::find(note).unwrap_or_else(|| panic!("no note {note}")).title, "{question}");
        }
        assert_eq!(titled("what is arduino uno"), "Arduino Uno");
        // A part beside the board, a deed, and two boards belong to others.
        for question in ["how to turn on an led arduino", "how to connect servo to arduino uno", "esp32 vs arduino", "how do i use wifi on the esp32", "how to make esp32 led blink", "raspberry pi pico web server", "how to use arduino to control a relay", "how does arduino ide work"] {
            assert!(answer(question, boards::find("esp32-c3-supermini").unwrap()).is_none(), "{question}: {}", told(question));
        }
    }

    #[test]
    fn another_program_is_not_repaired_here() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        for question in ["why does my arduino ide keep crashing", "why is my arduino ide not opening", "how long does arduino ide take to load"] {
            assert_eq!(of_the_board(question, board).map(|answer| answer.title).as_deref(), Some("The Arduino IDE"), "{question}");
        }
        for question in ["why is my arduino ide not detecting com ports", "can i use liyab and the arduino ide", "how does arduino ide work", "why does my sketch crash"] {
            assert_ne!(of_the_board(question, board).map(|answer| answer.title).as_deref(), Some("The Arduino IDE"), "{question}");
        }
    }

    #[test]
    fn every_form_has_its_notes() {
        for form in FORMS {
            for note in form.notes.iter().filter(|note| **note != "-") {
                assert!(note.strip_prefix("say:").map_or_else(|| answers::find(note).is_some(), |line| !said(line).is_empty()), "{note}");
            }
        }
        for table in facts::chips().values().filter(|table| table.contains_key("called")) {
            assert!(table.contains_key("title") && ["processor", "wifi", "bluetooth", "os", "supply", "age"].iter().all(|key| table.contains_key(*key)), "{table:?}");
        }
    }
}
