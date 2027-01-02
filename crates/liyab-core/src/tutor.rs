//! Lia's answers in Ask: what is asked is matched to something she knows, on this computer.
//!
//! She knows her notes (`answers.rs`), every step of every lesson, the Liyab libraries
//! from their own source, the crates on the list, the numbered errors of the compiler,
//! and the boards. And she can look at the sketch that is open: run it in the simulator,
//! find its waits, find the line that names the light.
//!
//! A question is cut into its words, the words are brought to one form (plural and
//! singular, `borrowing` and `borrow`, `&mut` and its name), and the thing whose ways of
//! being asked share the most telling words with it is the answer. A word that few things
//! share tells more than one that many do. The coach also builds kit programs from
//! validated parameters. Only reviewed corpora are used to fit the classifiers. The
//! last monitor proposal may be revised in memory. It is never a training example.
//!
//! Every answer has words she speaks. They are written here and in the notes, and her
//! voice is recorded from them, so what is on the screen is what is heard.

mod about_parts;
mod another_rust;
mod bare;
mod beside;
mod boards_asked;
mod coach;
mod conversation;
mod decide;
mod elsewhere;
mod exercises;
mod facts;
mod formulas;
mod goes_on;
mod heart;
mod in_lessons;
mod in_window;
mod kept;
mod kinds;
mod known;
mod letters;
mod line_by_line;
mod measures;
mod next;
mod pairs;
mod pinouts;
mod pins;
mod projects;
mod requests;
mod small_talk;
mod standing;
mod subjects;
mod sums;
mod syntax;
mod languages;
mod taglish;
mod terms;
mod window;
mod wires;
mod wishes;
mod with_the_library;

#[doc(hidden)]
pub use coach::{corrected_label, inspect_route};
pub use conversation::how_it_goes_on;
#[doc(hidden)]
pub use decide::{leave_itself_out, leave_the_judge_out, study, taught_texts};
pub use in_lessons::InLesson;
pub use kept::Kept;
#[doc(hidden)]
pub use in_lessons::step_texts;

use crate::answers::{self, Manner, Note};
use crate::project::{KIT_BOARD_GROUP, KIT_LIBRARIES, LIBRARIES};
use crate::{
    boards::{self, Board},
    debug, explain, kit_guide, lessons,
    runner::Diagnostic,
    suggest::{self, slips},
};
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

pub use facts::{Row, Sign};
pub use wires::{Carries, Wire};
pub use wishes::strips::Show as OnAStrip;

/// What lies in front of both of them while something is asked.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub board: &'a Board,
    pub source: &'a str,
    pub help: Option<&'a explain::Help>,
    pub problem: Option<&'a Diagnostic>,
    pub lesson: Option<(&'static lessons::Lesson, usize)>,
}

/// An entire, self-contained kit program. This is separate from `more`, which
/// can also be an excerpt, an explainer or an unfinished transport adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Practice {
    pub board_id: &'static str,
    pub code: String,
}

#[derive(Clone, Debug, Default)]
pub struct Answer {
    pub title: String,
    /// What she says: sentences, and the words of her recording when there is one.
    pub text: String,
    /// A sentence or two more that is about this one sketch or board. It is shown under
    /// what she says and is not spoken: it has numbers in it that no recording has.
    pub also: String,
    /// Round 29: what her notebook has on the very question, its title and its words, where a sure note leaves out what the question
    /// turns on. Shown on a page of its own below what she says, and not spoken.
    pub noted: Option<(String, String)>,
    /// Lines of a program, or the words of a part, shown last and never spoken.
    pub more: String,
    /// Round 22: which wire of a part goes where, for the board that is chosen. Drawn as wires.
    pub wires: Vec<Wire>,
    /// Round 22: what a chip has, or the steps of a calculation. Drawn as a small table.
    pub rows: Vec<Row>,
    /// Round 22: the colors of the bands of a resistor. Drawn as one.
    pub bands: Vec<&'static str>,
    /// Round 28: how a strip of colored lights will shine with this program. Drawn as one, and it moves.
    pub on_a_strip: Option<OnAStrip>,
    pub line: Option<usize>,
    pub lesson: Option<&'static str>,
    /// Round 20: the lessons that speak of what was asked, the most probable first, each with the
    /// step it is opened at. Named where no note of hers is a sure answer.
    pub lessons: Vec<InLesson>,
    pub library: Option<usize>,
    /// The Liyab library the answer is about, counted as the Libraries list counts them.
    pub kit: Option<usize>,
    pub simulate: bool,
    pub show_board: bool,
    /// Round 21: the pins of the map the answer is about. The Board tab and the answer light them.
    pub pins: Vec<&'static str>,
    /// The recording of her saying `text`, by its name in the bank.
    pub voice: Option<String>,
    /// How she holds herself while she says it.
    pub manner: Manner,
    /// What could be asked next: what a button says, and the question it asks.
    pub related: Vec<(String, String)>,
    /// Round 25: that this is her best guess, and no answer she is sure of. What else came near stands in `related`.
    pub guess: bool,
    /// Whether the lines of `more` are whole, and can be put into the sketch as they
    /// stand.
    pub put: bool,
    /// A new file is offered only for a complete coach-generated program.
    pub practice: Option<Practice>,
    /// Round 30: a whole program for it in the Examples list, by its name there. A press opens it.
    pub example: Option<&'static str>,
    /// Round 30: lines are what was asked for, so they stand above what she says, and not below the wires.
    pub lines_first: bool,
    /// One change for the student to compare with the preceding proposal.
    pub change: Option<String>,
    /// Numeric settings for the last sensor proposal. No source code or chat history.
    monitor: Option<coach::Monitor>,
    /// At most one typed slot, valid only on the immediately following turn.
    pending: Option<coach::Pending>,
    /// An incomplete ADC conversion can carry only named numeric inputs.
    adc: Option<coach::AdcQuestion>,
    /// Round 25: what was asked, read in full, for the question that comes next.
    asked: String,
    /// Round 25: the question this one was taken to go on from, when it was read together with it.
    pub goes_on_from: Option<String>,
    /// Round 25: what can be asked of the lines of this answer: the words of a button, and the question it asks.
    pub may_be_asked: Vec<(&'static str, &'static str)>,
    /// Round 25: what was spoken of, when this is a thank you or she had nothing to say.
    before: Option<Box<Answer>>,
    /// Round 25: the notes that were said since the subject came up, so that "tell me more" says none twice.
    told: Vec<&'static str>,
}

impl Answer {
    /// True for a monitor proposal or a clarification that can still be corrected.
    pub fn can_revise(&self) -> bool {
        self.monitor.is_some()
    }

    /// A cue for the input field, not a sample value to be silently accepted.
    pub fn clarification_hint(&self) -> Option<&'static str> {
        if let Some(input) = self.adc {
            return Some(input.hint());
        }
        self.pending.map(|slot| match slot {
            coach::Pending::Which(_) => "Choose a timer below",
            coach::Pending::HowLong(_) => "Enter a time with units",
        })
    }

    fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            ..Self::default()
        }
    }

    fn lesson(mut self, id: &'static str) -> Self {
        self.lesson = Some(id);
        self
    }

    fn said_as(mut self, voice: impl Into<String>) -> Self {
        self.voice = Some(voice.into());
        self
    }

    fn in_the_manner(mut self, manner: Manner) -> Self {
        self.manner = manner;
        self
    }
}

/// What she says before something she worked out from the sketch, the board or the
/// lesson that is open. What she worked out is shown under it: it holds line numbers and
/// values, and a recording cannot hold those. Each is recorded under `ask/` and its name.
pub const SAID: &[(&str, &str)] = &[
    ("coach-blink", "Here is the loop with your count and timing. Put it before the main loop if you want the sequence to run only once."),
    ("coach-color", "This is the kit call for your selected color. The three numbers are red, green and blue, in that order."),
    ("coach-format", "Here is the same value in the base you asked for. The print helper changes the digits you see, not the stored number."),
    ("coach-current", "Whole milliamps discard the fractional part. Read microamps directly to keep the smaller steps. A missing reading is different from zero."),
    ("coach-decimal", "The free function changes how a value prints. The method on a reading in tenths gives a decimal number you can calculate with."),
    ("coach-timer", "Use a timer instead of stopping the whole loop. Check the button on every pass and change the light only when the timer is due."),
    ("coach-station", "Give each job its own timer. This loop samples the sensor, updates the light and checks the button without a blocking delay."),
    ("coach-socket", "This example schedules sensor readings for an open WebSocket. The network connection and message transport are separate from the sampling code."),
    ("coach-profile", "This depends on the selected board. Check its hardware before using a code example for a different board."),
    ("coach-clarify", "I need one more detail before I can match that request. I have put the question below rather than filling in a value for you."),
    ("coach-window", "Keep the newest readings in a circle. Replace the oldest one each time. While the buffer fills, divide by the number of readings you actually have."),
    ("coach-low", "This light warns you when the reading drops. It turns on below the lower limit and turns off above the higher limit. Between those limits it keeps its state."),
    ("coach-press", "Watch the raw button level without waiting. Start the clock again whenever it changes. Count one press only after the level has stayed steady."),
    ("coach-phase", "Start with the light on. At each deadline, change phase. Count the flashes as the light turns off, and leave it off after the last one."),
    ("coach-convert", "This calculation maps a raw count to millivolts. Check the range before multiplying. Use a wider integer so the product fits, then round once."),
    ("coach-retime", "I changed when the readings are taken. Keep in mind that the same number of samples now covers a different amount of time."),
    ("coach-reprint", "I changed the reporting timer. The sensor still takes readings at the same rate. A report shows the latest available value."),
    ("coach-resize", "I changed the number of readings in the average. A longer window smooths more noise, but responds more slowly to a sudden change."),
    ("coach-relight", "I changed the light timer. One toggle changes the light once. Two toggles make one complete cycle."),
    ("coach-reband", "I changed the switching limits. Check which side turns the light on. Right at either limit, the last state stays in effect."),
    ("coach-restable", "I changed the time a press must stay steady. A longer time filters more contact bounce, but a quick tap may be missed."),
    ("coach-retry", "I kept your last plan. Tell me which setting to change and give me its new value, with units if it is a time or voltage."),
    ("pin-free", "That one is an ordinary pin: you may read it or drive it. What I know of it stands below, and the Board tab draws where it is."),
    ("pin-careful", "You can use that one, and there is something to know first. It stands below."),
    ("pin-taken", "Leave that one alone. The board needs it for something of its own, and that stands below."),
    ("pin-only-reads", "That one only reads. It can hear a button or a sensor, and it cannot drive anything."),
    ("pin-not-there", "This board does not bring out a pin with that number. The ones you can use stand below."),
    ("pin-where", "Here is where it is, counted with the USB socket at the top."),
    ("pins-to-use", "These are the ones on this board. Begin with the four that the Liyab libraries have a name for."),
    ("pins-to-leave", "These are the ones to be careful with on this board. What each is for stands in the Board tab."),
    ("pin-for-this", "Take what stands below. It is free on this board, and the Liyab libraries have a name for it."),
    ("which-one", "I am not sure which of these you mean. Press the one that comes nearest, or ask it in other words."),
    ("best-guess", "I am not quite sure what you mean, so take this as my best guess. What else came near stands below it."),
    ("what-measures-it", "Each of these can do it, and the usual one for a beginning stands first. Press one, and you get its wires on your board and the lines that read it."),
    ("part-facts", "This is what its sheet says, in short. Makers differ a little, so look at the label of yours as well."),
    ("another-part", "These can stand in its place. Each has its own wires and its own lines: press one, and I show them."),
    ("no-other-part", "I know no other part that does the same. What it needs stands below."),
    ("another-rust", "That sounds like the game Rust, or like the rust on iron. I only know Rust, the language. Ask me how something is written in it, or what a part on your board needs."),
    ("another-ide", "That is asked of the Arduino IDE, which is another program, and I know little of its insides. What mostly helps there: start it again, close a second window of it, and take out the library or the board package that came last. Here the sketch is written in Rust, and with that I can help you."),
    ("side-by-side", "Here they stand side by side. Under each you read when to take it."),
    ("to-work-out", "Here is one to work out yourself. Take a sheet of paper, and when you have a number, press the way to it: there each step is shown."),
    ("part-pins", "Here are its pins, and what each one is for. Before you join anything, look which way round you hold it."),
    ("the-kinds", "These are the kinds of it that you meet. Beside each one stands what it is like, and what people take it for."),
    ("board-and-chip", "It is a board, and the small computer is the black chip on it: a microcontroller, with its memory and its pins inside, that runs one program. A microprocessor is only the part that computes, as in a PC."),
    ("stm32-family", "STM32 is a family of chips of STMicroelectronics: small computers with 32 bits and an ARM core, some slow and thrifty, some very fast. They sit in printers, drones and machines. Students mostly buy one of two boards with such a chip, and Liyab builds for both."),
    ("parts-of-a-board", "Every board has the same parts: the chip in the middle, a regulator that makes its voltage, a crystal for the beat, a plug for USB, often with a second small chip behind it, one or two buttons, a light, and the pins at the edges."),
    ("one-and-the-same", "Those are two names of one thing, or two of one family. This is what there is to know."),
    ("one-of-the-two", "I know only one of the two, so I cannot choose for you. This is what I know of it."),
    ("two-parts", "I have no program ready for these two together, but one for each. Set both up above the loop, give every signal a pin of its own, and then do in one loop what each of them does."),
    ("measured-by-another", "That takes a part that I have no card for. What it is called, and what to look out for, stands below."),
    ("wish-moment", "Here is a program for that. Each time round the loop it asks whether it has just happened, and then does the thing once. What I took for granted stands beside it."),
    ("wish-state", "Here is a program for that. Each time round the loop it asks whether it is so at this moment, and does what goes with it. What I took for granted stands beside it."),
    ("wish-level", "Here is a program for that. It has two limits, one to begin and one to end, so that it does not flicker when the number stands right at the edge. Print the number first, and set the limits to your place."),
    ("wish-time", "Here is a program for that. It does one thing after the other, and waits in between. While it waits it hears no button. For two things at a time take an Every for each."),
    ("wish-reading", "Here is a program for that: read the sensor, show the number, wait a little, and begin again. What I took for granted stands beside it."),
    ("wish-follow", "Here is a program for that. Round after round it reads the one and hands it to the other, so quickly that they seem to move together. What I took for granted stands beside it."),
    ("wish-set", "Here is a program for that. It is told once, and so it stays until you tell it something else. What I took for granted stands beside it."),
    ("wish-strip", "Here is a program for your strip. Every light on it has a number, and what they are told is seen when the program says show. What I took for granted stands beside it."),
    ("wish-count", "Here is a program for that. It counts one at the moment it begins, and not again for as long as it lasts. After a reset it begins at zero."),
    ("wish-hour", "Here is a program for that. A clock with a coin cell tells the time, and the program looks at it again and again. What is to be done is done once, when the minute begins."),
    ("wish-sleep", "Here is a program for that. The board does its work, sleeps, and begins again at the first line. What was in its variables is gone by then."),
    ("wish-until", "Here is a program for that. It goes round the first loop until it is so, and break leads out of it. What stands below is done after that."),
    ("wish-piece", "Here are the lines for that. They run once when they stand above the loop, and the Serial tab shows what they print. The numbers in them are examples: put your own there."),
    ("in-a-lesson", "I have no note of my own on that, but one of the lessons speaks of it. Press it, and I open it at the step that does."),
    ("the-lessons", "These lessons speak of it. Press one, and I take you through it a step at a time."),
    ("a-sum", "Here is what that comes to. I worked it out myself, and this once I am quite sure."),
    ("a-formula", "I worked that out for you. Each step stands below, so you can put your own numbers in."),
    ("chip-facts", "That stands in the datasheet of the chip. Here is what it says."),
    ("known-1", "I know this one. The answer stands right below."),
    ("known-2", "That is in my notebook. Here is what it says."),
    ("known-3", "Good question. This is the short answer."),
    ("known-4", "I have read about that. Here is the gist of it."),
    ("known-5", "That one I can answer. Have a look."),
    ("known-program", "This is how it goes in Rust. The little program ran on a computer, and what it printed stands with it. In a sketch, take the lines that stand in main."),
    ("board-standing", "The list of boards knows that. Here is how far Liyab is with it today."),
    ("board-pins", "Here are its pins, and what each of them is for. The Board tab draws the board that is chosen at the top."),
    ("chips-beside", "Here they are side by side, so you can see which one has it and which one has more."),
    ("go-further", "There is a lesson on it that goes one step at a time, with the lines lit in the editor. Press Lesson, and I take you through it."),
    ("beside-it", "That is all I have on it. These stand beside it, and one of them may help."),
    ("not-said", "My note on that does not say it. The lesson goes further, and what stands beside it is below."),
    ("its-lines", "Here are lines that use it. Read them once, change one thing at a time, and press Verify."),
    ("the-sketch", "I ran your sketch in my head. Here is what it does first. Press Debug to step through it yourself."),
    ("a-line", "Here is what happens from that line on, as I ran it."),
    ("not-reached", "That line was not reached when I ran the sketch. It may be in a branch that was not taken, or it may not be a line that does something."),
    ("cannot-run", "I cannot run this sketch in my head, so I cannot step through it. What stands in the way is written below."),
    ("a-step", "Here is what happens at this step, and where the program goes next."),
    ("a-hint", "Here is what this step asks of you."),
    ("the-timing", "Here are the waits in your sketch. A smaller number is a shorter wait, and a faster blink. Change one, then press Verify."),
    ("no-timing", "I did not find a wait in this sketch. In a blink, the waits after the light changes set how fast it blinks: shorter waits, faster blinking."),
    ("an-error", "Here is what that error means, and the first thing to try."),
    ("verify-first", "Press Verify first, then ask me about the first error. You can also give me the number of an error, such as E0382."),
    ("no-code", "I do not have that error number in my notes. Look at the first error in the Problems tab: the compiler says there what it found and where."),
    ("words-of-the-makers", "I have no plain words of my own for this number yet. Below is what the makers of Rust say of it, in their words."),
    ("an-old-number", "The compiler of today does not write this number any more. Below is what the makers of Rust said of it."),
    ("no-led", "I have no light written down for this board, so I cannot say which pin it is on. The Board tab shows what I know of its pins."),
    ("a-near-word", "That word is written another way in the Liyab libraries. Here is the one I think you meant, how it is written, and what it does."),
    ("unknown", "I have no note on that yet, and I would rather say so than guess. Here is what I know that is nearest to it."),
    ("nothing-near", "I have no note on that yet, and I would rather say so than guess. Ask me about a word of Rust, a part, an error by its number, or your own sketch."),
    // Round 25: what is wanted of the answer before.
    ("plainer", "Then slower, and one thing at a time. Which of these words is new to you? Press it, and we begin there."),
    ("plainer-with-lesson", "Then slower, and one thing at a time. Which of these words is new to you? Press it, and we begin there. Or press Lesson: it goes step by step."),
    ("in-short", "In one sentence, it is this."),
    ("whole-sketch", "Here is all of it in one sketch. Press New sketch, look at the wires once more, and then press Verify."),
    ("line-by-line", "Here is what each line does, from the top. Read them beside the lines, and change one number to see what it is for."),
    ("one-line", "Here is what that line does."),
    ("in-there", "That is in what I told you just now. It is this sentence."),
    ("other-ways", "There is more than one way. These stand beside it, and one of them may suit you better."),
    ("its-wires", "Here is each wire again, from the leg of the part to the pin of your board. Take the cable out before you plug anything in."),
    ("no-wires", "That needs no wire of yours. It uses the light or the button that is on the board already."),
    ("its-parts", "For that you need what stands below, and a breadboard with a few wires to join them."),
    ("no-parts", "That needs nothing but your board and its cable."),
    ("projects-with-it", "These have it in them. Press one, and I show you what it needs, how it is wired, and its first lines."),
    ("no-lesson", "No lesson of mine speaks of that yet. What stands beside it may help."),
    ("another-pin", "Yes, another pin will do. Change it in the line that names the pin, and move the wire. The free ones of your board stand below."),
    ("faster-now", "Here it is again with shorter waits. The smaller the number, the faster it goes."),
    ("slower-now", "Here it is again with longer waits. The larger the number, the slower it goes."),
    ("which-two", "Between which two? Name them both, as in: I2C or SPI. Then I put them side by side."),
    ("also-there", "Yes, that board does it too. Choose it at the top, and Liyab builds the same lines for it. Only the numbers of the pins differ."),
    ("no-radio-there", "Not that one: it has no radio, so what goes through the air stays with an ESP32. Everything else works on both."),
    ("built-for-it", "Those lines were built for every board on my list before I showed them to you. What I cannot see is your table: press Verify, then Upload, and watch."),
    ("only-english", "I read English so far, and Tagalog or Bisaya mixed with it. Ask me again in a few English words: the part, the pin, and what it should do."),
];

fn said(name: &str) -> &'static str {
    SAID.iter()
        .find(|(key, _)| *key == name)
        .map(|(_, words)| *words)
        .unwrap_or_else(|| panic!("she has no line called {name}"))
}

/// An answer that begins with one of her lines.
fn begun(title: impl Into<String>, name: &str) -> Answer {
    Answer::new(title, said(name)).said_as(format!("ask/{name}"))
}

/// As much of a text as she says in one go: whole sentences, no more than a step of a
/// lesson holds. What is left over is given back to be shown.
fn sayable(text: &str) -> (String, String) {
    const MOST: usize = 460;
    let text = text.trim();
    if text.chars().count() <= MOST {
        return (text.to_string(), String::new());
    }
    let mut end = 0;
    let mut letters = 0;
    for (at, letter) in text.char_indices() {
        letters += 1;
        if letters > MOST {
            break;
        }
        let closes = matches!(letter, '.' | '!' | '?')
            && text[at + letter.len_utf8()..].chars().next().is_none_or(char::is_whitespace);
        if closes {
            end = at + letter.len_utf8();
        }
    }
    if end == 0 {
        // One sentence longer than that: it is shown, and not said.
        return (String::new(), text.to_string());
    }
    (text[..end].trim().to_string(), text[end..].trim().to_string())
}

#[derive(Clone, Copy, Debug)]
enum Intent {
    Led,
    Board,
    Speed,
    Trace,
    Error,
    Crate(usize),
    Step(&'static lessons::Lesson, usize),
    Note(&'static Note),
}

/// What is asked about the sketch and the board that are open. These are answered by
/// looking, so they have no note. Where one of them and a note are asked for in the same
/// words, the one that looks is taken: it knows the pin, the line and the numbers.
const ABOUT_WHAT_IS_OPEN: &[(Intent, &str)] = &[
    (Intent::Led, "led pin|which pin is the led|light pin|pin of the light|pin number of the led|which gpio is the led|led reversed|led backwards|why is the led inverted|led inverted|why led dark|onboard led|built in led|where is the led"),
    (Intent::Board, "my board|this board|which chip is this|pinout|pin map|which board is this|what board|about this board|does this board work"),
    (Intent::Speed, "blink faster|blink slower|blink speed|speed up blinking|change delay|change the speed|change the timing|timing of this|how fast does it blink|slow it down|make it faster|make it slower|blink rate"),
    (Intent::Trace, "this sketch|my sketch|my code|this code|my program|this program|explain code|what does this program do|what does my code do|how this program works|walk through|execution order|where it jumps|trace it"),
    (Intent::Error, "this error|my error|fix this|fix the error|why build fails|why does it not build|what is wrong with this|the red line|current error"),
];

/// Round 16: how near the question must come to one of the questions that the note the
/// router found declares, for that note to answer it, by the cosine of what the encoder makes
/// of the two (`sense.rs`). Fixed from Round 15's development questions before any Round 16
/// question was read (docs/research/round16-guide.md). The question must also be of the same
/// kind as that declared question (`same_kind`).
///
/// Round 18: what she says of the open board and sketch stands by the same bar, against the
/// ways of asking for it. Round 14 had given those a bar of their own, 0.6, and of the nine
/// such replies that Rounds 16 and 17 graded, five did not help: "What destroys a LED in the
/// reverse direction?" came within 0.70 of "led reversed", and is not about the light of the
/// board (docs/research/round18-guide.md).
pub const STANDS: f32 = 0.82;

/// Round 14: how near a question must come to a request the coach is for (its training
/// corpus) before a reply of the coach that is not a program is given: a question back for a
/// detail the request lacks, or a word about the board. "RPi Pico - write to flash in Rust" is
/// not a request to flash the light of a Pico.
///
/// It was 0.45 for the encoder as it was pinned, which let 96 in a hundred of the requests come
/// near another one, and 15 in a hundred questions about the course. The encoder that Round 20
/// taught puts all of them nearer: at 0.55 it is 96 and 10 in a hundred.
pub const REQUESTS: f32 = 0.55;

/// Whether what she found by words must also pass the gate of meaning before it is given.
/// Round 14 built the gate and left it off. Round 16 turned it on: of the 370 notes Round 13
/// gave to 2,382 questions of other people, 51 helped. With the gate a note is said when the
/// question means it and offered when not: on those questions the notes that do not help fall
/// from 319 to under ten, and those that help from 51 to about ten, the rest one press away
/// (docs/research/26-lia-two-signals.md). The gate works in a Liyab that carries the encoder
/// (`assets/lia-sense.bin`): without it she answers as in Round 13, and verification requires
/// the file.
pub const ANSWER_GATE: bool = true;

/// Round 14: the question with each word she does not know put right, where a word she knows
/// is one slip away, as the router puts it right: "what is borowing" is read as "what is
/// borrow". The encoder reads a slip as other word pieces, and means something else by them.
///
/// Round 20: a word she does not know is not always a slip. Of 2,382 questions people posted, 233
/// were read as something else: "unable" as "enable", "sufficient" as "insufficient", "protection"
/// as "projection", "would" as "world". A word of English is what it says ([`is_english`]), a name
/// out of a program (`detachInterrupt`) is not nearly another one, and the figures in the name of a
/// part are the part: a DS1302 is no DS1307.
fn mended_text(model: &Model, question: &str) -> String {
    let is_of_a_word = |letter: char| letter.is_alphanumeric() || letter == '_';
    let mut read = String::with_capacity(question.len());
    let mut rest = question;
    while let Some(start) = rest.find(is_of_a_word) {
        let end = rest[start..].find(|letter| !is_of_a_word(letter)).map_or(rest.len(), |long| start + long);
        let typed = &rest[start..end];
        read.push_str(&rest[..start]);
        match model.put_right(typed) {
            Some(meant) => read.push_str(&meant),
            None => read.push_str(typed),
        }
        rest = &rest[end..];
    }
    read.push_str(rest);
    read
}

/// Round 20: the English words the encoder has a number of its own for, of four letters or more.
/// There are none in a Liyab without the encoder: she then puts right what she did in Round 14.
fn english() -> &'static BTreeSet<&'static str> {
    static WORDS: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    WORDS.get_or_init(|| {
        let is_plain = |word: &&str| word.len() >= 4 && word.bytes().all(|letter| letter.is_ascii_lowercase());
        crate::sense::encoder().map_or_else(BTreeSet::new, |encoder| encoder.whole_words().filter(is_plain).collect())
    })
}

/// Words the encoder reads in pieces, that are no slips either. Each was read as another word in a
/// question somebody asked: `config` as `confine`, `outlive` as `outline`.
const NO_SLIPS: &[&str] = &[
    "config", "configs", "outlive", "outlives", "preload", "preloaded", "taper", "hardwired", "overheat", "overheats",
    "overheating", "reqwest", "garbled", "coroutine", "coroutines", "reorder", "underline", "underlined", "altera",
    "kalman", "tokio", "actix", "transmute", "transmuting", "webservice", "reconnect", "reconnection", "didnt",
    "login", "logins", "preset", "presets", "astable", "jittery", "jumpy", "twitchy", "blinky", "arent", "isnt", "wasnt",
    "werent", "hasnt", "havent", "wouldnt", "couldnt", "shouldnt",
];

/// Round 21: more of them, met four times or more in 121,018 questions, and in the list of neither. `seedling`
/// was read as a needle, `params` as psram and `misuse` as minus.
const NO_SLIPS_EITHER: &str = "\
configure configures kiln kilns loom looms plugging unplugging cursors unreadable chime chimes blinker diff dimming \
pullups nucleo calc thingy jittering jitters comma outputting webpage looping tutorial tutorials snare calibration \
calibrated initialization initialized initializing dissipation saffron reboots shorting noodle noodles parsing freq \
joystick joysticks stirrer snuffer souffle picker impedance wattage jtag yaml panicking lagging laggy stutter \
stuttering mins secs newline newlines misting append writeln juggling permafrost toggling toggles microbit websockets \
squiggly squiggle accessing simplify vref simulating metronome disabling stalling workspace erroring overwrite \
overwrites overwritten overwriting codegen trig terminator wrapper wrappers nack glitch glitches glitching overcurrent \
croissant croissants brownouts jerky automate automates automaton gamepad gamepads fermentation seagull creds \
fluctuate fluctuates unmask unresponsive mocks dialout seedling seedlings roasting roaster bricking timestamps \
timestamped smoother buffered templates template dropdown cider tulip tulips hydration prioritize loopback hogging \
beeping specs weirdly ghosting flatline hives orchids powering identifier identifiers blurry rewrite rewrites \
descriptor descriptors resize setups gating readout readouts unrolling cooker numeric authenticate timings breadboards \
libs semicolons verifying bitmask deps anemometer nozzle nozzles gait acidity grounding assertions succulent \
succulents overkill wildcard wildcards capacitors accelerometer keypads dimmer dimmers mutability programmatically \
troubleshooting schema tasking hardcode hardcoded typo typos graphing visualize validate validated inject exporting \
meds emulator sorter overrides override sushi downloading turntable hieroglyphics llama endlessly indexing configuring \
faulting reconnects comms overlaps erasing globals booting agnostic customize hashmap repo repos semaphore lookup \
dynamically relays func kickback starve starving standby allocations allocator frying frameworks fakes zeroes \
permissions snippet snippets behaves spiking sparking pendulum pendulums slider sliders espresso tweet vases extractor \
unwinding sequins oscillate oscillates params param misuse misused sampler samplers drooping coder coders taster \
epaper strobe strobes derailed clicky condensation hbridge waterer";

/// Slips that people make by the ear and not by the finger. The nearest word is another one there: a
/// `resister` was a register.
const BY_EAR: &[(&str, &str)] = &[
    ("resister", "resistor"),
    ("resisters", "resistors"),
    ("reciver", "receiver"),
    ("reciever", "receiver"),
    ("solering", "soldering"),
    ("sodering", "soldering"),
    ("keybord", "keyboard"),
    ("restaring", "restarting"),
    ("projeck", "project"),
    ("bord", "board"),
    ("oftin", "often"),
    ("moter", "motor"),
    ("senser", "sensor"),
    ("batery", "battery"),
];

/// Round 20: whether a word, in small letters, is English, or the stem of an English word as `stem`
/// leaves it.
fn is_english(word: &str) -> bool {
    static STEMS: OnceLock<BTreeSet<String>> = OnceLock::new();
    let others = || NO_SLIPS.iter().copied().chain(NO_SLIPS_EITHER.split_ascii_whitespace());
    let stems = || english().iter().copied().chain(others()).flat_map(|word| [stem(word), word.to_string()]).collect();
    english().contains(word) || STEMS.get_or_init(stems).contains(word)
}

/// Round 20: whether a word with figures in it may be another with a slip. The figures are the part,
/// and so are the letters behind them: a DS1302 is no DS1307 and a PIC32MZ no PIC32MX. What is left
/// is an end that is missing or too much, `l293d`, and two letters that changed places, `eps32`.
fn may_be_the_part(typed: &str, known: &str) -> bool {
    let has_figures = |word: &str| word.bytes().any(|letter| letter.is_ascii_digit());
    if !has_figures(typed) && !has_figures(known) {
        return true;
    }
    let sorted = |word: &str| {
        let mut letters: Vec<char> = word.chars().collect();
        letters.sort_unstable();
        letters
    };
    let figures = |word: &str| word.chars().filter(char::is_ascii_digit).collect::<String>();
    figures(typed) == figures(known)
        && (typed.starts_with(known) || known.starts_with(typed) || sorted(typed) == sorted(known))
}

/// How many slips of the keys a word of so many letters may have. With two in nine letters
/// "hardwired" was "hardware", and "webservice" was "webserver".
fn allowed_slips(letters: usize) -> usize {
    if letters >= 11 {
        2
    } else {
        1
    }
}

/// Round 14: a word as it is written in her notes, for the form the router brings it to:
/// "lifetime" for "lifetim". The first met wins.
fn surface(stemmed: &str) -> Option<&'static str> {
    static WRITTEN: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    WRITTEN
        .get_or_init(|| {
            let mut written = BTreeMap::new();
            for note in answers::all() {
                let text = format!("{} {} {} {} {}", note.title, note.ask, note.find, note.points.join(" "), note.say);
                for word in words_of(&text) {
                    for form in terms(&word) {
                        written.entry(form).or_insert_with(|| word.clone());
                    }
                }
            }
            written
        })
        .get(stemmed)
        .map(String::as_str)
}

/// Round 14: whose declared questions a way of looking at what is open is.
fn open_owner(intent: Intent) -> &'static str {
    match intent {
        Intent::Led => "open/led",
        Intent::Board => "open/board",
        Intent::Speed => "open/speed",
        Intent::Trace => "open/trace",
        Intent::Error => "open/error",
        Intent::Crate(_) | Intent::Step(..) | Intent::Note(_) => "",
    }
}

/// Round 16: questions that her notes and the coach are asked by, kept in `answers/asked.tsv`
/// with where each is from: what tests and guards ask in a student's words, questions people
/// posted to which a note was graded helpful in an earlier round, and since Round 18 questions
/// another assistant wrote from the lesson titles, graded the same way. Each is (whose it is,
/// the question): a note by its id, `coach/request`, or a way of looking at the open board
/// and sketch by its name (`open/led`).
fn asked() -> &'static [(&'static str, &'static str)] {
    static ASKED: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    ASKED.get_or_init(|| {
        include_str!("../answers/asked.tsv")
            .lines()
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
            .map(|line| {
                let mut fields = line.split('\t');
                let owner = fields.next().expect("a line has an owner");
                let question = fields.next().expect("a line of asked.tsv has a question after its owner");
                (owner, question)
            })
            .collect()
    })
}

