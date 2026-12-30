//! The lessons: what Lia says, what is in the editor while she says it, and what the
//! student does.
//!
//! A lesson is a file of words, not code of the application: `lessons/*/*.toml`. It has
//! steps. In a step Lia says one thing; a program may be put in the editor and some of
//! its lines lit; the student may be asked to do something, and the application sees
//! whether it was done (a build that passes, a build that fails on purpose, a word that is
//! now in the sketch, an answer picked).
//!
//! The shape follows what research on teaching programming found to work
//! (`docs/RESEARCH.md`, section 9): read a working program before writing one, predict,
//! run, change one thing, with each group of lines named for what it is for; one idea a
//! step, at the student's pace; the words next to the thing they are about.
//!
//! `lessons/shelves.toml` is the whole course: every shelf, and on each the lessons that
//! are still to be written, by title. The application shows those as what is coming, and
//! says that they are not there yet.
//!
//! Nothing in a lesson is taken on trust. `liyab-check lessons` builds every program of
//! every lesson for a board, and a program that is wrong on purpose has to fail with an
//! error that Lia can explain.

use crate::boards::{Board, Family};
use crate::data::Files;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, Deserialize)]
pub struct Quiz {
    pub ask: String,
    pub choices: Vec<String>,
    /// Which choice is right, counted from zero.
    pub right: usize,
    /// Said once it is answered.
    pub why: String,
}

/// What the application looks for before it ticks a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Check {
    /// A build passed since the step was shown.
    Builds,
    /// A build failed since the step was shown: the error is the lesson.
    Fails,
    /// The sketch now has this text in it.
    Has(String),
    /// A program with this text in it was built: the change was made, and verified.
    Built(String),
    /// A program was uploaded since the step was shown.
    Uploaded,
    /// The student did a thing in the window that the application can see, in the words
    /// of `DOINGS`: opened a list (`did:rail examples`), brought a tab forward
    /// (`did:tab serial`, `did:side ask`), stepped the simulator as far as an operation
    /// counted from zero (`did:stepped 9`), asked Lia something (`did:asked`), looked
    /// inside a word (`did:peeked`) or went to where one is written (`did:went`), opened
    /// a menu at the top (`did:menu tools`), did a line of a menu by its name
    /// (`did:chose comment`), or marked a line for the simulator to stop at
    /// (`did:stops`, or `did:stops 14` for that very line).
    Did(String),
}

/// What a step can ask a student to do in the window itself, by its first word. Research
/// on tutorials inside a tool finds that doing the thing teaches more than being shown it
/// (`docs/RESEARCH.md`, section 14).
pub const DOINGS: &[&str] = &["rail", "tab", "side", "stepped", "asked", "peeked", "went", "menu", "chose", "stops"];

/// The menus at the top of the window, as a step names them in `did:menu`.
pub const MENUS: &[&str] = &["file", "edit", "sketch", "tools", "help"];

#[derive(Clone, Debug, Deserialize)]
pub struct Step {
    /// What Lia says.
    pub say: String,
    /// The program to put in the editor, by its name in this lesson.
    #[serde(default)]
    pub code: Option<String>,
    /// The first and the last line to light, counted from one.
    #[serde(default)]
    pub focus: Option<[usize; 2]>,
    /// The words in the lit lines that the step is about, as the program writes them:
    /// `mark = ["connect_async", "Err"]`. They are marked in the editor, so that the eye
    /// goes to the very word and not only to its line. A step that names none has them
    /// found for it: the words of its lit lines that Lia says (`Step::marks`).
    #[serde(default)]
    pub mark: Option<Vec<String>>,
    /// What the student is asked to do.
    #[serde(default, rename = "do")]
    pub task: Option<String>,
    /// How the application sees that it was done: `builds`, `fails`, `uploaded`, `has:text`,
    /// `built:text`, or `did:` and a thing done in the window, as `did:rail examples`.
    #[serde(default)]
    pub check: Option<String>,
    /// The part of the window the light goes to while Lia says the step: `verify`,
    /// `tab.serial`, `rail.libraries`. The window has the list of the names, and a test
    /// there holds every lesson to it.
    #[serde(default)]
    pub show: Option<String>,
    /// What the step does itself, in the words of a script: `rail libraries; library
    /// Servo`. The pointer goes to each control and presses it, and then the thing
    /// happens. A step may open lists and tabs, step the simulator and let a board be
    /// heard. It never builds, uploads or types.
    #[serde(default)]
    pub act: Option<String>,
    /// The key that does what the step is about, shown as a key beside the part.
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub quiz: Option<Quiz>,
}

/// Words that are in nearly every sentence and are words of a program too: `for`, `in`,
/// `on`, `new`. Where Lia says one of them it is nearly always the English word, so it is
/// not taken for the word of the program. A step that is about one of them names it in
/// `mark`.
const SAID_ANYWAY: &[&str] = &[
    "a", "an", "and", "as", "at", "be", "by", "do", "else", "for", "if", "in", "is", "it", "let", "no",
    "not", "of", "off", "on", "or", "out", "so", "the", "to", "up", "use", "new", "one", "two", "set",
    "get", "end", "all", "any", "some", "true", "false", "return", "break", "continue", "self", "type",
    "move", "where", "while", "then", "this", "that", "with", "from", "into", "has", "have", "can",
    "will", "was", "its", "i", "now", "here", "there", "line", "first", "last", "next", "same", "more",
    "each", "every", "name", "value", "time", "once", "start", "read", "write", "wait", "main",
];
/// A step marks no more words than this by itself: with more than a few marked, none of
/// them stands out.
const MARKS_AT_MOST: usize = 5;

