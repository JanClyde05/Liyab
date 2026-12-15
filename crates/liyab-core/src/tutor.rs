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

mod coach;

use crate::answers::{self, Manner, Note};
use crate::project::{KIT_BOARD_GROUP, KIT_LIBRARIES, LIBRARIES};
use crate::{
    boards::{self, Board},
    debug, explain, kit_guide, lessons,
    runner::Diagnostic,
    suggest,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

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
    /// Lines of a program, or the words of a part, shown last and never spoken.
    pub more: String,
    pub line: Option<usize>,
    pub lesson: Option<&'static str>,
    pub library: Option<usize>,
    /// The Liyab library the answer is about, counted as the Libraries list counts them.
    pub kit: Option<usize>,
    pub simulate: bool,
    pub show_board: bool,
    /// The recording of her saying `text`, by its name in the bank.
    pub voice: Option<String>,
    /// How she holds herself while she says it.
    pub manner: Manner,
    /// What could be asked next: what a button says, and the question it asks.
    pub related: Vec<(String, String)>,
    /// Whether the lines of `more` are whole, and can be put into the sketch as they
    /// stand.
    pub put: bool,
    /// A new file is offered only for a complete coach-generated program.
    pub practice: Option<Practice>,
    /// One change for the student to compare with the preceding proposal.
    pub change: Option<String>,
    /// Numeric settings for the last sensor proposal. No source code or chat history.
    monitor: Option<coach::Monitor>,
}

impl Answer {
    /// True for a monitor proposal or a clarification that can still be corrected.
    pub fn can_revise(&self) -> bool {
        self.monitor.is_some()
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
    ("no-led", "I have no light written down for this board, so I cannot say which pin it is on. The Board tab shows what I know of its pins."),
    ("a-near-word", "That word is written another way in the Liyab libraries. Here is the one I think you meant, how it is written, and what it does."),
    ("unknown", "I have no note on that yet, and I would rather say so than guess. Here is what I know that is nearest to it."),
    ("nothing-near", "I have no note on that yet, and I would rather say so than guess. Ask me about a word of Rust, a part, an error by its number, or your own sketch."),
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

/// How many letters have to be changed, added or taken out to make one word of another.
/// Three stands for three or more: past two, two words are simply not the same.
fn slips(one: &str, other: &str) -> usize {
    let (one, other): (Vec<char>, Vec<char>) = (one.chars().collect(), other.chars().collect());
    if one.len().abs_diff(other.len()) > 2 {
        return 3;
    }
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (i, letter) in one.iter().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, against) in other.iter().enumerate() {
            let swap = before + usize::from(letter != against);
            before = row[j + 1];
            row[j + 1] = swap.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }
    row[other.len()].min(3)
}

struct Model {
    weights: BTreeMap<String, f32>,
    samples: Vec<(BTreeSet<String>, Intent, f32)>,
    /// What a word counts for that nothing she knows holds: as much as the rarest word
    /// she does know. It is the word that says the question is about something else.
    unknown: f32,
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
        for (words, _, _) in &samples {
            for word in words {
                *weights.entry(word.clone()).or_insert(0.0) += 1.0;
            }
        }
        for count in weights.values_mut() {
            *count = (1.0 + (samples.len() as f32 / *count).ln()).powi(2);
        }
        let unknown = (1.0 + (samples.len() as f32).ln()).powi(2);
        Self { weights, samples, unknown }
    }

    /// The question with each word she does not know put right, where a word she does
    /// know is one slip away: `borow`, `lifetme`, `regster`.
    fn mended(&self, query: &BTreeSet<String>) -> BTreeSet<String> {
        query
            .iter()
            .map(|word| {
                let letters = word.chars().count();
                if self.weights.contains_key(word) || letters < 5 {
                    return word.clone();
                }
                let allowed = if letters >= 9 { 2 } else { 1 };
                self.weights
                    .keys()
                    .filter(|known| known.chars().count() >= 4)
                    .map(|known| (slips(word, known), known))
                    .filter(|(slips, _)| *slips <= allowed)
                    .min_by_key(|(slips, known)| (*slips, known.len().abs_diff(word.len())))
                    .map_or_else(|| word.clone(), |(_, known)| known.clone())
            })
            .collect()
    }