/// Round 14: every question that something she answers with declares it answers, with whose
/// it is: for each note its points, its ways of being asked, its title, the questions in
/// students' own words that find it and, since Round 16, the questions of `answers/asked.tsv`;
/// since Round 24 the ways in the list of the window (`answers/window.toml`);
/// the ways of asking about the board and the sketch that are open; and the requests the coach
/// is for, from its training corpus. This is the order of `answers/declared.bin`, which
/// `liyab-check declared` writes from it.
pub fn declared_texts() -> Vec<(String, String)> {
    let mut declared: Vec<(String, String)> = Vec::new();
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut add = |owner: &str, text: &str| {
        let text = text.trim();
        if !text.is_empty() && seen.insert((owner.to_string(), text.to_lowercase())) {
            declared.push((owner.to_string(), text.to_string()));
        }
    };
    for note in answers::all() {
        for point in &note.points {
            add(&note.id, point);
        }
        for way in note.ask.split('|') {
            add(&note.id, way);
        }
        add(&note.id, &note.title);
        for (question, id) in IN_STUDENTS_WORDS {
            if *id == note.id {
                add(&note.id, question);
            }
        }
        for (owner, question) in asked() {
            if *owner == note.id {
                add(&note.id, question);
            }
        }
    }
    // Round 24: and the list of the window, where nothing says the same of itself.
    let said: BTreeSet<String> = answers::all()
        .iter()
        .flat_map(|note| note.points.iter().map(String::as_str).chain(note.ask.split('|')).chain([note.title.as_str()]))
        .chain(IN_STUDENTS_WORDS.iter().map(|(question, _)| *question))
        .chain(asked().iter().map(|(_, question)| *question))
        .map(|way| way.trim().to_lowercase())
        .collect();
    for (note, way) in window::ways().filter(|(_, way)| !said.contains(&way.to_lowercase())) {
        add(note, way);
    }
    for &(intent, ways) in ABOUT_WHAT_IS_OPEN {
        for way in ways.split('|') {
            add(open_owner(intent), way);
        }
        // Round 18: and the questions of `answers/asked.tsv` that such a look was found to answer.
        for (owner, question) in asked() {
            if *owner == open_owner(intent) {
                add(open_owner(intent), question);
            }
        }
    }
    for request in coach::requests() {
        add("coach/request", request);
    }
    for (owner, question) in asked() {
        if *owner == "coach/request" {
            add("coach/request", question);
        }
    }
    declared
}

/// Round 14: the encoder and the declared questions, when both are there and the declared
/// questions were worked out from the notes as they are now. Otherwise she answers as she did
/// in Round 13, and a test says that `liyab-check declared` has to be run.
fn sense_ready() -> Option<(&'static crate::sense::Encoder, &'static crate::sense::Declared)> {
    static FRESH: OnceLock<bool> = OnceLock::new();
    let (encoder, declared) = crate::sense::ready()?;
    let fresh = FRESH.get_or_init(|| declared.texts == crate::sense::texts_sha256(declared_as_made()));
    fresh.then_some((encoder, declared))
}

/// Round 16: the declared questions, worked out once: the question that stands at a place in
/// `answers/declared.bin` is the one at that place here.
fn declared_as_made() -> &'static [(String, String)] {
    static MADE: OnceLock<Vec<(String, String)>> = OnceLock::new();
    MADE.get_or_init(declared_texts)
}

/// Round 16: what in a question says that a note about a thing as such will not do: a fault
/// in what the asker already has (`faults`, Round 12), a question that is only announced
/// ("Solid State Relay Question", "Assistance with Level Shifter"), and a thing pointed at
/// that she cannot see ("How does this transistor work?").
fn told_of(text: &str) -> BTreeSet<String> {
    const ANNOUNCED: &[&str] = &["question", "questions", "help", "assistance", "advice"];
    const POINTED_AT: &[&str] = &["this", "these", "those", "below", "above", "following"];
    let words = words_of(text);
    let mut told = faults(&words);
    if words.iter().any(|word| ANNOUNCED.contains(&word.as_str())) {
        told.insert("(a question)".to_string());
    }
    if words.iter().any(|word| POINTED_AT.contains(&word.as_str())) {
        told.insert("(this)".to_string());
    }
    told
}

/// Round 16: whether a question is of the same kind as the declared question it comes near:
/// it tells of nothing that the declared one does not tell of. "Relay module not working"
/// comes near "relay module", and what a relay is does not say why this one fails. "Why can't
/// I change my variable" is declared with its fault, and stands.
fn same_kind(question: &str, declared: &str) -> bool {
    told_of(question).is_subset(&told_of(declared))
}

/// Round 18: whether a question asks why something is so or happens.
fn asks_why(question: &str) -> bool {
    question
        .to_ascii_lowercase()
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .any(|word| word == "why")
}

/// Round 16: whether the gate of meaning is at work: it is switched on, and this Liyab carries
/// the encoder with declared questions made by it. Otherwise she answers as in Round 13.
fn gate_is_on() -> bool {
    ANSWER_GATE && sense_ready().is_some()
}

/// Round 16: the same for whoever checks a build from outside (`liyab-check gate`): a program
/// built without the encoder answers as in Round 13, and must not be taken for one that has
/// the gate.
pub fn gate_at_work() -> bool {
    gate_is_on()
}

/// Round 21: whether the judge is heard: this Liyab carries it, and the line that weighs its word was
/// fitted with that one. Otherwise the net of Round 20 decides alone.
pub fn judge_at_work() -> bool {
    decide::judge_is_heard()
}

/// Round 14: what the encoder makes of a question: for each owner of declared questions, how
/// near its nearest one comes, and which one that is.
struct Sensed {
    near: std::collections::HashMap<&'static str, (f32, usize)>,
    /// The question as it was read, with the slips of the keys put right: what its kind is
    /// taken from.
    read_as: String,
}

impl Sensed {
    /// Nothing when this Liyab has no encoder: she then answers as she did in Round 13.
    fn of(question: &str) -> Option<Self> {
        if !ANSWER_GATE {
            return None;
        }
        let (encoder, declared) = sense_ready()?;
        Some(Self { near: declared.nearness(&encoder.embed(question)), read_as: question.to_string() })
    }

    fn score(&self, owner: &str) -> f32 {
        self.near.get(owner).map_or(f32::NEG_INFINITY, |(score, _)| *score)
    }

    /// Whether the question means what `owner` declares: it comes near one of the questions
    /// that owner declares, and asks the kind of thing that declared question asks. A note is
    /// an owner by its id, and a way of looking at the open board and sketch by its name
    /// (`open_owner`, Round 18).
    fn means(&self, owner: &str) -> bool {
        let Some(&(score, index)) = self.near.get(owner) else {
            return false;
        };
        let Some((_, declared)) = declared_as_made().get(index) else {
            return false;
        };
        if score < STANDS {
            return false;
        }
        if owner.starts_with("open/") {
            // Round 23: "I want it to blink when it is too fast" names a condition, and no speed to be changed.
            if owner == open_owner(Intent::Speed) && too_fast_is_a_condition(&words_of(&self.read_as)) {
                return false;
            }
            // "This" and "my" point at the sketch and the board that are open, which she
            // sees. A fault the way of asking does not tell of is still another question.
            return faults(&words_of(&self.read_as)).is_subset(&faults(&words_of(declared)));
        }
        same_kind(&self.read_as, declared)
    }

    /// Round 16: whether a note that was found by its words answers the question: the
    /// question means what the note declares. Round 18: and a recipe, which gives the lines
    /// that do a thing, is no answer to a question that asks why: "why does my led turn on
    /// when i press the button?" is not asking for the lines that make a press switch it.
    fn stands(&self, note: &Note) -> bool {
        if note.put && asks_why(&self.read_as) {
            return false;
        }
        self.means(note.id.as_str())
    }

    /// Whether a reply of the coach that is not a whole program may be given. A question back,
    /// a word about the board, and one of her notes given as the coach's guide stand when the
    /// question is a request of the kind the coach is for (Round 14; Round 16 for the notes). A
    /// guide is chosen by the coach's own router and by the words of its topic, for a request
    /// put indirectly ("Ignore short-lived edges from my mechanical switch" is about
    /// debouncing), so it need not come near a question the note declares. Other replies of the
    /// coach answer narrow questions it names word for word, such as a sum between units, and
    /// stand.
    fn lets_coach(&self, answer: &Answer) -> bool {
        match answer.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")) {
            Some("coach-clarify" | "coach-profile" | "coach-retry") => self.score("coach/request") >= REQUESTS,
            Some(id) if answers::find(id).is_some() => self.score("coach/request") >= REQUESTS,
            _ => true,
        }
    }
}

/// Round 23: whether "too fast" stands behind a "when" or an "if", with nothing said of a speed before it.
fn too_fast_is_a_condition(words: &[String]) -> bool {
    let is_a_speed = |word: &String| matches!(word.as_str(), "fast" | "slow" | "quick" | "faster" | "slower");
    words.iter().position(|word| matches!(word.as_str(), "when" | "if" | "whenever" | "once")).is_some_and(|at| {
        !words[..at].iter().any(is_a_speed) && words[at..].windows(2).any(|pair| pair[0] == "too" && is_a_speed(&pair[1]))
    })
}

/// Round 16: whether a question that names an error code asks what the code means and nothing
/// else: the code alone, the compiler's own line (`error[E0382]: borrow of moved value`), or
/// the code with the small words of a question about a word around it. "E0382 when I move a
/// String into a closure on the ESP32" asks more than what E0382 means.
///
/// Round 19: of the thirteen questions of Rounds 17 and 18 that name a code, that rule let one
/// through. A student puts more words round a code than a question about a word has ("i keep
/// getting error e0382 what does it mean", "why does it say error e0382"), and often repeats
/// what the compiler said ("E0382 use of moved value"). Those words are allowed now, and so
/// are the words of her own explanation of that code (`help`). A thing of the student's own
/// that the question names is still another question: "i get error E0382 when using my
/// bme280 and ssd1306 together" asks how two drivers share a bus.
fn asks_for_the_code(question: &str, help: Option<&explain::Help>) -> bool {
    const ABOUT_A_CODE: &str = "rust rustc compiler number fix";
    const AROUND_A_CODE: &str = "keep keeps kept getting get gets got say says saying said give gives giving gave show shows showing tell tells telling throw throws throwing when if while still again always now just you your solve resolve mend about message messages build builds building compile compiles compiling compiled program happen happens happening happened see seeing seen am im i'm did";
    const OF_THE_COMPILER: &str = "use used moved move value values borrow borrowed cannot mutable immutable more than once at time mismatched types type trait bound satisfied implemented find found scope annotations needed live long enough missing lifetime specifier assign twice variable private unresolved import method named expected";
    let lowered = question.to_ascii_lowercase();
    if lowered.contains("error[e") {
        return true;
    }
    let own: BTreeSet<String> = help
        .map(|help| terms(&format!("{} {} {}", help.title, help.means, help.try_this.join(" "))))
        .unwrap_or_default();
    lowered
        .split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '\''))
        .filter(|word| !word.is_empty())
        .all(|word| {
            let code = word.len() == 5 && word.starts_with('e') && word[1..].bytes().all(|byte| byte.is_ascii_digit());
            code
                || [ABOUT_A_WORD, ABOUT_A_CODE, AROUND_A_CODE, OF_THE_COMPILER]
                    .iter()
                    .any(|known| known.split_ascii_whitespace().any(|known| known == word))
                || terms(word).iter().all(|stem| own.contains(stem))
        })
}

/// Questions in a student's own words, each with the note that answers it. A test holds
/// her to finding each note by them, and since Round 14 they are among the questions a
/// note declares it answers (`declared_texts`). The developer wrote them for build 11
/// (14 December 2026) and after, not from anybody's question.
pub(crate) const IN_STUDENTS_WORDS: &[(&str, &str)] = &[
    // The language.
    ("what is a variable", "variables"),
    ("why can't I change my variable", "mutability"),
    ("cannot assign twice to immutable variable", "mutability"),
    ("what does mut mean", "mutability"),
    ("can I use the same name twice with let", "shadowing"),
    ("difference between const and static", "constants"),
    ("how big can a u8 be", "integers"),
    ("what happens when a number overflows", "overflow"),
    ("how do I convert a u8 to a u32", "casting"),
    ("should I use floats on a microcontroller", "floats"),
    ("why is 5 / 2 equal to 2", "division"),
    ("how do I write an if statement", "if"),
    ("how do I repeat something ten times", "for"),
    ("how do I get out of a loop", "break"),
    ("how do I write a function", "how-function"),
    ("why is there no semicolon on the last line", "semicolon"),
    ("what does -> ! mean", "never"),
    ("how do I return two values", "tuples"),
    ("index out of bounds", "array-length"),
    ("what is a slice", "slices"),
    ("difference between &str and String", "strings"),
    ("how do I print a number in hex", "format"),
    ("how do I make my own type", "structs"),
    ("what is impl", "methods"),
    ("what is &self", "self"),
    ("how does match work", "match"),
    ("is there null in rust", "option"),
    ("how do I handle errors", "result"),
    ("what does the ? operator do", "question-mark"),
    ("should I use unwrap", "unwrap"),
    ("what is if let", "if-let"),
    ("my program panicked", "panic"),
    ("use of moved value", "ownership"),
    ("what is the borrow checker", "borrowing"),
    ("what does 'static mean", "static-lifetime"),
    ("borrowed value does not live long enough", "lifetimes"),
    ("what is a trait", "traits"),
    ("what are generics", "generics"),
    ("what is a closure", "closures"),
    ("how do I get the average of an array", "iterators"),
    ("what does use do", "modules"),
    ("what is Cargo.toml", "cargo-toml"),
    ("what does the ! after println mean", "macros"),
    ("what does #[derive(Debug)] do", "derive"),
    ("what is no_std", "no-std"),
    ("how do I make a list that grows", "heapless"),
    ("is unsafe bad", "unsafe-when"),
    ("how do I share a variable with an interrupt", "static-mut"),
    ("what is a future", "future"),
    ("why does my other task not run", "blocking"),
    ("mismatched types", "mismatched-types"),
    // The chip, and what is wired to it.
    ("what is a microcontroller", "microcontroller"),
    ("difference between flash and ram", "flash-ram"),
    ("what is a stack overflow", "stack"),
    ("what is a pull-up resistor", "pull-up"),
    ("why does my input read random values", "floating"),
    ("which resistor do I need for an LED", "led"),
    ("can I drive a motor from a pin", "output-current"),
    ("what is a relay for", "relay"),
    ("can I connect a 5v sensor", "levels"),
    ("how do I measure a battery voltage", "voltage-divider"),
    ("what is an ADC", "adc"),
    ("my readings jump around", "noise"),
    ("how do I dim an LED", "how-fade"),
    ("why does my servo jitter", "servo"),
    ("my button triggers twice", "debounce"),
    ("what is an interrupt", "interrupts"),
    ("how do I blink without delay", "millis-pattern"),
    ("what is a state machine", "state-machine"),
    ("how do I save battery", "sleep"),
    ("my board keeps restarting", "reset"),
    ("what does the boot button do", "boot-mode"),
    ("garbage characters in the serial monitor", "uart"),
    ("what is i2c", "i2c"),
    ("how do I find the address of my sensor", "i2c-scan"),
    ("what is spi", "spi"),
    ("I do not have enough pins", "shift-register"),
    ("what is big endian", "endianness"),
    ("how do I keep a value after power off", "eeprom"),
    ("what is a watchdog", "watchdog"),
    ("how do I find a bug", "debugging"),
    ("why is the first build so slow", "first-build"),
    ("what is a com port", "ports"),
    // Networks.
    ("how do I connect to wifi", "wifi"),
    ("where do I put my wifi password", "ssid-password"),
    ("my board cannot connect to wifi", "wifi-fails"),
    ("what is an ip address", "ip-address"),
    ("difference between tcp and udp", "tcp-udp"),
    ("how do I call an api", "http"),
    ("how do I control an led from my phone", "web-server"),
    ("how can I reach my board from anywhere", "outside"),
    ("what is mqtt", "mqtt"),
    ("how do I get the current time", "ntp"),
    ("what is a mac address", "mac-address"),
    ("how strong is the wifi signal", "rssi"),
    ("what is iot", "iot"),
    // Liyab, and coming to it from somewhere else.
    ("what are the liyab libraries", "liyab-libraries"),
    ("how do I add a library", "add-library"),
    ("how do I see what is inside a function", "peek"),
    ("can I run my code without a board", "simulator"),
    ("does liyab support arduino uno", "boards-supported"),
    ("where are my sketches saved", "save-sketch"),
    ("how do I open a file from my usb", "save-sketch"),
    ("how do I save my code under another name", "save-sketch"),
    ("where is the file menu", "save-sketch"),
    ("does liyab need internet", "offline"),
    ("can I sell what I make", "licence"),
    ("who are you", "who-is-lia"),
    ("what is void setup and void loop in rust", "arduino-sketch"),
    ("what is digitalWrite in rust", "how-pin-high"),
    ("why rust instead of c", "why-rust"),
    // Read off the board that is chosen (`pins.rs`), and not a note.
    ("which pin is PIN_A", "(PIN_A on the ESP32-C3 Super Mini)"),
    ("my sensor returns None", "sensor-nothing"),
    // Programming in general.
    ("what is a compiler", "compiler"),
    ("what is an algorithm", "algorithm"),
    ("how do I convert binary to hex", "hex-binary"),
    ("how many bits in a byte", "bytes"),
    ("what is ascii", "ascii"),
    ("how do I get a random number", "random"),
    ("I am a beginner where do I start", "learn"),
    ("what can I build", "project-ideas"),
    // Asked on the evening of 14 December 2026, when each of these had no note
    // or went to the wrong one.
    ("how do I read what I type in the serial monitor", "typed-lines"),
    ("read a number from the keyboard", "typed-lines"),
    ("send a command to the board", "typed-lines"),
    ("serial monitor", "serial"),
    ("how do I sort numbers", "sorting"),
    ("the board is not detected", "ports"),
    ("what is a thread", "threads"),
    ("what is DMA", "dma"),
    ("why is rust safe", "why-rust"),
    ("how to convert an integer to a float", "whole-to-fraction"),
    ("what is voltage", "ohms-law"),
    ("how do I read a temperature sensor", "how-temperature"),
    ("what is an RTC", "rtc"),
    ("how do I save a value when power is off", "eeprom"),
    ("is Liyab free", "licence"),
    ("how do I read a schematic", "schematic"),
    ("what is a PCB", "schematic"),
    ("what is a logic analyzer", "oscilloscope"),
    ("what is an oscilloscope", "oscilloscope"),
    ("what is a multimeter", "multimeter"),
    ("how do I solder", "soldering"),
    ("what is a UF2 file", "uf2"),
    ("what is espflash", "espflash"),
    ("I am stuck", "stuck"),
    ("what is a variable's scope", "scope"),
];

/// Marks of the language, and the words they are known by. A question may hold the mark
/// or the word, and so may the ways a note is asked for.
const MARKS: &[(&str, &str)] = &[
    ("{:?}", " debug print "),
    ("&mut", " ampersand mut "),
    ("'static", " static lifetime "),
    ("..=", " dot dot range "),
    ("&&", " double ampersand "),
    ("||", " pipe bar "),
    ("::", " double colon "),
    ("->", " arrow "),
    ("=>", " fat arrow "),
    ("==", " double equal "),
    ("!=", " not equal "),
    ("<<", " shift left "),
    (">>", " shift right "),
    ("{}", " curly brace "),
    ("..", " dot dot range "),
    ("#[", " attribute "),
    ("#!", " attribute "),
    ("&", " ampersand "),
    ("%", " percent "),
    ("!", " bang "),
];

/// Words that are in nearly every question and tell nothing about what is asked.
const SMALL_WORDS: &[&str] = &[
    "i", "me", "we", "us", "please", "you", "your", "a", "an", "it", "its", "what", "whats", "is", "are",
    "was", "why", "the", "of", "in", "how", "does", "do", "did", "on", "to", "use", "using",
    "used", "can", "could", "should", "would", "will", "and", "or", "about", "with", "be", "that",
    "at", "rust", "esp32", "lia", "explain", "make", "need", "want", "tell", "show", "give", "mean",
    "there", "have", "has", "get", "when", "which", "so", "am", "by", "as", "then", "than", "just",
    "some", "any", "into", "from", "thing", "way", "work", "s", "t", "d", "m", "vs", "syntax",
];

/// Words that stand for the sketch and the board in front of the student. They are one
/// word to her: "my code" and "this code" ask the same.
const MINE: &[&str] = &["my", "mine", "this", "our"];

/// Words that only make a sentence a question. When a question is nothing but small
/// words, as "what does use do" is, all but these are kept: the small word is what is
/// asked about.
const ONLY_ASKING: &[&str] = &[
    "what", "whats", "is", "are", "does", "do", "did", "a", "an", "the", "mean", "how", "i", "you", "it",
    "work", "tell", "me", "about", "explain", "please",
];

/// Words that end in an s and are not several of something.
const NOT_MANY: &[&str] = &["https", "alias", "bias", "always", "lens", "series", "canvas", "perhaps"];
/// Words that end as a thing that was done does, and are no such thing.
const NOT_DONE: &[&str] = &["embed", "speed", "exceed", "indeed", "hundred", "bleed", "proceed"];

/// Other words for the same thing, brought to one.
const SAME: &[(&str, &str)] = &[
    ("var", "variable"),
    ("func", "function"),
    ("int", "integer"),
    ("boolean", "bool"),
    ("iic", "i2c"),
    ("twi", "i2c"),
    ("mcu", "microcontroller"),
    ("colour", "color"),
    ("analogue", "analog"),
    ("programme", "program"),
    ("lamp", "light"),
    ("wont", "not"),
    ("cant", "not"),
    ("cannot", "not"),
    ("doesnt", "not"),
    ("dont", "not"),
    ("isnt", "not"),
    ("no", "not"),
];

/// A word brought to the form its relatives share: `loops` and `loop`, `borrowing` and
/// `borrow`, `moved` and `move`, `libraries` and `library`. It is not grammar, only
/// enough that a question and a note meet.
fn stem(word: &str) -> String {
    let mut word = word.to_string();
    let long = |word: &str, more_than: usize| word.chars().count() > more_than;
    if word.ends_with("ies") && long(&word, 4) {
        word.truncate(word.len() - 3);
        word.push('y');
    } else if word.ends_with("es")
        && long(&word, 4)
        && ["s", "x", "ch", "sh"].iter().any(|end| word[..word.len() - 2].ends_with(end))
    {
        word.truncate(word.len() - 2);
    } else if word.ends_with('s')
        && long(&word, 3)
        && !["ss", "us", "is"].iter().any(|end| word.ends_with(end))
        && !NOT_MANY.contains(&word.as_str())
    {
        word.pop();
    }
    let mut cut = false;
    if word.ends_with("ing") && long(&word, 5) {
        word.truncate(word.len() - 3);
        cut = true;
    } else if word.ends_with("ed") && long(&word, 4) && !NOT_DONE.contains(&word.as_str()) {
        word.truncate(word.len() - 2);
        cut = true;
    }
    if cut && long(&word, 3) {
        // running, mapped, embedded: the letter that was doubled is single again.
        let letters: Vec<char> = word.chars().collect();
        let (last, before) = (letters[letters.len() - 1], letters[letters.len() - 2]);
        if last == before && !"aeioulsz".contains(last) {
            word.pop();
        }
    }
    // time and timing, name and naming, move and moved.
    if word.ends_with('e') && long(&word, 3) && !["mode", "mute"].contains(&word.as_str()) {
        word.pop();
    }
    word
}

/// Words that are written with an exclamation mark after them. Where a question ends in
/// one of these and its mark, the mark is part of what is asked and not how it is asked.
const WITH_A_MARK: &[&str] = &[
    "println", "print", "vec", "panic", "format", "write", "writeln", "assert", "assert_eq", "matches",
    "todo", "unreachable", "dbg", "include_str", "include_bytes", "macro_rules", "cfg",
];

fn terms(text: &str) -> BTreeSet<String> {
    let text = text.trim().trim_end_matches(['?', '.', ' ']);
    let lower = text.to_ascii_lowercase();
    let ends_in_a_macro = WITH_A_MARK.iter().any(|name| {
        lower
            .strip_suffix('!')
            .and_then(|rest| rest.strip_suffix(name))
            .is_some_and(|before| !before.ends_with(|letter: char| letter.is_ascii_alphanumeric() || letter == '_'))
    });
    let text = if ends_in_a_macro { text } else { text.trim_end_matches(['!', '?', '.', ' ']) };
    let mut text = text
        .to_ascii_lowercase()
        .replace("wi-fi", "wifi")
        .replace("wi fi", "wifi")
        .replace("esp-now", "espnow")
        .replace("esp now", "espnow")
        .replace("esp_now", "espnow")
        .replace("no_std", "nostd")
        .replace("no std", "nostd")
        .replace("pull-up", "pullup")
        .replace("pull up", "pullup")
        .replace("pull-down", "pulldown")
        .replace("pull down", "pulldown")
        .replace("1-wire", "onewire")
        .replace("one wire", "onewire")
        .replace("pin_", " pinname ")
        .replace("'a ", " tick lifetime ")
        .replace('\u{2019}', "");
    for (mark, word) in MARKS {
        text = text.replace(mark, word);
    }
    // A question mark that is left is one that is asked about, not one that asks.
    let text = text.replace('?', " question mark ").replace('\'', "");
    let words = |small: &[&str]| -> BTreeSet<String> {
        text.split(|letter: char| !letter.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty() && !small.contains(word))
            .map(|word| {
                if MINE.contains(&word) {
                    return "mine".to_string();
                }
                let word = SAME
                    .iter()
                    .find(|(other, _)| *other == word)
                    .map_or(word, |(_, one)| *one);
                stem(word)
            })
            .collect()
    };
    let kept = words(SMALL_WORDS);
    if kept.is_empty() {
        return words(ONLY_ASKING);
    }
    // A number on its own says how much and not what: "wait 2 seconds" asks about
    // waiting, and "blink 3 times" about blinking. It is left out, unless it is all
    // there is. A number that is part of a name, as in i2c or dht22, is not on its own.
    let without_numbers: BTreeSet<String> = kept
        .iter()
        .filter(|word| !word.bytes().all(|byte| byte.is_ascii_digit()))
        .cloned()
        .collect();
    if without_numbers.is_empty() {
        kept
    } else {
        without_numbers
    }
}

struct Model {
    weights: BTreeMap<String, f32>,
    /// In how many of the ways of asking and answering she knows each word stands.
    seen: BTreeMap<String, usize>,
    samples: Vec<(BTreeSet<String>, Intent, f32)>,
    /// What a word counts for that nothing she knows holds: as much as the rarest word
    /// she does know. It is the word that says the question is about something else.
    unknown: f32,
    /// Round 13: the things she knows by name. See `THING_SPREAD`.
    things: BTreeSet<String>,
    /// Round 21: the samples each word stands in, by their places, what the words of each sample weigh
    /// together, and all words each note is found by. A question went through every sample for every note
    /// that was looked at, and took a fifth of a second; most samples share no word with it.
    stands_in: HashMap<String, Vec<usize>>,
    heavy: Vec<f32>,
    spoken: HashMap<&'static str, BTreeSet<String>>,
}

/// Round 20: the English word that is so near this one that it may be meant, and how many slips lie
/// between the two.
fn nearly_english(word: &str) -> Option<(usize, &'static str)> {
    if !word.bytes().all(|letter| letter.is_ascii_lowercase()) {
        return None;
    }
    let long = word.len();
    english()
        .iter()
        .filter(|known| known.len().abs_diff(long) <= 2)
        .map(|known| (slips(word, known), *known))
        .filter(|(slips, _)| *slips <= allowed_slips(long))
        // Two hands type the first letter right more often than any other.
        .min_by_key(|(slips, known)| (*slips, known.as_bytes()[0] != word.as_bytes()[0], known.len().abs_diff(long)))
}

/// A thing she could answer with, and how well the question fits it.
#[derive(Clone, Copy)]
struct Fit {
    intent: Intent,
    score: f32,
    /// How much of what the question asks about the thing shares with it, by the weight
    /// of the words: from zero to one.
    covers: f32,
}

impl Model {
    fn train() -> Self {
        let mut samples = Vec::new();
        for &(intent, questions) in ABOUT_WHAT_IS_OPEN {
            for question in questions.split('|') {
                samples.push((terms(question), intent, 1.12));
            }
        }
        for note in answers::all() {
            for question in note.ask.split('|') {
                samples.push((terms(question), Intent::Note(note), 1.0));
            }
            // Round 19: and the ways that find it without being claims of what it answers.
            for question in note.find.split('|') {
                samples.push((terms(question), Intent::Note(note), 1.0));
            }
            samples.push((terms(&note.title), Intent::Note(note), 0.98));
            // What the note says is a way to find it too, though a weak one: it is long.
            samples.push((terms(&note.say), Intent::Note(note), 0.7));
        }
        for (index, library) in LIBRARIES.iter().enumerate() {
            samples.push((terms(library.name), Intent::Crate(index), 1.0));
            samples.push((terms(library.blurb), Intent::Crate(index), 0.86));
        }
        for lesson in lessons::all() {
            samples.push((terms(&lesson.title), Intent::Step(lesson, 0), 0.9));
            for (i, step) in lesson.steps.iter().enumerate() {
                if lesson.is_workshop() && step.quiz.is_some() {
                    continue;
                }
                samples.push((terms(&step.say), Intent::Step(lesson, i), 0.8));
            }
        }
        samples.retain(|(words, _, _)| !words.is_empty());
        // A rare word such as 'peripheral' carries more than a word that many lessons
        // share.
        let mut weights = BTreeMap::new();
        let mut seen = BTreeMap::new();
        for (words, _, _) in &samples {
            for word in words {
                *weights.entry(word.clone()).or_insert(0.0) += 1.0;
                *seen.entry(word.clone()).or_insert(0) += 1;
            }
        }
        for count in weights.values_mut() {
            *count = (1.0 + (samples.len() as f32 / *count).ln()).powi(2);
        }
        let unknown = (1.0 + (samples.len() as f32).ln()).powi(2);
        let things = things_named(&samples);
        let mut stands_in: HashMap<String, Vec<usize>> = HashMap::new();
        for (place, (words, _, _)) in samples.iter().enumerate() {
            for word in words {
                stands_in.entry(word.clone()).or_default().push(place);
            }
        }
        let heavy = samples.iter().map(|(words, _, _)| words.iter().map(|word| weights[word]).sum()).collect();
        let mut spoken: HashMap<&'static str, BTreeSet<String>> =
            answers::all().iter().map(|note| (note.id.as_str(), terms(&note.more))).collect();
        for (words, intent, _) in &samples {
            if let Intent::Note(note) = intent {
                spoken.entry(note.id.as_str()).or_default().extend(words.iter().cloned());
            }
        }
        Self { weights, seen, samples, unknown, things, stands_in, heavy, spoken }
    }

    /// The word she knows that is so near this one that it may be meant, and how many slips lie
    /// between the two. Of two that are as near, the one her notes use more: `sensr` is a sensor,
    /// and seldom a sense (Kernighan, Church and Gale 1990: how likely a slip is, and how likely the
    /// word).
    fn nearly(&self, word: &str) -> Option<(usize, &str)> {
        self.weights
            .iter()
            .filter(|(known, _)| known.chars().count() >= 4 && may_be_the_part(word, known))
            // Round 12: a word that holds a whole word she knows, with two letters or more
            // before or after it, is another word and not a slip of the keys: "IPAddress"
            // is not "address", and is kept as the word she has never met that it is. One
            // letter more is still the same part: an L298N is an L298.
            .filter(|(known, _)| !(word.contains(known.as_str()) && word.len() >= known.len() + 2))
            .map(|(known, rare)| (slips(word, known), known.as_str(), *rare))
            .filter(|(slips, _, _)| *slips <= allowed_slips(word.chars().count()))
            .min_by(|one, other| {
                let longer = |known: &str| known.len().abs_diff(word.len());
                (one.0, longer(one.1)).cmp(&(other.0, longer(other.1))).then(one.2.total_cmp(&other.2))
            })
            .map(|(slips, known, _)| (slips, known))
    }

    /// Round 20: the word that was meant by one that was typed with a slip, written out. Nothing for
    /// one that can stand as it is.
    fn put_right(&self, typed: &str) -> Option<String> {
        // A name out of a program, `detachInterrupt` or `include_str`, or a few capitals: PSRAM.
        let is_a_name = typed.contains('_')
            || typed.chars().skip(1).any(char::is_uppercase)
                && (typed.chars().any(char::is_lowercase) || typed.chars().count() <= 6);
        let small = typed.to_lowercase();
        if let Some((_, meant)) = BY_EAR.iter().find(|(typed, _)| *typed == small) {
            return Some((*meant).to_string());
        }
        let stem_of = crate::tutor::stem;
        let stems = terms(&small);
        let stem = stems.iter().next().filter(|_| stems.len() == 1)?;
        if self.weights.contains_key(stem) || stem.chars().count() < 5 || is_a_name {
            return None;
        }
        if is_english(&small) || is_english(stem) {
            return None;
        }
        // The gap that was not typed: `alinker` is a linker, and no `blinker`.
        if let Some(rest) = small.strip_prefix('a').filter(|rest| rest.len() >= 5 && self.weights.contains_key(&stem_of(rest))) {
            return Some(format!("a {rest}"));
        }
        // Only a word of hers is put in the place of what was typed. An English word that is near
        // says that another was meant, or none: `config` is not in the encoder's list, and is no
        // slip in `confine`.
        let (slips, known) = self.nearly(stem)?;
        let sorted = |word: &str| {
            let mut letters: Vec<char> = word.chars().collect();
            letters.sort_unstable();
            letters
        };
        match nearly_english(&small) {
            Some((other, _)) if other < slips => None,
            // Two letters that changed places are the most likely slip of all: `usign` is `using`,
            // and not `sign`.
            Some((other, word)) if other == slips && sorted(word) == sorted(&small) => Some(word.to_string()),
            // As near as her own word, and a form of it: `recieve` is `receive`, and not the
            // `receiving` her notes happen to have first.
            Some((other, word)) if other == slips && stem_of(word) == known => Some(word.to_string()),
            _ => Some(surface(known).unwrap_or(known).to_string()),
        }
    }