/// The words of a stretch of a program: each with where it begins, in bytes from the
/// start of the stretch. Comments and what is between quotes are passed over.
fn words_of(code: &str) -> Vec<(usize, &str)> {
    let bytes = code.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    let wordy = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    while at < bytes.len() {
        let byte = bytes[at];
        if byte == b'/' && bytes.get(at + 1) == Some(&b'/') {
            // A comment runs to the end of its line.
            while at < bytes.len() && bytes[at] != b'\n' {
                at += 1;
            }
        } else if byte == b'"' {
            at += 1;
            while at < bytes.len() && bytes[at] != b'"' {
                at += if bytes[at] == b'\\' { 2 } else { 1 };
            }
            at += 1;
        } else if wordy(byte) {
            let from = at;
            while at < bytes.len() && wordy(bytes[at]) {
                at += 1;
            }
            found.push((from, &code[from..at]));
        } else {
            at += 1;
        }
    }
    found
}

/// Whether a text says a word as a word of its own: `on` is not said by `connection`.
fn says_the_word(text: &str, word: &str) -> bool {
    let wordy = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        !before.is_some_and(wordy) && !after.is_some_and(wordy)
    })
}

impl Step {
    /// The words of a program that this step is about: where each begins and ends, in
    /// bytes, in the order they stand. They are within the lines the step lights.
    ///
    /// A step that names its words in `mark` has those, each where it first stands in
    /// the lit lines. Any other step has the words of its lit lines that Lia says, each
    /// where it first stands: she says `connect_async`, and the program says it on a lit
    /// line, so that is the word to look at. Words that are English as much as Rust are
    /// left out, and so is everything when the lines hold more such words than a few.
    pub fn marks(&self, program: &str) -> Vec<(usize, usize)> {
        let Some([first, last]) = self.focus else {
            return Vec::new();
        };
        // Where the lit lines begin and end in the program.
        let mut from = program.len();
        let mut to = program.len();
        let mut at = 0;
        for (index, line) in program.split_inclusive('\n').enumerate() {
            if index + 1 == first {
                from = at;
            }
            at += line.len();
            if index + 1 == last {
                to = at;
            }
        }
        if from >= to {
            return Vec::new();
        }
        let lit = &program[from..to];
        let mut marks: Vec<(usize, usize)> = match &self.mark {
            Some(named) => named
                .iter()
                .filter(|text| !text.is_empty())
                .filter_map(|text| lit.find(text.as_str()).map(|at| (from + at, from + at + text.len())))
                .collect(),
            None => {
                let mut seen: Vec<&str> = Vec::new();
                let mut marks = Vec::new();
                for (at, word) in words_of(lit) {
                    let small = word.to_ascii_lowercase();
                    if seen.contains(&word) || SAID_ANYWAY.contains(&small.as_str()) {
                        continue;
                    }
                    seen.push(word);
                    if says_the_word(&self.say, word) {
                        marks.push((from + at, from + at + word.len()));
                    }
                }
                if marks.len() > MARKS_AT_MOST {
                    // More than a few: those that could only be words of a program are
                    // kept before those that are English too, and the longer before the
                    // shorter.
                    let of_a_program = |word: &str| {
                        word.contains('_')
                            || word.bytes().any(|byte| byte.is_ascii_digit())
                            || word.bytes().skip(1).any(|byte| byte.is_ascii_uppercase())
                    };
                    marks.sort_by_key(|(start, end)| {
                        let word = &program[*start..*end];
                        (!of_a_program(word), std::cmp::Reverse(word.len()), *start)
                    });
                    marks.truncate(MARKS_AT_MOST);
                }
                marks
            }
        };
        marks.sort();
        // Two that overlap are one.
        let mut joined: Vec<(usize, usize)> = Vec::new();
        for (start, end) in marks {
            match joined.last_mut() {
                Some(before) if start <= before.1 => before.1 = before.1.max(end),
                _ => joined.push((start, end)),
            }
        }
        joined
    }

