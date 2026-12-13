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
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, Deserialize)]
pub struct Quiz {
    pub ask: String,
    pub choices: Vec<String>,
    /// Which choice is right, counted from nought.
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
}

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
    /// What the student is asked to do.
    #[serde(default, rename = "do")]
    pub task: Option<String>,
    /// How the application sees that it was done: `builds`, `fails`, `uploaded`, `has:text`,
    /// `built:text`.
    #[serde(default)]
    pub check: Option<String>,
    /// The part of the window to light: `editor`, `verify`, `upload`, `board`, `output`,
    /// `serial`, `rail`, `lia`.
    #[serde(default)]
    pub show: Option<String>,
    #[serde(default)]
    pub quiz: Option<Quiz>,
}

impl Step {
    pub fn checked_by(&self) -> Option<Check> {
        let text = self.check.as_deref()?;
        Some(match text {
            "builds" => Check::Builds,
            "fails" => Check::Fails,
            "uploaded" => Check::Uploaded,
            other => match other.strip_prefix("built:") {
                Some(text) => Check::Built(text.to_string()),
                None => Check::Has(other.strip_prefix("has:")?.to_string()),
            },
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
}

impl Lesson {
    /// The name of the program that belongs in the editor at a step, counted from nought:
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
    include_str!("../lessons/start/02-your-first-light.toml"),
    include_str!("../lessons/start/03-when-it-goes-red.toml"),
    include_str!("../lessons/start/04-the-chip-talks-back.toml"),
    include_str!("../lessons/start/05-the-short-way.toml"),
    include_str!("../lessons/start/06-pins-by-number.toml"),
    include_str!("../lessons/start/07-what-the-kit-does-for-you.toml"),
    include_str!("../lessons/start/08-a-sensor-in-three-lines.toml"),
    include_str!("../lessons/start/09-many-parts-one-bus.toml"),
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
    include_str!("../lessons/parts/46-a-colour-sensor.toml"),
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
        FILES
            .iter()
            .enumerate()
            .map(|(index, text)| {
                toml::from_str::<Lesson>(text).unwrap_or_else(|error| {
                    panic!("lesson file {} does not read: {error}", index + 1)
                })
            })
            .collect()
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
        "**{written} lessons are written. {total} are planned in all.** A lesson counts as written when its file is\nthere, every program in it builds, and the tests of the lessons pass. The others are titles: they say what\nwill be taught, in the order it will be taught, so that nothing is forgotten.\n\n"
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
                "- **{}** ({} min, written). {} *Draws on: {}.*\n",
                lesson.title,
                lesson.minutes,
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
                    assert!(!code.contains("{{"), "{place}: the program still has a gap");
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
    fn a_lesson_with_the_kit_is_the_same_program_on_every_family() {
        let small = crate::boards::find("esp32-c3-supermini").unwrap();
        let zero = crate::boards::find("rp2040-zero").unwrap();
        let short = find("the-short-way").unwrap();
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
            task: None,
            check: Some(check.to_string()),
            show: None,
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
    fn the_course_is_larger_than_what_is_written_and_says_so() {
        let (written, total) = count();
        assert_eq!(written, FILES.len());
        assert!(total > 250, "the plan has shrunk to {total}");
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