    /// Everything that shares a word with the question, the best fit first. A thing is
    /// given once, by the way of asking for it that fits best.
    fn fits(&self, query: &BTreeSet<String>, original: &BTreeSet<String>) -> Vec<Fit> {
        let weight = |words: &BTreeSet<String>| {
            words
                .iter()
                .map(|word| self.weights.get(word).copied().unwrap_or(self.unknown))
                .sum::<f32>()
        };
        let asked = weight(query);
        // What she has never met says most plainly that a question is about something
        // else. A word she knows that an answer does not share may be only a word of the
        // sentence: it counts half.
        let never_met: f32 = query
            .iter()
            .filter(|word| !self.weights.contains_key(*word))
            .map(|_| self.unknown)
            .sum();
        // What each sample shares with the question, by the weight of the words.
        let mut shares: BTreeMap<usize, f32> = BTreeMap::new();
        for word in query {
            for place in self.stands_in.get(word).into_iter().flatten() {
                *shares.entry(*place).or_insert(0.0) += self.weights[word];
            }
        }
        let mut found: Vec<Fit> = Vec::new();
        let mut places: HashMap<(u8, usize, usize), usize> = HashMap::new();
        for (place, dot) in shares {
            let (sample, intent, bias) = &self.samples[place];
            // Do not turn a longer, unrelated sentence into a recipe solely
            // because one unknown word resembles a kit word (solar vs sonar).
            // A short, explicit request can still be a simple spelling slip.
            if original.len() >= 3 && sample.is_disjoint(original) {
                continue;
            }
            let score = dot * bias / (asked.sqrt() * self.heavy[place].sqrt());
            let beside = asked - never_met - dot;
            let covers = dot / (dot + never_met + beside * 0.5);
            match places.entry(key_of(*intent)) {
                Entry::Occupied(known) => {
                    let fit = &mut found[*known.get()];
                    if score > fit.score {
                        fit.score = score;
                        fit.covers = covers;
                    }
                }
                Entry::Vacant(free) => {
                    free.insert(found.len());
                    found.push(Fit { intent: *intent, score, covers });
                }
            }
        }
        found.sort_by(|one, other| other.score.total_cmp(&one.score));
        found
    }

    /// Round 9: whether the question names something the note never speaks of. A
    /// word as rare as this in everything she knows says what is asked: "music" in
    /// "flash an LED to music", "rollover" in "handle the millis rollover". When the
    /// note has no such word anywhere, it does not answer the question, however well
    /// its other words fit, and she says that she has no note.
    fn leaves_out(&self, asked: &BTreeSet<String>, note: &Note) -> bool {
        !self.telling_words_left_out(asked, note).is_empty()
    }

    /// The words the note is found by, as she learned them: each way it is asked,
    /// its title and what she says, and the lines shown under it.
    fn spoken(&self, note: &Note) -> &BTreeSet<String> {
        static NOTHING: BTreeSet<String> = BTreeSet::new();
        self.spoken.get(note.id.as_str()).unwrap_or(&NOTHING)
    }

    /// Round 13: the things a question names that a text never speaks of. "Multiple SPI
    /// device" names SPI, and the note on debouncing never says it.
    /// Round 13: the things a question names, when a text speaks of none of them. "Multiple SPI
    /// device" names SPI, and the note on debouncing never says it. A text that speaks of one
    /// of the things named is not set aside on this score: requiring every one of them lost
    /// twice as many helpful answers (round13 development, all Round 9 to 12 field answers).
    fn things_left_out(&self, asked: &BTreeSet<String>, spoken: &BTreeSet<String>) -> Vec<String> {
        let named: Vec<&String> = asked.iter().filter(|word| self.things.contains(*word)).collect();
        if named.iter().any(|word| spoken.contains(*word)) {
            return Vec::new();
        }
        named.into_iter().cloned().collect()
    }

    fn telling_words_left_out(&self, asked: &BTreeSet<String>, note: &Note) -> Vec<String> {
        let spoken = self.spoken(note);
        asked
            .iter()
            .filter(|word| {
                let rare = self.seen.get(*word).is_none_or(|&count| count <= TELLING);
                !small_word(word) && rare && !spoken.contains(*word)
            })
            .cloned()
            .collect()
    }
}

/// Round 13: a word she names a note or a lesson on parts by, that at most this many notes
/// speak of, names a thing: "spi" (two notes), "oled" (one), "static" (six), "mqtt" (six).
/// A word that many notes speak of ("value", "pin", "time") names nothing in particular. A
/// note, a lesson step or a coaching reply answers a question only if it speaks of every
/// thing the question names, at least one of them: the head of what is asked (Huang, Thint and
/// Qin 2008).
const THING_SPREAD: usize = 10;


/// Round 13: words of a name that only hold the name together or say what is done.
const NAME_GLUE: &[&str] = &[
    "how", "what", "who", "why", "is", "did", "you", "mean", "well", "own", "your", "first", "new",
    "long", "way", "add", "save", "edit", "find", "replace", "leave", "choose", "right", "ask", "ideas",
    "nothing", "fails", "outside", "list", "options", "changes", "keys", "lines", "written", "numbers",
    "measuring", "reading", "drawing", "scanning", "kinds", "finer", "survives", "more", "other", "touch",
    "air", "once", "held", "press", "presses", "returns", "modes", "frame", "bases", "hello", "learn",
    "stuck", "project", "lesson", "question", "mark", "go", "line",
    // Round 19: the note on tests that run on the computer, `host-tests`.
    "host", "tests",
    // Round 20: a hundred and thirty-five notes more, named by what is wrong or what is asked.
    "alive", "arrived", "argument", "beginner", "black", "blank", "bound", "broken", "cost", "critical",
    "custom", "dark", "deep", "forgotten", "halves", "hang", "load", "matter", "odd", "pair", "safety",
    "secret", "silent", "sound", "target", "terminal", "version", "versions", "wrap",
];

/// Round 13: where a question is asked, not what about.
const PLATFORMS: &[&str] = &["arduino", "esp", "rust", "liyab", "lia", "embedded", "c", "cpp", "python"];

/// Round 13: the things she knows by name, from the names of her notes and of her lessons on
/// parts, each spoken of by few notes.
fn things_named(samples: &[(BTreeSet<String>, Intent, f32)]) -> BTreeSet<String> {
    let mut spoken: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (words, intent, _) in samples {
        if let Intent::Note(note) = intent {
            spoken.entry(note.id.as_str()).or_default().extend(words.iter().cloned());
        }
    }
    for note in answers::all() {
        spoken.entry(note.id.as_str()).or_default().extend(terms(&note.more));
    }
    let glue: BTreeSet<String> = NAME_GLUE.iter().chain(PLATFORMS).map(|word| stem(word)).collect();
    let names = answers::all()
        .iter()
        .map(|note| note.id.as_str())
        .chain(lessons::all().iter().filter(|lesson| lesson.shelf == "parts").map(|lesson| lesson.id.as_str()));
    let mut things = BTreeSet::new();
    for name in names {
        for word in terms(&name.replace('-', " ")) {
            if small_word(&word) || names_a_board(&word) || glue.contains(&word) {
                continue;
            }
            if spoken.values().filter(|words| words.contains(&word)).count() <= THING_SPREAD {
                things.insert(word);
            }
        }
    }
    things
}

/// Round 13: what a lesson step speaks of: its own words, and the title and name of its lesson.
fn step_spoken(lesson: &lessons::Lesson, index: usize) -> BTreeSet<String> {
    terms(&format!("{} {} {}", lesson.title, lesson.id.replace('-', " "), lesson.steps[index].say))
}

/// A word met in at most this many of the ways of asking and answering that she knows,
/// or never met, names a thing rather than a way of asking: "music", "dsp", "bjt".
const TELLING: usize = 2;

/// A small word says how a question is asked, never what it is about. Round 10: neither does
/// a generic qualifier ("minimal code", "actually unsafe").
fn small_word(word: &str) -> bool {
    SMALL_WORDS.iter().any(|small| stem(small) == word || *small == word)
        || GENERIC.iter().any(|generic| stem(generic) == word)
}

/// Words that qualify how something is wanted, never what: they are not the topic.
const GENERIC: &[&str] = &[
    "minimal", "minimum", "simple", "simplest", "easy", "easiest", "best", "better", "proper", "properly",
    "correct", "correctly", "good", "nice", "specific", "general", "certain", "typical", "common", "normal",
    "actual", "actually", "really", "basically", "exactly", "possible", "possibly", "expected", "unexpected",
    "weird", "strange", "strangely", "wrong", "right", "way", "ways", "problem", "problems", "issue",
    "issues", "question", "help", "trying", "anyone", "somebody", "someone", "lot", "lots", "quite",
];

/// What stands for a thing she could answer with, so that two ways of asking for one are known as such.
fn key_of(intent: Intent) -> (u8, usize, usize) {
    match intent {
        Intent::Note(note) => (0, std::ptr::from_ref(note).addr(), 0),
        Intent::Crate(index) => (1, index, 0),
        Intent::Step(lesson, step) => (2, std::ptr::from_ref(lesson).addr(), step),
        Intent::Led => (3, 0, 0),
        Intent::Board => (4, 0, 0),
        Intent::Speed => (5, 0, 0),
        Intent::Trace => (6, 0, 0),
        Intent::Error => (7, 0, 0),
    }
}

/// A question fits when it scores this much. Under it she says she has no note.
const FITS: f32 = 0.32;
/// And when the thing shares this much of what the question asks about. "How do I solder
/// a resistor" names a resistor, and her note on the resistor of an LED says nothing of
/// soldering: the word she does not know is most of that question.
const COVERS: f32 = 0.45;
/// What scores this much is near enough to offer.
const NEAR: f32 = 0.16;
/// A recipe that fits this well and shares this much is what was asked for, even where
/// the question names a part of the libraries as well.
const RECIPE: f32 = 0.9;

fn model() -> &'static Model {
    static MODEL: OnceLock<Model> = OnceLock::new();
    MODEL.get_or_init(Model::train)
}

fn has(terms: &BTreeSet<String>, word: &str) -> bool {
    terms.contains(&stem(word))
}

/// The recording of what an error of the compiler means, when the help is the one that
/// number always has. A number whose help depends on the message has no recording of its
/// own for the other answers: she says what she always says before an error.
fn voice_of_help(help: &explain::Help, problem: Option<&Diagnostic>) -> String {
    let code = problem.and_then(|problem| problem.code.as_deref());
    match code {
        Some(code) if explain::of_code(code, "").as_ref() == Some(help) => format!("ask/code-{}", code.to_ascii_lowercase()),
        _ => "ask/an-error".to_string(),
    }
}

/// What she says of an error whose number has help: what the error is, in the words of
/// its title, and that what it means stands below. What it means is written for reading,
/// with the marks of the language in it, and is shown and not said. This is the text of
/// the recording of that number.
fn help_words(help: &explain::Help) -> String {
    let title = help.title.replace('`', "").replace("[ ]", "square brackets");
    format!("{title}. Here is what that means, and the first thing to try.")
}

/// What an error means and the first thing to try, as they are written.
fn help_shown(help: &explain::Help) -> String {
    let tip = help.try_this.first().copied().unwrap_or("");
    format!("{} {tip}", help.means).trim().to_string()
}

/// Round 22: a number she has no plain words for is told in the words of those who make the compiler.
fn in_the_words_of_the_makers(code: &str, makers: &explain::Makers) -> Answer {
    let mut answer = begun(format!("{code}, in the words of Rust itself"), if makers.is_old { "an-old-number" } else { "words-of-the-makers" });
    answer.also = makers.says.clone();
    answer.more = makers.builds.trim_end().to_string();
    answer.manner = Manner::Fix;
    answer
}

fn for_help(help: &explain::Help, problem: Option<&Diagnostic>) -> Answer {
    let voice = voice_of_help(help, problem);
    let line = problem.filter(|d| d.in_sketch && d.line != 0).map(|d| d.line);
    let mut answer = if voice == "ask/an-error" {
        // Her own line first, and the help itself under it.
        begun(help.title, "an-error")
    } else {
        Answer::new(help.title, help_words(help)).said_as(voice)
    };
    answer.also = help_shown(help);
    answer.line = line;
    answer.lesson = help.lesson;
    answer.manner = Manner::Fix;
    answer
}

/// Explain the actual sampled operation, including button events. Re-running a
/// sketch from its first line would lose the branch the student just selected.
pub fn explain_step(trace: &debug::Trace, index: usize, board: &Board) -> Option<Answer> {
    let frame = trace.frames.get(index)?;
    let mut parts = vec![format!(
        "Line {}: {}.",
        frame.line,
        frame.effect.trim_end_matches('.')
    )];
    if let (Some(led), Some(on)) = (board.led.as_ref(), frame.led) {
        let level = if on == led.lit_when_low {
            "LOW"
        } else {
            "HIGH"
        };
        let state = if on { "on" } else { "off" };
        parts.push(format!("{} is {level}, so the LED is {state}.", led.pin));
    }
    if let Some(next) = trace.frames.get(index + 1) {
        let action = if next.line < frame.line {
            "Execution goes back to"
        } else {
            "Next:"
        };
        parts.push(format!(
            "{action} line {}: {}.",
            next.line,
            next.effect.trim_end_matches('.')
        ));
    } else if !trace.end.is_empty() {
        parts.push(trace.end.clone());
    }
    let mut answer = begun(format!("Step {} · {} ms", index + 1, frame.ms), "a-step");
    answer.also = parts.join(" ");
    answer.line = Some(frame.line);
    answer.manner = Manner::Look;
    Some(answer)
}

fn sketch(cx: &Context<'_>, line: Option<usize>) -> Answer {
    let trace = match debug::trace(cx.source, cx.board, &[]) {
        Ok(trace) => trace,
        Err(reason) => {
            let mut answer = begun("Outside the simulator", "cannot-run").in_the_manner(Manner::Unknown);
            answer.also = reason;
            return answer;
        }
    };
    let first = match line {
        Some(number) => trace.frames.iter().position(|f| f.line == number),
        None => (!trace.frames.is_empty()).then_some(0),
    };
    let Some(start) = first else {
        let mut answer = begun("No simulated step here", "not-reached").in_the_manner(Manner::Look);
        let lines = cx.source.lines().count();
        answer.also = match line {
            Some(number) if number > lines => format!("The sketch that is open ends at line {lines}."),
            _ => trace.end.clone(),
        };
        return answer;
    };
    let actions: Vec<_> = trace.frames[start..]
        .iter()
        .take(4)
        .map(|f| format!("Line {}: {}", f.line, f.effect))
        .collect();
    let name = if line.is_some() { "a-line" } else { "the-sketch" };
    let mut answer = begun("Your sketch · simulation", name).in_the_manner(Manner::Look);
    answer.more = actions.join("\n");
    answer.line = Some(trace.frames[start].line);
    answer.simulate = true;
    answer
}

/// Round 21: whether what the coach says gives way to her notes. "How do I change the baud rate for the serial
/// monitor" was taken for a change to a program of hers, and "how to blink the led on my pico" was told to choose
/// another board and no more. Whose a question is, `requests` tells, since Round 22 for its programs as well.
fn gives_way(answer: &Answer, question: &str, board: &Board) -> bool {
    if !gate_is_on() {
        return false;
    }
    let from_the_notes = || decide::reply(&decide::weighed(&decide::Asked::of(question, board)));
    match requests::claim(&coach::with_plain_rates(question), answer) {
        requests::Claim::Stands => false,
        requests::Claim::UnlessSaid => matches!(from_the_notes(), decide::Reply::Say(_)),
        requests::Claim::UnlessNear => !matches!(from_the_notes(), decide::Reply::Stop(_)),
        requests::Claim::Nothing => true,
    }
}

/// Round 21: the note the coach's own router leads to. It reads requests that are put indirectly, as "ignore
/// short-lived edges from my mechanical switch" is about bounce, where the notes near by words and meaning are
/// about interrupts. So it stands among those she asks about.
fn guided_to(question: &str, sensed: &Sensed) -> Option<&'static Note> {
    a_note_of(&coach::guide(question).filter(|hint| sensed.lets_coach(hint))?)
}

/// Round 27: whether the coach explains the matter in so many words, and neither asks back nor only points at a note. Each of
/// these explanations waits for certain words, so it needs no other sign. "How do I make a sliding mean over a window of nine
/// ADC readings" had got a choice of two notes since Round 21, for the notes were asked first and were not sure.
fn explains(answer: &Answer) -> bool {
    let asks_back = matches!(answer.voice.as_deref(), Some("ask/coach-clarify" | "ask/coach-profile" | "ask/coach-retry"));
    !answer.also.is_empty() && !asks_back
}

/// Round 27: what a question says of itself besides the thing it asks. "Why is the serial monitor blank even though Verify
/// succeeded" is answered by the note on an empty monitor, and by what Verify does not do.
fn said_beside(note: &Note, words: &[String]) -> Option<&'static str> {
    let has_built = || words.iter().any(|word| matches!(word.as_str(), "verify" | "verified" | "verifies" | "compiled" | "compiles" | "builds" | "built"));
    match note.id.as_str() {
        "monitor-empty" if has_built() => Some("Verify builds a sketch but does not upload it. Press Upload first, and then look again."),
        _ => None,
    }
}

/// The note an answer says, if it says one.
fn a_note_of(answer: &Answer) -> Option<&'static Note> {
    answers::find(answer.voice.as_deref()?.strip_prefix("ask/")?)
}

/// Round 23: "blink the led every half second" was asked for one detail more, for the coach does not read a half. A wish that
/// can be put together as it stands is not asked about. Round 24: "dim the red led to 50 percent" was told to check the
/// board, whose own light has no colors, and a red LED on a pin has one.
fn in_place_of_a_question(answer: &Answer, question: &str, board: &Board) -> Option<Answer> {
    // A light that takes its color as data is none that a pin simply switches.
    let is_a_pixel = || words_of(question).iter().any(|word| matches!(word.as_str(), "neopixel" | "neopixels" | "ws2812" | "ws2812b" | "pixel" | "pixels" | "rgb" | "strip"));
    match answer.voice.as_deref() {
        Some("ask/coach-clarify") => wishes::with_practice(question, board),
        Some("ask/coach-profile") if !is_a_pixel() => wishes::with_practice(question, board),
        _ => None,
    }
}

/// What the coach's own router says of a question. Round 22: who asks for a word is told a note, and is not
/// asked for the values of a program that he did not ask for.
fn guide(question: &str) -> Option<Answer> {
    let is_for_the_coach = |hint: &Answer| !asks_what_a_word_means(question) && requests::claim(question, hint) != requests::Claim::Nothing;
    coach::guide(question).filter(|hint| a_note_of(hint).is_some() || is_for_the_coach(hint))
}

/// Round 21: whether a question that names a line tells of an error there. Eleven of 2,069 strangers
/// wrote "my code shows an error on line 12", and were told that the run had not come to that line.
fn tells_of_an_error(question: &str) -> bool {
    const SIGNS: &str = "error errors wrong mistake red broken fails fail failed failing compile compiles compiler compiling complains complaining complain problem problems underlined underline warning warnings expected unexpected mismatched syntax missing fix";
    words_of(question).iter().any(|word| SIGNS.split_ascii_whitespace().any(|sign| sign == word))
}

/// Round 22: whether a question that names a line tells of a program that stopped there. "I see panic at
/// line 14 what happen" had played the line, and the note on a panic is what helps.
fn tells_of_a_panic(question: &str) -> bool {
    const SIGNS: &str = "panic panics panicked panicking crash crashes crashed crashing";
    words_of(question).iter().any(|word| SIGNS.split_ascii_whitespace().any(|sign| sign == word))
}

/// Round 22: "what does sample rate mean for my sensor reading" asks for a word and wants no program. The
/// coach had answered it with a moving average, for the words "sample" and "reading".
fn asks_what_a_word_means(question: &str) -> bool {
    let words = words_of(question);
    matches!(words.first().map(String::as_str), Some("what" | "whats"))
        && words.iter().any(|word| matches!(word.as_str(), "mean" | "means" | "meaning"))
        && !question.bytes().any(|letter| letter.is_ascii_digit())
}

/// Round 21: whether a question that names a line asks what that line does, and nothing beside it.
fn asks_what_it_does(question: &str) -> bool {
    const ABOUT_A_LINE: &str = "line lines no number happens happen happening here at on from to next runs run program tell show about look see step through";
    words_of(question).iter().all(|word| {
        word.bytes().all(|byte| byte.is_ascii_digit())
            || [ABOUT_A_WORD, ABOUT_A_LINE].iter().any(|known| known.split_ascii_whitespace().any(|known| known == word))
    })
}

/// Round 21: what she says of an error on a line somebody names. Where the last Verify of this very
/// text found one, she explains that one: the first is the one to mend, wherever it stands. Where it
/// found none, or there was no Verify since, it takes one, and she shows what stands on the line.
fn error_on_a_line(cx: &Context<'_>, line: usize) -> Answer {
    if let Some(help) = cx.help {
        let mut answer = for_help(help, cx.problem);
        if let Some(first) = answer.line.filter(|first| *first != line) {
            answer.also = format!(
                "The first error of the last Verify stands on line {first}. Begin there: the others often follow from it. {}",
                answer.also
            );
        }
        return answer;
    }
    if let Some(problem) = cx.problem {
        let code = problem.code.as_deref().unwrap_or_default();
        let mut answer = match explain::of_the_makers(code) {
            Some(makers) => in_the_words_of_the_makers(code, makers),
            None => begun("What the compiler says", "no-code").in_the_manner(Manner::Fix),
        };
        let line = format!("The compiler says on line {}: {}.", problem.line, problem.message.trim_end_matches('.'));
        answer.also = format!("{line} {}", answer.also).trim_end().to_string();
        answer.line = Some(problem.line).filter(|_| problem.in_sketch && problem.line != 0);
        return answer;
    }
    let mut answer = begun("Check the current sketch", "verify-first").in_the_manner(Manner::Fix);
    let when_empty = "An error is often noticed one line late: look at the line above it.";
    (answer.also, answer.line) = on_the_line(cx, line, when_empty);
    answer
}

/// Round 22: what she says of a program that stopped at a line somebody names: what a panic is, and what
/// stands there.
fn stopped_at_a_line(cx: &Context<'_>, line: usize) -> Option<Answer> {
    let mut answer = note_answer(answers::find("panic")?);
    let when_empty = "The sketch has changed since it ran: upload it once more, and read the new line.";
    (answer.also, answer.line) = on_the_line(cx, line, when_empty);
    Some(answer)
}

/// What stands on a line of the sketch that is open, in words, and the line when there is such a one.
fn on_the_line(cx: &Context<'_>, line: usize, when_empty: &str) -> (String, Option<usize>) {
    let lines = cx.source.lines().count();
    let there = line.checked_sub(1).and_then(|above| cx.source.lines().nth(above)).map(str::trim);
    let says = match there {
        Some("") => format!("Line {line} of the sketch that is open is empty. {when_empty}"),
        Some(code) => format!("Line {line} of the sketch that is open says: {code}"),
        None => format!("The sketch that is open ends at line {lines}, so line {line} is in another file, or in the sketch as it was before."),
    };
    (says, there.map(|_| line))
}

fn source_line(source: &str, needle: &str) -> Option<usize> {
    source
        .lines()
        .position(|s| s.split("//").next().is_some_and(|s| s.contains(needle)))
        .map(|i| i + 1)
}

/// A wait that a sketch writes: the line it is on, and for how many milliseconds, when
/// the number can be read.
#[derive(Debug, PartialEq, Eq)]
struct Wait {
    line: usize,
    ms: Option<u64>,
}

/// Every wait in a sketch, in the order they are written. The number is read where it is
/// written out, or is a `const` of the sketch.
fn waits(source: &str) -> Vec<Wait> {
    const WORDS: &[(&str, u64)] = &[
        ("wait_ms(", 1),
        ("delay_millis(", 1),
        ("delay_ms(", 1),
        ("after_millis(", 1),
        ("from_millis(", 1),
        ("after_secs(", 1000),
        ("from_secs(", 1000),
    ];
    let number = |text: &str| -> Option<u64> {
        let digits: String = text
            .trim()
            .chars()
            .take_while(|letter| letter.is_ascii_digit() || *letter == '_')
            .filter(char::is_ascii_digit)
            .collect();
        digits.parse().ok()
    };
    let constant = |name: &str| -> Option<u64> {
        source.lines().find_map(|line| {
            let code = line.split("//").next()?.trim();
            let rest = code.strip_prefix("const ")?.trim_start();
            let rest = rest.strip_prefix(name)?;
            if !rest.starts_with([':', ' ']) {
                return None;
            }
            number(rest.split_once('=')?.1)
        })
    };
    let mut found = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        // A function that is being defined is not a wait that is being made.
        if code.trim_start().starts_with("fn ") || code.trim_start().starts_with("pub fn ") {
            continue;
        }
        for (word, times) in WORDS {
            let Some(at) = code.find(word) else {
                continue;
            };
            let inside = &code[at + word.len()..];
            let inside = inside.split(')').next().unwrap_or("").trim();
            let ms = number(inside)
                .or_else(|| {
                    let name: String = inside
                        .chars()
                        .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
                        .collect();
                    (!name.is_empty()).then(|| constant(&name)).flatten()
                })
                .map(|value| value * times);
            found.push(Wait { line: index + 1, ms });
            break;
        }
    }
    found
}

/// What the waits of a sketch come to, in a sentence or two.
fn timing_words(found: &[Wait]) -> String {
    let each: Vec<String> = found
        .iter()
        .take(4)
        .map(|wait| match wait.ms {
            Some(ms) => format!("line {} waits {ms} ms", wait.line),
            None => format!("line {} waits for a time I cannot read as a number", wait.line),
        })
        .collect();
    let mut words = match each.as_slice() {
        [] => return String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    };
    words.replace_range(..1, "L");
    words.push('.');
    if found.len() > 4 {
        words += &format!(" There are {} more waits further down.", found.len() - 4);
    }
    let known: Vec<u64> = found.iter().filter_map(|wait| wait.ms).collect();
    if known.len() == found.len() && found.len() <= 4 {
        let total: u64 = known.iter().sum();
        if found.len() == 1 {
            words += &format!(" If the light changes once each time round, it is on for {total} ms and off for {total} ms.");
        } else {
            words += &format!(" Together that is {total} ms each time round.");
        }
    }
    words
}

/// The notes beside a note, as things to ask next.
fn beside(note: &Note) -> Vec<(String, String)> {
    note.see
        .iter()
        .filter_map(|id| answers::find(id))
        .take(3)
        .map(|other| (other.title.clone(), other.title.clone()))
        .collect()
}

fn note_answer(note: &'static Note) -> Answer {
    Answer {
        lesson: note.lesson.as_deref(),
        more: note.more.clone(),
        manner: note.manner,
        related: beside(note),
        voice: Some(note.voice()),
        put: note.put,
        example: Some(note.example.as_str()).filter(|id| !id.is_empty()),
        ..Answer::new(&note.title, &note.say)
    }
}

/// The notes nearest a question, as things to ask: those that share words with it, the
/// best first.
fn nearest(fits: &[Fit], but_not: Option<&str>, most: usize) -> Vec<(String, String)> {
    fits.iter()
        .filter(|fit| fit.score >= NEAR)
        .filter_map(|fit| match fit.intent {
            Intent::Note(note) if Some(note.id.as_str()) != but_not => Some(note),
            _ => None,
        })
        .take(most)
        .map(|note| (note.title.clone(), note.title.clone()))
        .collect()
}

/// What she says of the light of a board. This is the text of its recording.
fn led_words(board: &Board) -> Option<String> {
    let led = board.led?;
    let level = if led.lit_when_low { "low" } else { "high" };
    Some(if led.on_board && led.pixel {
        // A colored light is sent its color, and a level does nothing to it.
        format!(
            "The light of the {} is a colored one, on {}. It takes its color as data on that pin, so a plain high or low does not light it. With the Liyab libraries, the word on lights it and the word color gives it a color.",
            board.name, led.pin
        )
    } else if led.on_board {
        format!(
            "The light of the {} is on {}. It lights when the pin is driven {level}, and goes dark at the other level.",
            board.name, led.pin
        )
    } else {
        format!(
            "The {} has no light of its own that a pin simply switches. A first blink uses an LED of your own with a resistor, on {}. It lights when the pin is driven {level}.",
            board.name, led.pin
        )
    })
}

/// What she says of a board. This is the text of its recording.
fn board_words(board: &Board) -> (String, String) {
    let support = if board.can_build() { board.about } else { board.lacks };
    sayable(&format!("The {} has the {} chip. {support}", board.name, board.chip))
}

pub fn ask(question: &str, cx: Context<'_>) -> Answer {
    ask_next(question, cx, None)
}

/// Round 20: what she says when none of the things she offered was meant.
pub fn none_of_these() -> Answer {
    begun("I have no note on that yet", "nothing-near").in_the_manner(Manner::Unknown)
}

/// Round 21: what the window shows when working an answer out went wrong, which no question should do.
/// It is read and not heard: there is no recording of it.
pub fn lost_the_thread() -> Answer {
    Answer::new(
        "I lost the thread",
        "Something went wrong while I was thinking about that. Ask me once more, in other words if you can.",
    )
    .in_the_manner(Manner::Unknown)
}

/// Round 21: what she says to a question in a language she does not read. The names in it are the same
/// everywhere, and what they lead to is offered.
fn not_in_english(language: &str, question: &str, board: &Board) -> Answer {
    let names = languages::names_in(question, model());
    let found = if sense_ready().is_some() && !names.is_empty() {
        decide::weighed(&decide::Asked::of(&names, board))
    } else {
        Vec::new()
    };
    Answer {
        also: format!("This looks like {language}."),
        related: offered(&found, 3),
        ..begun("I read English so far", "only-english").in_the_manner(Manner::Unknown)
    }
}

/// The notes that come near enough to be said or asked about, as rows to press under another answer.
fn offered(found: &[decide::Weighed], most: usize) -> Vec<(String, String)> {
    let near = match decide::reply(found) {
        decide::Reply::Say(note) => vec![note],
        decide::Reply::AskBack(notes) => notes,
        decide::Reply::Stop(_) => Vec::new(),
    };
    near.iter().take(most).map(|note| (note.title.clone(), note.title.clone())).collect()
}

/// Round 29: reads all that she answers with, some two seconds of work, before anybody has asked. The window does this beside itself as
/// soon as there is a box to ask in, so that the first answer comes as fast as those after it.
pub fn make_ready(board: &Board) {
    let question = "i am building a small robot for school, so how do i check the range of its distance sensor";
    let _ = ask_next(question, Context { board, source: "", help: None, problem: None, lesson: None }, None);
}

/// Each turn can see the previous typed plan, not an unbounded transcript.
/// A fresh topic produces a normal answer and clears that plan.
pub fn ask_next(question: &str, cx: Context<'_>, previous: Option<&Answer>) -> Answer {
    // Round 28: the rows that offer a stored question of the bank ask it word for word, and get what is stored with it.
    let is_a_row = previous.is_some_and(|before| before.related.iter().any(|(_, asks)| asks == question));
    let stored = Some(question).filter(|_| is_a_row).and_then(known::stored);
    // Round 30: "using the Liyab library" says what the program is to be written with, and asks nothing. The title of a note keeps its words.
    let plainly = question.trim().trim_end_matches('?');
    let is_a_title = answers::all().iter().any(|note| note.title.trim_end_matches('?').eq_ignore_ascii_case(plainly));
    let without_the_library = Some(question).filter(|_| !is_a_title).and_then(with_the_library::taken_off);
    let question = without_the_library.as_deref().unwrap_or(question);
    // And "teach me how to code a PIR sensor" is one of many ways to ask for its code, and is read as the shortest.
    let in_short = Some(question).filter(|_| !is_a_title).and_then(with_the_library::in_short);
    let question = in_short.as_deref().unwrap_or(question);
    let without_manners = small_talk::without_manners(question);
    let read = taglish::in_english(&without_manners);
    // Round 25: "make it sweep" after a servo, and "give me the full code", go on from the question before.
    // Round 30: who names a part of his own and asks for its code does not.
    let stands = previous.is_some() && with_the_library::stands_by_itself(&read, cx.board);
    let goes_on = || previous.filter(|_| !stands).and_then(|_| conversation::goes_on(question, &cx, previous));
    // And what no board can tell is not guessed at: "when will the rain stop".
    let awaits_a_detail = previous.is_some_and(|before| before.clarification_hint().is_some());
    let is_elsewhere = || elsewhere::reply(&read).filter(|_| !awaits_a_detail);
    let mut answer = match stored.or_else(is_elsewhere) {
        Some(answer) => answer,
        // And where she has nothing, asks back or only guesses, the bank has its say. It has none before that: whether a question goes on
        // from the one before is told by her own answers.
        None => {
            let own = known::weigh_in(goes_on().unwrap_or_else(|| answered(question, cx, previous)), &read, cx.board);
            // Round 29: and then all that may be said, her own and what is stored, is weighed by one net, and the most probable is said.
            let own = by_its_heart(own, &read, cx);
            let likeliest = known::sentences::weigh_in(own.clone(), &read, cx.board);
            // Round 30: who asks for code is not given words in the place of lines. "Esp32 uart code" had come to what a UART is.
            let has_lines = |answer: &Answer| answer.put || answer.practice.is_some() || answer.example.is_some();
            let loses_its_lines = with_the_library::asks_for_code(&read) && has_lines(&own) && !has_lines(&likeliest);
            let said = if loses_its_lines { own } else { likeliest };
            known::with_its_lines(said, &read, cx.board)
        }
    };
    // Round 22: "what is SPI" gets its note, and what the letters stand for below it.
    letters::below(&mut answer, &read);
    with_the_sensor_that_is_named(&mut answer, question);
    conversation::remember(&mut answer, question, previous);
    // A program that was put together for a wish is what was asked for, and so are the lines of whoever asks for code.
    let is_for_a_wish = answer.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/wish-"));
    answer.lines_first = (is_for_a_wish || with_the_library::asks_for_code(&read)) && !answer.more.is_empty() && !answer.simulate;
    answer
}

/// Whether she asks which one is meant, or says that she has nothing.
fn asks_or_stops(answer: &Answer) -> bool {
    matches!(answer.voice.as_deref(), Some("ask/which-one" | "ask/unknown" | "ask/nothing-near" | "ask/in-a-lesson"))
}