    pub fn checked_by(&self) -> Option<Check> {
        let text = self.check.as_deref()?;
        Some(match text {
            "builds" => Check::Builds,
            "fails" => Check::Fails,
            "uploaded" => Check::Uploaded,
            other => {
                if let Some(text) = other.strip_prefix("built:") {
                    Check::Built(text.to_string())
                } else if let Some(what) = other.strip_prefix("did:") {
                    // Only what the window can see is a thing to ask for.
                    let (doing, rest) = what.split_once(' ').unwrap_or((what, ""));
                    let known = DOINGS.contains(&doing)
                        && match doing {
                            "stepped" => rest.parse::<usize>().is_ok(),
                            "menu" => MENUS.contains(&rest),
                            // The application knows its own lines: a test there holds
                            // every lesson to them.
                            "chose" => !rest.is_empty(),
                            "stops" => rest.is_empty() || rest.parse::<usize>().is_ok(),
                            _ => true,
                        };
                    if !known {
                        return None;
                    }
                    Check::Did(what.to_string())
                } else {
                    Check::Has(other.strip_prefix("has:")?.to_string())
                }
            }
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub shelf: String,
    pub minutes: u32,
    /// What it is about, in a sentence, for the card.
    pub about: String,
    /// What it draws on. Nothing is copied from these: they give the order and the facts.
    pub sources: Vec<String>,
    /// The families of chips it is written for: `esp`, `rp`, or `any` when it has no program.
    pub families: Vec<String>,
    #[serde(rename = "step")]
    pub steps: Vec<Step>,
    /// The programs of the lesson: by name, then by family. A program under `kit` is
    /// written with the Liyab kit, and is the same for every family that has the kit.
    #[serde(default)]
    pub code: BTreeMap<String, BTreeMap<String, String>>,
    /// The files that go with a program of the lesson: by its name, then by their own, as they
    /// would lie in the data folder of a sketch (`data`).
    #[serde(default)]
    pub files: BTreeMap<String, BTreeMap<String, String>>,
}

impl Lesson {
    /// A guided concept workshop, with a worked example and a prediction quiz.
    /// These are study material, not a claim of hardware or uploader support.
    pub fn is_workshop(&self) -> bool {
        self.id.starts_with("lab-")
    }

    /// The name of the program that belongs in the editor at a step, counted from zero:
    /// the one that step names, or the last one named before it. None when the lesson
    /// has not named a program yet.
    pub fn program_at(&self, step: usize) -> Option<&str> {
        self.steps
            .iter()
            .take(step.saturating_add(1))
            .rev()
            .find_map(|step| step.code.as_deref())
    }

    pub fn fits(&self, family: Family) -> bool {
        self.families
            .iter()
            .any(|name| name == "any" || name == family.key())
    }

    /// A program of the lesson for a board, with the board's pins put in. A program
    /// written as `@blink` is the example of that name.
    pub fn code_for(&self, name: &str, board: &Board) -> Option<String> {
        let by_family = self.code.get(name)?;
        let text = by_family
            .get(board.family.key())
            .or_else(|| by_family.get("kit"))?;
        match text.strip_prefix('@') {
            Some(example) => crate::examples::find(board.family, example.trim())
                .map(|example| example.for_board(board)),
            None => Some(board.fill(text)),
        }
    }

    /// The files that go with a program of the lesson on a board. A program that is an example
    /// has the files of the example.
    pub fn files_of(&self, name: &str, board: &Board) -> Files {
        if let Some(files) = self.files.get(name) {
            return Files::With(files.iter().map(|(name, holds)| (name.clone(), holds.clone())).collect());
        }
        let by_family = self.code.get(name);
        let text = by_family.and_then(|by_family| by_family.get(board.family.key()).or_else(|| by_family.get("kit")));
        text.and_then(|text| text.strip_prefix('@'))
            .map_or(Files::None, |example| crate::examples::files_of(board.family, example.trim()))
    }

    /// The names of the programs that are wrong on purpose.
    pub fn meant_to_fail(&self) -> Vec<&str> {
        let mut names = Vec::new();
        let mut current: Option<&str> = None;
        for step in &self.steps {
            if let Some(code) = &step.code {
                current = Some(code);
            }
            if step.checked_by() == Some(Check::Fails) {
                names.extend(current);
            }
        }
        names
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Shelf {
    pub id: String,
    pub title: String,
    pub about: String,
    /// The lessons that are not written yet, by title, in the order they will come.
    #[serde(default)]
    pub planned: Vec<String>,
}

#[derive(Deserialize)]
struct Shelves {
    shelf: Vec<Shelf>,
}

const SHELVES: &str = include_str!("../lessons/shelves.toml");

/// Every lesson file. A new lesson is one more line here.
const FILES: &[&str] = &[
    include_str!("../lessons/start/01-what-liyab-is.toml"),
    include_str!("../lessons/start/02-first-light.toml"),
    include_str!("../lessons/start/03-when-it-goes-red.toml"),
    include_str!("../lessons/start/04-the-chip-talks-back.toml"),
    include_str!("../lessons/start/05-the-long-way.toml"),
    include_str!("../lessons/window/01-the-bar-at-the-top.toml"),
    include_str!("../lessons/window/02-the-lists.toml"),
    include_str!("../lessons/window/03-the-editor.toml"),
    include_str!("../lessons/window/04-what-a-build-says.toml"),
    include_str!("../lessons/window/05-the-serial-monitor.toml"),
    include_str!("../lessons/window/06-step-through.toml"),
    include_str!("../lessons/window/07-finding-a-mistake.toml"),
    include_str!("../lessons/window/08-lia-and-ask.toml"),
    include_str!("../lessons/window/09-the-board-tab.toml"),
    include_str!("../lessons/window/10-the-libraries-list.toml"),
    include_str!("../lessons/window/11-your-sketches.toml"),
    include_str!("../lessons/window/12-tools-and-keys.toml"),
    include_str!("../lessons/window/13-getting-a-program-onto-a-board.toml"),
    include_str!("../lessons/window/14-looking-inside-a-word.toml"),
    include_str!("../lessons/window/15-the-menus.toml"),
    include_str!("../lessons/window/16-the-tools-menu.toml"),
    include_str!("../lessons/window/17-the-edit-menu.toml"),
    include_str!("../lessons/window/18-the-right-button.toml"),
    include_str!("../lessons/window/19-debug-mode.toml"),
    include_str!("../lessons/window/20-words-that-are-offered.toml"),
    include_str!("../lessons/window/21-files-beside-the-sketch.toml"),
    include_str!("../lessons/libraries/01-one-line-at-the-top.toml"),
    include_str!("../lessons/libraries/02-the-board.toml"),
    include_str!("../lessons/libraries/03-the-light.toml"),
    include_str!("../lessons/libraries/04-the-button.toml"),
    include_str!("../lessons/libraries/05-pins-by-number.toml"),
    include_str!("../lessons/libraries/06-analog-input.toml"),
    include_str!("../lessons/libraries/07-time-and-printing.toml"),
    include_str!("../lessons/libraries/08-a-sensor-in-three-lines.toml"),
    include_str!("../lessons/libraries/09-many-parts-one-bus.toml"),
    include_str!("../lessons/libraries/10-the-sensors.toml"),
    include_str!("../lessons/libraries/11-displays-sound-and-motion.toml"),
    include_str!("../lessons/libraries/12-what-the-kit-does-for-you.toml"),
    include_str!("../lessons/libraries/13-a-part-of-your-own.toml"),
    include_str!("../lessons/libraries/14-every-so-often.toml"),
    include_str!("../lessons/libraries/15-the-board-listens.toml"),
    include_str!("../lessons/libraries/16-part-of-the-time.toml"),
    include_str!("../lessons/libraries/17-a-part-that-talks.toml"),
    include_str!("../lessons/libraries/18-a-strip-of-lights.toml"),
    include_str!("../lessons/rust/01-names-for-values.toml"),
    include_str!("../lessons/rust/02-numbers-have-sizes.toml"),
    include_str!("../lessons/rust/03-functions.toml"),
    include_str!("../lessons/rust/04-who-owns-the-pin.toml"),
    include_str!("../lessons/rust/05-lending-the-light.toml"),
    include_str!("../lessons/rust/06-choosing-and-repeating.toml"),
    include_str!("../lessons/rust/07-tuples-and-arrays.toml"),
    include_str!("../lessons/rust/08-slices.toml"),
    include_str!("../lessons/rust/09-text-on-a-chip.toml"),
    include_str!("../lessons/rust/10-structs.toml"),
    include_str!("../lessons/rust/11-methods.toml"),
    include_str!("../lessons/rust/12-enums.toml"),
    include_str!("../lessons/rust/13-match.toml"),
    include_str!("../lessons/rust/14-option.toml"),
    include_str!("../lessons/rust/15-result.toml"),
    include_str!("../lessons/rust/16-traits.toml"),
    include_str!("../lessons/rust/17-generics.toml"),
    include_str!("../lessons/rust/18-closures.toml"),
    include_str!("../lessons/rust/19-iterators.toml"),
    include_str!("../lessons/rust/20-const-and-static.toml"),
    include_str!("../lessons/rust/21-bits.toml"),
    include_str!("../lessons/rust/22-integer-overflow.toml"),
    include_str!("../lessons/rust/23-converting.toml"),
    include_str!("../lessons/rust/24-heapless.toml"),
    include_str!("../lessons/rust/25-shadowing-and-scope.toml"),
    include_str!("../lessons/rust/26-panic.toml"),
    include_str!("../lessons/rust/27-fractions.toml"),
    include_str!("../lessons/chip/01-what-is-inside-the-chip.toml"),
    include_str!("../lessons/chip/02-the-memory-map.toml"),
    include_str!("../lessons/chip/03-a-register-is-a-row-of-switches.toml"),
    include_str!("../lessons/chip/04-one-bit-at-a-time.toml"),
    include_str!("../lessons/chip/05-blink-with-no-hal.toml"),
    include_str!("../lessons/parts/01-measuring-a-voltage.toml"),
    include_str!("../lessons/parts/02-a-knob.toml"),
    include_str!("../lessons/parts/03-reading-a-battery.toml"),
    include_str!("../lessons/parts/04-a-light-sensor.toml"),
    include_str!("../lessons/parts/05-a-thermistor.toml"),
    include_str!("../lessons/parts/06-a-joystick.toml"),
    include_str!("../lessons/parts/07-soil-moisture.toml"),
    include_str!("../lessons/parts/08-a-gas-sensor.toml"),
    include_str!("../lessons/parts/09-an-led-of-your-own.toml"),
    include_str!("../lessons/parts/10-debouncing.toml"),
    include_str!("../lessons/parts/11-a-button-by-interrupt.toml"),
    include_str!("../lessons/parts/12-pwm.toml"),
    include_str!("../lessons/parts/13-fading-an-led.toml"),
    include_str!("../lessons/parts/14-an-rgb-led.toml"),
    include_str!("../lessons/parts/15-a-buzzer.toml"),
    include_str!("../lessons/parts/16-a-servo.toml"),
    include_str!("../lessons/parts/17-a-dc-motor.toml"),
    include_str!("../lessons/parts/18-a-stepper-motor.toml"),
    include_str!("../lessons/parts/19-a-relay.toml"),
    include_str!("../lessons/parts/20-a-motion-sensor.toml"),
    include_str!("../lessons/parts/21-distance-by-sound.toml"),
    include_str!("../lessons/parts/22-a-rotary-encoder.toml"),
    include_str!("../lessons/parts/23-switches-of-other-kinds.toml"),
    include_str!("../lessons/parts/24-modules-with-a-threshold.toml"),
    include_str!("../lessons/parts/25-a-dht22.toml"),
    include_str!("../lessons/parts/26-a-four-digit-display.toml"),
    include_str!("../lessons/parts/27-a-shift-register.toml"),
    include_str!("../lessons/parts/28-a-keypad.toml"),
    include_str!("../lessons/parts/29-one-wire.toml"),
    include_str!("../lessons/parts/30-a-load-cell.toml"),
    include_str!("../lessons/parts/31-an-infrared-remote.toml"),
    include_str!("../lessons/parts/32-i2c.toml"),
    include_str!("../lessons/parts/33-scanning-the-bus.toml"),
    include_str!("../lessons/parts/34-reading-a-register.toml"),
    include_str!("../lessons/parts/35-bme280.toml"),
    include_str!("../lessons/parts/36-aht20.toml"),
    include_str!("../lessons/parts/37-mpu6050.toml"),
    include_str!("../lessons/parts/38-a-real-time-clock.toml"),
    include_str!("../lessons/parts/39-an-oled-display.toml"),
    include_str!("../lessons/parts/40-drawing-on-a-display.toml"),
    include_str!("../lessons/parts/41-a-character-lcd.toml"),
    include_str!("../lessons/parts/42-sht31.toml"),
    include_str!("../lessons/parts/43-current-and-power.toml"),
    include_str!("../lessons/parts/44-a-finer-converter.toml"),
    include_str!("../lessons/parts/45-more-pins.toml"),
    include_str!("../lessons/parts/46-a-color-sensor.toml"),
    include_str!("../lessons/parts/47-a-compass.toml"),
    include_str!("../lessons/parts/48-a-thermometer-that-does-not-touch.toml"),
    include_str!("../lessons/parts/49-memory-that-survives.toml"),
    include_str!("../lessons/parts/50-carbon-dioxide.toml"),
    include_str!("../lessons/parts/51-spi.toml"),
    include_str!("../lessons/parts/52-spi-loopback.toml"),
    include_str!("../lessons/parts/53-an-led-matrix.toml"),
    include_str!("../lessons/parts/54-an-rfid-reader.toml"),
    include_str!("../lessons/parts/55-uart.toml"),
    include_str!("../lessons/parts/56-reading-a-line.toml"),
    include_str!("../lessons/parts/57-a-gps-module.toml"),
    include_str!("../lessons/parts/58-dust-in-the-air.toml"),
    include_str!("../lessons/parts/59-question-and-answer.toml"),
    include_str!("../lessons/esp/01-a-button.toml"),
    include_str!("../lessons/esp/02-two-things-at-once.toml"),
    include_str!("../lessons/esp/03-boards-that-talk.toml"),
    include_str!("../lessons/esp/04-joining-wifi.toml"),
    include_str!("../lessons/esp/05-the-esp32-family.toml"),
    include_str!("../lessons/esp/06-pins-that-are-not-free.toml"),
    include_str!("../lessons/esp/07-the-adc-of-an-esp32.toml"),
    include_str!("../lessons/esp/08-scanning-for-networks.toml"),
    include_str!("../lessons/esp/09-dns.toml"),
    include_str!("../lessons/esp/10-tcp-by-hand.toml"),
    include_str!("../lessons/esp/11-http-by-hand.toml"),
    include_str!("../lessons/esp/12-a-web-server.toml"),
    include_str!("../lessons/esp/13-a-light-from-a-phone.toml"),
    include_str!("../lessons/esp/22-a-page-of-its-own.toml"),
    include_str!("../lessons/esp/23-a-live-page.toml"),
    include_str!("../lessons/esp/24-a-setup-page.toml"),
    include_str!("../lessons/esp/14-udp.toml"),
    include_str!("../lessons/esp/15-time-from-the-internet.toml"),
    include_str!("../lessons/esp/16-mqtt.toml"),
    include_str!("../lessons/esp/17-mqtt-a-sensor-that-reports.toml"),
    include_str!("../lessons/esp/18-mqtt-a-light-that-listens.toml"),
    include_str!("../lessons/esp/19-esp-now-to-one-board.toml"),
    include_str!("../lessons/esp/20-esp-now-many-sensors.toml"),
    include_str!("../lessons/esp/21-deep-sleep.toml"),
    include_str!("../lessons/async/01-what-a-future-is.toml"),
    include_str!("../lessons/async/02-timers-and-tickers.toml"),
    include_str!("../lessons/async/03-timeouts.toml"),
    include_str!("../lessons/async/04-channels.toml"),
    include_str!("../lessons/async/05-signals.toml"),
    include_str!("../lessons/async/06-async-pins.toml"),
    include_str!("../lessons/async/07-join-and-select.toml"),
    include_str!("../lessons/async/08-a-mutex-that-waits.toml"),
    include_str!("../lessons/async/09-blocking-in-async.toml"),
    include_str!("../lessons/boards/01-which-chips-rust-can-program.toml"),
    include_str!("../lessons/boards/02-the-rp2040.toml"),
    include_str!("../lessons/boards/03-a-board-that-is-a-drive.toml"),
    include_str!("../lessons/boards/04-one-sketch-two-boards.toml"),
    include_str!("../lessons/boards/05-the-rp2040-without-the-kit.toml"),
    include_str!("../lessons/boards/06-the-stm32.toml"),
];

pub fn shelves() -> &'static [Shelf] {
    static PARSED: OnceLock<Vec<Shelf>> = OnceLock::new();
    PARSED.get_or_init(|| {
        toml::from_str::<Shelves>(SHELVES)
            .expect("lessons/shelves.toml does not read")
            .shelf
    })
}

pub fn all() -> &'static [Lesson] {
    static PARSED: OnceLock<Vec<Lesson>> = OnceLock::new();
    PARSED.get_or_init(|| {
        let mut course: Vec<Lesson> = FILES
            .iter()
            .enumerate()
            .map(|(index, text)| {
                toml::from_str::<Lesson>(text).unwrap_or_else(|error| {
                    panic!("lesson file {} does not read: {error}", index + 1)
                })
            })
            .collect();
        let workshops: Vec<Lesson> = serde_json::from_str(include_str!("../lessons/workshops.json"))
            .expect("lessons/workshops.json must contain valid lessons");
        course.extend(workshops);
        // Stable ordering keeps the original sequence and adds the new work at the end
        // of each shelf. Next must not jump from the last shelf back to the first.
        course.sort_by_key(|item| shelves().iter().position(|s| s.id == item.shelf));
        course
    })
}

pub fn find(id: &str) -> Option<&'static Lesson> {
    all().iter().find(|lesson| lesson.id == id)
}

pub fn on_shelf(shelf: &str) -> impl Iterator<Item = &'static Lesson> + '_ {
    all().iter().filter(move |lesson| lesson.shelf == shelf)
}

/// The lesson after this one: the next on its shelf, then the first of the next shelf.
pub fn after(id: &str) -> Option<&'static Lesson> {
    let at = all().iter().position(|lesson| lesson.id == id)?;
    all().get(at + 1)
}

/// How many lessons are written, and how many the course will have.
pub fn count() -> (usize, usize) {
    let planned: usize = shelves().iter().map(|shelf| shelf.planned.len()).sum();
    (all().len(), all().len() + planned)
}

/// The course as a document: `docs/CURRICULUM.md` is written from this, so that the
/// document and the application cannot say different things.
pub fn as_document() -> String {
    let (written, total) = count();
    let mut out = String::new();
    out.push_str("# The course: every shelf, what is written and what is still to come\n\n");
    out.push_str("Written by `liyab-check curriculum` from `crates/liyab-core/lessons/`. Do not edit it by hand: change\n");
    out.push_str("`shelves.toml` or a lesson file and run the tool again.\n\n");
    out.push_str(&format!(
        "**{written} lessons are written. {total} are planned in all.** Written means authored, not hardware-tested or fully narrated.\nA workshop includes a worked case, quiz, feedback and practice. Its optional model is a small calculation,\nnot an implementation of a peripheral. See the verification report for separate build and audio evidence.\n\n"
    ));
    out.push_str(
        "Where the order and the subjects come from is in `docs/RESEARCH.md`, section 10.\n\n",
    );
    out.push_str("| Shelf | Written | Still to come |\n|---|---|---|\n");
    for shelf in shelves() {
        out.push_str(&format!(
            "| {} | {} | {} |\n",
            shelf.title,
            on_shelf(&shelf.id).count(),
            shelf.planned.len()
        ));
    }
    for shelf in shelves() {
        out.push_str(&format!("\n## {}\n\n{}\n\n", shelf.title, shelf.about));
        for lesson in on_shelf(&shelf.id) {
            out.push_str(&format!(
                "- **{}** ({} min, {}). {} *Draws on: {}.*\n",
                lesson.title,
                lesson.minutes,
                if !lesson.is_workshop() { "lesson" } else if lesson.code.is_empty() { "workshop" } else { "workshop with Rust model" },
                lesson.about,
                lesson.sources.join("; ")
            ));
        }
        for title in &shelf.planned {
            out.push_str(&format!("- {title}\n"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_reads_and_stands_on_a_shelf_that_exists() {
        let shelves: Vec<&str> = shelves().iter().map(|shelf| shelf.id.as_str()).collect();
        assert!(shelves.len() >= 8);
        for lesson in all() {
            assert!(
                shelves.contains(&lesson.shelf.as_str()),
                "{} is on the shelf '{}', which is not there",
                lesson.id,
                lesson.shelf
            );
        }
    }

    #[test]
    fn no_two_lessons_share_a_name() {
        let mut ids: Vec<&str> = all().iter().map(|lesson| lesson.id.as_str()).collect();
        ids.sort_unstable();
        let count = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), count);
    }

    #[test]
    fn a_lesson_says_what_it_draws_on_and_how_long_it_is() {
        for lesson in all() {
            assert!(!lesson.sources.is_empty(), "{} names no source", lesson.id);
            assert!((2..=20).contains(&lesson.minutes), "{}", lesson.id);
            assert!(
                lesson.about.ends_with('.'),
                "{}: what it is about should be a sentence",
                lesson.id
            );
            assert!(
                (4..=16).contains(&lesson.steps.len()),
                "{} has {} steps",
                lesson.id,
                lesson.steps.len()
            );
        }
    }

    #[test]
    fn a_step_says_one_thing_in_sentences_a_beginner_can_read() {
        for lesson in all() {
            for (index, step) in lesson.steps.iter().enumerate() {
                let place = format!("{} step {}", lesson.id, index + 1);
                let length = step.say.chars().count();
                assert!(
                    (40..=460).contains(&length),
                    "{place} is {length} letters long"
                );
                assert!(
                    step.say.ends_with(['.', '?', '!']),
                    "{place} does not end as a sentence"
                );
                assert!(!step.say.contains('\u{2014}'), "{place} has a long dash");
                for jargon in ["trait bound", "borrow checker", "monomorph", "zero-cost"] {
                    assert!(!step.say.contains(jargon), "{place} says '{jargon}'");
                }
            }
        }
    }

    #[test]
    fn a_program_a_step_names_is_there_and_its_lit_lines_exist() {
        // One board of each family that lessons are written for.
        for id in ["esp32-c3-supermini", "rp2040-zero"] {
        let board = crate::boards::find(id).unwrap();
        for lesson in all().iter().filter(|lesson| lesson.fits(board.family)) {
            let mut lines = 0;
            for (index, step) in lesson.steps.iter().enumerate() {
                let place = format!("{} step {}", lesson.id, index + 1);
                if let Some(name) = &step.code {
                    let code = lesson.code_for(name, board).unwrap_or_else(|| {
                        panic!("{place} names the program '{name}', which is not there")
                    });
                    assert_eq!(crate::boards::gap_in(&code), None, "{place}: the program still has a gap");
                    lines = code.lines().count();
                }
                if let Some([first, last]) = step.focus {
                    assert!(
                        lines > 0,
                        "{place} lights lines before any program is shown"
                    );
                    assert!(
                        first >= 1 && first <= last && last <= lines,
                        "{place} lights lines {first} to {last} of {lines}"
                    );
                }
            }
        }
        }
    }

    #[test]
    fn the_words_a_step_is_about_are_marked_in_its_lit_lines() {
        let step = |say: &str, focus: [usize; 2], mark: Option<Vec<&str>>| Step {
            say: say.to_string(),
            code: None,
            focus: Some(focus),
            mark: mark.map(|words| words.into_iter().map(str::to_string).collect()),
            task: None,
            check: None,
            show: None,
            act: None,
            key: None,
            quiz: None,
        };
        let program = "use liyab::prelude::*;\nfn main() -> ! {\n    let mut board = Board::start(); // start it\n    loop {\n        board.led.toggle();\n        wait_ms(500);\n        println!(\"on the board\");\n    }\n}\n";
        let words = |step: &Step| -> Vec<&str> {
            step.marks(program).into_iter().map(|(from, to)| &program[from..to]).collect()
        };
        // What she says, where the lit lines say it: toggle and wait_ms, each once.
        let said = step("toggle changes the light, and wait_ms waits. The loop goes on for ever.", [4, 6], None);
        assert_eq!(words(&said), ["loop", "toggle", "wait_ms"]);
        // A word that is English as much as Rust is not taken for the program's: `on`
        // is said here, and `for`, and neither is marked. Nor is what stands in a comment
        // or between quotes: `start` in the comment, `board` in the text that is printed.
        let plain = step("The board is started on the first line, for good. Start it once.", [3, 7], None);
        assert_eq!(words(&plain), ["board"]);
        assert_eq!(program[plain.marks(program)[0].0..].lines().next().unwrap(), "board = Board::start(); // start it");
        // A word is marked where it is a word: `led` is not marked inside `toggled`.
        assert!(says_the_word("the led is lit", "led") && !says_the_word("it toggled", "led"));
        // What a step names is marked as it names it, a mark of several words too, and
        // nothing else is.
        let named = step("The board is started here, with its light.", [3, 3], Some(vec!["Board::start()", "mut"]));
        assert_eq!(words(&named), ["mut", "Board::start()"]);
        // An empty list says: mark nothing in this step.
        assert!(words(&step("toggle and wait_ms", [4, 6], Some(vec![]))).is_empty());
        // Out of the lit lines nothing is marked, and a step without lit lines marks nothing.
        assert!(words(&step("wait_ms waits.", [1, 2], None)).is_empty());
        let mut unlit = step("wait_ms waits.", [4, 6], None);
        unlit.focus = None;
        assert!(unlit.marks(program).is_empty());
        // More than a few: the words that could only be a program's are kept.
        let many = step("loop, board, led, toggle, wait_ms, println, main and Board are all said.", [1, 8], None);
        let kept = words(&many);
        assert_eq!(kept.len(), MARKS_AT_MOST);
        assert!(kept.contains(&"wait_ms") && kept.contains(&"println"), "{kept:?}");

        // In the lessons themselves: what a step names is there to be marked, on every
        // family the lesson has a program for.
        for lesson in all() {
            for (index, step) in lesson.steps.iter().enumerate() {
                let Some(named) = &step.mark else { continue };
                let which = format!("{}, step {}", lesson.id, index + 1);
                assert!(step.focus.is_some(), "{which} marks words and lights no lines");
                let program = lesson.program_at(index).unwrap_or_else(|| panic!("{which} has no program"));
                let mut checked = 0;
                for board in crate::boards::all() {
                    if !lesson.fits(board.family) {
                        continue;
                    }
                    let Some(text) = lesson.code_for(program, board) else { continue };
                    assert_eq!(step.marks(&text).len(), named.len(), "{which} on the {}: {named:?}", board.name);
                    checked += 1;
                }
                assert!(checked > 0, "{which}: no board has its program");
            }
        }
    }

    #[test]
    fn a_lesson_with_the_kit_is_the_same_program_on_every_family() {
        let small = crate::boards::find("esp32-c3-supermini").unwrap();
        let zero = crate::boards::find("rp2040-zero").unwrap();
        let short = find("first-light").unwrap();
        assert!(short.fits(small.family) && short.fits(zero.family));
        let on_esp = short.code_for("blink", small).unwrap();
        let on_rp = short.code_for("blink", zero).unwrap();
        assert!(on_esp.contains("use liyab::prelude::*;"));
        // The program is the same. Only the name of the board in its note differs.
        assert_eq!(
            on_esp.replace(small.name, "the board"),
            on_rp.replace(zero.name, "the board")
        );
        // A lesson for one family alone is not offered to another.
        let drive = find("a-board-that-is-a-drive").unwrap();
        assert!(drive.fits(zero.family) && !drive.fits(small.family));
        assert!(drive.code_for("blink", zero).is_some());
    }

    #[test]
    fn what_a_student_is_asked_to_do_can_be_seen_to_be_done() {
        for lesson in all() {
            for (index, step) in lesson.steps.iter().enumerate() {
                let place = format!("{} step {}", lesson.id, index + 1);
                if step.check.is_some() {
                    assert!(
                        step.checked_by().is_some(),
                        "{place}: '{}' is not a check",
                        step.check.as_deref().unwrap()
                    );
                    assert!(
                        step.task.is_some(),
                        "{place} checks something it did not ask for"
                    );
                }
                // A task that says to verify is done once something was built, and not
                // as soon as the words are in the editor.
                if let (Some(task), Some(Check::Has(_))) = (&step.task, step.checked_by()) {
                    assert!(
                        !task.to_lowercase().contains("verify"),
                        "{place} asks for a build and looks only at the text"
                    );
                }
                if let Some(quiz) = &step.quiz {
                    assert!((2..=4).contains(&quiz.choices.len()), "{place}");
                    assert!(quiz.right < quiz.choices.len(), "{place}");
                    assert!(quiz.why.ends_with('.'), "{place}");
                }
            }
        }
    }

    #[test]
    fn a_check_is_read_from_its_word() {
        let asked = |check: &str| Step {
            say: String::new(),
            code: None,
            focus: None,
            mark: None,
            task: None,
            check: Some(check.to_string()),
            show: None,
            act: None,
            key: None,
            quiz: None,
        };
        assert_eq!(asked("builds").checked_by(), Some(Check::Builds));
        assert_eq!(asked("fails").checked_by(), Some(Check::Fails));
        assert_eq!(asked("uploaded").checked_by(), Some(Check::Uploaded));
        assert_eq!(
            asked("has:let mut").checked_by(),
            Some(Check::Has("let mut".to_string()))
        );
        assert_eq!(
            asked("built:delay_millis(100)").checked_by(),
            Some(Check::Built("delay_millis(100)".to_string()))
        );
        assert_eq!(asked("something else").checked_by(), None);
        // A thing done in the window: one of the doings the window can see.
        assert_eq!(
            asked("did:rail examples").checked_by(),
            Some(Check::Did("rail examples".to_string()))
        );
        assert_eq!(asked("did:stepped 9").checked_by(), Some(Check::Did("stepped 9".to_string())));
        assert_eq!(asked("did:asked").checked_by(), Some(Check::Did("asked".to_string())));
        assert_eq!(asked("did:stepped far").checked_by(), None);
        assert_eq!(asked("did:danced").checked_by(), None);
        // A menu by its name, a line of a menu, a line to stop at.
        assert_eq!(asked("did:menu tools").checked_by(), Some(Check::Did("menu tools".to_string())));
        assert_eq!(asked("did:menu window").checked_by(), None);
        assert_eq!(asked("did:chose comment").checked_by(), Some(Check::Did("chose comment".to_string())));
        assert_eq!(asked("did:chose").checked_by(), None);
        assert_eq!(asked("did:stops").checked_by(), Some(Check::Did("stops".to_string())));
        assert_eq!(asked("did:stops 14").checked_by(), Some(Check::Did("stops 14".to_string())));
        assert_eq!(asked("did:stops here").checked_by(), None);
    }

    #[test]
    fn the_lessons_on_the_window_ask_the_student_to_do_some_of_it() {
        let mut asked = 0;
        for lesson in on_shelf("window") {
            for step in &lesson.steps {
                if let Some(Check::Did(what)) = step.checked_by() {
                    asked += 1;
                    // A step that asks for a list to be opened does not open it itself.
                    if let Some(list) = what.strip_prefix("rail ") {
                        let opens_it = step
                            .act
                            .as_deref()
                            .is_some_and(|act| act.contains(&format!("rail {list}")));
                        assert!(!opens_it, "{}: the step does what it asks for", lesson.id);
                    }
                }
            }
        }
        assert!(asked >= 3, "only {asked} steps of the window lessons ask for a thing to be done");
    }

    #[test]
    fn a_step_shows_the_program_named_at_or_before_it() {
        for lesson in all() {
            let mut named: Option<&str> = None;
            for (index, step) in lesson.steps.iter().enumerate() {
                if let Some(code) = &step.code {
                    named = Some(code.as_str());
                }
                assert_eq!(
                    lesson.program_at(index),
                    named,
                    "{} step {}",
                    lesson.id,
                    index + 1
                );
            }
        }
        // A lesson with one program keeps it to the end.
        let red = find("when-it-goes-red").unwrap();
        assert_eq!(red.program_at(red.steps.len() - 1), Some("broken"));
        // One with two programs is on the second by its last step. A step past the end is
        // read as the last step.
        let names = find("names-for-values").unwrap();
        assert_eq!(names.program_at(names.steps.len() - 1), Some("twice"));
        assert_eq!(names.program_at(usize::MAX), Some("twice"));
    }

    #[test]
    fn the_course_keeps_all_the_original_and_workshop_topics() {
        let (written, total) = count();
        let workshops: Vec<_> = all().iter().filter(|l| l.is_workshop()).collect();
        assert_eq!(written, FILES.len() + workshops.len());
        assert!(workshops.len() >= 234 && written >= 401 && total >= written);
        let mut questions = std::collections::BTreeSet::new();
        for lesson in workshops {
            let quiz = lesson.steps.iter().find_map(|s| s.quiz.as_ref()).expect("missing retrieval exercise");
            assert!(questions.insert(&quiz.ask), "repeated question: {}", quiz.ask);
            assert!(lesson.steps.iter().all(|s| s.say.len() >= 40));
        }
        for shelf in shelves() {
            assert!(on_shelf(&shelf.id).next().is_some(), "empty shelf: {}", shelf.id);
        }
        let document = as_document();
        assert!(document.contains(&format!("{written} lessons are written")));
        for shelf in shelves() {
            assert!(shelf.about.ends_with('.'), "{}", shelf.id);
        }
    }

    #[test]
    fn a_title_is_planned_or_written_and_not_both() {
        for shelf in shelves() {
            for lesson in on_shelf(&shelf.id) {
                assert!(
                    !shelf.planned.contains(&lesson.title),
                    "'{}' is written and still listed as planned",
                    lesson.title
                );
            }
        }
    }
}