    /// Everything that shares a word with the question, the best fit first. A thing is
    /// given once, by the way of asking for it that fits best.
    fn fits(&self, query: &BTreeSet<String>) -> Vec<Fit> {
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
        let mut found: Vec<Fit> = Vec::new();
        for (sample, intent, bias) in &self.samples {
            let dot: f32 = sample.intersection(query).map(|word| self.weights[word]).sum();
            if dot == 0.0 {
                continue;
            }
            let score = dot * bias / (asked.sqrt() * weight(sample).sqrt());
            let beside = asked - never_met - dot;
            let covers = dot / (dot + never_met + beside * 0.5);
            match found.iter_mut().find(|fit| same_thing(fit.intent, *intent)) {
                Some(fit) if score > fit.score => {
                    fit.score = score;
                    fit.covers = covers;
                }
                Some(_) => {}
                None => found.push(Fit { intent: *intent, score, covers }),
            }
        }
        found.sort_by(|one, other| other.score.total_cmp(&one.score));
        found
    }
}

fn same_thing(one: Intent, other: Intent) -> bool {
    match (one, other) {
        (Intent::Note(a), Intent::Note(b)) => a.id == b.id,
        (Intent::Crate(a), Intent::Crate(b)) => a == b,
        (Intent::Step(a, i), Intent::Step(b, j)) => a.id == b.id && i == j,
        (Intent::Led, Intent::Led)
        | (Intent::Board, Intent::Board)
        | (Intent::Speed, Intent::Speed)
        | (Intent::Trace, Intent::Trace)
        | (Intent::Error, Intent::Error) => true,
        _ => false,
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
        answer.also = trace.end.clone();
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

/// Each turn can see the previous typed plan, not an unbounded transcript.
/// A fresh topic produces a normal answer and clears that plan.
pub fn ask_next(question: &str, cx: Context<'_>, previous: Option<&Answer>) -> Answer {
    let asked = terms(question);
    if let Some(code) = asked
        .iter()
        .find(|s| s.len() == 5 && s.starts_with('e') && s[1..].bytes().all(|c| c.is_ascii_digit()))
    {
        let code = code.to_ascii_uppercase();
        let matching = cx.problem.filter(|d| d.code.as_deref() == Some(&code));
        let message = matching.map(|d| d.message.as_str()).unwrap_or("");
        return match explain::of_code(&code, message) {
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
            None => begun("Unknown diagnostic", "no-code").in_the_manner(Manner::Unknown),
        };
    }
    if has(&asked, "line") {
        let line = question
            .split(|letter: char| !letter.is_ascii_digit())
            .find_map(|number| number.parse::<usize>().ok());
        if line.is_some() {
            return sketch(&cx, line);
        }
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
    // A note asked for by its own title, as the buttons under an answer do.
    let plainly = question.trim().trim_end_matches('?');
    if let Some(note) = answers::all()
        .iter()
        .find(|note| note.title.trim_end_matches('?').eq_ignore_ascii_case(plainly))
    {
        return note_answer(note);
    }
    // Preserve requested quantities and comparisons before reducing a question to a keyword.
    let proposal = previous.and_then(|last| last.monitor);
    if let Some(mut answer) = coach::revise(question, &cx, proposal)
        .or_else(|| coach::compose(question, &cx))
    {
        answer.practice = coach::practice(&answer, cx.board);
        return answer;
    }
    // The Liyab libraries come first: a part or a word of theirs is answered from their
    // own source.
    let model = model();
    let mended = model.mended(&asked);
    let fits = model.fits(&mended);
    // A question that says what is to be done with a part, in nearly the words of a
    // recipe, is answered with the lines that do it: "how do I sweep a servo" does not
    // ask what a servo is.
    let recipe = fits
        .first()
        .filter(|fit| fit.score >= RECIPE && fit.covers >= RECIPE && mended.len() >= 2)
        .is_some_and(|fit| matches!(fit.intent, Intent::Note(note) if note.put));
    if let Some(mut answer) = kit_answer(question, !recipe) {
        answer.related = nearest(&fits, None, 2);
        return answer;
    }
    for (index, library) in LIBRARIES.iter().enumerate() {
        if asked.is_superset(&terms(library.name)) {
            return library_answer(index, cx.source);
        }
    }
    let best = fits
        .first()
        .filter(|fit| fit.score > FITS && fit.covers >= COVERS)
        .map(|fit| fit.intent);
    let board = cx.board;
    match best {
        Some(Intent::Crate(index)) => library_answer(index, cx.source),
        Some(Intent::Board) => {
            let (words, rest) = board_words(board);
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
            let near = nearest(&fits, None, 3);
            let name = if near.is_empty() { "nothing-near" } else { "unknown" };
            Answer {
                related: near,
                ..begun("I have no note on that yet", name).in_the_manner(Manner::Unknown)
            }
        }
    }
}

/// How a question is matched, for whoever tunes her notes: its words as she takes them,
/// and the best things she could answer with, each with how well it fits and how much of
/// the question it covers.
pub fn why(question: &str) -> (Vec<String>, Vec<(String, f32, f32)>) {
    let model = model();
    let asked = model.mended(&terms(question));
    let fits = model
        .fits(&asked)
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

/// Match the type or the variable used in its library example, such as `meter`.
fn belongs_to(word: &kit_guide::Word, owner: &str) -> bool {
    word.owner.eq_ignore_ascii_case(owner)
        || kit_guide::handle(&word.owner).eq_ignore_ascii_case(owner)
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
    // A crate of the same name is another thing, and has an answer of its own.
    let of_a_crate = ["crate", "crates", "cargo", "version", "dependency"];
    if asked.iter().any(|word| of_a_crate.contains(&word.as_str())) {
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
        let called = token.contains('(') || token.matches('.').count() >= 2 || token.contains("::");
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
        if !words.is_empty() {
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
    for word in asked
        .iter()
        .filter(|word| {
            word.contains('_') || word.ends_with('!') || alone
                || matches!(word.as_str(), "microsec" | "kilo" | "milvolts" | "microvolts")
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
            return Some(part_answer(index));
        }
    }
    None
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
    Answer {
        kit: Some(index),
        also,
        more,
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
    for note in answers::all() {
        lines.push((note.voice(), note.say.clone()));
    }
    for code in explain::CODES {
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
            ("How can I borrow this peripheral?", "lending-the-light"),
            ("Does ESP-NOW need a router?", "boards-that-talk"),
            ("Can a WebSocket push values?", "a-web-server"),
            ("How do I await in Rust?", "two-things-at-once"),
            ("Is there an allocator on bare metal?", "your-first-light"),
            // The shelf on how a microcontroller works.
            ("What is a register inside the chip?", "a-register-is-a-row-of-switches"),
            ("Why must a write to a register be volatile?", "blink-with-no-hal"),
            ("How do I write to an address without a library?", "blink-with-no-hal"),
            ("How do I flip just one bit of a number?", "one-bit-at-a-time"),
            ("How do I clear one bit?", "one-bit-at-a-time"),
        ] {
            let reply = question(query);
            assert_eq!(reply.lesson, Some(id), "{query}: {reply:?}");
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

    #[test]
    fn a_question_in_a_students_own_words_finds_its_note() {
        let mut missed = Vec::new();
        for (query, id) in [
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
            ("index out of bounds", "arrays"),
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
            ("what is Cargo.toml", "crates"),
            ("what does the ! after println mean", "macros"),
            ("what does #[derive(Debug)] do", "derive"),
            ("what is no_std", "no-std"),
            ("how do I make a list that grows", "heapless"),
            ("is unsafe bad", "unsafe"),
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
            ("how do I use a relay", "relay"),
            ("can I connect a 5v sensor", "levels"),
            ("how do I measure a battery voltage", "voltage-divider"),
            ("what is an ADC", "adc"),
            ("my readings jump around", "noise"),
            ("how do I dim an LED", "pwm"),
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
            ("what is digitalWrite in rust", "arduino-words"),
            ("why rust instead of c", "why-rust"),
            ("which pin is PIN_A", "pins-by-name"),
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
            ("how to convert an integer to a float", "casting"),
            ("what is voltage", "ohms-law"),
            ("how do I read a temperature sensor", "temperature"),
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
        ] {
            let found = note_for(query);
            if found != id {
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
            ("ultrasonic sensor code", "how-distance"),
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
        assert_eq!(question("How do I use the servo?").title, "Servo · a Liyab library");
        assert_eq!(question("servo").title, "Servo · a Liyab library");
        // Every recipe has lines, a lesson that teaches them, and words to say.
        for note in answers::all().iter().filter(|note| note.put) {
            assert!(note.id.starts_with("how-"), "{}", note.id);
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
            if reply.voice.as_deref() != Some(note.voice().as_str()) && !taken {
                missed.push(format!("{} asked as `{first}`: {}", note.id, reply.title));
            }
            // And by its own title, as the buttons under an answer ask.
            assert_eq!(question(&note.title).voice, Some(note.voice()), "{}", note.title);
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
        assert_eq!(note_for("how do I print all four bases?"), "how-four-bases");
        assert_eq!(note_for("milAmps vs microAmps"), "how-measure-current");
        assert!(question("as_decimal").more.contains("value.dec() -> f32"));
        assert_eq!(question("meter.milliamps()").title, "milliamps is written milAmps");
        assert_eq!(question("meter.microamps()").title, "microamps is written microAmps");
        assert_eq!(question("knob.per_thousand()").title, "per_thousand is written kilo");
        assert_eq!(question("temperature.as_decimal()").title, "as_decimal is written dec");
    }

    #[test]
    fn a_part_or_a_word_of_the_liyab_libraries_is_answered_from_their_source() {
        let servo = question("How do I use the servo?");
        assert_eq!(servo.title, "Servo · a Liyab library");
        assert_eq!(KIT_LIBRARIES[servo.kit.unwrap()].word, "Servo");
        assert!(servo.text.contains("It needs one pin."), "{}", servo.text);
        let said_and_shown = format!("{} {}", servo.text, servo.also);
        assert!(said_and_shown.contains("power it from 5 V"), "{said_and_shown}");
        assert!(servo.more.contains("servo.turn_to(degrees: u32, hold_ms: u32): Turns to an angle"), "{}", servo.more);
        assert_eq!(servo.voice.as_deref(), Some("ask/kit-servo"));
        assert_eq!(question("shift register").title, "ShiftRegister · a Liyab library");
        assert_eq!(question("is there an OLED?").title, "Oled · a Liyab library");
        // Why a part misbehaves is another question than what the part is.
        assert_eq!(note_for("why does my servo twitch"), "servo");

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
        assert_eq!(question("println!").title, "println! · a word of the Liyab libraries");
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
        // A word of the Arduino IDE, and one the libraries had before, asked alone.
        assert_eq!(question("millis").title, "millis is written milsec");
        assert_eq!(question("micros").title, "micros is written microsec");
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
        assert_eq!(question("e9999").title, "Unknown diagnostic");
        // Nothing she knows is near: she says so, and offers nothing.
        let weather = question("the weather in Tokyo?");
        assert_eq!(weather.title, "I have no note on that yet");
        assert_eq!(weather.manner, Manner::Unknown);
        assert!(weather.text.contains("I would rather say so than guess"));
        // Something is near: she says so all the same, and offers it.
        let near = question("how do I glue a resistor");
        assert_eq!(near.title, "I have no note on that yet", "{near:?}");
        assert!(!near.related.is_empty());
        // What is offered can be asked, and is answered with that note.
        for (label, asks) in &near.related {
            assert_eq!(&question(asks).title, label);
        }
    }

    #[test]
    fn what_stands_beside_an_answer_can_be_asked() {
        let borrowing = question("what is borrowing");
        assert_eq!(borrowing.title, "Borrowing: & and &mut");
        assert_eq!(borrowing.lesson, Some("lending-the-light"));
        assert!(borrowing.more.contains("&mut board.led"));
        assert_eq!(borrowing.related.len(), 3);
        for (label, asks) in &borrowing.related {
            let next = question(asks);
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