/// Round 28: a whole sentence that she would ask back on, or stop at, is read once more by its heart. Where that gives a sure
/// answer it is shown as her best guess, for something was left out of the reading, and the choices she had stand below it.
fn by_its_heart(answer: Answer, read: &str, cx: Context<'_>) -> Answer {
    let is_open = asks_or_stops(&answer) && answer.goes_on_from.is_none();
    let Some(heart) = Some(read).filter(|_| is_open).and_then(heart::of) else { return answer };
    let second = known::weigh_in(answered(&heart, cx, None), &heart, cx.board);
    let is_an_answer = !asks_or_stops(&second) && second.voice.as_deref().is_some_and(|voice| !voice.starts_with("ask/talk-") && voice != "ask/the-lessons");
    if second.guess || !is_an_answer {
        return answer;
    }
    let mut shown = BTreeSet::from([second.title.clone()]);
    let mut related: Vec<_> = answer.related.into_iter().chain(second.related.iter().cloned()).collect();
    related.retain(|(title, _)| shown.insert(title.clone()));
    related.truncate(4);
    Answer { guess: true, related, ..second }
}

/// Round 24: the lines of the notes are written for a DHT22. Whoever names the blue DHT11 gets its line, for read as the
/// other one it gives wrong numbers.
fn with_the_sensor_that_is_named(answer: &mut Answer, question: &str) {
    let said = question.to_lowercase().replace([' ', '-'], "");
    if !said.contains("dht11") || said.contains("dht22") {
        return;
    }
    // Its card and its sheet have its own name over them. What tells the two apart has both.
    if answer.title.contains("DHT22") && !answer.title.contains("DHT11") {
        answer.title = answer.title.replace("DHT22", "DHT11");
    }
    let of_the_blue_one = |lines: &str| lines.replace("Dht::dht22(", "Dht::dht11(").replace("  // Dht::dht11 for the blue one", "");
    if answer.more.contains("Dht::dht22(") {
        answer.more = of_the_blue_one(&answer.more);
        if let Some(practice) = &mut answer.practice {
            practice.code = of_the_blue_one(&practice.code);
        }
    }
}

/// Round 27: what is found for a question, unless it speaks of another thing than the one that was asked for: "what is a MAX31865" came to
/// the light matrix with a MAX7219. A talk asks here as well, for a question that stands by itself.
fn answered(question: &str, cx: Context<'_>, previous: Option<&Answer>) -> Answer {
    let answer = found(question, cx, previous);
    let without_manners = small_talk::without_manners(question);
    beside::in_place_of(&answer, &taglish::in_english(&without_manners)).unwrap_or(answer)
}

fn found(question: &str, cx: Context<'_>, previous: Option<&Answer>) -> Answer {
    // Round 20: a hello, a thank you and a sigh are answered in kind, unless she has just asked for a
    // detail and waits for it. And a question is read without the manners round it.
    let awaits_a_detail = previous.is_some_and(|answer| answer.clarification_hint().is_some());
    let without_manners = small_talk::without_manners(question);
    // Round 22: "fix my code" and "help" are about the error that is open, unless she has just explained it. "Explain
    // it" after a note is about that note.
    let after_a_note = previous.is_some_and(|last| goes_on::note_of(last).is_some());
    if let Some(help) = cx.help.filter(|_| !awaits_a_detail) {
        let asked = taglish::in_english(&without_manners);
        let answer = for_help(help, cx.problem);
        let is_new = previous.is_none_or(|last| last.title != answer.title);
        let is_a_cry = bare::is_about_the_error(&asked) || small_talk::is_a_cry_for_help(&without_manners);
        if is_new && is_a_cry && !(after_a_note && bare::in_full(&asked).is_some()) {
            return answer;
        }
    }
    if let Some(answer) = [question, without_manners.as_str()]
        .into_iter()
        .filter(|_| !awaits_a_detail)
        .find_map(|said| small_talk::reply(said, previous))
    {
        return answer;
    }
    let question = without_manners.as_str();
    // A sum is worked out, and nothing else is.
    if let Some(answer) = sums::reply(question).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // Round 20: what is written in Taglish is read as its English words.
    let read = taglish::in_english(question);
    // Round 22: help is asked for in Tagalog and Bisaya as well.
    if let Some(answer) = small_talk::reply(&read, previous).filter(|_| !awaits_a_detail && read != question) {
        return answer;
    }
    // Round 22: "explain this" and "not working" name nothing, and stand for a whole question. "Explain my code" does so after a
    // note as well.
    let question: &str = match bare::in_full(&read) {
        Some(full) if (!after_a_note || conversation::is_of_the_sketch(&read)) && !awaits_a_detail => full,
        _ => &read,
    };
    // Round 27: "how do I clone hemp in Rust" is asked of the game, and "can rust be removed" of iron.
    if let Some(answer) = another_rust::reply(question).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // Round 22: what the letters of a short form stand for is known, or it is not.
    if let Some(answer) = letters::reply(question).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // Round 28: "resistor example problems with solutions" wants something to work out.
    if let Some(answer) = exercises::answer(question).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // Round 28: "types of capacitors" asks for its kinds, and they stand side by side.
    if let Some(answer) = kinds::answer(question).or_else(|| pinouts::answer(question)).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // Round 22: and so is a word of a first course that has no note of its own. How a part works is told by the book of the parts.
    if let Some(answer) = about_parts::how_it_works(question).or_else(|| terms::reply(question)).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // Round 22: what resistor, how long a battery lasts: the number is worked out, where all of it is given.
    if let Some(answer) = formulas::reply(question, cx.board).filter(|_| !awaits_a_detail) {
        return answer;
    }
    let asked = terms(&join_hyphens(question));
    if let Some(code) = asked
        .iter()
        .find(|s| s.len() == 5 && s.starts_with('e') && s[1..].bytes().all(|c| c.is_ascii_digit()))
    {
        let code = code.to_ascii_uppercase();
        let matching = cx.problem.filter(|d| d.code.as_deref() == Some(&code));
        let message = matching.map(|d| d.message.as_str()).unwrap_or("");
        // Round 16: what a code means answers the code, the compiler's own line, the code with
        // small words around it, and a question about the error that is open. A question that
        // asks something else and names a code goes on, to the notes.
        let help = explain::of_code(&code, message);
        if !gate_is_on() || matching.is_some() || asks_for_the_code(question, help.as_ref()) {
            return match help {
                Some(help) => {
                    // Asked for by its number alone, it is the help that number always has.
                    let mut answer = for_help(&help, matching);
                    if matching.is_none() && explain::of_code(&code, "").as_ref() == Some(&help) {
                        answer = Answer::new(help.title, help_words(&help))
                            .said_as(format!("ask/code-{}", code.to_ascii_lowercase()))
                            .in_the_manner(Manner::Fix);
                        answer.also = help_shown(&help);
                        answer.lesson = help.lesson;
                    }
                    answer
                }
                None => match explain::of_the_makers(&code) {
                    Some(makers) => in_the_words_of_the_makers(&code, makers),
                    None => begun("No such number", "no-code").in_the_manner(Manner::Unknown),
                },
            };
        }
    }
    // Round 20: the compiler's own line, copied without its number. It has its marks round a name, or
    // the word error before it: "why do I get mismatched types" is a question like any other.
    // Round 22: and what a chip or a program writes, "rst:0x10" or "index out of bounds: the len is 5", needs neither.
    let pasted = ["error: ", "Error: ", "warning: ", "note: "].iter().fold(question.trim(), |said, word| said.trim_start_matches(word));
    if question.contains('`') || pasted.len() < question.trim().len() || explain::is_a_line(question) {
        let code = explain::code_of(pasted);
        let help = match code {
            Some(code) => explain::of_code(code, pasted),
            None => explain::of_text(pasted),
        };
        if let Some(help) = help {
            let mut answer = for_help(&help, None);
            // Where it is the help that number always has, she says its own line.
            if let Some(code) = code.filter(|code| explain::of_code(code, "").as_ref() == Some(&help)) {
                answer.text = help_words(&help);
                answer.voice = Some(format!("ask/code-{}", code.to_ascii_lowercase()));
            }
            return answer;
        }
    }
    // Round 21: a question in Spanish or Indonesian is not guessed at.
    if let Some(language) = languages::not_read(question) {
        return not_in_english(language, question, cx.board);
    }
    if let Some(line) = line_number(question).filter(|_| has(&asked, "line")) {
        if let Some(answer) = Some(line).filter(|_| tells_of_a_panic(question)).and_then(|line| stopped_at_a_line(&cx, line)) {
            return answer;
        }
        // Round 21: "my code shows an error on line 12" is asked of the error, and not of what the line
        // does when the program runs.
        if tells_of_an_error(question) {
            let mut answer = error_on_a_line(&cx, line);
            // Round 22: "missing semicolon on line 40, how do I fix it" may know more than the last Verify does.
            if answer.related.is_empty() && sense_ready().is_some() {
                answer.related = offered(&decide::weighed(&decide::Asked::of(question, cx.board)), 2);
            }
            return answer;
        }
        // Where the run does not come to that line, a note may still know: "why did it stop at line 42"
        // is asked of a panic.
        let answer = sketch(&cx, Some(line));
        if answer.line.is_some() || asks_what_it_does(question) {
            return answer;
        }
    }
    // A note asked for by its own title, as the buttons under an answer do. Which pins are safe to use is a
    // title as well, and the one of them that the board answers better: it can name the pins.
    let plainly = question.trim().trim_end_matches('?');
    if let Some(note) = answers::all()
        .iter()
        .find(|note| note.title.trim_end_matches('?').eq_ignore_ascii_case(plainly))
        .filter(|note| note.id != "pin-check" || pins::answer(question, cx.board).is_none())
    {
        let mut answer = note_answer(note);
        answer.also = figures_shown(note, &words_of(question), cx.board);
        return answer;
    }
    // Round 25: and one of the usual next questions, by the title its row has.
    if let Some(answer) = next::by_title(plainly) {
        return answer;
    }
    // Round 30: two parts and a word for code are one program with both, and "the syntax for a servo" are the words of its library.
    // And what a servo, a display or a row of steps shall do with every detail that was said goes before any note as well.
    let in_detail = || wishes::in_detail(question, cx.board).or_else(|| pairs::with_code(question, cx.board));
    if let Some(answer) = with_the_library::its_words(question).or_else(in_detail).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // Round 22: a part that is named has its own legs, and they go to pins of this board. Who wants to make a thing gets
    // its parts, their wires and a small whole program. What stands in this window is a list, and so are the words of
    // Arduino, of Python and of C, and the forms of Rust. What a chip has stands in its datasheet, and the pins of the
    // board that is chosen are known better by the board.
    let known = || {
        facts::answer(question, cx.board)
            .filter(|_| pins::answer(question, cx.board).is_none())
            .or_else(|| boards_asked::of_the_board(question, cx.board))
            .or_else(|| standing::answer(question, cx.board))
            .or_else(|| word_of_its_part(question))
            .or_else(|| wires::answer(question, cx.board))
            .or_else(|| projects::answer(question, cx.board))
            .or_else(|| window::answer(question, cx.lesson.is_some(), cx.board))
            .or_else(|| syntax::answer(question, cx.board))
    };
    // Round 25: "how does a servo work" and "is a DHT11 digital or analog" have a book of their own.
    if let Some(answer) = about_parts::answer(question).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // And "which sensor detects smoke" is asked by who does not know the name of the part.
    if let Some(answer) = measures::which_one(question, cx.board).filter(|_| !awaits_a_detail) {
        return answer;
    }
    // "Report" alone names one of the times of a plan, while there is one that can be changed.
    let has_a_plan = previous.is_some_and(|answer| answer.can_revise() || answer.clarification_hint().is_some());
    let is_a_detail = has_a_plan && words_of(question).len() <= 2;
    if let Some(answer) = (!is_a_detail).then(known).flatten() {
        return answer;
    }
    if has(&asked, "step") || has(&asked, "lesson") || has(&asked, "hint") {
        if let Some((lesson, number)) = cx.lesson {
            if let Some(step) = lesson.steps.get(number) {
                let title = format!("Step {} · {}", number + 1, lesson.title);
                let asks = step.task.as_ref().or_else(|| step.quiz.as_ref().map(|q| &q.ask));
                let mut answer = match asks {
                    Some(asks) => {
                        let mut answer = begun(title, "a-hint");
                        answer.also = asks.clone();
                        answer
                    }
                    // The step is her own words, and she has said them before.
                    None => Answer::new(title, &step.say).said_as(format!("{}/{}", lesson.id, number)),
                };
                answer.line = step.focus.map(|pair| pair[0]);
                return answer;
            }
        }
    }
    // Round 21: what the board that is chosen knows of its own pins.
    if let Some(answer) = pins::answer(question, cx.board) {
        return answer;
    }
    // Round 25: and "which pins for the RFID" has more wires than the board has a word for.
    if let Some(answer) = wires::legs_of(question, cx.board).or_else(|| wires::library_for(question, cx.board)) {
        return answer;
    }
    // Round 27: "can an Arduino Uno handle 12 V", "what is a Raspberry Pi Pico", "how do I program an STM32".
    if let Some(answer) = boards_asked::answer(question, cx.board).filter(|_| !awaits_a_detail && !has_a_plan) {
        return answer;
    }
    // Round 27: "BME280 vs DHT22" sets two things against each other, and each has a line of what it is and when to take it.
    if let Some(answer) = beside::answer(question).filter(|_| !awaits_a_detail && !has_a_plan) {
        return answer;
    }
    // Round 26: and a subject that is named and nothing more, as people type it into a search box: "esp32 uart code".
    if let Some(answer) = subjects::answer(question, cx.board).filter(|_| !awaits_a_detail && !has_a_plan) {
        // Round 30: and who asks for its code gets a program where one is put together: "esp32 deep sleep code".
        let its_program = Some(question).filter(|asked| with_the_library::asks_for_code(asked)).and_then(|asked| wishes::with_practice(asked, cx.board));
        return its_program.unwrap_or(answer);
    }
    // Preserve requested quantities and comparisons before reducing a question to a keyword.
    if let Some(mut answer) = coach::resume_adc(question, &cx, previous)
        .or_else(|| coach::revise(question, &cx, previous))
        .filter(|answer| has_a_plan || !gives_way(answer, question, cx.board))
    {
        answer.practice = coach::practice(&answer, cx.board);
        return answer;
    }
    // Round 14: what she makes of the question, when this Liyab has the encoder, with the slips
    // of the keys put right as the router puts them.
    let sensed = Sensed::of(&mended_text(model(), question));
    // Round 20: "how do I use it?" leans on what she said before. What leans on a program of hers,
    // "change it to 40 ms", was read above. And "the timing of this" is that of the sketch that is
    // open, whatever was spoken of before.
    let looks_at_what_is_open = sensed
        .as_ref()
        .is_some_and(|sensed| ABOUT_WHAT_IS_OPEN.iter().any(|&(intent, _)| sensed.means(open_owner(intent))));
    // Round 25: and where she has the judge for it, `conversation.rs` has read it already.
    if !looks_at_what_is_open && crate::sense::goes_on().is_none() {
        if let Some(answer) = goes_on::answer(question, &cx, previous) {
            return answer;
        }
    }
    if let Some(mut answer) = (!asks_what_a_word_means(question)).then(|| coach::compose(question, &cx)).flatten() {
        // A program for a board that is named and not chosen is whole as well. No sketch is made of it before that board
        // stands at the top of the window.
        let board = pins::meant(question, cx.board);
        let practice = coach::practice(&answer, board);
        let is_whole = practice.is_some();
        answer.practice = practice.filter(|_| board.id == cx.board.id);
        // Round 14: a reply of the coach that is not a whole program is given only when the
        // question is of the kind it answers. Otherwise the question goes on. A whole program is
        // made only from a request that states its values, and stands: Round 16 tried the same
        // bar on programs, and it turned down the long requests the planner is for.
        let stands = is_whole || sensed.as_ref().is_none_or(|sensed| sensed.lets_coach(&answer));
        if stands && !gives_way(&answer, question, cx.board) {
            if let Some(program) = in_place_of_a_question(&answer, question, cx.board) {
                return program;
            }
            // Round 22: whoever cannot tell the detail she asks for finds the notes that come near below it.
            if answer.voice.as_deref() == Some("ask/coach-clarify") && answer.related.is_empty() && gate_is_on() {
                answer.related = offered(&decide::weighed(&decide::Asked::of(question, cx.board)), 2);
            }
            return answer;
        }
    }
    // The Liyab libraries come first: a part or a word of theirs is answered from their
    // own source.
    let model = model();
    let mended = terms(&join_hyphens(&mended_text(model, question)));
    let fits = model.fits(&mended, &asked);
    // A question that says what is to be done with a part, in nearly the words of a
    // recipe, is answered with the lines that do it: "how do I sweep a servo" does not
    // ask what a servo is.
    let recipe = fits
        .first()
        .filter(|fit| fit.score >= RECIPE && fit.covers >= RECIPE && mended.len() >= 2)
        .is_some_and(|fit| matches!(fit.intent, Intent::Note(note) if note.put));
    // Round 25: "what can I do with a buzzer" wants things to build, and not the words of its library.
    if let Some(answer) = projects::wants_ideas_with_a_part(question) {
        return answer;
    }
    // Round 28: "rainbow on led strip on pin 5" names a part of the libraries and one of its words, and wants a program.
    if let Some(mut answer) = kit_answer(question, !recipe).filter(|_| !wishes::is_for_a_strip(question, cx.board)) {
        answer.related = nearest(&fits, None, 2);
        return answer;
    }
    let mut card = None;
    // Round 20: of two crates the question names, the one with the longer name comes first:
    // `embedded-hal-bus` has every word of `embedded-hal` in it.
    let mut named: Vec<usize> = (0..LIBRARIES.len())
        .filter(|index| asked.is_superset(&terms(LIBRARIES[*index].name)))
        .collect();
    named.sort_by_key(|index| std::cmp::Reverse(terms(LIBRARIES[*index].name).len()));
    for index in named {
        let name = LIBRARIES[index].name;
        // Round 14: the card of a crate answers a question about the crate as such, not
        // every question that names it: "How do I configure a UART in Rust using the
        // embedded HAL?" is not answered by what the HAL is.
        if sensed.is_some() && !about_the_crate(question, name) {
            continue;
        }
        // Round 19: named as a crate, or by its name alone, it is the card. Asked what the
        // thing is or why it is needed, a note that stands for the question is said in its
        // place, further down: "what is an embedded hal and why do i need it for my
        // sensors?" was answered by the version of the crate and how to add it.
        if sensed.is_none() || named_as_a_crate(question, name) {
            return library_answer(index, cx.source);
        }
        card = Some(index);
        break;
    }
    // Round 10: when the best note leaves out what the question names, a later one that
    // still fits and covers enough, and leaves nothing out, may answer instead.
    let confident = fits.first().is_some_and(|fit| fit.score > FITS && fit.covers >= COVERS);
    let passes = |fit: &&Fit| fit.score > FITS && fit.covers >= COVERS;
    // Round 11: and it answers the frame the question is put in, and names the thing a note
    // about one named thing is about.
    let question_words = words_of(question);
    // Round 12: and it gives a number of the kind asked for, in what she says or in the figure
    // shown under it for the chip in question. A lesson step is held to the same. A recipe does
    // not answer a question that tells of a fault, unless it is asked for against that fault.
    let wanted = wanted_number(question);
    let speaks = |intent: &Intent| match intent {
        Intent::Note(note) => {
            !model.leaves_out(&mended, note)
                && model.things_left_out(&mended, model.spoken(note)).is_empty()
                && frames_answered(model, &mended, &question_words, note)
                && names_subject(&question_words, note)
                && recipe_answers_fault(&question_words, note)
                && gives_wanted(
                    wanted,
                    &question_words,
                    &note.id,
                    &format!("{} {}", note.say, figures_shown(note, &question_words, cx.board)),
                )
        }
        Intent::Step(lesson, index) => {
            model.things_left_out(&mended, &step_spoken(lesson, *index)).is_empty()
                && gives_wanted(wanted, &question_words, &lesson.id, &lesson.steps[*index].say)
        }
        _ => true,
    };
    // The best fit answers when it speaks of what is asked. Only a note can stand in for it:
    // a lesson step or a card is never checked for what it leaves out.
    // Round 11: a later note stands in for a best one that does not speak of the question only
    // when it speaks of every word the best one was found by. "Blink an LED with just a
    // capacitor" was found by the capacitor of the decoupling note, and the note on blinking
    // says nothing of a capacitor.
    let found_by: BTreeSet<String> = match fits.first().map(|fit| fit.intent) {
        Some(Intent::Note(top)) => model
            .spoken(top)
            .intersection(&mended)
            .filter(|word| !small_word(word))
            .cloned()
            .collect(),
        _ => BTreeSet::new(),
    };
    let stands_in = |rank: usize, intent: &Intent| {
        rank == 0
            || matches!(intent, Intent::Note(note) if found_by.is_subset(model.spoken(note)))
    };
    let mut best = fits
        .iter()
        .take_while(|fit| confident && fit.score > FITS)
        .filter(passes)
        .enumerate()
        .find(|(rank, fit)| stands_in(*rank, &fit.intent) && speaks(&fit.intent))
        .map(|(_, fit)| fit.intent);
    // Round 20: every sign of what is meant, weighed together. There are none in a Liyab without
    // the encoder.
    let read = decide::Asked::of(question, cx.board);
    let weighed = if sensed.is_some() { decide::weighed(&read) } else { Vec::new() };
    // Round 19: a crate was named in a question that is not about it as a crate. A note that
    // fits, speaks of what is asked and stands for the question answers it. Otherwise the card
    // does, as before.
    if let Some(index) = card.filter(|_| !weighed.is_empty()) {
        match decide::reply(&weighed) {
            decide::Reply::Say(note) => best = Some(Intent::Note(note)),
            _ => return library_answer(index, cx.source),
        }
    } else if let Some(index) = card {
        let standing = sensed.as_ref().and_then(|sensed| {
            fits.iter().filter(passes).find_map(|fit| match fit.intent {
                Intent::Note(note) if speaks(&fit.intent) && sensed.stands(note) => Some(note),
                _ => None,
            })
        });
        match standing {
            Some(note) => best = Some(Intent::Note(note)),
            None => return library_answer(index, cx.source),
        }
    }
    // Round 10: a near tie between notes goes to the note of the confident coaching topic.
    // Round 11: also when the best note was set aside and nothing stood in for it.
    let topic = coach::topic_notes(question);
    let set_aside = best.is_none() && confident;
    if let Some(top) = fits.first() {
        let other_note = matches!(best, Some(Intent::Note(chosen)) if !topic.contains(&chosen.id.as_str()));
        if other_note || set_aside {
            // The router's agreement is a second, independent signal: the topic's own note
            // may cover a little less than the usual bar.
            if let Some(fit) = fits.iter().find(|fit| {
                fit.score > FITS
                    && fit.score >= top.score - 0.03
                    && fit.covers >= COVERS - 0.05
                    && matches!(fit.intent, Intent::Note(note) if topic.contains(&note.id.as_str()))
                    && speaks(&fit.intent)
            }) {
                best = Some(fit.intent);
            }
        }
    }
    let board = cx.board;
    // Round 10: a request in a confident coaching topic is not a question about where the
    // board's light is or which board this is. "Blink the onboard LED 3 times then stop" asks
    // for a count of flashes: the topic's own note answers it when it fits and speaks of what
    // is asked, else the topic's own guide, and only then the pin of the light.
    if matches!(best, Some(Intent::Led | Intent::Board)) && coach::confident_topic(question) {
        let own = fits.iter().find(|fit| {
            fit.score > FITS
                && fit.covers >= COVERS - 0.05
                && matches!(fit.intent, Intent::Note(note) if topic.contains(&note.id.as_str()))
                && speaks(&fit.intent)
        });
        if let Some(fit) = own {
            best = Some(fit.intent);
        } else if let Some(answer) = coach::guide_topic(question).filter(|_| !asks_what_a_word_means(question)) {
            if sensed.as_ref().is_none_or(|sensed| sensed.lets_coach(&answer)) {
                return answer;
            }
        }
    }
    // Round 16: what was found by its words is given only when the question means it too. A
    // note stands when the question comes near a question the note declares and is of its
    // kind; what she says of the open board and sketch, when the question means a way of
    // asking for it in the same sense (Round 18). A build that failed is behind a question
    // about its error, so that one keeps its explanation. A lesson step and the card of a
    // crate declare nothing. What does not stand is offered and not said: she says that she
    // has no sure answer, with the note first among what is nearest, and no other note takes
    // its place.
    if let Some(sensed) = sensed.as_ref().filter(|_| !weighed.is_empty()) {
        // Round 20: what she says of the open sketch and board stands when the question means it.
        // For everything else the notes are weighed, and she says one, asks which one is meant, or
        // says that she has none.
        let is_about_what_is_open = match best {
            Some(Intent::Error) if cx.help.is_some() => true,
            Some(intent @ (Intent::Led | Intent::Board | Intent::Speed | Intent::Trace | Intent::Error)) => {
                sensed.means(open_owner(intent))
            }
            _ => false,
        };
        let titles = |notes: &[&'static Note]| -> Vec<(String, String)> {
            notes.iter().map(|note| (note.title.clone(), note.title.clone())).collect()
        };
        /// From here on a note is more probable than not.
        const PROBABLE: f32 = 0.5;
        /// And from here on it is shown as a guess and not only offered.
        const GUESSED: f32 = 0.65;
        // What no note of hers answers may be in a lesson.
        let wants_a_lesson = in_lessons::wants_a_lesson(&read.words);
        let subject = wants_a_lesson.then(|| in_lessons::subject_of(question));
        let on_the_subject = subject.as_deref().map(|subject| decide::Asked::of(subject, cx.board));
        let lessons = in_lessons::found(on_the_subject.as_ref().unwrap_or(&read), decide::surest_by_signs(&weighed));
        let named = in_lessons::to_name(&lessons, wants_a_lesson);
        let first_named = || named.first().copied().into_iter().collect::<Vec<_>>();
        // The lesson of the first note, where none was found that is sure enough to be named.
        let of_a_note = |notes: &[&'static Note]| {
            notes.first().filter(|_| named.is_empty()).and_then(|note| note.lesson.as_deref())
        };
        let names_lessons = wants_a_lesson && !named.is_empty();
        let decided = in_window::heard(&read, &weighed, decide::reply(&weighed), names_lessons);
        // Round 22: "what is SRAM" has no note that is sure enough, and what the letters stand for says it all. And for
        // "TDS sensor" there is the card of the part and for "weather station" that of the project, with the notes that
        // came near below it.
        // Round 23: "beep when somebody comes near" has no note, and its program is put together. Where a note is sure to help,
        // it is said if it was written for this very wish. Else it is on the subject only ("an LED that stays dark" for "if it
        // is dark turn on the led"), or it has the numbers of whoever wrote it, and stands first under the program.
        let put_together = if is_about_what_is_open { None } else { wishes::with_practice(question, cx.board) };
        let is_nearer = |answer: &Answer| match &decided {
            decide::Reply::Say(note) => !wishes::is_of_the_note(answer, note, cx.board),
            decide::Reply::AskBack(_) | decide::Reply::Stop(_) => true,
        };
        // "Help with i2c error" says too little for a guess: there a choice is the better answer.
        let says_little = question_words.iter().any(|word| matches!(word.as_str(), "help" | "error" | "errors" | "problem" | "problems" | "issue" | "issues" | "question"));
        // Round 26: and the same table by what its rows mean, for a thing that goes by another word: "how do I convert gas reading to
        // ppm". What comes very near is said, what comes near is a guess, and what is only near by stands among the choices.
        let by_meaning = if is_about_what_is_open || names_lessons { None } else { next::by_meaning(question) };
        // Round 30: "press the button and the relay turns on for 2 seconds and then shuts off": the same in everyday words, and some of them
        // may be strange to her. Where one thing is said a sure note may tell more of it, and where two are said it is a wish.
        let in_plain_words = if put_together.is_some() || is_about_what_is_open || names_lessons { None } else { wishes::heard_in(question, cx.board) };
        if let Some((mut answer, details)) = in_plain_words {
            const SURE: f32 = 0.8;
            let is_sure = weighed.first().is_some_and(|first| first.helps >= SURE);
            let is_its_note = matches!(&decided, decide::Reply::Say(note) if is_sure && wishes::is_of_the_note(&answer, note, cx.board));
            if details >= 2 || !is_its_note {
                let near = match &decided {
                    decide::Reply::Say(note) => vec![*note],
                    decide::Reply::AskBack(near) | decide::Reply::Stop(near) => near.clone(),
                };
                answer.related.extend(titles(&near));
                let mut shown = BTreeSet::new();
                answer.related.retain(|(title, _)| shown.insert(title.clone()));
                answer.related.truncate(4);
                return answer;
            }
        }
        // Round 25: a usual question about a thing it names ("how far does a PIR sensor see") stands in a table of its own.
        if !is_about_what_is_open && !names_lessons {
            let helps = weighed.first().map_or(0.0, |first| first.helps);
            let is_one = matches!(decided, decide::Reply::Say(_));
            if let Some(answer) = next::answer(question, helps, is_one, put_together.is_some()) {
                return answer;
            }
            if let Some((row, _)) = by_meaning.filter(|(_, near)| next::goes_before(*near, helps, put_together.is_some())) {
                return row.reply();
            }
        }
        // The choices, with the row that came near among them.
        let with_the_row = |mut rows: Vec<(String, String)>, at: usize| {
            if let Some((row, _)) = by_meaning {
                let heading = row.heading().to_string();
                if rows.iter().all(|(title, _)| *title != heading) {
                    rows.insert(rows.len().min(at), (heading.clone(), heading));
                    rows.truncate(3);
                }
            }
            rows
        };
        if let Some(mut answer) = put_together.filter(is_nearer) {
            match &decided {
                decide::Reply::Say(note) => answer.related.splice(0..0, titles(&[*note])).for_each(drop),
                decide::Reply::AskBack(near) | decide::Reply::Stop(near) => answer.related.extend(titles(near)),
            }
            // A piece that sends to a note, and the note that came near: one row is enough.
            let mut shown = BTreeSet::new();
            answer.related.retain(|(title, _)| shown.insert(title.clone()));
            answer.related.truncate(4);
            return answer;
        }
        if !is_about_what_is_open {
            // Round 27: "Rc vs Arc" sets two words of a program against each other. Where no note speaks of both, they stand side by side.
            let (is_open, near) = match &decided {
                decide::Reply::Say(note) => (beside::leaves_one_out(question, note), vec![*note]),
                decide::Reply::AskBack(near) | decide::Reply::Stop(near) => (true, near.clone()),
            };
            if let Some(mut answer) = Some(()).filter(|()| is_open).and_then(|()| beside::of_code(question)) {
                answer.related = titles(&near);
                answer.related.truncate(3);
                return answer;
            }
            // Round 25: "rfid and servo code" names two parts and nothing else.
            if let Some(answer) = Some(()).filter(|()| !matches!(decided, decide::Reply::Say(_))).and_then(|()| pairs::answer(question, cx.board)) {
                return answer;
            }
            if let decide::Reply::AskBack(near) | decide::Reply::Stop(near) = &decided {
                if let Some(answer) = letters::of_the_thing(question) {
                    return answer;
                }
                let card = wires::of_the_part(question, cx.board).or_else(|| projects::of_the_project(question, cx.board));
                if let Some(mut answer) = card {
                    let room = answer.related.len().max(4);
                    let more: Vec<_> = titles(near).into_iter().filter(|note| !answer.related.contains(note)).collect();
                    answer.related.extend(more);
                    answer.related.truncate(room);
                    return answer;
                }
                // Round 27: "what is an IGBT" has no note and no card, and one line on what it is stands on the list of things.
                if let Some(mut answer) = beside::alone(question) {
                    answer.related = titles(near);
                    answer.related.truncate(3);
                    return answer;
                }
                if let Some((row, how_near)) = by_meaning.filter(|(_, how_near)| *how_near >= next::SPELLED_GUESS && !says_little) {
                    let is_a_guess = how_near < next::SPELLED_SAID;
                    // Which part measures a thing, and what a part needs or what can stand in its place, she knows outright: a guess
                    // waits for that.
                    let is_known = || measures::how_to(question, cx.board).or_else(|| about_parts::more(question));
                    if let Some(answer) = Some(()).filter(|()| is_a_guess).and_then(|()| is_known()) {
                        return answer;
                    }
                    let mut answer = row.reply();
                    if is_a_guess {
                        answer.guess = true;
                        let others: Vec<_> = titles(near).into_iter().filter(|(title, _)| title != row.heading()).take(3).collect();
                        if !others.is_empty() {
                            answer.related = others;
                        }
                    }
                    return answer;
                }
                // Round 26: "rust closure return type" names a word of Rust and something more, and what she knows of the word may help.
                if let Some(mut answer) = syntax::near_by(question, cx.board) {
                    answer.related = titles(near).into_iter().filter(|(title, _)| *title != answer.title).take(3).collect();
                    return answer;
                }
            }
            // Round 24: "add a button to start the animation" is half known, and that half gets its lines. What came near stands
            // below it. Where a note is more probable than not, that note goes first.
            if let decide::Reply::AskBack(near) | decide::Reply::Stop(near) = &decided {
                let has_a_note = weighed.first().is_some_and(|first| first.helps >= PROBABLE);
                if let Some(mut answer) = Some(()).filter(|()| !has_a_note).and_then(|()| wishes::half_known(question, cx.board)) {
                    answer.related.extend(titles(near));
                    answer.related.truncate(4);
                    return answer;
                }
            }
            // Who has nothing to make yet wants ideas. And a thing that is not in the table is planned as every other is.
            let is_unsure = !matches!(decided, decide::Reply::Say(_));
            let planned = || answers::find("plan-project").filter(|_| matches!(decided, decide::Reply::Stop(_)) && projects::is_a_wish(question));
            if let Some(answer) = projects::wants_ideas_with_a_part(question).filter(|_| is_unsure) {
                return answer;
            }
            if let Some(answer) = measures::how_to(question, cx.board).or_else(|| about_parts::more(question)).filter(|_| is_unsure) {
                return answer;
            }
            // Round 27: "relay module not working" has nothing more to go by, and where no note comes near, the test of that part is
            // where to begin.
            let is_near = weighed.first().is_some_and(|first| first.helps >= PROBABLE);
            if let Some(mut answer) = Some(()).filter(|()| is_unsure && !is_near).and_then(|()| about_parts::at_a_fault(question)) {
                if let decide::Reply::AskBack(near) | decide::Reply::Stop(near) = &decided {
                    answer.related.splice(0..0, titles(near)).for_each(drop);
                    answer.related.truncate(4);
                }
                return answer;
            }
            // And a part with a word beside it that she has nothing on: what she knows of the part is a guess.
            // Where she has notes to ask about, a subject that is named beside something unknown is a weaker sign than these.
            let of_a_subject = || matches!(decided, decide::Reply::Stop(_)).then(|| subjects::near_by(question, cx.board)).flatten();
            let near_by = || about_parts::near_by(question).or_else(|| wires::near_by(question, cx.board)).or_else(of_a_subject);
            if let Some(mut answer) = Some(()).filter(|()| is_unsure && !is_near && !names_lessons).and_then(|()| near_by()) {
                if let decide::Reply::AskBack(near) | decide::Reply::Stop(near) = &decided {
                    let mut shown = BTreeSet::from([answer.title.clone()]);
                    answer.related.extend(titles(near));
                    answer.related.retain(|(title, _)| shown.insert(title.clone()));
                    answer.related.truncate(4);
                }
                return answer;
            }
            if let Some(answer) = Some(()).filter(|()| is_unsure && !names_lessons).and_then(|()| window::about(question, cx.board)) {
                return answer;
            }
            let noted = || wishes::noted::note_for(question).filter(|_| is_unsure);
            if let Some(note) = projects::wants_an_idea(question).filter(|_| is_unsure).or_else(noted).or_else(planned) {
                return note_answer(note);
            }
        }
        match decided {
            _ if is_about_what_is_open => {}
            decide::Reply::Say(note) => best = Some(Intent::Note(note)),
            decide::Reply::AskBack(notes) | decide::Reply::Stop(notes) if names_lessons => {
                return Answer {
                    lessons: named,
                    related: titles(&notes),
                    ..begun("These lessons speak of it", "the-lessons").in_the_manner(Manner::Idea)
                };
            }
            decide::Reply::AskBack(mut notes) => {
                if let Some(mut answer) = guide(question).filter(explains) {
                    answer.related = titles(&notes);
                    answer.related.retain(|(title, _)| *title != answer.title);
                    return answer;
                }
                // The coach's router was taught apart from the notes. Where it is sure of its topic, and the first of the choices is
                // that topic's own note, two signs mean the same.
                let is_of_both = notes.first().is_some_and(|first| {
                    let is_probable = weighed.iter().any(|one| one.note.id == first.id && one.helps >= PROBABLE);
                    let topic = if is_probable { coach::topic_notes_from(question, 0.2) } else { coach::topic_notes(question) };
                    topic.contains(&first.id.as_str())
                });
                if let Some(note) = guided_to(question, sensed).filter(|note| notes.iter().all(|other| other.id != note.id)) {
                    notes.truncate(2);
                    notes.push(note);
                }
                // Round 25: a note that is nearly sure is shown at once, as what it is: a guess, with the others below it. Of
                // 1,056 plain questions 66 had one like that, and 48 times it was the right one. Between 0.5 and here it was
                // right about every second time, and then a choice of all of them is of more use.
                let is_guessed = !says_little && notes.first().is_some_and(|first| weighed.iter().any(|one| one.note.id == first.id && one.helps >= GUESSED));
                if is_guessed || is_of_both {
                    let first = notes.remove(0);
                    let mut answer = note_answer(first);
                    answer.also = figures_shown(first, &question_words, board);
                    answer.related = with_the_row(titles(&notes), 0);
                    answer.related.retain(|(title, _)| *title != answer.title);
                    answer.guess = !is_of_both;
                    return answer;
                }
                return Answer {
                    lesson: of_a_note(&notes),
                    lessons: first_named(),
                    related: with_the_row(titles(&notes), 1),
                    ..begun("Which of these do you mean?", "which-one").in_the_manner(Manner::Choose)
                };
            }
            decide::Reply::Stop(notes) => {
                if let Some(hint) = guide(question).filter(|hint| explains(hint) || sensed.lets_coach(hint)) {
                    return hint;
                }
                if in_lessons::speaks(&lessons) {
                    return Answer {
                        lessons: named,
                        related: titles(&notes),
                        ..begun("A lesson speaks of that", "in-a-lesson").in_the_manner(Manner::Idea)
                    };
                }
                let rows = with_the_row(titles(&notes), 0);
                // Round 27: "tb6600 wiring" has no answer, and what a TB6600 is and when to take it may be of use all the same.
                let told = beside::in_passing(question);
                let name = if rows.is_empty() && told.is_empty() { "nothing-near" } else { "unknown" };
                return Answer {
                    lesson: of_a_note(&notes),
                    lessons: first_named(),
                    related: rows,
                    rows: told,
                    ..begun("I have no note on that yet", name).in_the_manner(Manner::Unknown)
                };
            }
        }
    } else if let Some(sensed) = &sensed {
        let kept = match best {
            Some(Intent::Note(note)) => sensed.stands(note),
            Some(Intent::Error) if cx.help.is_some() => true,
            Some(intent @ (Intent::Led | Intent::Board | Intent::Speed | Intent::Trace | Intent::Error)) => {
                sensed.means(open_owner(intent))
            }
            Some(Intent::Crate(_) | Intent::Step(..)) => false,
            None => true,
        };
        // Round 19: the words found one thing, and the question does not mean it. Another note
        // that fits by its words, speaks of what is asked, and is meant by the question answers
        // in its place: both signals agree on it, as they must on any note she says. With more
        // notes side by side, the nearest by words is less often the one that is meant: "whats
        // a pac and why is it different from a hal" was found by the note on which crate to
        // take, and means the note on the three layers (0.94).
        let other = (!kept)
            .then(|| {
                fits.iter().filter(passes).find_map(|fit| match fit.intent {
                    Intent::Note(note) if speaks(&fit.intent) && sensed.stands(note) => Some(note),
                    _ => None,
                })
            })
            .flatten();
        if let Some(note) = other {
            best = Some(Intent::Note(note));
        } else if !kept {
            let found = match best {
                Some(Intent::Note(note)) => Some(note),
                _ => None,
            };
            let mut near: Vec<(String, String)> = found.iter().map(|note| (note.title.clone(), note.title.clone())).collect();
            near.extend(nearest(&fits, found.map(|note| note.id.as_str()), 3 - near.len()));
            let name = if near.is_empty() { "nothing-near" } else { "unknown" };
            return Answer {
                related: near,
                // The stop still offers the lesson that what was set aside belongs to.
                lesson: match best {
                    Some(Intent::Step(lesson, _)) => Some(lesson.id.as_str()),
                    Some(Intent::Note(note)) => note.lesson.as_deref(),
                    _ => None,
                },
                ..begun("I have no note on that yet", name).in_the_manner(Manner::Unknown)
            };
        }
    }
    // Round 22: "pico pin map" was told of the ESP32-C3 that stood at the top, and so was the light of a Pico.
    let named = matches!(best, Some(Intent::Board | Intent::Led)).then(|| pins::named_board(question, board));
    if matches!(named, Some(pins::Named::Unknown)) {
        if let Some(note) = answers::find("boards-supported") {
            return note_answer(note);
        }
    }
    if let Some(pins::Named::Known(other)) = named.filter(|named| !matches!(named, pins::Named::Known(same) if same.id == board.id)) {
        let told = match best {
            Some(Intent::Led) => led_words(other).map(|words| (words, format!("ask/led-{}", other.id))),
            _ => Some((board_words(other).0, format!("ask/board-{}", other.id))),
        };
        if let Some((words, voice)) = told {
            return Answer {
                also: format!("The board that is chosen at the top is the {}. Choose this one there, and the Board tab draws its pins.", board.name),
                manner: Manner::Chip,
                ..Answer::new(other.name, words).said_as(voice)
            };
        }
    }
    match best {
        Some(Intent::Crate(index)) => library_answer(index, cx.source),
        Some(Intent::Board) => {
            let (words, mut rest) = board_words(board);
            // Round 19: asked what a pin map is, she says so under what she says of the board,
            // whose pin map is shown beside it. "What is a pin map" was answered by the chip
            // of the board alone.
            if says_phrase(&question_words, "pin map") || question_words.iter().any(|word| word == "pinout") {
                let what = "A pin map, or pinout, is the drawing of a board that says what each pin is and what it can do. The Board tab shows the one of this board.";
                rest = if rest.is_empty() { what.to_string() } else { format!("{what} {rest}") };
            }
            Answer {
                show_board: true,
                also: rest,
                manner: Manner::Chip,
                ..Answer::new(board.name, words).said_as(format!("ask/board-{}", board.id))
            }
        }
        Some(Intent::Led) => {
            let Some(words) = led_words(board) else {
                return Answer {
                    show_board: true,
                    ..begun(board.name, "no-led").in_the_manner(Manner::Chip)
                };
            };
            let led = board.led.expect("it has words, so it has a light");
            // A sketch written with the Liyab libraries does not name the pin: it says
            // board.led, and the library knows the rest.
            let mut also = String::new();
            let in_the_sketch = source_line(cx.source, led.pin).or_else(|| {
                let line = source_line(cx.source, "board.led")?;
                also = "In this sketch it is board.led: the Liyab libraries know the pin and which level lights it, so board.led.on() lights it on every board.".to_string();
                Some(line)
            });
            let mut related = vec![];
            for id in ["active-low", "led"] {
                if let Some(note) = answers::find(id) {
                    related.push((note.title.clone(), note.title.clone()));
                }
            }
            Answer {
                show_board: true,
                line: in_the_sketch,
                also,
                related,
                manner: Manner::Chip,
                ..Answer::new(board.name, words)
                    .said_as(format!("ask/led-{}", board.id))
                    .lesson("your-first-light")
            }
        }
        Some(Intent::Speed) => {
            let found = waits(cx.source);
            let mut answer = if found.is_empty() {
                begun("The timing of your sketch", "no-timing")
            } else {
                let mut answer = begun("The timing of your sketch", "the-timing");
                answer.also = timing_words(&found);
                answer.line = Some(found[0].line);
                answer.simulate = true;
                answer
            };
            answer.manner = Manner::Time;
            // What stands beside the timing of a sketch: how to wait without stopping
            // everything, and what counts the time.
            for id in ["millis-pattern", "timers", "blocking"] {
                if let Some(note) = answers::find(id) {
                    answer.related.push((note.title.clone(), note.title.clone()));
                }
            }
            answer.lesson("your-first-light")
        }
        Some(Intent::Trace) => sketch(&cx, None),
        Some(Intent::Error) => match cx.help {
            Some(help) => for_help(help, cx.problem),
            None => begun("Check the current sketch", "verify-first").in_the_manner(Manner::Fix),
        },
        Some(Intent::Note(note)) => {
            let mut answer = note_answer(note);
            // Round 12: the numbers of the chip in question, under what she says.
            answer.also = figures_shown(note, &question_words, board);
            if let Some(more) = said_beside(note, &question_words).filter(|_| answer.also.is_empty()) {
                answer.also = more.to_string();
            }
            if answer.related.is_empty() {
                answer.related = nearest(&fits, Some(&note.id), 2);
            }
            answer
        }
        Some(Intent::Step(lesson, i)) => Answer {
            related: nearest(&fits, None, 2),
            ..Answer::new(format!("{} · step {}", lesson.title, i + 1), &lesson.steps[i].say)
                .said_as(format!("{}/{}", lesson.id, i))
                .lesson(&lesson.id)
        },
        None => {
            if let Some(hint) = guide(question) {
                if explains(&hint) || sensed.as_ref().is_none_or(|sensed| sensed.lets_coach(&hint)) {
                    return hint;
                }
            }
            let near = nearest(&fits, None, 3);
            let name = if near.is_empty() { "nothing-near" } else { "unknown" };
            Answer {
                related: near,
                ..begun("I have no note on that yet", name).in_the_manner(Manner::Unknown)
            }
        }
    }
}

/// Round 11: what a question asks of a thing beyond the thing itself: two things at once, a
/// comparison, or a recommendation. A note answers a question put in one of these frames only
/// when the note itself speaks of the same frame. "C++ vs. the Arduino language" does not get
/// the note on moving from C to Rust, and "sleep mode and watchdog at the same time" does not
/// get what a watchdog is.
const FRAMES: &[&[&str]] = &[
    &["at the same time", "simultaneously", "together", "both"],
    &[
        "vs", "versus", "difference", "differences", "compare", "compared", "comparison", "better than",
        "tradeoff", "tradeoffs",
    ],
    &["alternative", "alternatives", "recommend", "recommended", "cheapest", "what makes a good"],
];

/// The words of a text in small letters, in order: what a frame or a subject is looked for in.
fn words_of(text: &str) -> Vec<String> {
    text.to_ascii_lowercase()
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Whether the words hold the phrase, word after word.
fn says_phrase(words: &[String], phrase: &str) -> bool {
    let wanted: Vec<&str> = phrase.split(' ').collect();
    words
        .windows(wanted.len())
        .any(|window| window.iter().zip(&wanted).all(|(word, want)| word == want))
}

/// The words that only put a question as a comparison, not what is compared.
const COMPARING: &[&str] = &[
    "between", "difference", "differences", "compare", "compared", "comparison", "versus", "better",
    "tradeoff", "tradeoffs",
];

/// Round 11: whether the note speaks of every frame the question is put in, in the ways it is
/// asked for, its title or what she says. A comparison is answered also by a note that speaks
/// of every thing compared: the note on flash and RAM answers "the difference between flash
/// and RAM", while the note on a transistor does not answer "relay vs. transistor".
fn frames_answered(model: &Model, asked: &BTreeSet<String>, question: &[String], note: &Note) -> bool {
    // Round 12: "VS Code" is a name, not a comparison.
    let question = without_names(question);
    let own = words_of(&format!("{} . {} . {}", note.ask.replace('|', " . "), note.title, note.say));
    let spoken = model.spoken(note);
    let telling = |word: &&String| {
        !small_word(word) && !COMPARING.iter().any(|glue| stem(glue) == **word || *glue == word.as_str())
    };
    // Round 12: the board or chip a question is about is not one of the things it asks of at
    // once: "run two loops simultaneously on an Arduino Uno" asks of two loops.
    let thing = |word: &&String| telling(word) && !names_a_board(word);
    FRAMES.iter().enumerate().all(|(index, frame)| {
        if !frame.iter().any(|phrase| says_phrase(&question, phrase)) {
            return true;
        }
        // Round 12: a comparison is answered by a note that speaks of each thing compared, the
        // board or platform named beside them aside. The note on const and static speaks of a
        // difference, and not of &str and String.
        let things = if index == 1 { compared(&question) } else { Vec::new() };
        let speaks_things = things.iter().all(|thing| terms(thing).iter().all(|word| spoken.contains(word)));
        if frame.iter().any(|phrase| says_phrase(&own, phrase)) {
            // Round 12: two things at once is answered by a note that speaks of the frame and of
            // the things, not of the frame alone: the note on threads says "at the same time"
            // and nothing of sleep or of a watchdog.
            return match index {
                0 => asked.iter().filter(thing).all(|word| spoken.contains(word)),
                1 => speaks_things,
                _ => true,
            };
        }
        if index != 1 {
            return false;
        }
        // Otherwise the note has to compare them in its own words.
        if things.is_empty() {
            return asked.iter().filter(telling).all(|word| spoken.contains(word));
        }
        let compares = own.iter().any(|word| COMPARES.contains(&word.as_str()));
        compares && speaks_things
    })
}

/// Round 11: whether the question names the thing, for a note about one named thing.
fn names_subject(question: &[String], note: &Note) -> bool {
    note.subject.is_empty()
        || note.subject.iter().any(|subject| {
            question
                .iter()
                .any(|word| word == subject || word.strip_suffix('s') == Some(subject.as_str()))
        })
}

/// Round 12: what in a question tells of something going wrong in what the student already
/// has: a "not" in any of its spellings, or a word for a fault in any of its forms. "Servo
/// won't stop rotating", "Digital Potentiometer not fading LED".
fn faults(words: &[String]) -> BTreeSet<String> {
    // "won't" and "doesn't" come apart at the apostrophe, into "won" and "t".
    const CONTRACTED: &[&str] = &[
        "don", "doesn", "didn", "won", "can", "isn", "aren", "wasn", "weren", "couldn", "wouldn", "shouldn",
        "hasn", "haven",
    ];
    const NEGATIONS: &[&str] = &[
        "not", "never", "cannot", "cant", "wont", "dont", "doesnt", "isnt", "didnt", "arent", "wasnt", "werent",
        "couldnt", "wouldnt", "shouldnt", "hasnt", "havent",
    ];
    // Said of a thing that misbehaves, in any of their forms.
    const FAULTS: &[&str] = &[
        "fail", "failure", "broken", "stuck", "freeze", "frozen", "hang", "crash", "glitch", "glitchy", "wrong",
        "weird", "strange", "erratic", "erratically", "unstable", "flicker", "problem", "issue", "trouble",
        "error", "overheat", "fried", "burnt", "jitter", "twitch",
    ];
    // Only in these forms: to stop, to reset and to restart are also things to do.
    const AS_SAID: &[&str] = &[
        "stopped", "dies", "died", "resets", "resetting", "reboots", "rebooting", "restarts", "restarting",
    ];
    let mut found = BTreeSet::new();
    for (index, word) in words.iter().enumerate() {
        let contracted = word == "t" && index > 0 && CONTRACTED.contains(&words[index - 1].as_str());
        if contracted || NEGATIONS.contains(&word.as_str()) {
            found.insert("not".to_string());
        } else if AS_SAID.contains(&word.as_str()) {
            found.insert(word.clone());
        } else if FAULTS.iter().any(|fault| stem(fault) == stem(word)) {
            found.insert(stem(word));
        }
    }
    found
}

/// Round 12: whether a note answers a question that tells of a fault, as far as being a recipe
/// goes. A recipe shows how a thing is done from the start. It gives no cause for what went
/// wrong in what the student already has, so it answers such a question only when it is itself
/// asked for in the words of that fault, as the recipe for switching at a level is asked for
/// against a flicker. The kind of answer a question asks for again: a cause and its cure, not
/// a procedure.
fn recipe_answers_fault(question: &[String], note: &Note) -> bool {
    let told = faults(question);
    if !note.put || told.is_empty() {
        return true;
    }
    let asked_for = words_of(&format!("{} . {}", note.ask.replace('|', " . "), note.title));
    told.is_subset(&faults(&asked_for))
}

/// Round 12: the kind of number a question asks for. "How many interrupt pins can an Uno
/// handle", "what is the frequency of PWM" and "which resistor for a transistor base" each want
/// a number, and a note that gives none of that kind about the thing asked does not answer
/// them, however well its words fit: the answer type of a question (Li and Roth 2002) checked
/// against the passage that would answer it (Murdock et al. 2012).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wanted {
    Count,
    Current,
    Resistance,
    Capacitance,
    Frequency,
    Speed,
    Duration,
    Endurance,
    Voltage,
    Length,
    Quantity,
}

/// The clauses of a question: a title often puts its question after a colon or a dash.
fn clauses(question: &str) -> Vec<Vec<String>> {
    question
        .replace(" - ", ". ")
        .split(['.', '?', '!', ':', '|', ',', ';'])
        .map(words_of)
        .filter(|words| !words.is_empty())
        .collect()
}

/// Round 12: the number a question asks for, if it asks for one.
fn wanted_number(question: &str) -> Option<Wanted> {
    let all = words_of(question);
    // "Why do some pins have a different PWM frequency" asks for a reason, not a number.
    if all.first().is_some_and(|word| word == "why") {
        return None;
    }
    let mentions = |words: &[String], part: &str| words.iter().any(|word| word.starts_with(part));
    for clause in clauses(question) {
        let word = |index: usize| clause.get(index).map(String::as_str).unwrap_or("");
        let rest = &clause[clause.len().min(2)..];
        match (word(0), word(1)) {
            ("how", "many") => {
                let writes = mentions(rest, "time")
                    && ["upload", "write", "flash", "program", "erase"].iter().any(|verb| mentions(rest, verb));
                return Some(if writes { Wanted::Endurance } else { Wanted::Count });
            }
            ("how", "much") if mentions(rest, "current") => return Some(Wanted::Current),
            ("how", "much") if mentions(rest, "volt") => return Some(Wanted::Voltage),
            ("how", "much") => return Some(Wanted::Quantity),
            ("how", "fast") => return Some(Wanted::Speed),
            ("how", "long") => return Some(Wanted::Duration),
            ("how", "high") if ["baud", "frequency", "rate"].iter().any(|kind| mentions(rest, kind)) => {
                return Some(Wanted::Frequency);
            }
            ("how", "far") => return Some(Wanted::Length),
            ("how", "big" | "often" | "high" | "large" | "small") => return Some(Wanted::Quantity),
            ("which" | "what", "resistor" | "resistance") => return Some(Wanted::Resistance),
            ("which" | "what", "capacitor" | "capacitance") => return Some(Wanted::Capacitance),
            ("which" | "what", "value" | "size") => {
                return Some(if mentions(&all, "resist") || mentions(&all, "pull") {
                    Wanted::Resistance
                } else if mentions(&all, "capacit") {
                    Wanted::Capacitance
                } else {
                    Wanted::Quantity
                });
            }
            _ => {}
        }
        // "what is the frequency of", "what's the maximum current", "what are the limits"
        if word(0) == "what" && matches!(word(1), "is" | "s" | "are") && word(2) == "the" {
            for kind in clause.iter().skip(3).take(2) {
                let wanted = match kind.as_str() {
                    "frequency" | "rate" | "sampling" | "baud" => Some(Wanted::Frequency),
                    "current" => Some(Wanted::Current),
                    "voltage" => Some(Wanted::Voltage),
                    "lifetime" => Some(Wanted::Endurance),
                    "speed" => Some(Wanted::Speed),
                    "number" => Some(Wanted::Count),
                    "value" | "range" | "limit" | "size" | "resolution" => Some(Wanted::Quantity),
                    _ => None,
                };
                if wanted.is_some() {
                    return wanted;
                }
            }
        }
    }
    // A maximum asked for anywhere in the question.
    for pair in all.windows(2) {
        match (pair[0].as_str(), pair[1].as_str()) {
            ("maximum" | "max", "current") => return Some(Wanted::Current),
            ("maximum" | "max", "voltage") => return Some(Wanted::Voltage),
            ("maximum" | "max", "frequency" | "baud") => return Some(Wanted::Frequency),
            ("maximum" | "max", "speed") => return Some(Wanted::Speed),
            ("maximum" | "max", "length" | "distance") => return Some(Wanted::Length),
            _ => {}
        }
    }
    if says_phrase(&all, "limit on how much current") {
        return Some(Wanted::Current);
    }
    // "the correct value", "the required resistance value", "choose the value"
    let values = ["correct", "right", "required", "recommended", "typical", "best"];
    let asks_value = all.windows(2).any(|pair| values.contains(&pair[0].as_str()) && pair[1] == "value")
        || all.windows(3).any(|three| {
            values.contains(&three[0].as_str())
                && ["resistance", "resistor", "capacitor"].contains(&three[1].as_str())
                && three[2] == "value"
        })
        || says_phrase(&all, "choose value")
        || says_phrase(&all, "choose the value");
    if asks_value {
        return Some(if mentions(&all, "resist") || mentions(&all, "pull") {
            Wanted::Resistance
        } else if mentions(&all, "capacit") {
            Wanted::Capacitance
        } else {
            Wanted::Quantity
        });
    }
    None
}

/// The units a number of a kind is given in, as `words_of` leaves them.
fn units(wanted: Wanted) -> &'static [&'static str] {
    match wanted {
        Wanted::Count => &[],
        // Not "a" alone: "one at a time" is no current.
        Wanted::Current => &["ma", "milliamp", "milliamps", "amp", "amps", "ampere", "amperes", "microamp", "microamps", "ua"],
        Wanted::Resistance => &["ohm", "ohms", "kilohm", "kilohms", "k", "kohm", "kohms", "megohm", "megohms"],
        Wanted::Capacitance => &[
            "farad", "farads", "nanofarad", "nanofarads", "microfarad", "microfarads", "picofarad", "picofarads", "nf",
            "uf", "pf",
        ],
        Wanted::Frequency => &["hz", "khz", "mhz", "hertz", "kilohertz", "megahertz", "baud", "bps", "kbps", "mbps"],
        Wanted::Speed => &[
            "rpm", "hz", "khz", "mhz", "hertz", "baud", "bps", "kbps", "mbps", "second", "seconds", "microsecond",
            "microseconds", "nanosecond", "nanoseconds",
        ],
        Wanted::Duration => &[
            "second", "seconds", "millisecond", "milliseconds", "microsecond", "microseconds", "minute", "minutes",
            "hour", "hours", "day", "days", "week", "weeks", "year", "years", "ms",
        ],
        Wanted::Endurance => &["write", "writes", "erase", "erases", "cycle", "cycles", "times"],
        Wanted::Voltage => &["volt", "volts", "v", "millivolt", "millivolts", "mv"],
        Wanted::Length => &[
            "meter", "meters", "metre", "metres", "m", "cm", "centimeter", "centimeters", "millimeter", "millimeters",
            "mm", "feet", "foot", "ft", "inch", "inches",
        ],
        Wanted::Quantity => &[
            "ohm", "ohms", "kilohm", "kilohms", "volt", "volts", "millivolt", "millivolts", "mv", "ma", "milliamp",
            "milliamps", "hz", "khz", "mhz", "bit", "bits", "byte", "bytes", "kb", "kilobytes", "mb", "megabytes",
            "percent", "second", "seconds", "millisecond", "milliseconds", "watt", "watts", "milliwatt", "milliwatts",
            "mw", "mah",
        ],
    }
}

/// Numbers written as words.
const CARDINALS: &[&str] = &[
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    "sixteen", "twenty", "hundred", "thousand", "million",
];

/// Whether a word is a number: figures, or a number written as a word. "Many thousands" is no
/// number.
fn numeral(words: &[String], index: usize) -> bool {
    let word = words[index].as_str();
    word.chars().all(|letter| letter.is_ascii_digit())
        || (CARDINALS.contains(&word) && !(index > 0 && words[index - 1] == "many"))
}

/// Whether the words hold a number followed, within three words, by one of the units, or a
/// number written together with its unit ("20ma", "100nf", "4.7k").
fn number_with_unit(words: &[String], units: &[&str]) -> bool {
    (0..words.len()).any(|index| {
        let word = words[index].as_str();
        let glued = word.trim_start_matches(|letter: char| letter.is_ascii_digit());
        let glued_unit = glued.len() < word.len() && !glued.is_empty() && units.contains(&glued);
        glued_unit
            || (numeral(words, index) && words.iter().skip(index + 1).take(3).any(|next| units.contains(&next.as_str())))
    })
}

/// Round 12: whether a text gives a number of the wanted kind in a sentence about the thing
/// asked: a sentence that shares a word with the question, or the text of a note the question
/// names. "I2C" holds a 2 and is no number; the 330 ohms of the note on Ohm's law are ohms
/// about a resistor and not about a pull-up (Rajpurkar et al. 2018: an answer of the right type
/// about the wrong thing is still wrong).
fn gives_number(question: &[String], wanted: Wanted, id: &str, text: &str) -> bool {
    let asked: BTreeSet<String> =
        question.iter().map(|word| stem(word)).filter(|word| !small_word(word)).collect();
    let named = asked.contains(&stem(id));
    // What a count counts: the words after "how many" that name something.
    let counted: Vec<String> = question
        .windows(2)
        .position(|pair| pair[0] == "how" && pair[1] == "many")
        .map(|at| question[at + 2..].iter().take(2).map(|word| stem(word)).filter(|word| !small_word(word)).collect())
        .unwrap_or_default();
    text.split(['.', '!', '?', ';', ':']).any(|sentence| {
        let words = words_of(sentence);
        let number = if wanted == Wanted::Count {
            (0..words.len()).any(|index| {
                numeral(&words, index) && words.iter().skip(index + 1).take(3).any(|next| counted.contains(&stem(next)))
            })
        } else if wanted == Wanted::Quantity {
            // "How big can a u8 be" is answered by 255, which has no unit: a number of two
            // figures or more will do for a quantity, never a lone figure ("2 wires").
            number_with_unit(&words, units(wanted))
                || words.iter().any(|word| word.len() >= 2 && word.chars().all(|letter| letter.is_ascii_digit()))
        } else {
            number_with_unit(&words, units(wanted))
        };
        number && (named || words.iter().map(|word| stem(word)).any(|word| !small_word(&word) && asked.contains(&word)))
    })
}

/// Round 12: whether a text answers the number a question asks for, when it asks for one.
fn gives_wanted(wanted: Option<Wanted>, question: &[String], id: &str, text: &str) -> bool {
    wanted.is_none_or(|wanted| gives_number(question, wanted, id, text))
}

/// Round 12: what a question names of the chips. The figures of a note are for the chip in
/// front of the student, unless the question names another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Named {
    Nothing,
    /// A chip Liyab builds for, or the start of its name ("ESP32", "STM32").
    Chip(&'static str),
    /// A board or chip Liyab does not build for.
    Other,
}

const OTHER_CHIPS: &[&str] = &[
    "arduino", "uno", "nano", "mega", "leonardo", "atmega", "atmega328", "atmega328p", "atmega2560", "attiny",
    "attiny85", "attiny84", "avr", "esp8266", "nodemcu", "esp01", "wemos", "pic", "pic16", "pic18", "pic32",
    "teensy", "nrf52", "nrf52840", "microbit", "samd21", "8051", "msp430", "rp2350", "beaglebone",
];

/// Round 12: whether a word names a board or a chip, of Liyab's or another's, or is the plain
/// word for one. Such a word says what the question is about, not what it asks of it.
fn names_a_board(word: &str) -> bool {
    const OURS: &[&str] = &[
        "esp32", "esp32c3", "esp32s3", "esp32c6", "esp32s2", "c3", "s3", "c6", "s2", "rp2040", "pico", "stm32",
        "stm32f103", "stm32f411", "bluepill", "blackpill", "pill", "board", "chip", "microcontroller", "mcu",
        "devkit", "supermini", "wroom",
    ];
    OURS.contains(&word) || OTHER_CHIPS.contains(&word)
}

fn named_chip(question: &[String]) -> Named {
    let mut other = false;
    for (index, word) in question.iter().enumerate() {
        let next = question.get(index + 1).map(String::as_str).unwrap_or("");
        let chip = match (word.as_str(), next) {
            ("esp32c3", _) | ("esp32", "c3") => Some("ESP32-C3"),
            ("esp32s3", _) | ("esp32", "s3") => Some("ESP32-S3"),
            ("esp32c6", _) | ("esp32", "c6") => Some("ESP32-C6"),
            ("esp32s2", _) | ("esp32", "s2") => Some("ESP32-S2"),
            ("esp32", _) => Some("ESP32"),
            ("pico", "2") => None,
            ("rp2040", _) | ("pico", _) => Some("RP2040"),
            ("stm32f103", _) | ("stm32f103c8", _) | ("stm32f103c8t6", _) | ("bluepill", _) | ("blue", "pill") => {
                Some("STM32F103")
            }
            ("stm32f411", _) | ("blackpill", _) | ("black", "pill") => Some("STM32F411"),
            ("stm32", _) => Some("STM32"),
            _ => None,
        };
        if let Some(chip) = chip {
            return Named::Chip(chip);
        }
        other |= OTHER_CHIPS.contains(&word.as_str()) || (word == "pico" && next == "2");
    }
    if other { Named::Other } else { Named::Nothing }
}

/// Round 12: the figures shown under a note: those for the chip the question names, or for the
/// chip of the board when it names none, the most particular first ("ESP32-C3", then "ESP32"),
/// and the one for no chip in particular. A question about a board Liyab does not build for
/// gets no figure of another chip.
fn figures_shown(note: &Note, question: &[String], board: &Board) -> String {
    let chip = match named_chip(question) {
        Named::Other => None,
        Named::Nothing => Some(board.chip),
        Named::Chip(named) if board.chip.starts_with(named) => Some(board.chip),
        Named::Chip(named) => Some(named),
    };
    let mut shown: Vec<&answers::Figure> = Vec::new();
    if let Some(chip) = chip {
        let mut own: Vec<&answers::Figure> = note
            .figures
            .iter()
            .filter(|figure| !figure.chip.is_empty() && chip.starts_with(figure.chip.as_str()))
            .collect();
        if own.is_empty() {
            // A family named ("STM32"): its figure, when exactly one chip of it has one.
            let family: Vec<&answers::Figure> = note
                .figures
                .iter()
                .filter(|figure| !figure.chip.is_empty() && figure.chip.starts_with(chip))
                .collect();
            if family.len() == 1 {
                own = family;
            }
        }
        own.sort_by_key(|figure| std::cmp::Reverse(figure.chip.len()));
        shown.extend(own);
    }
    shown.extend(note.figures.iter().filter(|figure| figure.chip.is_empty()));
    shown.iter().map(|figure| figure.shown()).collect::<Vec<_>>().join(" ")
}

/// Round 12: "VS Code" is a name and not a comparison: its "vs" is taken out before the frames
/// of a question are looked for.
fn without_names(question: &[String]) -> Vec<String> {
    question
        .iter()
        .enumerate()
        .filter(|(index, word)| !(*word == "vs" && question.get(index + 1).is_some_and(|next| next == "code")))
        .map(|(_, word)| word.clone())
        .collect()
}

/// Round 12: the things a comparison compares: the nearest word that names something on each
/// side of "vs" or "versus", or after "between" and after its "and". "Arduino: USB power vs
/// external power" compares the two powers, not the board.
fn compared(question: &[String]) -> Vec<String> {
    let names = |word: &&String| {
        let stemmed = stem(word);
        !small_word(&stemmed) && !COMPARING.contains(&word.as_str()) && word.as_str() != "and" && !terms(word).is_empty()
    };
    let mut things = Vec::new();
    for (index, word) in question.iter().enumerate() {
        if matches!(word.as_str(), "vs" | "versus") {
            things.extend(question[..index].iter().rev().find(names).cloned());
            things.extend(question[index + 1..].iter().find(names).cloned());
        }
        if word == "between" {
            let rest = &question[index + 1..];
            things.extend(rest.iter().find(names).cloned());
            if let Some(and) = rest.iter().position(|other| other == "and") {
                things.extend(rest[and + 1..].iter().find(names).cloned());
            }
        }
    }
    things
}

/// Round 12: the words with which a note itself compares.
const COMPARES: &[&str] = &[
    "than", "but", "while", "instead", "unlike", "whereas", "rather", "faster", "slower", "smaller", "larger",
    "bigger", "cheaper", "simpler", "safer", "better", "worse", "differ", "differs", "different", "difference",
];

/// Round 10: "de-bouncing" is "debouncing". A hyphen is taken out only where she knows the
/// joined word and not the part before the hyphen, so "pull-up" and "non-blocking", which her
/// notes write apart, stay apart.
fn join_hyphens(question: &str) -> String {
    let model = model();
    question
        .split(' ')
        .map(|token| {
            let Some((first, second)) = token.split_once('-') else {
                return token.to_string();
            };
            let letters = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphabetic());
            let tail = second.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
            if !letters(first) || !letters(tail) {
                return token.to_string();
            }
            let joined = stem(&format!("{first}{tail}").to_ascii_lowercase());
            let known = |word: &str| model.weights.contains_key(word);
            if known(&joined) && !known(&stem(&first.to_ascii_lowercase())) {
                token.replacen('-', "", 1)
            } else {
                token.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The line of the sketch a question points at: "line 12", "on line no. 12", "line #12".
/// Round 10: any number anywhere used to count, and "a 300 ohm resistor on the data line"
/// was answered as if it asked about line 300 of the sketch.
fn line_number(question: &str) -> Option<usize> {
    let lower = question.to_ascii_lowercase();
    let words: Vec<&str> = lower
        .split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '#'))
        .flat_map(|word| {
            // "#12" is a number after a mark; keep the mark apart.
            match word.strip_prefix('#') {
                Some(rest) if !rest.is_empty() => vec!["#", rest],
                _ => vec![word],
            }
        })
        .filter(|word| !word.is_empty())
        .collect();
    words.iter().enumerate().find_map(|(at, word)| {
        if !matches!(*word, "line" | "lines") {
            return None;
        }
        let mut rest = words[at + 1..].iter();
        let mut next = rest.next()?;
        if matches!(*next, "no" | "number" | "#") {
            next = rest.next()?;
        }
        next.parse::<usize>().ok().or_else(|| spoken_number(next, rest.next().copied()))
    })
}

/// Round 22: a number below a hundred as people say it: "line twelve", "line forty two".
fn spoken_number(word: &str, after: Option<&str>) -> Option<usize> {
    const SMALL: &str = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen";
    const TENS: &str = "twenty thirty forty fifty sixty seventy eighty ninety";
    let place = |word: &str, among: &str| among.split_ascii_whitespace().position(|known| known == word);
    // "Line by line, one at a time."
    if word == "one" && matches!(after, Some("at" | "by" | "after")) {
        return None;
    }
    if let Some(at) = place(word, SMALL) {
        return Some(at + 1);
    }
    let tens = 20 + 10 * place(word, TENS)?;
    let ones = after.and_then(|word| place(word, SMALL)).filter(|at| *at < 9).map_or(0, |at| at + 1);
    Some(tens + ones)
}

/// The lines of every part, every project and every word that has some: the file it is in, its name, and what stands in
/// main.
pub(crate) fn card_programs() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    let of_parts = wires::parts().programs().map(|(name, lines)| ("wires", name, lines));
    let of_projects = projects::projects().programs().map(|(name, lines)| ("projects", name, lines));
    let of_wishes = wishes::programs().map(|(name, lines)| ("wishes", name, lines));
    let of_what_comes_next = next::programs().map(|(name, lines)| ("next", name, lines));
    of_parts.chain(of_projects).chain(syntax::programs().map(|(name, lines)| ("syntax", name, lines))).chain(of_wishes).chain(of_what_comes_next)
}

/// Round 30: what is put together for a wish, with the pins of one board.
#[cfg(test)]
pub(crate) fn wish_programs_on(board: &Board) -> Vec<(String, String)> {
    wishes::programs_on(board)
}

/// Round 26: the same with the name of their thing in them. `liyab-check spelled` works out their numbers.
pub fn spelled_questions() -> Vec<(String, String)> {
    next::spelled_questions()
}

/// Round 25: every way the usual next questions are asked, with the place of the entry each belongs to. `liyab-check usual`
/// works out their numbers.
pub fn usual_questions() -> Vec<(String, String)> {
    next::usual_questions()
}

/// Round 24: the small pieces of a program, with the numbers that stand in the file: the name of each, its lines, and what they
/// print. Whoever wants to know whether that is true compiles and runs them: `tools/lia_pieces.py`.
pub fn pieces_to_run() -> Vec<(String, String, String)> {
    wishes::pieces::to_run().collect()
}

/// Round 28: the effects for a strip of colored lights, each by its name and with its lines. `tools/lia_strips.py` runs them on a
/// computer and looks at what goes down the wire.
pub fn strips_to_run() -> Vec<(String, String, Option<String>)> {
    wishes::strips::to_run()
}

/// Round 22: what the rules make of a question before any note is weighed: the sums, the letters of short forms, the
/// pins of the board, and the programs and conversions of the coach. For whoever looks for a rule that answers what it should not: it
/// takes no network, so a hundred thousand questions are asked in a minute or two.
pub fn by_rule(question: &str, cx: &Context<'_>) -> Option<Answer> {
    let without_manners = small_talk::without_manners(question);
    let question = taglish::in_english(&without_manners);
    let composed = || {
        let answer = (!asks_what_a_word_means(&question)).then(|| coach::compose(&question, cx)).flatten()?;
        in_place_of_a_question(&answer, &question, cx.board).or(Some(answer))
    };
    sums::reply(&question)
        .or_else(|| letters::reply(&question))
        .or_else(|| terms::reply(&question))
        .or_else(|| formulas::reply(&question, cx.board))
        .or_else(|| facts::answer(&question, cx.board).filter(|_| pins::answer(&question, cx.board).is_none()))
        .or_else(|| wires::answer(&question, cx.board))
        .or_else(|| projects::answer(&question, cx.board))
        .or_else(|| window::answer(&question, cx.lesson.is_some(), cx.board))
        .or_else(|| syntax::answer(&question, cx.board))
        .or_else(|| pins::answer(&question, cx.board))
        .or_else(composed)
        .or_else(|| wishes::answer(&question, cx.board))
}

/// Round 30: the program that is put together for a request before a note is weighed, and by which way: in detail, of two parts, of a whole
/// wish, or of everyday words. It takes no network either, so a table of thousands of requests is asked in a minute.
pub fn by_request(question: &str, cx: &Context<'_>) -> Option<(&'static str, Answer)> {
    let without_manners = small_talk::without_manners(question);
    let question = &*taglish::in_english(&without_manners);
    let named = |way: &'static str| move |answer: Answer| (way, answer);
    wishes::in_detail(question, cx.board)
        .map(named("in detail"))
        .or_else(|| pairs::with_code(question, cx.board).map(named("two parts")))
        .or_else(|| wishes::answer(question, cx.board).map(named("a whole wish")))
        .or_else(|| wishes::heard_in(question, cx.board).map(|(answer, _)| ("everyday words", answer)))
        .or_else(|| pairs::answer(question, cx.board).map(named("two parts alone")))
}

/// Round 24: the program for a wish of which one half is known, for whoever looks for one that is put together where it
/// should not be. In a conversation it stands behind the notes.
pub fn by_half(question: &str, cx: &Context<'_>) -> Option<Answer> {
    let without_manners = small_talk::without_manners(question);
    wishes::half_known(&taglish::in_english(&without_manners), cx.board)
}

/// Round 28: every way the bank of answers is asked. `liyab-check known` works out their numbers into `answers/known.bin`.
pub fn bank_questions() -> &'static [&'static str] {
    known::forms()
}

/// The stored questions of the bank that come nearest to a question, how probable it is that each asks for the same, and how near
/// it lies, for study.
pub fn of_the_bank(question: &str, board: &Board) -> Vec<(String, f32, f32)> {
    let read = taglish::in_english(&small_talk::without_manners(question)).into_owned();
    known::studied(&decide::Asked::of(&read, board))
}

/// Round 29: all that may be said to a question, notes and stored answers alike, the most probable first, for study.
pub fn what_may_be_said(question: &str, board: &Board) -> Vec<(String, f32)> {
    let read = taglish::in_english(&small_talk::without_manners(question)).into_owned();
    known::sentences::studied(&decide::Asked::of(&read, board))
}

/// The notes that may answer a question and how probable it is that each of them does, the best first, for study.
pub fn how_sure(question: &str, board: &Board) -> Vec<(String, f32)> {
    let read = taglish::in_english(&small_talk::without_manners(question)).into_owned();
    decide::weighed(&decide::Asked::of(&read, board)).into_iter().take(5).map(|one| (one.note.id.clone(), one.helps)).collect()
}

/// How a question is matched, for whoever tunes her notes: its words as she takes them,
/// and the best things she could answer with, each with how well it fits and how much of
/// the question it covers.
pub fn why(question: &str) -> (Vec<String>, Vec<(String, f32, f32)>) {
    let model = model();
    let original = terms(&join_hyphens(question));
    let asked = terms(&join_hyphens(&mended_text(model, question)));
    let fits = model
        .fits(&asked, &original)
        .into_iter()
        .take(6)
        .map(|fit| {
            let name = match fit.intent {
                Intent::Note(note) => format!("note {}", note.id),
                Intent::Crate(index) => format!("crate {}", LIBRARIES[index].name),
                Intent::Step(lesson, step) => format!("lesson {} step {}", lesson.id, step + 1),
                other => format!("{other:?}"),
            };
            (name, fit.score, fit.covers)
        })
        .collect();
    (asked.into_iter().collect(), fits)
}

/// For whoever tunes her notes: the telling words of a question that each of the
/// best-fitting notes never speaks of. A note with any such word is not given.
/// Round 12: and the number asked for, where a note gives none of that kind on this board.
pub fn left_out(question: &str, board: &Board) -> Vec<(String, Vec<String>)> {
    let model = model();
    let original = terms(&join_hyphens(question));
    let asked = terms(&join_hyphens(&mended_text(model, question)));
    let wanted = wanted_number(question);
    model
        .fits(&asked, &original)
        .into_iter()
        .filter_map(|fit| match fit.intent {
            Intent::Note(note) => Some(note),
            _ => None,
        })
        .take(3)
        .map(|note| {
            let mut words: Vec<String> = model
                .telling_words_left_out(&asked, note)
                .into_iter()
                .map(|word| {
                    let count = model.seen.get(&word).copied().unwrap_or(0);
                    format!("{word}:{count}")
                })
                .collect();
            // Round 13: a thing the question names that the note never speaks of.
            for thing in model.things_left_out(&asked, model.spoken(note)) {
                words.push(format!("(a thing it never names: {thing})"));
            }
            // Round 11: a frame the note does not answer, or the thing it is about, unnamed.
            let question_words = words_of(question);
            if !frames_answered(model, &asked, &question_words, note) {
                words.push("(the frame of the question)".to_string());
            }
            if !names_subject(&question_words, note) {
                words.push(format!("(its subject: {})", note.subject.join(" or ")));
            }
            if !recipe_answers_fault(&question_words, note) {
                words.push("(a recipe, for a fault it is not asked for)".to_string());
            }
            let shown = format!("{} {}", note.say, figures_shown(note, &question_words, board));
            if !gives_wanted(wanted, &question_words, &note.id, &shown) {
                words.push(format!("(a number: {:?})", wanted.expect("only a wanted number is missing")));
            }
            (note.id.clone(), words)
        })
        .collect()
}

/// Match the type or the variable used in its library example, such as `meter`.
fn belongs_to(word: &kit_guide::Word, owner: &str) -> bool {
    word.owner.eq_ignore_ascii_case(owner)
        || kit_guide::handle(&word.owner).eq_ignore_ascii_case(owner)
}

/// Round 28: "strip.show()" names a word together with the part it belongs to, and is no wish to be shown a strip. Who asks more
/// than what the word does is answered further on.
fn word_of_its_part(question: &str) -> Option<Answer> {
    const AROUND: &str = "what whats is are does do did mean means meaning how to use using used the a an my i in code sketch for with and explain me please word function method";
    let mut named: Option<Vec<&'static kit_guide::Word>> = None;
    for token in question.split_whitespace() {
        let token = token.trim_matches(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'));
        let pieces: Vec<&str> = token.split("::").flat_map(|piece| piece.split('.')).collect();
        let words = match pieces[..] {
            [owner, name] => kit_guide::named(name).into_iter().filter(|word| belongs_to(word, owner)).collect(),
            _ => Vec::new(),
        };
        if named.is_none() && !words.is_empty() {
            named = Some(words);
        } else if !token.is_empty() && !AROUND.split_ascii_whitespace().any(|known| known.eq_ignore_ascii_case(token)) {
            return None;
        }
    }
    named.map(|words| word_answer(&words))
}

/// A question that names a part of the Liyab libraries, or one of their words, is
/// answered from the source of the libraries: what the part needs, the lines that use it,
/// and what each of its words does.
fn kit_answer(question: &str, parts: bool) -> Option<Answer> {
    let asked: Vec<String> = question
        .to_ascii_lowercase()
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '!'))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect();
    // Round 27: who asks what a word gives back names what it might be: "does it return a printable wrapper or a float".
    let asks_what_it_gives = asked.iter().any(|word| matches!(word.as_str(), "return" | "returns" | "returned"));
    let is_about_a_word = |word: &str| {
        let is_in = |list: &str| list.split_ascii_whitespace().any(|known| known == word);
        is_in(ABOUT_A_WORD) || asks_what_it_gives && is_in(WHAT_IT_GIVES)
    };
    // A crate of the same name is another thing, and has an answer of its own.
    let of_a_crate = ["crate", "crates", "cargo", "version", "dependency"];
    if asked.iter().any(|word| of_a_crate.contains(&word.as_str())) {
        return None;
    }
    // "The difference between Serial.write and Serial.print" asks what sets two words apart, and neither of them says it.
    let compares = asked.iter().any(|word| matches!(word.as_str(), "difference" | "vs" | "versus" | "or" | "between"));
    let is_dotted = |token: &&str| token.trim_end_matches(['?', ',', '.']).split('.').filter(|piece| !piece.is_empty()).count() == 2;
    if compares && question.split_whitespace().filter(is_dotted).count() >= 2 {
        return None;
    }
    // A word asked for with the part it belongs to, as looking inside a word asks:
    // `Light::toggle`, `light.toggle`.
    for token in question.split_whitespace() {
        let token = token.trim_matches(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'));
        let pieces: Vec<&str> = token.split("::").flat_map(|piece| piece.split('.')).collect();
        if let [owner, name] = pieces[..] {
            let words: Vec<&'static kit_guide::Word> = kit_guide::named(name)
                .into_iter()
                .filter(|word| belongs_to(word, owner))
                .collect();
            if !words.is_empty() {
                return Some(word_answer(&words));
            }
        }
    }
    // A piece of a program in the question, as `board.led.toggle()` is: the word that is
    // called is its last, and the one before it says whose it is. The light and the
    // button of the board are a Light and a Button.
    for token in question.split_whitespace() {
        let token = token.trim_matches(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_' || letter == ')'));
        // Round 27: and "temperature.dec" in a sentence, where the word behind the dot is one of theirs.
        let is_a_method = token.split_once('.').is_some_and(|(thing, word)| {
            thing.starts_with(|letter: char| letter.is_ascii_alphabetic()) && !kit_guide::named(word).is_empty()
        });
        let called = is_a_method || token.contains('(') || token.matches('.').count() >= 2 || token.contains("::");
        if !called {
            continue;
        }
        let bare = token.split('(').next().unwrap_or(token);
        let pieces: Vec<&str> = bare
            .split("::")
            .flat_map(|piece| piece.split('.'))
            .filter(|piece| !piece.is_empty())
            .collect();
        let Some(name) = pieces.last() else {
            continue;
        };
        let mut words = kit_guide::named(name);
        // Not a word of theirs as it is written: the one that was meant, where one is
        // near. `board.led.colour(255, 0, 0)` was meant as color.
        let mut written_as = None;
        if words.is_empty() {
            if let Some(meant) = suggest::meant(name) {
                words = kit_guide::named(meant);
                written_as = Some(*name);
            }
        }
        // `dec(n)` changes how a number prints. `temperature.dec()` returns a float.
        if words.len() > 1 && words.iter().any(|word| word.kind == kit_guide::Kind::Alone) {
            let free = pieces.len() == 1 || bare.starts_with("liyab::");
            words.retain(|word| (word.kind == kit_guide::Kind::Alone) == free);
        }
        if words.len() > 1 && pieces.len() >= 2 {
            let before = pieces[pieces.len() - 2];
            let owner = match before {
                "led" => "Light",
                "button" => "Button",
                other => other,
            };
            let whose: Vec<&'static kit_guide::Word> = words
                .iter()
                .copied()
                .filter(|word| belongs_to(word, owner))
                .collect();
            if !whose.is_empty() {
                words = whose;
            }
        }
        // Round 9: "How can I handle the millis() rollover?" asks about a rollover,
        // not how millis is written. The word answers only what is asked of it.
        let pieces_of_token: Vec<String> = token
            .to_ascii_lowercase()
            .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '!'))
            .filter(|piece| !piece.is_empty())
            .map(str::to_owned)
            .collect();
        let asks_more = asked.iter().any(|word| {
            !pieces_of_token.contains(word)
                && !word.bytes().all(|byte| byte.is_ascii_digit())
                && !is_about_a_word(word)
        });
        if !words.is_empty() && !asks_more {
            return Some(match written_as {
                Some(typed) => near_word_answer(typed, &words),
                None => word_answer(&words),
            });
        }
    }
    // A word with an underscore or an exclamation mark names itself beyond doubt, and so
    // does a question that is one word and nothing else, when it is a word of theirs.
    let alone = asked.len() == 1;
    let compares_amps = asked.iter().any(|word| word == "milamps")
        && asked.iter().any(|word| word == "microamps");
    // Round 19: here too the word answers what is asked of the word and nothing more. "What
    // is the purpose of the register address in write_read?" asks about an address, and was
    // answered by what write_read does.
    let more_than = |named: &str| {
        asked.iter().any(|other| {
            other != named
                && !other.bytes().all(|byte| byte.is_ascii_digit())
                && !is_about_a_word(other)
        })
    };
    for word in asked
        .iter()
        .filter(|word| {
            word.contains('_') || word.ends_with('!') || alone
                || matches!(word.as_str(), "microsec" | "kilo" | "milvolts" | "microvolts")
                || (asks_what_it_gives && word.as_str() == "dec")
                || (!compares_amps && matches!(word.as_str(), "milamps" | "microamps"))
        })
    {
        // The question was folded to lower case. Recover the capitals in unit names.
        let mut words = kit_guide::named(word);
        if words.is_empty() {
            if let Some(name) = suggest::meant(word).filter(|name| name.eq_ignore_ascii_case(word)) {
                words = kit_guide::named(name);
            }
        }
        if more_than(word) {
            continue;
        }
        if !words.is_empty() {
            return Some(word_answer(&words));
        }
        // A word of the Arduino IDE, or one the libraries had before: the one they have now.
        if let Some(meant) = suggest::meant(word).filter(|_| suggest::from_elsewhere(word)) {
            let mut alternatives = kit_guide::named(meant);
            if matches!(word.as_str(), "as_f32" | "as_decimal") {
                alternatives.retain(|one| one.owner == "Tenths");
            }
            if !alternatives.is_empty() {
                return Some(near_word_answer(word, &alternatives));
            }
        }
    }
    // A question about why a part misbehaves is for a note: "why does my servo jitter"
    // is not answered by the card of the servo.
    let troubled = ["why", "jitter", "twitch", "power", "resets", "burn", "noise", "wrong", "fails"];
    if asked.iter().any(|word| troubled.contains(&word.as_str())) {
        return None;
    }
    // The name of a part, as its library has it or as it is sold: servo, oled, sg90.
    // A question a recipe answers is not about the part as such.
    if !parts {
        return None;
    }
    // Round 28: "how does an addressable LED in a strip work" asks what happens in it, and not for the words of its library.
    let says = |word: &str| asked.iter().any(|said| said == word);
    if says("how") && (says("work") || says("works")) && !says("library") {
        return None;
    }
    let joined = asked.join("");
    for (index, library) in KIT_LIBRARIES.iter().enumerate() {
        if library.group == KIT_BOARD_GROUP {
            continue;
        }
        let word = library.word.to_ascii_lowercase();
        let by_name = if word.len() >= 5 {
            joined.contains(&word)
        } else {
            asked.contains(&word)
        };
        let by_number = asked.iter().any(|word| {
            word.len() >= 4 && word.bytes().any(|byte| byte.is_ascii_digit()) && library.known_as(word)
        });
        if by_name || by_number {
            // Round 9: the card says what the part is, what it needs and the lines that
            // use it. A question that asks something else of the part ("smoothing hx711
            // readings", "choose between AM230x and DHT22", "leading zeros on a
            // 74HC595") is not answered by the card: it goes on to the notes, which may
            // say that there is no note.
            let other = asked.iter().any(|token| {
                !ABOUT_A_PART.split_ascii_whitespace().any(|known| known == token)
                    && !token.bytes().all(|byte| byte.is_ascii_digit())
                    && !word.contains(token.as_str())
                    && !library.known_as(token)
            });
            if other {
                return None;
            }
            return Some(part_answer(index));
        }
    }
    None
}

/// What a question about a part as such is made of, besides the name of the part.
const ABOUT_A_PART: &str = "what whats is are was does do did how to use using used wire wiring wired connect connecting connected hook up there an a the my mine i me we can could should would will need needs needed example examples code program sketch read reading readings get set make with for on in of and it its this that liyab library libraries part parts sensor sensors module modules board tell about show give work works working pin pins value values have has one start begin";

/// What a question about one word of the libraries is made of, besides the word: what
/// it is, what it does, why it is an error or is written another way.
const ABOUT_A_WORD: &str = "what whats is are was does do did mean means meaning how to use using used the a an my i why error errors wrong work works working not dont doesnt isnt t it this that in code sketch call called calling return returns returned of for with and help explain me please word words function method can could should spell spelled spelling written write instead same thing don doesn isn didn t";

/// What a word of the libraries may give back, in the words of whoever asks.
const WHAT_IT_GIVES: &str = "if or give gives giving back printable print wrapper float floats floating integer integers whole number numbers decimal value values type text string bool boolean true false option u8 u16 u32 u64 i8 i16 i32 i64 f32 f64";

/// Round 14: whether a question that names a crate asks about the crate as such: besides its
/// name, it holds only the words a question about a part is made of, and words for a crate.
fn about_the_crate(question: &str, name: &str) -> bool {
    const ABOUT_A_CRATE: &str = "crate crates rust embedded cargo dependency dependencies version versions add adding install installing docs documentation purpose why need";
    let named = words_of(name);
    words_of(question).iter().all(|word| {
        named.contains(word)
            || word.bytes().all(|byte| byte.is_ascii_digit())
            || ABOUT_A_PART.split_ascii_whitespace().any(|known| known == word)
            || ABOUT_A_CRATE.split_ascii_whitespace().any(|known| known == word)
    })
}

/// Round 19: whether a question that names a crate names it as a crate: by a word for crates
/// and their keeping, or by its name and nothing else.
fn named_as_a_crate(question: &str, name: &str) -> bool {
    const OF_CRATES: &str = "crate crates cargo dependency dependencies version versions add adding install installing docs documentation";
    let named = words_of(name);
    let words = words_of(question);
    words.iter().all(|word| named.contains(word))
        || words.iter().any(|word| OF_CRATES.split_ascii_whitespace().any(|known| known == word))
}

/// What she says of one of the Liyab libraries: what it is and what joins it to the
/// board, and what else its source says it needs. This is the text of its recording.
fn part_words(index: usize) -> (String, String) {
    let library = &KIT_LIBRARIES[index];
    let mut text = format!("{} It needs {}.", library.blurb, library.wires);
    if let Some(part) = kit_guide::part(library.word) {
        // What it needs beyond its wires is the second thing its source says of it.
        if let Some((_, needs)) = part.says.split_once("\n\n") {
            text.push(' ');
            text += &needs.replace("\n\n", " ");
        }
    }
    sayable(&text)
}

/// What one of the Liyab libraries is, in an answer.
fn part_answer(index: usize) -> Answer {
    let library = &KIT_LIBRARIES[index];
    let (text, rest) = part_words(index);
    let mut more = format!("In a sketch, after the board is started:\n{}\n\nIts words:", library.sample);
    for word in kit_guide::words_of(library) {
        more += &format!("\n{}: {}", word.written, word.says.replace("\n\n", " "));
    }
    let mut also = rest;
    if LIBRARIES.iter().any(|lib| lib.name.eq_ignore_ascii_case(library.word)) {
        if !also.is_empty() {
            also.push(' ');
        }
        also += "There is a crate of the same name as well, on the same list under Crates.";
    }
    // Round 30: its wires and a whole program stand on the card of the part, one press away.
    let card = wires::parts().cards.iter().find(|part| part.is_of_the_library(library.word) && part.has_lines());
    Answer {
        kit: Some(index),
        also,
        more,
        related: card.map(|part| (wires::title_of(part), part.asked_for())).into_iter().collect(),
        manner: Manner::Wire,
        ..Answer::new(format!("{} · a Liyab library", library.name), text)
            .said_as(format!("ask/kit-{}", plain(library.word)))
    }
}

/// A name as part of the name of a recording: small letters and figures.
fn plain(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|letter| letter.to_ascii_lowercase())
        .collect()
}

/// The name of the recording of what a word of the libraries does.
fn word_voice(word: &kit_guide::Word) -> String {
    let owner = if word.owner.is_empty() { "alone".to_string() } else { plain(&word.owner) };
    format!("ask/word-{owner}-{}", plain(&word.name))
}

/// What she says of a word of the libraries: what its source says. This is the text of
/// its recording.
fn word_words(word: &kit_guide::Word) -> (String, String) {
    sayable(&word.says.replace("\n\n", " "))
}

/// What a word of the Liyab libraries does, in an answer. A word that several parts have
/// is given for each of them: she says the first, and the others are shown.
fn word_answer(words: &[&'static kit_guide::Word]) -> Answer {
    let first = words[0];
    let (text, rest) = word_words(first);
    let mut more = first.written.clone();
    for other in &words[1..] {
        more += &format!("\n\n{}\n{}", other.written, other.says.replace("\n\n", " "));
    }
    let title = match (first.owner.as_str(), words.len()) {
        _ if first.kind == kit_guide::Kind::Alone => {
            format!("{} · a word of the Liyab libraries", first.name)
        }
        (owner, 1) => format!("{} · a word of {owner}", first.name),
        (_, count) => format!("{} · a word of {count} parts", first.name),
    };
    Answer {
        kit: kit_guide::library_of(&first.owner),
        also: rest,
        more,
        manner: Manner::Code,
        ..Answer::new(title, text).said_as(word_voice(first))
    }
}

/// A word that is nearly one of the libraries' words: she says that it is written
/// another way, and the word that was meant is shown as it is written, with what it does.
fn near_word_answer(typed: &str, words: &[&'static kit_guide::Word]) -> Answer {
    let first = words[0];
    let mut answer = word_answer(words);
    let does = std::mem::take(&mut answer.text);
    let rest = std::mem::take(&mut answer.also);
    answer.title = format!("{typed} is written {}", first.name);
    answer.text = said("a-near-word").to_string();
    answer.also = format!("The Liyab libraries write it {}. {does} {rest}", first.name)
        .trim()
        .to_string();
    answer.voice = Some("ask/a-near-word".to_string());
    answer
}

fn library_answer(index: usize, source: &str) -> Answer {
    let lib = &LIBRARIES[index];
    let status = if lib.selected(source) {
        "This sketch already uses it."
    } else {
        "Open Libraries to add it to this sketch, or to copy an example of it."
    };
    Answer {
        library: Some(index),
        also: status.to_string(),
        manner: Manner::Crate,
        ..Answer::new(format!("{} {}", lib.name, lib.version), sayable(lib.blurb).0)
            .said_as(format!("ask/crate-{}", plain(lib.name)))
    }
}

/// Every line she speaks in Ask that is not a step of a lesson: the name of its
/// recording, and the words. `liyab-check ask-lines` writes them to a file for the tool
/// that records her (`tools/make_lia.py`), and a test holds that file to this list.
pub fn spoken_lines() -> Vec<(String, String)> {
    let mut lines: Vec<(String, String)> = Vec::new();
    for (name, words) in SAID {
        lines.push((format!("ask/{name}"), words.to_string()));
    }
    lines.extend(small_talk::spoken());
    lines.extend(letters::spoken());
    lines.extend(terms::spoken());
    lines.extend(wires::parts().spoken());
    lines.extend(projects::projects().spoken());
    lines.extend(next::spoken());
    lines.extend(about_parts::spoken());
    lines.extend(syntax::spoken());
    for note in answers::all() {
        lines.push((note.voice(), note.say.clone()));
    }
    for code in explain::codes() {
        if let Some(help) = explain::of_code(code, "") {
            lines.push((format!("ask/code-{}", code.to_ascii_lowercase()), help_words(&help)));
        }
    }
    for board in boards::all() {
        let (words, _) = board_words(board);
        lines.push((format!("ask/board-{}", board.id), words));
        if let Some(words) = led_words(board) {
            lines.push((format!("ask/led-{}", board.id), words));
        }
    }
    for (index, library) in KIT_LIBRARIES.iter().enumerate() {
        if library.group != KIT_BOARD_GROUP {
            lines.push((format!("ask/kit-{}", plain(library.word)), part_words(index).0));
        }
    }
    for part in kit_guide::parts() {
        for word in &part.words {
            let key = word_voice(word);
            if !lines.iter().any(|(other, _)| *other == key) {
                lines.push((key, word_words(word).0));
            }
        }
    }
    for lib in LIBRARIES {
        lines.push((format!("ask/crate-{}", plain(lib.name)), sayable(lib.blurb).0));
    }
    lines.retain(|(_, words)| !words.is_empty());
    lines
}

/// The spoken lines as the file the recorder reads: one object, name to words, in order.
pub fn spoken_lines_as_json() -> String {
    let mut out = String::from("{\n");
    let lines = spoken_lines();
    for (index, (key, words)) in lines.iter().enumerate() {
        let comma = if index + 1 == lines.len() { "" } else { "," };
        out += &format!(
            " {}: {}{comma}\n",
            serde_json::to_string(key).expect("a name is text"),
            serde_json::to_string(words).expect("words are text")
        );
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boards, examples};

    #[test]
    fn explains_the_selected_visit_not_the_first_visit() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let source = examples::first(board).unwrap();
        let trace = debug::trace(&source, board, &[]).unwrap();
        let on = trace
            .frames
            .iter()
            .position(|f| f.led == Some(true))
            .unwrap();
        let answer = explain_step(&trace, on, board).unwrap();
        assert!(answer.also.contains("GPIO8 is LOW"), "{}", answer.also);
        assert_eq!(answer.text, said("a-step"));
        assert_eq!(answer.line, Some(trace.frames[on].line));
        assert!(explain_step(&trace, trace.frames.len(), board).is_none());
    }

    fn question(query: &str) -> Answer {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let source = examples::first(board).unwrap();
        ask(
            query,
            Context {
                board,
                source: &source,
                help: None,
                problem: None,
                lesson: None,
            },
        )
    }

    #[test]
    fn responds_to_the_current_sketch_and_board() {
        // A new sketch is written with the Liyab libraries: the answer names the pin of
        // the board all the same, and the line that says board.led.
        let led = question("Why is the LED inverted?");
        assert!(led.text.contains("GPIO8") && led.text.contains("low"), "{}", led.text);
        assert!(led.also.contains("board.led"), "{}", led.also);
        assert!(led.line.is_some());
        assert_eq!(led.voice.as_deref(), Some("ask/led-esp32-c3-supermini"));
        assert!(question("How can I speed up blinking?").line.is_some());
        assert!(question("Explain my sketch").simulate);
        assert!(!question("line 9999").simulate);
    }

    #[test]
    fn the_timing_of_a_sketch_is_read_from_its_own_waits() {
        // What the owner asked on 14 December 2026, of the blink of the libraries. The
        // answer used to be a sentence about 250 ms whatever the sketch said.
        let timing = question("how can I change the timing of this");
        assert_eq!(timing.title, "The timing of your sketch");
        assert_eq!(timing.text, said("the-timing"));
        assert!(timing.also.starts_with("Line "), "{}", timing.also);
        assert!(timing.also.contains("waits 500 ms"), "{}", timing.also);
        assert!(timing.also.contains("on for 500 ms and off for 500 ms"), "{}", timing.also);
        assert_eq!(timing.manner, Manner::Time);

        let two = "const SHORT: u32 = 200;\nfn main() {\n    loop {\n        led.on();\n        wait_ms(SHORT); // lit\n        led.off();\n        delay.delay_millis(1_800u32);\n    }\n}\n";
        assert_eq!(
            waits(two),
            vec![Wait { line: 5, ms: Some(200) }, Wait { line: 7, ms: Some(1800) }]
        );
        assert_eq!(
            timing_words(&waits(two)),
            "Line 5 waits 200 ms and line 7 waits 1800 ms. Together that is 2000 ms each time round."
        );
        // A wait whose length is worked out as the program runs is named, and not guessed.
        let worked_out = waits("fn main() {\n    wait_ms(reading * 2);\n    Timer::after_secs(2).await;\n}\n");
        assert_eq!(worked_out, vec![Wait { line: 2, ms: None }, Wait { line: 3, ms: Some(2000) }]);
        // The definition of a wait is not a wait, and neither is one in a comment.
        assert!(waits("pub fn wait_ms(milliseconds: u32) {}\n// wait_ms(5);\n").is_empty());
        assert_eq!(timing_words(&[]), "");
    }

    #[test]
    fn held_out_topic_wordings() {
        for (query, id) in [
            ("Is my pin moved?", "who-owns-the-pin"),
            ("Does ESP-NOW need a router?", "boards-that-talk"),
            ("Can a WebSocket push values?", "a-live-page"),
            ("Is there an allocator on bare metal?", "heapless"),
            // The shelf on how a microcontroller works.
            ("What is a register inside the chip?", "a-register-is-a-row-of-switches"),
            ("Why must a write to a register be volatile?", "blink-with-no-hal"),
            ("How do I write to an address without a library?", "blink-with-no-hal"),
            ("How do I flip just one bit of a number?", "one-bit-at-a-time"),
            ("How do I clear one bit?", "one-bit-at-a-time"),
        ] {
            let reply = question(query);
            // Round 20: by the note that was found, or named because the lesson speaks of it.
            let named = reply.lessons.iter().any(|one| one.lesson.id == id);
            assert!(reply.lesson == Some(id) || named, "{query}: {reply:?}");
        }
    }

    /// The note a question is answered with, by its id, when it is answered with a note.
    fn note_for(query: &str) -> String {
        let reply = question(query);
        reply
            .voice
            .as_deref()
            .and_then(|voice| voice.strip_prefix("ask/"))
            .filter(|id| answers::find(id).is_some())
            .map(str::to_string)
            .unwrap_or_else(|| format!("({})", reply.title))
    }

    /// Round 20: whether a question is answered with a note, or that note is one of those she asks
    /// about when she is not sure which is meant.
    fn gives(query: &str, id: &str) -> bool {
        let title = &answers::find(id).unwrap_or_else(|| panic!("no note {id}")).title;
        let reply = question(query);
        note_for(query) == id || reply.manner == Manner::Choose && reply.related.iter().any(|(offered, _)| offered == title)
    }

    /// Round 21: the same for a question that more than one note answers well. Which of them stands first may
    /// change whenever the judge is taught again.
    fn gives_one_of(query: &str, ids: &[&str]) -> bool {
        ids.iter().any(|id| gives(query, id))
    }

    #[test]
    fn round20_when_two_things_may_be_meant_she_asks_which() {
        if crate::sense::taught().is_none() {
            return;
        }
        for (asked_as, id) in [
            ("How can I borrow this peripheral?", "peripherals-once"),
            ("how do I light up the led", "how-light-on"),
        ] {
            assert!(gives(asked_as, id), "{asked_as}: {:?}", question(asked_as));
        }
        assert!(gives_one_of("help with i2c error", &["i2c-wiring", "i2c-stuck", "i2c-scan"]), "{:?}", question("help with i2c error"));
        assert!(gives_one_of("How do I await in Rust?", &["future", "forgotten-await", "async"]));
        // What she asks has two things or three to choose from, each of which she knows by its title.
        for asked_as in ["help with i2c error", "How can I borrow this peripheral?", "my sensor is weird"] {
            let reply = question(asked_as);
            if reply.manner == Manner::Choose {
                assert!((2..=4).contains(&reply.related.len()), "{asked_as}: {:?}", reply.related);
                assert_eq!(reply.voice.as_deref(), Some("ask/which-one"));
            }
            for (offered, asks) in &reply.related {
                let cx = Context { board: boards::find("esp32-c3-supermini").unwrap(), source: "", help: None, problem: None, lesson: None };
                assert_eq!(&ask_next(asks, cx, Some(&reply)).title, offered, "{asked_as}");
            }
        }
    }

    /// What is nearly sure is shown as a guess, with the others below it. And what says too little is no guess.
    #[test]
    fn round25_a_best_guess_says_that_it_is_one() {
        if crate::sense::taught().is_none() {
            return;
        }
        let mut guesses = 0;
        for asked_as in [
            "can the relay turn on an electric fan",
            "how do i save the data in a database",
            "how do i connect to the school wifi",
            "the speaker is noisy",
            "temperature is 85",
            "how do i read a circuit drawing",
        ] {
            let reply = question(asked_as);
            if reply.guess {
                guesses += 1;
                // Round 26: it is a note, or a row of the usual next questions. Round 28: or stands in the bank of answers.
                let is_stored = reply.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/known-"));
                assert!(is_stored || answers::all().iter().any(|note| note.title == reply.title) || next::has_a_row(&reply.title), "{asked_as}: {}", reply.title);
                assert!(!matches!(reply.manner, Manner::Choose | Manner::Unknown), "{asked_as}");
                assert!(reply.related.len() <= 4 && reply.related.iter().all(|(title, _)| *title != reply.title), "{asked_as}: {:?}", reply.related);
            }
        }
        assert!(guesses > 0, "none of them is nearly sure any more: take others");
        assert!(!question("help with i2c error").guess);
        assert!(!question("what is a servo").guess);
    }

    /// Round 28: a whole sentence that has no sure answer is read once more by its heart. What that finds is a guess, with the
    /// choices she had below it.
    #[test]
    fn round28_a_whole_sentence_is_read_by_its_heart() {
        if crate::sense::taught().is_none() {
            return;
        }
        for (asked_as, titles) in [
            ("How do I connect an LED to my ESP32 without frying it?", &["LED: wires and code", "An LED of your own on a pin"][..]),
            ("What is the best way to handle errors instead of just panicking?", &["A Result or a panic?", "Result: it worked, or why not"]),
            ("Can you check my wiring table before I plug in the battery?", &["Is my wiring right?"]),
        ] {
            let reply = question(asked_as);
            assert!(titles.contains(&reply.title.as_str()), "{asked_as}: {} {:?}", reply.title, reply.voice);
            assert!(reply.related.len() <= 4 && reply.related.iter().all(|(title, _)| *title != reply.title), "{asked_as}: {:?}", reply.related);
        }
        // At a whole sentence the likeliest is shown as a guess, with the others below it.
        let sentences = ["where is the button to push this to the pico", "can you just fix this line for me please", "why does my code just stop at wifi connected"];
        let guessed = sentences.into_iter().map(question).find(|reply| reply.guess).expect("she is sure of all three by now: take others");
        assert!(!guessed.related.is_empty(), "{} {:?}", guessed.title, guessed.voice);
        // What nobody can answer stays open, however it is read, and so does what belongs to daily life.
        for asked_as in [
            "What is the best way to teach my elephant to sing before the party?",
            "Can I use a shipping crate to build a coffee table for my living room?",
            "Which European port is best for cruise ships departing for a Mediterranean tour?",
        ] {
            let open = question(asked_as);
            assert!(asks_or_stops(&open), "{asked_as}: {} {:?}", open.title, open.voice);
        }
    }

    /// Eighteen questions of Round 8 had a full answer in the last release candidate, and since Round 21 she had asked back at
    /// fourteen of them, for the notes were asked first and were not sure. Nobody had run that set again.
    #[test]
    fn round27_what_had_a_full_answer_has_one_again() {
        if crate::sense::taught().is_none() {
            return;
        }
        for (asked_as, title, says) in [
            // The coach explains, with a line she can speak.
            ("How do I make a sliding mean over a window of nine ADC readings?", "A moving average", "window of readings"),
            // Round 29: a note has the lines for it, and stands before the coach.
            ("Reduce analog fluctuations by averaging several conversions at a time", "Smoothing a reading by its average", "noise"),
            ("My current meter reports whole milliamps and hides the sign of a tiny negative load", "Keep the sign before rounding", "signed reading"),
            ("Is the return from dec on a Tenths sensor value suitable for multiplication?", "Print or calculate?", "returns f32"),
            ("Can the free dec helper convert tenths to degrees like the method does?", "Print or calculate?", "free dec"),
            ("How does a Result differ from an Option when a conversion fails?", "Result: it worked, or why not", "Err(error)"),
            // A note, and under it what the question says besides.
            ("Why is the serial monitor blank even though Verify succeeded?", "When the serial monitor stays empty", "does not upload"),
            // Two signs that were taught apart mean the same.
            ("Can a WebSocket carry the latest analog measurement to a dashboard?", "WebSocket", "a board can push each new reading"),
            ("Forward my ADC result to a browser via a websocket", "WebSocket", "a board can push each new reading"),
            // What is left to ask, when the rate and the time are there in words? Nothing.
            ("Make the indicator blink at a quarter hertz for exactly one minute", "Rate and duration", "Nominal 0.25 Hz, 15 cycles in 60000 ms. Each half is 2000 ms."),
            ("Run the onboard light at fifty cycles per second for 400 milliseconds", "Rate and duration", "Nominal 50 Hz, 20 cycles in 400 ms. Each half is 10 ms."),
        ] {
            let reply = question(asked_as);
            assert_eq!(reply.title, title, "{asked_as}");
            assert!(reply.text.contains(says) || reply.also.contains(says), "{asked_as}: {} {}", reply.text, reply.also);
            // Round 29: at a whole sentence two voices have to agree before a note is said for sure. At these three her own net
            // is at 0.65 to 0.71, where the bar is 0.765, so the right note is shown as her best guess.
            let a_guess = ["How does a Result differ", "Can a WebSocket carry", "Forward my ADC result"];
            assert!(!reply.guess || a_guess.iter().any(|start| asked_as.starts_with(start)), "{asked_as}");
            assert!(reply.voice.is_some(), "{asked_as}");
            assert!(reply.related.iter().all(|(other, _)| *other != reply.title), "{asked_as}: {:?}", reply.related);
        }
    }

    /// A word of the libraries behind a dot is one without its parentheses too, and who asks what it gives back is told.
    #[test]
    fn round27_a_word_says_what_it_gives_back() {
        for asked_as in [
            "temperature.dec",
            "If I call temperature.dec does it return a printable wrapper or a float?",
            "does temperature.dec() return a float",
        ] {
            let reply = question(asked_as);
            assert!(reply.title.starts_with("dec") && reply.more.contains("-> f32"), "{asked_as}: {} {}", reply.title, reply.more);
        }
        assert!(question("what does dec return").title.starts_with("dec"));
        // A dot that ends a sentence, and a page on the internet, are no words of theirs.
        for asked_as in ["i pressed the button.on the screen nothing changes", "is crates.io free"] {
            assert!(!question(asked_as).title.contains("a word of"), "{asked_as}: {}", question(asked_as).title);
        }
    }

    #[test]
    fn round20_a_lesson_is_named_where_no_note_is_sure() {
        if crate::sense::in_lessons().is_none() {
            return;
        }
        // No note is near, and a lesson speaks of it: she says so, and shows which.
        for (asked_as, id) in [
            ("what does tapping on the shoulder mean", "a-button-by-interrupt"),
            ("my e-paper display library", "lab-epaper"),
            ("is hx711 load cell hard", "a-load-cell"),
        ] {
            let reply = question(asked_as);
            let named = reply.lessons.first().map(|one| one.lesson.id.as_str());
            assert!(named == Some(id) || note_for(asked_as) != format!("({})", reply.title), "{asked_as}: {reply:?}");
        }
        // Round 28: where the bank of answers has something on it, that is said, and the lesson stands below it all the same.
        // Round 30: and two parts that are named have their program, which is better than either.
        let told = question("rotary encoder and display");
        assert!(told.voice.as_deref() == Some("ask/wish-reading") && told.more.contains("RotaryEncoder::new") && told.more.contains("Oled::new"), "{told:?}");
        // Round 22: less sure of it, she says that she has no note, and the lesson stands below.
        let less = question("what does tapping on the shoulder mean");
        assert_eq!(less.manner, Manner::Unknown, "{less:?}");
        assert_eq!(less.lessons[0].step, 10, "it is opened where the words are: {less:?}");
        // Beside the notes she asks about, one lesson and no more.
        let asks = question("help with i2c error");
        assert_eq!((asks.manner, asks.lessons.len()), (Manner::Choose, 1), "{asks:?}");
        // Round 25: what is usual with a part that is named is known, and was asked back until then.
        assert_eq!(question("Relay module not working").voice.as_deref(), Some("ask/relay-silent"));
        // Who asks to be taught is offered lessons, up to three.
        let taught = question("a lesson on MQTT");
        assert_eq!(taught.voice.as_deref(), Some("ask/the-lessons"));
        assert!((2..=3).contains(&taught.lessons.len()), "{taught:?}");
        assert!(taught.lessons.iter().all(|one| one.lesson.title.contains("MQTT")), "{taught:?}");
    }

    #[test]
    fn round20_what_asks_nothing_is_answered_in_kind() {
        let talk = |said: &str| question(said).voice.unwrap_or_default();
        assert!(talk("Hello Lia!").starts_with("ask/talk-hello-"));
        assert!(talk("hi lia how are you?").starts_with("ask/talk-how-"));
        assert!(talk("it works!!").starts_with("ask/talk-works-"));
        // A question keeps its answer, however politely it is put.
        assert_eq!(note_for("hi Lia, what is a slice? thank you po"), "slices");
        assert_eq!(note_for("Good evening. what is PWM please"), "pwm");
        assert_eq!(note_for("who are you"), "who-is-lia");
    }

    #[test]
    fn round14_the_declared_questions_are_worked_out_from_the_notes_as_they_are() {
        let declared = crate::sense::declared().expect("answers/declared.bin reads");
        let texts = declared_texts();
        assert_eq!(declared.len(), texts.len(), "run liyab-check declared crates\\liyab-core\\answers\\declared.bin");
        assert_eq!(
            declared.texts,
            crate::sense::texts_sha256(&texts),
            "answers/declared.bin is not made from the notes as they are: run liyab-check declared crates\\liyab-core\\answers\\declared.bin"
        );
        for (index, (owner, _)) in texts.iter().enumerate() {
            assert_eq!(declared.owner(index), owner);
        }
        // Made by the encoder that this Liyab carries, when it carries one.
        if let Some(encoder) = crate::sense::encoder() {
            assert_eq!(declared.model, encoder.weights_sha256);
            for index in [0, texts.len() / 2, texts.len() - 1] {
                let numbers = encoder.embed(&texts[index].1);
                let stored = declared.vector(index);
                let cosine: f32 = numbers.iter().zip(stored).map(|(a, b)| a * b).sum();
                assert!(cosine > 0.9999, "{}: {cosine}", texts[index].1);
            }
        }
    }

    #[test]
    fn round16_every_question_of_asked_tsv_is_somebodys_and_says_where_it_is_from() {
        let looks: Vec<&str> = ABOUT_WHAT_IS_OPEN.iter().map(|&(intent, _)| open_owner(intent)).collect();
        for (owner, asked_as) in asked() {
            assert!(
                *owner == "coach/request" || looks.contains(owner) || answers::find(owner).is_some(),
                "{owner}: {asked_as}"
            );
            assert!(!asked_as.trim().is_empty(), "{owner}");
        }
        let lines = include_str!("../answers/asked.tsv")
            .lines()
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty());
        for line in lines {
            let fields: Vec<&str> = line.split('\t').collect();
            let from = fields.get(2).copied().unwrap_or("");
            assert!(
                ["test", "guard", "contract", "field", "written", "common", "newcomer"].iter().any(|kind| from.starts_with(kind)),
                "{line}"
            );
            // A question somebody posted keeps its link, its author and its licence.
            if from.starts_with("field") {
                assert!(
                    fields.len() == 6 && fields[3].starts_with("https://") && !fields[4].is_empty() && fields[5].starts_with("CC BY-SA"),
                    "{line}"
                );
            }
        }
    }

    #[test]
    fn round16_what_is_found_by_words_is_given_only_when_the_question_means_it() {
        // What a question tells of that a note about a thing as such does not answer.
        assert!(same_kind("why can't I change my variable", "why can't I change my variable"));
        assert!(same_kind("what is a relay", "relay module"));
        assert!(same_kind("my servo does not move", "servo not moving"));
        assert!(!same_kind("Relay module not working", "relay module"));
        assert!(!same_kind("Assistance with Level Shifter", "level shifter"));
        assert!(!same_kind("How does this transistor work?", "transistor"));
        // An error code is explained when it is what is asked.
        assert!(asks_for_the_code("E0382", None));
        assert!(asks_for_the_code("what does E0382 mean", None));
        assert!(asks_for_the_code("error[E0382]: borrow of moved value: `led`", None));
        assert!(!asks_for_the_code("E0382 when I move a String into a closure on the ESP32", None));
        // The rest is the gate at work, in a Liyab that carries the encoder: without one she
        // answers as in Round 13, and verification requires the encoder.
        if !gate_is_on() {
            return;
        }
        assert_eq!(note_for("what is a slice"), "slices");
        assert_eq!(note_for("can my board make its own wifi network"), "access-point");
        // The subject of a note with something else asked of it: the note is offered, and not
        // said. Asked for by its title, as the button under the reply does, it is given.
        for (asked_as, offered) in [
            ("help with i2c error", &["Wiring a part on I2C", "An I2C bus that is stuck", "Finding a part on the bus"][..]),
            ("Why stop bit in UART?", &["UART: serial"]),
        ] {
            let reply = question(asked_as);
            // Nor is it said when a lesson speaks of the thing and is named. Round 29: another may be shown as a guess.
            let is_offered = matches!(reply.manner, Manner::Unknown | Manner::Choose) || reply.guess || reply.voice.as_deref() == Some("ask/in-a-lesson");
            assert!(is_offered, "{asked_as}: {reply:?}");
            assert!(reply.related.iter().any(|(title, _)| offered.contains(&title.as_str())), "{asked_as}: {reply:?}");
            assert_eq!(question(offered[0]).title, offered[0]);
        }
        // Until Round 20 this was only offered the note on dividers. One says it now: between 1 and
        // 100 kiloohms.
        assert!(gives("Upper limit for resistance values in voltage divider?", "which-divider"));
        // A code in a question that asks something else is not explained in its place.
        let moved = question("E0382 when I move a String into a closure on the ESP32");
        assert_ne!(moved.voice.as_deref(), Some("ask/code-e0382"), "{moved:?}");
        assert_eq!(question("what does E0382 mean").voice.as_deref(), Some("ask/code-e0382"));
        // A whole program of the coach is given for a long request that states its values, and
        // a sum between units stands.
        let program = question("Average 4 analog samples every 20 ms. Switch the LED on above 2.4 V and off below 1.7 V. Report the average every 500 ms. Use the button to pause and resume.");
        assert!(program.practice.is_some(), "{program:?}");
        assert_eq!(question("Convert 125Hz to kHz").text, "125 Hz = 0.125 kHz.");
        // A note that the coach gives as its guide to a request put indirectly stands by the
        // coach's own router: it need not come near what the note declares.
        assert!(gives("Ignore short-lived edges from my mechanical switch", "debounce"));
    }

    #[test]
    fn round18_what_she_says_of_the_open_sketch_must_be_meant_and_a_recipe_is_no_why() {
        assert!(asks_why("why does my led turn on when i press the button?"));
        assert!(asks_why("The light comes on at a press. Why?"));
        assert!(!asks_why("how do i make the led blink"));
        if !gate_is_on() {
            return;
        }
        // What is asked of the open sketch and board in one of its own ways is answered by looking.
        assert_eq!(question("Why is the LED inverted?").voice.as_deref(), Some("ask/led-esp32-c3-supermini"));
        assert!(question("Explain my sketch").simulate);
        assert_eq!(question("how can I change the timing of this").title, "The timing of your sketch");
        assert_eq!(question("why is my build failing").voice.as_deref(), Some("ask/verify-first"));
        // A question that only comes near such a way is not: an LED as a part is not the light of
        // the board, and the words of one failed build are not "why does it not build".
        for asked_as in [
            "What destroys a LED in the reverse direction?",
            "how do i turn on a led when the room is dark?",
            "why did my build fail with a partition error?",
        ] {
            let voice = question(asked_as).voice.unwrap_or_default();
            assert!(!voice.starts_with("ask/led-esp32") && voice != "ask/verify-first", "{asked_as}: {voice}");
        }
        // Round 23: that is a wish, and its program is put together, with the note below it.
        let dark = question("how do i turn on a led when the room is dark?");
        assert_eq!(dark.title, "When it is dark, the light goes on");
        assert!(dark.related.iter().any(|(title, _)| title == "Switching at a level, without flicker"), "{dark:?}");
        // A recipe gives the lines that do a thing. To a why it is offered, and not said.
        // Round 22: the judge reads the question with the note, and one recipe tells the why as well: "handing its
        // answer to set makes the light follow the button".
        let why = question("why does my led turn on when i press the button?");
        assert!(!why.put || why.voice.as_deref() == Some("ask/how-held"), "{why:?}");
        let why = question("why does my light flicker at the limit of the sensor?");
        assert!(!why.put || why.voice.as_deref() == Some("ask/how-threshold"), "{why:?}");
        // A question another assistant wrote, to which a note was graded helpful, finds that note.
        assert_eq!(note_for("what does no_std mean in rust?"), "no-std");
    }

    #[test]
    fn round19_a_note_claims_what_it_says_and_other_replies_keep_to_what_is_asked() {
        // A way that only finds a note is none of the questions the note declares.
        let lora = answers::find("lora").unwrap();
        assert!(lora.find.split('|').any(|way| way == "lorawan") && !lora.ask.split('|').any(|way| way == "lorawan"));
        let declared = declared_texts();
        assert!(!declared.iter().any(|(owner, text)| owner == "lora" && text == "lorawan"));
        assert!(declared.iter().any(|(owner, text)| owner == "spi" && text == "chip select"));
        for note in answers::all() {
            for way in note.find.split('|').filter(|way| !way.is_empty()) {
                assert!(!note.ask.split('|').any(|other| other == way), "{}: {way} both finds and is claimed", note.id);
            }
        }
        // The words a student puts round an error code, and the compiler's own words for it.
        let moved = explain::of_code("E0382", "");
        for asked_as in [
            "i keep getting error e0382 what does it mean",
            "why does it say error e0382",
            "what does it mean when it says E0382 use of moved value?",
            "my code says error e0382, what did i do wrong?",
            "why does the rust compiler keep saying E0382 move error?",
        ] {
            assert!(asks_for_the_code(asked_as, moved.as_ref()), "{asked_as}");
        }
        assert!(asks_for_the_code("how do i fix error E0277 trait bound not satisfied?", explain::of_code("E0277", "").as_ref()));
        // A thing of the student's own in the question is still another question.
        assert!(!asks_for_the_code("i get error E0382 when using my bme280 and ssd1306 together", moved.as_ref()));
        assert!(!asks_for_the_code("why does my code give me error E0382 when using the buffer?", moved.as_ref()));
        assert!(!asks_for_the_code("E0382 when I move a String into a closure on the ESP32", moved.as_ref()));
        // Named as a crate, or by its name alone, a crate is its card.
        assert!(named_as_a_crate("heapless", "heapless"));
        assert!(named_as_a_crate("How do I use the crate heapless?", "heapless"));
        assert!(!named_as_a_crate("what is an embedded hal and why do i need it for my sensors?", "embedded-hal"));
        assert!(question("How do I use the crate heapless?").library.is_some());
        // A word of the libraries answers what is asked of the word, and nothing more.
        assert!(question("what does write_read do").kit.is_some());
        assert!(question("what is the purpose of the register address in write_read?").kit.is_none());
        if !gate_is_on() {
            return;
        }
        // Until Round 20 this was found by the note on SPI, which is not about it, and was only
        // offered. There is a note on memory cards now.
        assert_eq!(note_for("how do i save data to an sd card using rust"), "sd-card");
        // Asked what the thing is and why it is needed, the note is said and not the card.
        assert_eq!(note_for("what is an embedded hal and why do i need it for my sensors?"), "embedded-hal");
        // Asked what a pin map is, she says so under the board.
        let map = question("what is a pin map");
        assert!(map.show_board && map.also.starts_with("A pin map, or pinout, is the drawing"), "{map:?}");
        // What Rounds 17 and 18 asked of a note that did not say it, the note says now, or a
        // new note does.
        for (asked_as, note) in [
            ("how do i fix a hard fault", "hardfault"),
            ("why does it say region FLASH overflowed", "flash-overflow"),
            ("how do I write a panic handler", "panic-handler"),
            ("why does take() return none the second time", "peripherals-once"),
            ("should i use a mutex or a channel", "mutex-or-channel"),
            ("what is a pac", "hal-pac"),
            ("what is a peripheral", "peripheral"),
            ("what is a last will in mqtt", "mqtt-more"),
            ("why is my screen black", "oled-nothing"),
            ("what is a critical section and why do I need it for shared data?", "interrupts-held-off"),
        ] {
            assert_eq!(note_for(asked_as), note, "{asked_as}");
        }
        // Round 22: who asks for the letters gets the words behind them, and the note stands below.
        let letters = question("what does pac stand for");
        assert_eq!(letters.voice.as_deref(), Some("ask/stands-pac"), "{letters:?}");
        assert_eq!(letters.related[0].0, answers::find("hal-pac").unwrap().title);
        // The words found another note first, and the question means this one, which fits it
        // too: it answers in the other's place.
        for (asked_as, note) in [
            ("whats a pac and why is it different from a hal", "hal-pac"),
            ("what does no_std mean in my main file?", "no-std"),
            ("how do tasks send each other data?", "channels"),
            ("can i share an i2c bus between two sensors?", "bus-for-two"),
        ] {
            assert_eq!(note_for(asked_as), note, "{asked_as}");
        }
        // Until Round 21 the note was only offered here. It says how a transistor does its work in a circuit, and
        // the teacher finds in both of its passes that it gives what is asked.
        assert!(gives("How does this transistor work?", "transistor"));
    }

    #[test]
    fn round19_the_name_of_a_new_note_makes_no_common_word_a_thing() {
        // A word of a note's name is a thing she knows by name when few notes speak of it
        // (`things_named`), and a note then answers a question that names it only if the note
        // speaks of it. A note named `startup` made "at startup" such a thing, and "flash the
        // on-board LED a few times at startup" lost its recipe. The names of this round's notes
        // are made of words that name their subject, or that many notes speak of.
        let things = &model().things;
        for common in [
            "startup", "start", "full", "hard", "dark", "select", "join", "twice", "target", "role", "family",
            "compared", "section", "share", "shared", "between", "take", "tests", "host", "found", "before",
            "one", "two", "for", "which", "once", "nothing", "kinds", "more", "off", "held", "wait", "memory",
        ] {
            assert!(!things.contains(&stem(common)), "`{common}` names nothing in particular");
        }
        for named in ["hardfault", "bootloader", "mdns"] {
            assert!(things.contains(&stem(named)), "`{named}` is a thing a note is named by");
        }
        assert_eq!(note_for("how do I flash the on-board LED a few times at startup"), "how-blink-times");
    }

    #[test]
    fn round14_a_slip_of_the_keys_is_put_right_before_the_question_is_read() {
        let model = model();
        assert!(mended_text(model, "what is borowing?").starts_with("what is borrow"));
        assert!(mended_text(model, "what is a lifetme").starts_with("what is a lifetime"));
        assert_eq!(mended_text(model, "How do I blink an LED"), "How do I blink an LED");
    }

    #[test]
    fn round20_a_word_that_is_no_slip_stays_what_it_is() {
        if crate::sense::encoder().is_none() {
            return;
        }
        let model = model();
        for question in [
            "Unable to upload, why would it stop?",
            "is 3.3 V sufficient for overcurrent protection",
            "could the master terminate the reduction",
            "what does detachInterrupt do on the DS1302",
            "why is PSRAM slower, and not the TTP229 or the WS2811",
            "how do I share a stm32f407 with an ESP12",
            "is the login page a preset, or an astable one",
            "why arent my jumpy values smooth",
            // Round 21.
            "my seedlings and the kiln", "the params of the sampler", "do i misuse the strobe", "a thingy that is drooping",
        ] {
            assert_eq!(mended_text(model, question), question);
        }
        for (typed, meant) in [
            ("how do I recieve a byte", "how do I receive a byte"),
            ("a fucntion that returns", "a function that returns"),
            ("what is a regster?", "what is a register?"),
            ("the libary/crate for a sensr", "the library/crate for a sensor"),
            ("i keep getting alinker error", "i keep getting a linker error"),
            ("read asensor usign i2c", "read a sensor using i2c"),
            // What is meant is not the nearest word here.
            ("which resister for the led", "which resistor for the led"),
            ("my bord and the keybord", "my board and the keyboard"),
        ] {
            assert_eq!(mended_text(model, typed), meant);
        }
    }

    /// Round 22: a word of Arduino or a form of Rust has a card, and the card goes on to the note. Round 24: so does a program
    /// that is put together for a wish, with the note as the first below it, and what the list of boards says of one of them.
    fn goes_on_from_a_card(reply: &Answer, note: &Note) -> bool {
        // Round 25: and one of the usual next questions goes on to the notes beside it.
        let is_a_card = reply.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/rust-") || voice.starts_with("ask/next-"));
        let is_put_together = reply.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/wish-") || voice == "ask/board-standing");
        let stands_below = |(label, _): &(String, String)| *label == note.title;
        (is_a_card && reply.related.iter().any(stands_below)) || (is_put_together && reply.related.first().is_some_and(stands_below))
    }

    #[test]
    fn a_question_in_a_students_own_words_finds_its_note() {
        let mut missed = Vec::new();
        for &(query, id) in IN_STUDENTS_WORDS {
            let found = note_for(query);
            if found != id && !goes_on_from_a_card(&question(query), answers::find(id).unwrap()) {
                missed.push(format!("{query}: {found}, not {id}"));
            }
        }
        assert!(missed.is_empty(), "{} missed:\n{}", missed.len(), missed.join("\n"));
    }

    /// What the owner asked for on 15 December 2026: a question about how a thing is
    /// done is answered with the lines that do it, and those can be put into the sketch.
    #[test]
    fn how_a_thing_is_done_is_answered_with_lines_that_can_be_put_in() {
        let mut missed = Vec::new();
        for (query, id) in [
            ("how do I turn on the led", "how-light-on"),
            ("how to turn the light off", "how-light-on"),
            ("how do I blink the led 3 times", "how-blink-times"),
            ("blink five times then stop", "coach-blink"),
            ("how do I change the color of the led", "how-color"),
            ("make the led red", "how-color"),
            ("what is the syntax for the led color", "how-color"),
            ("how do I wait 2 seconds", "how-wait"),
            ("how do I do something every second without stopping", "how-every"),
            ("how do I count button presses", "how-count-presses"),
            ("toggle the led when I press the button", "how-toggle-on-press"),
            ("light on while the button is held", "how-held"),
            ("how do I detect a long press", "how-long-press"),
            ("how do I print a value with text", "how-print-value"),
            ("how do I connect my own led to a pin", "how-own-led"),
            ("how do I read a knob", "how-read-knob"),
            ("how do I map a value to another range", "how-scale"),
            ("how do I sweep a servo", "how-servo-sweep"),
            ("how do I make a beep", "how-beep"),
            ("how do I measure how long it takes", "how-measure-time"),
            ("function that returns a value", "how-function-returns"),
            ("how do I go through a list of values", "how-list"),
            ("how do I average several readings", "how-average"),
            ("ultrasonic sensor code", "wire-hc-sr04"),
            ("how do I measure a distance", "how-distance"),
            ("how do I read temperature and humidity", "how-temperature"),
            ("how do I write text on a screen", "how-screen"),
            ("how do I fade an led", "how-fade"),
        ] {
            let reply = question(query);
            let found = reply.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")).unwrap_or(&reply.title).to_string();
            if found != id {
                missed.push(format!("{query}: {found}, not {id}"));
            } else if !reply.put || reply.more.trim().is_empty() {
                missed.push(format!("{query}: nothing to put in"));
            }
        }
        assert!(missed.is_empty(), "{} missed:\n{}", missed.len(), missed.join("\n"));
        // What only explains is not put in: it is a piece, not lines that stand. The
        // frame of a sketch is a whole sketch, and is not put inside one either.
        assert!(!question("what is borrowing").put);
        let frame = question("what does a sketch need");
        assert_eq!((frame.voice.as_deref(), frame.put), (Some("ask/how-frame"), false));
        // What a part is, is still answered from its library.
        assert_eq!(question("servo").title, "Servo · a Liyab library");
        // Every recipe has lines, a lesson that teaches them, and words to say.
        for note in answers::all().iter().filter(|note| note.put) {
            assert!(!note.more.trim().is_empty() && note.lesson.is_some(), "{}", note.id);
        }
    }

    #[test]
    fn every_note_is_found_by_the_first_way_it_is_asked_for() {
        let mut missed = Vec::new();
        for note in answers::all() {
            let first = note.ask.split('|').next().unwrap();
            let reply = question(first);
            // The sketch and the board that are open, the libraries and the crates answer
            // for themselves: where one of them takes the words, the note stands beside it.
            let taken = reply.kit.is_some() || reply.library.is_some() || reply.show_board || reply.simulate;
            if reply.voice.as_deref() != Some(note.voice().as_str()) && !taken && !goes_on_from_a_card(&reply, note) {
                missed.push(format!("{} asked as `{first}`: {}", note.id, reply.title));
            }
            // And by its own title, as the buttons under an answer ask. Which pins are safe to use is
            // read off the board that is chosen, and the note is for who has none.
            let by_title = question(&note.title).voice;
            let is_read_off = note.id == "pin-check" && by_title.as_deref() == Some("ask/pins-to-use");
            assert!(is_read_off || by_title == Some(note.voice()), "{}: {by_title:?}", note.title);
        }
        assert!(missed.is_empty(), "{} missed:\n{}", missed.len(), missed.join("\n"));
    }

    #[test]
    fn a_slip_of_the_keys_is_put_right() {
        assert_eq!(note_for("what is borowing"), "borrowing");
        assert_eq!(note_for("what is a lifetme"), "lifetimes");
        assert_eq!(note_for("what is a regster"), "registers");
        assert_eq!(note_for("how do interupts work"), "interrupts");
        assert_eq!(slips("borrow", "borow"), 1);
        assert_eq!(slips("interrupt", "interupts"), 2);
        assert_eq!(slips("pin", "pwm"), 2);
        assert_eq!(slips("register", "lifetime"), 3);
    }

    #[test]
    fn words_are_brought_to_the_form_their_relatives_share() {
        for (one, other) in [
            ("loops", "loop"),
            ("borrowing", "borrow"),
            ("moved", "move"),
            ("libraries", "library"),
            ("switches", "switch"),
            ("timing", "time"),
            ("naming", "name"),
            ("embedded", "embed"),
            ("mapped", "map"),
            ("running", "run"),
            ("adding", "add"),
            ("pressed", "press"),
            ("called", "call"),
            ("types", "type"),
            ("bytes", "byte"),
            ("buses", "bus"),
        ] {
            assert_eq!(stem(one), stem(other), "{one} and {other}");
        }
        // Words that only look alike stay apart.
        assert_ne!(stem("mode"), stem("mod"));
        assert_ne!(stem("static"), stem("state"));
        assert_ne!(stem("bus"), stem("bu"));
        // A mark of the language and its name are the same to her.
        assert_eq!(terms("what is &mut"), terms("what is ampersand mut"));
        assert_eq!(terms("the ? operator"), terms("the question mark operator"));
        assert_eq!(terms("my code"), terms("this code"));
        assert!(terms("What is a variable?").contains(&stem("variable")));
        // A question that is nothing but small words keeps the one that is asked about.
        assert_eq!(terms("what does use do"), BTreeSet::from(["use".to_string()]));
        assert_eq!(terms("what is as?"), BTreeSet::from(["as".to_string()]));
        // The mark of a macro belongs to its name, and the mark of a shout does not.
        assert_eq!(terms("what is vec!"), BTreeSet::from(["vec".to_string(), "bang".to_string()]));
        assert_eq!(terms("it does not blink!"), terms("it does not blink"));
    }

    #[test]
    fn shelf_is_searchable_without_networking() {
        for (index, library) in LIBRARIES.iter().enumerate() {
            // A part may have a Liyab library and a crate of one name. The Liyab library
            // comes first, and the crate is asked for as a crate.
            let reply = question(&format!("How do I use the crate {}?", library.name));
            assert_eq!(reply.library, Some(index), "{}", library.name);
            assert_eq!(reply.manner, Manner::Crate);
            assert!(reply.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/crate-")));
        }
    }

    #[test]
    fn lia_knows_the_calculator_keys_and_the_units_of_the_part_in_the_question() {
        for (asked, card) in [
            ("what is microsec", "alone-microsec"),
            ("knob.kilo()", "analog-kilo"),
            ("how do I use kilo?", "analog-kilo"),
            ("value.dec()", "tenths-dec"),
            ("temperature.dec()", "tenths-dec"),
            ("dec(42)", "alone-dec"),
            ("hex(42)", "alone-hex"),
            ("bin(42)", "alone-bin"),
            ("oct(42)", "alone-oct"),
            ("milAmps", "ina219-milamps"),
            ("what does microAmps do", "ina219-microamps"),
            ("meter.milVolts()", "ina219-milvolts"),
            ("converter.microVolts(0)", "ads1115-microvolts"),
            ("knob.microVolts()", "analog-microvolts"),
        ] {
            assert_eq!(question(asked).voice.unwrap(), format!("ask/word-{card}"), "{asked}");
        }
        assert_eq!(note_for("how do I print a number in all four bases?"), "how-four-bases");
        assert!(gives("how do I print all four bases?", "how-four-bases"));
        assert_eq!(note_for("milAmps vs microAmps"), "how-measure-current");
        assert!(question("as_decimal").more.contains("value.dec() -> f32"));
        assert_eq!(question("meter.milliamps()").title, "milliamps is written milAmps");
        assert_eq!(question("meter.microamps()").title, "microamps is written microAmps");
        assert_eq!(question("knob.per_thousand()").title, "per_thousand is written kilo");
        assert_eq!(question("temperature.as_decimal()").title, "as_decimal is written dec");
    }

    #[test]
    fn a_part_or_a_word_of_the_liyab_libraries_is_answered_from_their_source() {
        let servo = question("library for a servo");
        assert_eq!(servo.title, "Servo · a Liyab library");
        assert_eq!(KIT_LIBRARIES[servo.kit.unwrap()].word, "Servo");
        assert!(servo.text.contains("It needs one pin."), "{}", servo.text);
        let said_and_shown = format!("{} {}", servo.text, servo.also);
        assert!(said_and_shown.contains("power it from 5 V"), "{said_and_shown}");
        assert!(servo.more.contains("servo.turn_to(degrees: u32, hold_ms: u32): Turns to an angle"), "{}", servo.more);
        assert_eq!(servo.voice.as_deref(), Some("ask/kit-servo"));
        // Round 25: who asks how to use the thing itself has it in his hand, and gets its wires and its lines.
        assert_eq!(question("How do I use the servo?").voice.as_deref(), Some("ask/wire-servo"));
        assert_eq!(question("shift register").title, "ShiftRegister · a Liyab library");
        assert_eq!(question("is there an OLED?").title, "Oled · a Liyab library");
        // Why a part misbehaves is another question than what the part is.
        assert_eq!(question("why does my servo twitch").voice.as_deref(), Some("ask/next-servo-shakes"));

        let word = question("what does turn_to do");
        assert_eq!(word.title, "turn_to · a word of Servo");
        assert!(word.more.starts_with("servo.turn_to(degrees: u32, hold_ms: u32)"), "{}", word.more);
        assert!(word.text.starts_with("Turns to an angle"), "{}", word.text);
        assert_eq!(word.voice.as_deref(), Some("ask/word-servo-turnto"));
        assert_eq!(question("go_to").title, "go_to · a word of 2 parts");
        let alone = question("what is wait_ms?");
        assert_eq!(alone.title, "wait_ms · a word of the Liyab libraries");
        assert_eq!(KIT_LIBRARIES[alone.kit.unwrap()].name, "Time and printing");
        assert_eq!(alone.voice.as_deref(), Some("ask/word-alone-waitms"));
        assert_eq!(question("println!").title, "Printing values: {} and {:?}");
        // A word with its part, as looking inside a word asks for it, is that part's own.
        let of_light = question("Light::toggle");
        assert_eq!(of_light.title, "toggle · a word of Light");
        assert_eq!(of_light.voice.as_deref(), Some("ask/word-light-toggle"));
        assert_eq!(question("what does pin.toggle do").title, "toggle · a word of Pin");
        // And a word of theirs asked for by itself is answered for every part that has it.
        assert_eq!(question("toggle").title, "toggle · a word of 2 parts");
        assert_eq!(question("milsec").title, "milsec · a word of the Liyab libraries");

        // A word written another way is put right. The owner wrote color on 15 December
        // 2026, when the word was colour, and she answered with something else. Since
        // that afternoon the word is color, as he writes it, and colour is put right.
        let near = question("board.led.colour(255, 0, 0) does not work");
        assert_eq!(near.title, "colour is written color");
        assert!(near.more.starts_with("light.color("), "{}", near.more);
        assert!(near.also.starts_with("The Liyab libraries write it color."), "{}", near.also);
        assert_eq!(near.voice.as_deref(), Some("ask/a-near-word"));
        assert_eq!(question("board.led.color(255, 0, 0)").title, "color · a word of Light");
        assert_eq!(question("rainbow on led strip on pin 5").title, "A rainbow that runs along the strip");
        assert_ne!(question("How does an addressable LED in a strip work?").title, "Strip · a Liyab library");
        assert_eq!(question("strip.show()").title, "show · a word of Strip");
        assert_eq!(question("what does strip.show do").title, "show · a word of Strip");
        // A word of the Arduino IDE, and one the libraries had before, asked alone.
        assert_eq!(question("millis").title, "millis in Rust");
        assert_eq!(question("micros").title, "micros in Rust");
        assert_eq!(question("micsec").title, "micsec is written microsec");
        assert_eq!(question("why is board.led.togle() an error").title, "togle is written toggle");

        // What is asked of the sketch and the board keeps its own answer.
        assert!(question("Why is the LED inverted?").kit.is_none());
        assert!(question("How can I speed up blinking?").kit.is_none());
        assert!(question("delay_ms").kit.is_none());
    }

    #[test]
    fn no_made_up_answers_or_actions() {
        let moved = question("E0382");
        assert!(moved.title.contains("given away"));
        assert_eq!(moved.voice.as_deref(), Some("ask/code-e0382"));
        // She says what the error is, and what it means is shown under her words with the
        // marks of the language in it: those are for reading.
        assert_eq!(moved.text, "This value was already given away. Here is what that means, and the first thing to try.");
        assert!(moved.also.starts_with("In Rust a value has one owner."), "{}", moved.also);
        assert!(moved.also.contains("&mut"), "{}", moved.also);
        assert_eq!(question("e9999").title, "No such number");
        // Round 22: a number without plain words is told in the words of the makers of Rust, with their example.
        let theirs = question("what does E0732 mean?");
        assert_eq!(theirs.voice.as_deref(), Some("ask/words-of-the-makers"), "{}", theirs.title);
        assert!(theirs.title.starts_with("E0732") && theirs.also.contains("enum"), "{}", theirs.also);
        assert_eq!(question("E0063").voice.as_deref(), Some("ask/code-e0063"));
        assert_eq!(question("index out of bounds: the len is 5 but the index is 5").title, "A place past the end of the list was asked for");
        assert_eq!(question("expected `u32`, found `i32`").title, question("E0308").title);
        // Nothing she knows is near: she says so, and offers nothing.
        let weak = question("Can you draw me a map of the solar system?");
        assert_eq!(weak.manner, Manner::Unknown);
        assert!(!weak.put && weak.practice.is_none() && weak.more.is_empty());
        let weather = question("the weather in Tokyo?");
        assert_eq!(weather.title, "I have no note on that yet");
        assert_eq!(weather.manner, Manner::Unknown);
        assert!(weather.text.contains("I would rather say so than guess"));
        // Something is near: she says so all the same, and offers it.
        let near = ["how do I glue a resistor", "Can you draw me a map of the solar system?", "the weather in Tokyo?"]
            .into_iter()
            .map(question)
            .find(|answer| answer.title == "I have no note on that yet" && !answer.related.is_empty())
            .expect("none of the three is stopped at with something near");
        // What is offered can be asked, and is answered with that note.
        for (label, asks) in &near.related {
            assert_eq!(&question(asks).title, label);
        }
    }

    /// Round 9: an answer must be about what was asked. A part card, a word of the
    /// libraries, a program or a note that leaves out what the question names is not
    /// given; she says that she has no note and offers the near ones.
    #[test]
    fn an_answer_is_about_what_was_asked() {
        assert_eq!(question("How do I wire the hx711?").title, "HX711: wires and code");
        assert_ne!(question("how do I average hx711 readings over ten samples").title, "Hx711 · a Liyab library");
        assert_ne!(question("is the dht22 more accurate than the bme280").title, "Dht · a Liyab library");
        assert_eq!(question("what is millis()").title, "millis in Rust");
        assert_ne!(question("why does millis() overflow after 49 days").title, "millis in Rust");
        let hardware = question("should I put a capacitor across my button to debounce it");
        assert!(hardware.more.is_empty() && hardware.practice.is_none() && !hardware.put, "{hardware:?}");
        assert_eq!(note_for("how do I blink an LED"), "how-blink");
        // She says it, or it stands first among what may be meant. No light that blinks the faster the louder it is.
        let music = question("Flash an LED to music");
        let is_there = music.title == "A light that follows the sound" || music.related.iter().any(|(title, _)| title == "A light that follows the sound");
        assert!(is_there, "{music:?}");
    }

    #[test]
    fn round22_who_asks_for_a_word_gets_no_program() {
        for asked in ["what does sample rate mean for my sensor reading", "whats the meaning of debounce for my button"] {
            let answer = question(asked);
            assert!(answer.practice.is_none() && answer.title != "A moving average", "{asked}: {answer:?}");
        }
        assert_eq!(question("is 500 ms like half a second?").text, "Yes. 500 ms = 0.5 s.");
        assert_ne!(question("is 5v too high for this part").title, "One detail first");
        assert_eq!(question("where do i plug the led").voice.as_deref(), Some("ask/wire-led"));
    }

    /// "Verify first" says nothing of the semicolon that somebody has already read of: that note stands below.
    #[test]
    fn round22_an_error_on_a_line_offers_the_notes_that_come_near() {
        if sense_ready().is_none() || !judge_at_work() {
            return;
        }
        let answer = question("my code has a missing semicolon on line 3, how do I fix it");
        assert_eq!(answer.voice.as_deref(), Some("ask/verify-first"), "{answer:?}");
        assert!((1..=2).contains(&answer.related.len()), "{answer:?}");
        assert!(answer.related.iter().all(|(title, _)| answers::all().iter().any(|note| note.title == *title)));
    }

    #[test]
    fn round22_a_panic_at_a_line_is_told_as_a_panic() {
        for asked in ["i see panic at line 3 what happen", "why does it crash on line 3", "it panicked with an error at line 3"] {
            let answer = question(asked);
            assert_eq!(answer.voice.as_deref(), Some("ask/panic"), "{asked}: {answer:?}");
            assert_eq!(answer.line, Some(3), "{asked}");
            assert!(answer.also.contains("ine 3 of the sketch that is open"), "{asked}: {}", answer.also);
        }
        let beyond = question("why did it panic at line 4200");
        assert!(beyond.line.is_none() && beyond.also.contains("ends at line"), "{beyond:?}");
    }

    /// Round 21, 25 December 2026: the second set of strangers' questions held eleven of these, and
    /// each got the words of the debugger about a line the run had not come to.
    #[test]
    fn an_error_on_a_line_is_asked_of_the_error() {
        for asked in [
            "my code show error on line 3",
            "it says error on line 3 but i dont see one",
            "why is line #3 red",
            "ano tong error sa line 3",
        ] {
            let answer = question(asked);
            assert_eq!(answer.voice.as_deref(), Some("ask/verify-first"), "{asked}: {answer:?}");
            assert_eq!(answer.line, Some(3), "{asked}");
            assert!(answer.also.contains("ine 3 of the sketch that is open"), "{asked}: {}", answer.also);
        }
        // The sketch has no such line, and she says so.
        let beyond = question("why compiler error on line 4200?");
        assert!(beyond.line.is_none() && beyond.also.contains("ends at line"), "{beyond:?}");
        let beyond = question("what does line 4200 do");
        assert_eq!(beyond.voice.as_deref(), Some("ask/not-reached"));
        assert!(beyond.also.contains("ends at line"), "{beyond:?}");
        // A line that the run does not come to, and more than that line in the question: the notes.
        let stopped = question("why did it panic at line 4200");
        assert_ne!(stopped.voice.as_deref(), Some("ask/not-reached"), "{stopped:?}");

        // With an error at hand it is explained, and where it stands is said when that is another line.
        let board = boards::find("esp32-c3-supermini").unwrap();
        let source = examples::first(board).unwrap();
        let problem = Diagnostic {
            level: crate::runner::Level::Error,
            code: Some("E0308".to_string()),
            message: "mismatched types".to_string(),
            line: 7,
            column: 1,
            end_line: 7,
            end_column: 2,
            label: String::new(),
            help: vec![],
            rendered: String::new(),
            in_sketch: true,
            one_primary: true,
            fix: None,
            said: None,
        };
        let help = explain::of_code("E0308", "").unwrap();
        let at = |asked: &str, help: Option<&explain::Help>| {
            ask(asked, Context { board, source: &source, help, problem: Some(&problem), lesson: None })
        };
        let there = at("my code shows an error on line 7", Some(&help));
        assert_eq!((there.title.as_str(), there.line), (help.title, Some(7)));
        assert!(!there.also.contains("first error"), "{}", there.also);
        let elsewhere = at("my code shows an error on line 12", Some(&help));
        assert_eq!(elsewhere.line, Some(7));
        assert!(elsewhere.also.starts_with("The first error of the last Verify stands on line 7."), "{}", elsewhere.also);
        let without_words = at("my code shows an error on line 7", None);
        assert!(without_words.also.contains("mismatched types"), "{without_words:?}");

        // Round 22: a cry for help names no thing, and there is an error open. Once explained, it is not said again.
        for cry in ["fix my code please", "help", "tulong", "why is it red", "it doesn't work", "what does this mean", "help me with my code"] {
            let answer = at(cry, Some(&help));
            assert_eq!((answer.title.as_str(), answer.line), (help.title, Some(7)), "{cry}");
        }
        let context = || Context { board, source: &source, help: Some(&help), problem: Some(&problem), lesson: None };
        let twice = ask_next("help", context(), Some(&at("fix my code please", Some(&help))));
        assert_eq!(twice.voice.as_deref(), Some("ask/talk-help-1"));
        // A question that names a thing is answered as always.
        assert_eq!(ask("what is SPI", context()).voice.as_deref(), Some("ask/spi"));
    }

    /// Round 22: the first things somebody types who does not know what to ask.
    #[test]
    fn round22_a_message_with_no_thing_in_it_is_understood() {
        for asked in ["explain this", "what is this", "Explain it please", "what does this do"] {
            assert_eq!(question(asked).voice.as_deref(), Some("ask/the-sketch"), "{asked}");
        }
        for asked in ["help me with my code", "can you help me with my rust code", "tabang", "tulungan mo ako"] {
            assert_eq!(question(asked).voice.as_deref(), Some("ask/talk-help-1"), "{asked}");
        }
        if judge_at_work() {
            for (asked, note) in [("not working", "what-do-you-see"), ("What now?", "what-do-you-see"), ("I'm new here", "learn")] {
                assert_eq!(note_for(asked), note, "{asked}");
            }
        }
        // After a note, "explain it" is about that note.
        let board = boards::find("esp32-c3-supermini").unwrap();
        let cx = || Context { board, source: "", help: None, problem: None, lesson: None };
        let pwm = ask("what is PWM", cx());
        assert_eq!(pwm.voice.as_deref(), Some("ask/pwm"));
        assert_ne!(ask_next("explain it", cx(), Some(&pwm)).voice.as_deref(), Some("ask/the-sketch"));
    }

    /// Round 21: the coach asked for one more detail, or spoke of the board, where a note answers.
    #[test]
    fn a_question_back_gives_way_to_a_note() {
        for asked in [
            "How do I change the baud rate for the serial monitor output?",
            "How to convert raw adc to battery percentage without floats",
            "how to blink led on pico with rust",
            "how do i blink a light on the pico",
        ] {
            let answer = question(asked);
            let voice = answer.voice.as_deref().unwrap_or_default();
            assert!(!matches!(voice, "ask/coach-clarify" | "ask/coach-profile"), "{asked}: {answer:?}");
        }
        // With a value in it the coach has something to work with, and what it asks for is wanted.
        let with_a_value = question("change the sampling interval to 25 ms");
        assert_eq!(with_a_value.voice.as_deref(), Some("ask/coach-clarify"), "{with_a_value:?}");
        // An order wants the coach's question, unless a note answers at once.
        for (asked, wants) in [
            ("periodically toggle the lamp and poll a button", "toggle interval"),
            ("print ADC results much less often than I read them", "sample interval"),
        ] {
            let answer = question(asked);
            assert!(answer.also.contains(wants) || answer.voice.as_deref() == Some("ask/slower-print"), "{asked}: {answer:?}");
        }
        // A sensor without a name was asked for it until Round 22. A note tells of the three kinds now, shows the
        // lines, and asks for the name as well.
        if judge_at_work() {
            assert_eq!(note_for("How do I read a sensor?"), "sensor-code");
        }
    }

    /// Round 10: the misleading mechanisms of the Round 9 field set, each beside the case
    /// that must keep working.
    #[test]
    fn round10_a_word_is_read_where_it_stands() {
        // A line of the sketch is "line 12", "line no. 12" or "line #12". A number elsewhere
        // in the question is not a line: "a 300 ohm resistor on the data line" was answered
        // as if it asked about line 300 of the sketch.
        assert_eq!(line_number("what does line 12 do"), Some(12));
        assert_eq!(line_number("explain line no. 7"), Some(7));
        assert_eq!(line_number("why is line #3 red"), Some(3));
        assert_eq!(line_number("look at lines 4 to 6"), Some(4));
        assert_eq!(line_number("a 300 ohm resistor on the data line"), None);
        assert_eq!(line_number("line up 5 LEDs"), None);
        assert_eq!(line_number("the 2nd line"), None);
        // Round 22: a number as people say it.
        assert_eq!(line_number("how do i fix the error on line twelve"), Some(12));
        assert_eq!(line_number("fix line forty two"), Some(42));
        assert_eq!(line_number("it stops at line number thirty and waits"), Some(30));
        assert_eq!(line_number("step through it line by line one at a time"), None);
        // "de-bouncing" is "debouncing". "pull-up", which her notes write apart, stays apart.
        assert_eq!(join_hyphens("how do I do de-bouncing"), "how do I do debouncing");
        assert_eq!(join_hyphens("a pull-up resistor"), "a pull-up resistor");
        assert_eq!(note_for("how do I do de-bouncing of a button"), "debounce");
        // A word that says how much is wanted is not the topic.
        assert!(gives("minimal example of debouncing", "debounce"));
        // In a near tie between notes, the confident topic decides.
        assert_eq!(note_for("do I need a capacitor to debounce a button"), "debounce");
        assert_eq!(note_for("what capacitor should I put next to the chip for decoupling"), "decoupling");
        // A request to flash the light a number of times is not a question about its pin.
        assert_eq!(note_for("blink the onboard led 3 times then stop"), "how-blink-times");
        assert_eq!(note_for("how do I flash the on-board LED a few times at startup"), "how-blink-times");
        let pin = question("which pin is the onboard led");
        assert_eq!(pin.voice.as_deref(), Some("ask/led-esp32-c3-supermini"), "{pin:?}");
        assert_eq!(question("Why is the LED inverted?").voice.as_deref(), Some("ask/led-esp32-c3-supermini"));
    }

    /// Round 11: a note answers the frame a question is put in, a note about one named thing
    /// answers only questions that name it, and a later note stands in for a set-aside one only
    /// when it speaks of what that one was found by.
    #[test]
    fn round11_frames_subjects_and_stand_ins() {
        let words = words_of("C++ vs. the Arduino-language, at the same time");
        assert_eq!(words[..4], ["c", "vs", "the", "arduino"]);
        assert!(says_phrase(&words, "at the same time") && !says_phrase(&words, "same at"));
        // A comparison is answered by a note that speaks of both things compared...
        assert_eq!(note_for("what is the difference between flash and ram"), "flash-ram");
        assert_eq!(note_for("difference between &str and String"), "strings");
        // ...and not by a note on one side only.
        assert_ne!(note_for("relay vs transistor for a small motor"), "transistor");
        // A note about a named thing answers only a question that names it.
        assert_ne!(note_for("AC current sensor for a fridge"), "relay");
        assert_eq!(note_for("how do I switch a lamp with a relay"), "relay");
        assert_ne!(note_for("humidity sensor with an ID"), "mac-address");
        assert_eq!(note_for("what is the mac address of my board"), "mac-address");
        assert_ne!(note_for("what is the equivalent temperature of this ADC value"), "arduino-words");
        // Round 22: a word of Arduino has a card of its own.
        assert_eq!(question("what is the Rust equivalent of digitalWrite").title, "digitalWrite in Rust");
        assert_eq!(question("what is analogRead in Liyab").title, "analogRead in Rust");
        assert_ne!(note_for("how do I download a program from a board"), "offline");
        assert_eq!(note_for("does Liyab work without internet"), "offline");
        assert_eq!(note_for("what is a decoupling capacitor"), "decoupling");
        // Nothing stands in that does not speak of the capacitor the question was found by.
        let capacitor = note_for("blink an LED using only a capacitor");
        assert!(capacitor != "how-blink" && capacitor != "decoupling", "{capacitor}");
        // A near tie still goes to the confident topic when the best note was set aside.
        assert_eq!(note_for("is it possible to use just a capacitor to debounce a button"), "debounce");
        // Every subject is written as she reads a question: small letters and digits.
        for note in answers::all() {
            for subject in &note.subject {
                assert!(
                    !subject.is_empty() && subject.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
                    "{}: {subject}",
                    note.id
                );
            }
        }
    }

    #[test]
    fn round12_numbers_figures_and_frames() {
        // The kind of number a question asks for.
        assert_eq!(wanted_number("How many interrupt pins can an Uno handle?"), Some(Wanted::Count));
        assert_eq!(wanted_number("What is the frequency of PWM output on Arduino"), Some(Wanted::Frequency));
        assert_eq!(wanted_number("How much current can an ESP32 pin source?"), Some(Wanted::Current));
        assert_eq!(wanted_number("Is there a correct resistance value for I2C pull-up resistors?"), Some(Wanted::Resistance));
        assert_eq!(wanted_number("How many times can I upload a sketch?"), Some(Wanted::Endurance));
        assert_eq!(wanted_number("Why do some pins have a different PWM frequency?"), None);
        assert_eq!(wanted_number("How do I blink an LED"), None);
        // A 2 in I2C is no number, and the 330 ohms of a resistor for an LED are no pull-up.
        let asked = words_of("What value pull-up resistor for a button?");
        assert!(!gives_number(&asked, Wanted::Resistance, "i2c", "I2C joins many parts to a board with two wires."));
        assert!(!gives_number(&asked, Wanted::Resistance, "ohms-law", "So 3.3 volts across 330 ohms drives 10 milliamps."));
        assert!(gives_number(&asked, Wanted::Resistance, "pull-up", "For a button, 10 kilohms is the usual pull-up."));
        assert!(!number_with_unit(&words_of("one at a time"), units(Wanted::Current)));
        assert!(number_with_unit(&words_of("about 4.7k on each line"), units(Wanted::Resistance)));
        // The figure of the chip in front of the student, of a chip the question names, and
        // none of another chip for a board Liyab does not build for.
        let c3 = boards::find("esp32-c3-supermini").unwrap();
        let bluepill = boards::find("bluepill").unwrap();
        let pull_up = answers::find("pull-up").unwrap();
        let shown = figures_shown(pull_up, &words_of("what value of pull-up"), c3);
        assert!(shown.contains("ESP32-C3") && shown.contains("10 kilohms") && !shown.contains("RP2040"), "{shown}");
        let shown = figures_shown(pull_up, &words_of("the internal pull-up of the RP2040"), c3);
        assert!(shown.contains("RP2040") && !shown.contains("ESP32-C3"), "{shown}");
        let shown = figures_shown(pull_up, &words_of("the internal pull-up of an Arduino Uno"), c3);
        assert!(!shown.contains("ESP32-C3") && !shown.contains("RP2040") && shown.contains("10 kilohms"), "{shown}");
        assert!(figures_shown(pull_up, &words_of("pull-up value"), bluepill).contains("STM32F103"));
        // The chip's own figure comes first, then its family's: both hold for an ESP32-C3.
        let adc = answers::find("adc").unwrap();
        let shown = figures_shown(adc, &words_of("analog read not working while using wifi"), c3);
        let (own, family) = (shown.find("2,500 mV"), shown.find("ADC1 pins"));
        assert!(own.is_some() && family.is_some() && own < family, "{shown}");
        assert!(!figures_shown(adc, &words_of("analog read"), bluepill).contains("ADC1 pins"));
        assert_eq!(named_chip(&words_of("ESP32 open captive portal")), Named::Chip("ESP32"));
        assert_eq!(named_chip(&words_of("Arduino IDE with an ESP32-C3")), Named::Chip("ESP32-C3"));
        assert_eq!(named_chip(&words_of("Raspberry Pi Pico 2")), Named::Other);
        // End to end: a figure answers a number, and a note that has none for it does not.
        let current = question("How much current can an ESP32-C3 pin source?");
        assert_eq!(current.title, "How much a pin can drive", "{current:?}");
        assert!(current.also.contains("40 mA") && current.also.contains("Source: Espressif"), "{current:?}");
        assert_ne!(question("How fast can I drive a stepper motor?").title, "A stepper motor");
        assert_ne!(note_for("Is there a correct resistance value for I2C pull-up resistors?"), "ohms-law");
        // A note whose words alone are the thing, not a generic word around it.
        assert_ne!(note_for("Convert String to IPAddress"), "how-scale");
        // A word that holds a word she knows is another word, not a slip: "IPAddress" is not
        // "address", and the note on text does not answer it.
        let address = question("Convert String to IPAddress");
        assert!(address.guess || address.voice.as_deref() != Some("ask/strings"), "{address:?}");
        // One letter more is the same part: an L298N is an L298.
        // Round 14: a lesson step is no longer read out as an answer (round14-guide.md, item 3). Round 29: how the
        // INA219 is wired is said, for it is stored.
        let logger = question("INA219 with L298N POWER LOGGER");
        let names_the_part = |words: &str| words.contains("INA219");
        assert!(names_the_part(&logger.title) || logger.related.iter().any(|(title, _)| names_the_part(title)), "{logger:?}");
        assert_eq!(note_for("map a reading of 0 to 4095 onto an angle"), "how-scale");
        assert_ne!(note_for("Button state changing randomly"), "reset");
        assert_ne!(note_for("Button state changing randomly"), "random");
        assert_eq!(note_for("my board keeps restarting"), "reset");
        // VS Code is a name, and a comparison needs a note that compares the things compared.
        assert!(without_names(&words_of("Warning when verifying sketch with VS code")).iter().all(|word| word != "vs"));
        assert_eq!(compared(&words_of("Arduino USB Power vs External Power Supply")), ["power", "external"]);
        // Round 29: the bank says how an Arduino is powered over USB, and her note on both ways stands below it.
        let either = question("Arduino USB Power vs External Power Supply");
        assert!(either.title == "Power for the board" || either.related.iter().any(|(title, _)| title == "Power for the board"), "{either:?}");
        assert_ne!(note_for("What is the difference between Flash memory and EEPROM?"), "eeprom");
        // Two things at once needs a note that speaks of both things, not of the frame alone.
        assert_ne!(note_for("can I sleep and keep the watchdog running at the same time"), "threads");
        // The board the question is about is not one of the two things.
        let side_by_side = ["threads", "two-examples", "millis-pattern", "async"];
        assert!(gives_one_of("How can I run two loops simultaneously on an Arduino Uno?", &side_by_side));
        // A note that says what one thing is, in the other's name, answers "X vs Y" by its own
        // way of being asked.
        assert_eq!(note_for("MQTT Broker vs Server"), "mqtt");
    }

    #[test]
    fn round30_who_asks_for_code_gets_lines_or_a_whole_example() {
        for (asked_as, recording) in [
            ("esp32 uart code", "how-serial-module"),
            ("esp32 pwm code", "how-fade"),
            ("esp32 adc code", "how-read-knob"),
            ("esp32 timer code", "how-every"),
            ("esp32 i2c code", "i2c-wiring"),
            ("esp32 deep sleep code", "wish-sleep"),
            ("how do i connect a ws2812b strip", "wire-ws2812-strip"),
            ("how do i wire a neopixel strip", "wire-ws2812-strip"),
        ] {
            let told = question(asked_as);
            assert_eq!(told.voice.as_deref(), Some(format!("ask/{recording}").as_str()), "{asked_as}: {}", told.title);
            assert!(told.put && !told.more.is_empty(), "{asked_as}: {told:?}");
        }
        for asked_as in ["esp32 wifi code", "esp32 web server code", "esp32 mqtt code"] {
            let told = question(asked_as);
            assert!(told.example.is_some() || !told.more.is_empty(), "{asked_as}: {told:?}");
        }
        // Who asks what it is gets words.
        assert_eq!(note_for("what is uart"), "uart");
    }

    #[test]
    fn round30_what_no_board_can_tell_is_not_guessed_at() {
        for asked_as in ["When will the rain stop?", "Print a photo in full color", "What is the voltage in this wall outlet?"] {
            let told = question(asked_as);
            assert_eq!((told.voice.as_deref(), told.manner), (Some("ask/nothing-near"), Manner::Unknown), "{asked_as}: {told:?}");
            assert!(told.more.is_empty() && !told.guess, "{asked_as}: {told:?}");
        }
    }

    #[test]
    fn round12_a_recipe_answers_no_fault_it_is_not_asked_for() {
        let told = |question: &str| faults(&words_of(question));
        assert_eq!(told("Servo won't stop rotating"), BTreeSet::from(["not".to_string()]));
        assert_eq!(told("Can\u{2019}t stop the 3 pin active buzzer"), BTreeSet::from(["not".to_string()]));
        assert_eq!(told("my relay keeps flickering"), BTreeSet::from(["flicker".to_string()]));
        assert!(!told("Why does making this change to my DHT11 code cause it not to work?").is_empty());
        assert!(told("How can I filter out noise from ADC lines without delay?").is_empty());
        assert!(told("Trying to pulse an LED a number of times outside of the main loop").is_empty());
        assert!(told("how do I stop a loop and reset the counter").is_empty());
        // Every recipe is still asked for in its own words.
        for note in answers::all().iter().filter(|note| note.put) {
            for asked in note.ask.split('|') {
                assert!(recipe_answers_fault(&words_of(asked), note), "{}: {asked}", note.id);
            }
        }
        // A fault is not answered by the recipe for the thing that fails...
        assert_ne!(note_for("Servo won't stop rotating"), "how-servo-sweep");
        assert_ne!(note_for("Digital Potentiometer not fading LED"), "how-fade");
        assert_ne!(note_for("Can't stop the 3 pin active buzzer"), "how-beep");
        // ...while the same things asked for as things to do are recipes still.
        assert_eq!(note_for("how do I sweep a servo"), "how-servo-sweep");
        assert_eq!(note_for("how do I fade an led"), "how-fade");
        assert_eq!(note_for("how do I make a beep"), "how-beep");
    }

    #[test]
    fn what_stands_beside_an_answer_can_be_asked() {
        let borrowing = question("what is borrowing");
        assert_eq!(borrowing.title, "Borrowing: & and &mut");
        assert_eq!(borrowing.lesson, Some("lending-the-light"));
        assert!(borrowing.more.contains("&mut board.led"));
        assert!(borrowing.related.len() >= 3);
        for (label, asks) in &borrowing.related {
            // As the window asks: a row of the bank asks its question word for word, below the answer that offered it.
            let next = ask_next(asks, Context { board: crate::boards::find("esp32-c3-supermini").unwrap(), source: "", help: None, problem: None, lesson: None }, Some(&borrowing));
            assert_eq!(&next.title, label);
            assert!(next.voice.is_some());
        }
    }

    #[test]
    fn every_answer_is_spoken_in_words_that_were_written_beforehand() {
        let lines = spoken_lines();
        assert!(lines.len() > 400, "{} lines", lines.len());
        for (index, (key, words)) in lines.iter().enumerate() {
            assert!(key.starts_with("ask/"), "{key}");
            assert!(!lines[..index].iter().any(|(other, _)| other == key), "{key} is there twice");
            let letters = words.chars().count();
            assert!((12..=460).contains(&letters), "{key}: {letters} letters");
            assert!(!words.contains('\n'), "{key}: more than a paragraph");
            assert!(!words.contains('\u{2014}') && !words.contains('\u{2013}'), "{key}: a long dash");
        }
        // Whatever is asked, the recording named is one of these or a step of a lesson,
        // and its words are the words on the screen.
        let voiced = |answer: &Answer| {
            let voice = answer.voice.as_deref().unwrap_or_else(|| panic!("{} is not spoken", answer.title));
            match lines.iter().find(|(key, _)| key == voice) {
                Some((_, words)) => assert_eq!(words, &answer.text, "{voice}"),
                None => {
                    let (lesson, step) = voice.split_once('/').expect("a step of a lesson");
                    let lesson = lessons::find(lesson).unwrap_or_else(|| panic!("{voice} is no recording"));
                    assert_eq!(lesson.steps[step.parse::<usize>().unwrap()].say, answer.text);
                }
            }
        };
        for query in [
            "Why is the LED inverted?",
            "which board is this",
            "how can I change the timing of this",
            "Explain my sketch",
            "line 9",
            "line 9999",
            "fix this error",
            "E0382",
            "e9999",
            "servo",
            "what does turn_to do",
            "How do I use the crate heapless?",
            "what is borrowing",
            "the weather in Tokyo?",
            "how do I solder a resistor",
            "what happens in deep sleep",
        ] {
            voiced(&question(query));
        }
        // The file the recorder reads is this list, as it is now.
        let on_disk = include_str!("../../../assets/lia.ask.json");
        assert!(
            on_disk.replace("\r\n", "\n") == spoken_lines_as_json(),
            "assets/lia.ask.json is not what `liyab-check ask-lines assets\\lia.ask.json` writes now"
        );
    }
}
