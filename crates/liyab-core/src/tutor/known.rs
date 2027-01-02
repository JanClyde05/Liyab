//! The bank of answers: what people ask of parts, boards, tools, ideas, projects and Rust, each with a short answer.
//!
//! Round 28, 30 December 2026. 142 questions out of search boxes that she had missed were read one by one, and for 72 of them
//! nothing was written that answers them. A note takes a quarter of an hour, so that hole could not be filled one at a time. The
//! teacher wrote what stands in `answers/known.tsv`, read all of it twice more with a strict eye, and only what passed both
//! readings is here. The programs among them were compiled and run, and print what stands beside them.
//!
//! A question finds the stored question that asks for the same thing (after Lewis and others, 2021, "PAQ: 65 Million
//! Probably-Asked Questions and What You Can Do With Them"). That the numbers of two questions lie near each other does not say it:
//! "esp32 monitor speed" lies beside "esp32 clock speed". So a small net weighs it with the words, the names and what is asked for.
//! It learned from 29,106 pairs of questions which the teacher had read twice (`training/known.json`), and says how probable it is
//! that the two ask for the same.
//!
//! Her own notes, cards and tables go first: they have her voice, drawings and lines for the board that is chosen. How far each kind
//! of them can be trusted was counted on questions that were read one by one (`trust`), and the bank has its say only where she
//! asks back, stops, guesses, or answers in a way that was wrong too often (`weigh_in`). And where a sure note leaves out the word
//! that the question turns on, the line of the bank stands below it (`beside_a_note`).

use super::*;
use crate::sense;
use serde::Deserialize;
use std::collections::HashSet;
use std::ops::Range;

mod in_rust;
pub(super) mod sentences;

/// The words that count, and the net that weighs them. The scripts of the study read the same file, so both count alike.
#[derive(Deserialize)]
struct Picker {
    signs: Vec<String>,
    /// Words that tell nothing: "the", "how", "my".
    little: String,
    /// Words that stand for the same: "wiring" and "circuit" for "connect".
    same_as: HashMap<String, String>,
    /// Names that must stand in both questions, besides everything with a figure in it.
    names: String,
    endings: String,
    /// What is asked for and the words that ask for it, with bars between; a star stands for any ending.
    frames: Vec<(String, String)>,
    /// What speaks for a question being one of hers, a number for each of the encoder.
    hers: Vec<f32>,
    hers_bias: f32,
    /// How probable it is that two questions ask for the same, by their signs.
    #[serde(flatten)]
    net: decide::Net,
    /// From here on she says it, shows it as a guess, and offers it among the choices.
    said: f32,
    guessed: f32,
    offered: f32,
}

const SIGNS: [&str; 35] = [
    "near", "ahead_of_next", "ahead_of_third", "second_form", "share_of_asked", "share_of_stored", "missing_in_stored",
    "missing_in_asked", "names_missing", "names_added", "length_asked", "length_ratio", "frame versus", "frame trouble", "frame why",
    "frame price", "frame code", "frame wiring", "frame pinout", "frame how much", "frame what is", "frame can", "frame accuracy",
    "frame range", "frame voltage", "frame current", "frame without", "frame multiple", "frame use", "frame how to",
    "frame how it works", "frame best", "frames_differ", "is_rust", "hers",
];
/// Where the frames begin among the signs, and how many there are.
const FRAMES: Range<usize> = 12..32;
/// So many of the nearest entries are weighed.
const WEIGHED: usize = 6;

fn picker() -> &'static Picker {
    static READ: OnceLock<Picker> = OnceLock::new();
    READ.get_or_init(|| {
        let picker: Picker = serde_json::from_str(include_str!("../../training/known.json")).expect("training/known.json");
        assert_eq!(picker.signs, SIGNS, "the net of the bank was taught with other signs");
        picker
    })
}

/// One answer of the bank.
struct Entry {
    title: &'static str,
    /// Which of the forms are its own. The first one is a question as it was typed.
    forms: Range<usize>,
    says: &'static str,
    /// A small program that was run, and what it prints. Most have none.
    lines: String,
    prints: String,
}

struct Book {
    entries: Vec<Entry>,
    /// Every way each of them is asked, in order.
    forms: Vec<&'static str>,
    /// In how many of the forms a word stands: what stands in few tells more.
    counts: HashMap<String, u32>,
}

/// A field of the bank with its line ends put back.
fn unfolded(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    let mut letters = field.chars();
    while let Some(letter) = letters.next() {
        if letter != '\\' {
            out.push(letter);
            continue;
        }
        match letters.next() {
            Some('n') => out.push('\n'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

fn book() -> &'static Book {
    static READ: OnceLock<Book> = OnceLock::new();
    READ.get_or_init(|| {
        let mut book = Book { entries: Vec::new(), forms: Vec::new(), counts: HashMap::new() };
        for line in include_str!("../../answers/known.tsv").lines().filter(|line| !line.starts_with('#')) {
            let mut fields = line.split('\t');
            let (Some(title), Some(forms), Some(says)) = (fields.next(), fields.next(), fields.next()) else { continue };
            let from = book.forms.len();
            book.forms.extend(forms.split('|'));
            let (lines, prints) = (fields.next().map(unfolded).unwrap_or_default(), fields.next().map(unfolded).unwrap_or_default());
            book.entries.push(Entry { title, forms: from..book.forms.len(), says, lines, prints });
        }
        for form in &book.forms {
            for word in told_words(form).into_iter().collect::<HashSet<_>>() {
                *book.counts.entry(word).or_default() += 1;
            }
        }
        book
    })
}

/// Every way the bank is asked, in order. `liyab-check known` works out their numbers.
pub(super) fn forms() -> &'static [&'static str] {
    &book().forms
}

/// The numbers of the forms, when the file is of this bank and of this encoder.
fn numbers() -> Option<&'static sense::Lines> {
    static FRESH: OnceLock<bool> = OnceLock::new();
    let kept = sense::known()?;
    FRESH.get_or_init(|| kept.len() == forms().len() && kept.texts == sense::lines_sha256(forms())).then_some(kept)
}

/// Lists of words out of the file, ready to be asked.
struct Lists {
    little: HashSet<&'static str>,
    names: HashSet<&'static str>,
    endings: Vec<&'static str>,
    frames: Vec<Vec<Vec<&'static str>>>,
}

fn lists() -> &'static Lists {
    static READ: OnceLock<Lists> = OnceLock::new();
    READ.get_or_init(|| {
        let picker = picker();
        Lists {
            little: picker.little.split(' ').collect(),
            names: picker.names.split(' ').collect(),
            endings: picker.endings.split(' ').collect(),
            frames: picker.frames.iter().map(|(_, phrases)| phrases.split('|').map(|phrase| phrase.split(' ').collect()).collect()).collect(),
        }
    })
}

/// The words of a question in small letters. A line between letters and figures is taken out: "hc-sr04" is "hcsr04".
fn flat_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    for letter in text.to_lowercase().chars().chain([' ']) {
        let is_of_a_word = letter.is_ascii_lowercase() || letter.is_ascii_digit() || matches!(letter, '+' | '#');
        if is_of_a_word || !word.is_empty() && matches!(letter, '.' | '-') {
            word.push(letter);
        } else if !word.is_empty() {
            let flat = word.trim_end_matches(['-', '.']).replace('-', "");
            if !flat.is_empty() {
                words.push(flat);
            }
            word.clear();
        }
    }
    words
}

/// A word without its ending. It is coarse, and the same for both questions.
fn stem(word: &str) -> &str {
    if word.len() <= 3 || word.contains(|letter: char| letter.is_ascii_digit()) {
        return word;
    }
    let ending = lists().endings.iter().find(|ending| word.ends_with(**ending) && word.len() - ending.len() >= 3);
    ending.map_or(word, |ending| &word[..word.len() - ending.len()])
}

/// The words of a question that tell something, each as its stem or as the word that stands for it.
fn told_words(text: &str) -> Vec<String> {
    let (little, same_as) = (&lists().little, &picker().same_as);
    flat_words(text)
        .into_iter()
        .filter(|word| !little.contains(word.as_str()))
        .map(|word| {
            let stem = stem(&word);
            same_as.get(&word).or_else(|| same_as.get(stem)).cloned().unwrap_or_else(|| stem.to_string())
        })
        .collect()
}

/// The names and figures of a question. They must stand in the other one as well.
fn names_of(text: &str) -> HashSet<String> {
    let names = &lists().names;
    flat_words(text).into_iter().filter(|word| word.contains(|letter: char| letter.is_ascii_digit()) || names.contains(word.as_str())).collect()
}

/// What is asked for, by the words that ask for it: a price, a cause, the wiring.
fn frames_of(text: &str) -> Vec<bool> {
    let small = text.to_lowercase();
    let is_of_a_word = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || matches!(letter, '.' | '+' | '#');
    let words: Vec<&str> = small.split(|letter| !is_of_a_word(letter)).filter(|word| !word.is_empty()).map(|word| word.trim_matches('.')).collect();
    let fits = |word: &str, wanted: &str| wanted.strip_suffix('*').map_or(word == wanted, |begins| word.starts_with(begins));
    let stands = |phrase: &[&str]| words.windows(phrase.len()).any(|here| here.iter().zip(phrase).all(|(word, wanted)| fits(word, wanted)));
    lists().frames.iter().map(|phrases| phrases.iter().any(|phrase| stands(phrase))).collect()
}

/// Whether a question names Rust or its tools.
fn is_of_rust(text: &str) -> bool {
    let words = flat_words(text);
    let is_named = |word: &String| word.starts_with("rust") || word.starts_with("crate") || matches!(word.as_str(), "cargo" | "tokio" | "serde" | "clippy");
    words.iter().any(is_named) || words.windows(2).any(|two| two[0] == "borrow" && two[1] == "checker")
}

/// How telling a word is: what stands in few of the stored questions tells more.
fn weight(word: &str, book: &Book) -> f32 {
    (book.forms.len() as f32 / (1.0 + book.counts.get(word).copied().unwrap_or(0) as f32)).ln()
}

/// How much of what one question tells stands in the other, by how telling the words are, and how telling the word is that is
/// missed the most.
fn told_by(asked: &[String], stored: &[String], book: &Book) -> (f32, f32) {
    let joined = stored.concat();
    let is_there = |word: &str| stored.iter().any(|other| other == word) || word.len() >= 5 && joined.contains(word);
    let (mut all, mut there, mut missed) = (0.0, 0.0, 0.0f32);
    for word in asked.iter().collect::<BTreeSet<_>>() {
        let weight = weight(word, book);
        all += weight;
        if is_there(word) {
            there += weight;
        } else {
            missed = missed.max(weight);
        }
    }
    (if all > 0.0 { there / all } else { 1.0 }, missed)
}

/// The signs that a stored question asks for the same as the one that was typed. `others` says how near the next two entries lie,
/// `second` how near the second form of this one does, and `hers` how much speaks for the question being one of hers.
fn signs(question: &str, stored: &str, near: f32, others: [f32; 2], second: f32, hers: f32) -> [f32; SIGNS.len()] {
    let book = book();
    let (told, told_there) = (told_words(question), told_words(stored));
    let (share_of_asked, missing_in_stored) = told_by(&told, &told_there, book);
    let (share_of_stored, missing_in_asked) = told_by(&told_there, &told, book);
    let (names, names_there) = (names_of(question), names_of(stored));
    let words = |text: &str| text.split_whitespace().count() as f32;
    let mut out = [0.0; SIGNS.len()];
    let first = [
        near,
        near - others[0],
        near - others[1],
        second,
        share_of_asked,
        share_of_stored,
        missing_in_stored,
        missing_in_asked,
        names.difference(&names_there).count() as f32,
        names_there.difference(&names).count() as f32,
        words(question).ln_1p(),
        words(question) / words(stored).max(1.0),
    ];
    out[..FRAMES.start].copy_from_slice(&first);
    let mut differ = 0.0;
    for (at, (here, there)) in FRAMES.zip(frames_of(question).into_iter().zip(frames_of(stored))) {
        out[at] = f32::from(u8::from(here)) - f32::from(u8::from(there));
        differ += out[at].abs();
    }
    out[FRAMES.end] = differ;
    out[FRAMES.end + 1] = f32::from(u8::from(is_of_rust(question)));
    out[FRAMES.end + 2] = hers;
    out
}

impl Picker {
    /// How much speaks for a question being one of hers, by its numbers.
    fn hers(&self, vector: &[f32]) -> f32 {
        (sense::dot(&self.hers, vector) + self.hers_bias).clamp(-8.0, 8.0)
    }
}

/// A stored answer that came near.
#[derive(Clone, Copy, Debug)]
struct Found {
    entry: usize,
    /// Its nearest form.
    form: usize,
    /// How probable it is that the stored question asks for the same.
    chance: f32,
    /// How near its nearest form lies.
    near: f32,
}

/// The stored answers that came nearest, the most probable first. None in a Liyab without the encoder, or where the numbers are
/// of another bank.
fn found(asked: &decide::Asked) -> Vec<Found> {
    let (Some(vector), Some(numbers)) = (asked.vector(), numbers()) else { return Vec::new() };
    let near = numbers.nearness(vector);
    // The best form of each entry, and of these the few best.
    let mut best: Vec<(usize, f32, usize)> = Vec::with_capacity(WEIGHED + 1);
    for (at, entry) in book().entries.iter().enumerate() {
        let (form, most) = entry.forms.clone().map(|form| (form, near[form])).fold((entry.forms.start, f32::MIN), |best, one| if one.1 > best.1 { one } else { best });
        if best.len() < WEIGHED || best.last().is_some_and(|last| most > last.1) {
            let place = best.iter().position(|one| most > one.1).unwrap_or(best.len());
            best.insert(place, (at, most, form));
            best.truncate(WEIGHED);
        }
    }
    let (picker, question) = (picker(), asked.read_as());
    let hers = picker.hers(vector);
    let mut out: Vec<Found> = best
        .iter()
        .enumerate()
        .map(|(rank, &(entry, most, form))| {
            let mut others = best.iter().enumerate().filter(|(other, _)| *other != rank).map(|(_, one)| one.1);
            let others = [others.next().unwrap_or(0.5), others.next().unwrap_or(0.5)];
            let second = book().entries[entry].forms.clone().filter(|other| *other != form).map(|other| near[other]).fold(f32::MIN, f32::max);
            let second = if second > f32::MIN { second } else { most - 0.1 };
            let signs = signs(question, book().forms[form], most, others, second, hers);
            Found { entry, form, chance: picker.net.chance(&signs), near: most }
        })
        .collect();
    out.sort_by(|one, other| other.chance.total_cmp(&one.chance));
    out
}

/// What she says aloud before an answer of the bank, by turns. The answer itself stands below it: twenty thousand of them have no
/// recording.
const LINES: [&str; 5] = ["known-1", "known-2", "known-3", "known-4", "known-5"];

impl Found {
    fn is_said(&self) -> bool {
        self.chance >= picker().said
    }

    /// The row that offers it: what stands on it, and the question it asks.
    fn row(&self) -> (String, String) {
        let entry = &book().entries[self.entry];
        (entry.title.to_string(), book().forms[entry.forms.start].to_string())
    }

    fn says(&self) -> &'static str {
        book().entries[self.entry].says
    }

    fn reply(&self) -> Answer {
        let entry = &book().entries[self.entry];
        let is_a_program = !entry.lines.is_empty();
        let line = if is_a_program { "known-program" } else { LINES[self.entry % LINES.len()] };
        let rows = if entry.prints.is_empty() { Vec::new() } else { vec![facts::Row::result("It prints", entry.prints.as_str())] };
        let manner = if is_a_program { Manner::Code } else { Manner::Idea };
        Answer { also: entry.says.to_string(), more: entry.lines.clone(), rows, related: in_rust::rows(entry), ..begun(entry.title, line).in_the_manner(manner) }
    }
}

/// The answer that is stored with a question, for a row that offered it.
pub(super) fn stored(question: &str) -> Option<Answer> {
    let book = book();
    let entry = book.entries.iter().position(|entry| book.forms[entry.forms.start] == question)?;
    Some(Found { entry, form: book.entries[entry].forms.start, chance: 1.0, near: 1.0 }.reply())
}

/// Where the frames stand that `trust` looks at.
const CODE: usize = 4;
const WIRING: usize = 5;
const PINOUT: usize = 6;
const HOW_MUCH: usize = 7;

/// Whether wires, pins or lines of code are wanted.
fn asks_how_to_join(question: &str) -> bool {
    let frames = frames_of(question);
    let words = flat_words(question);
    let makes = |word: &str| matches!(word, "use" | "make" | "build" | "program" | "code" | "control" | "read");
    [CODE, WIRING, PINOUT].iter().any(|at| frames[*at]) || words.windows(3).any(|three| three[0] == "how" && three[1] == "to" && makes(&three[2]))
}

/// How often an answer of hers of this kind was right, out of 456 questions of search boxes that were read one by one
/// (`docs/research/round28/how-far-to-trust.tsv`). None for the kinds the bank has no say in: sure notes were right 89 times of a
/// hundred, cards with the wires 98 times, and they have more to them than words.
fn trust(answer: &Answer, question: &str) -> Option<f32> {
    let voice = answer.voice.as_deref()?.strip_prefix("ask/")?;
    let is_a_card = is_a_card(answer);
    let is_told_in_numbers = || {
        let words = [&answer.text, &answer.also].into_iter().chain(answer.rows.iter().map(|row| &row.value));
        words.flat_map(|words| words.chars()).any(|letter| letter.is_ascii_digit())
    };
    match voice {
        // She asked which one is meant, or had nothing.
        "which-one" | "unknown" | "nothing-near" | "in-a-lesson" => Some(0.0),
        // A note that is shown as a guess was right three times of four, and any other guess hardly more than every second time.
        _ if answer.guess && answers::find(voice).is_some() => Some(0.75),
        _ if answer.guess => Some(if is_a_card && asks_how_to_join(question) { 0.88 } else { 0.6 }),
        // "Raspberry pi pico chip" is asked for the chip, and that table names it.
        "board-and-chip" if flat_words(question).iter().any(|word| matches!(word.as_str(), "chip" | "ic" | "processor" | "cpu" | "mcu" | "microcontroller")) => None,
        "part-facts" | "one-of-the-two" | "one-and-the-same" | "board-and-chip" => Some(0.6),
        "boards-supported" => Some(0.9),
        // One line on what a thing is, where its wires were wanted: "esp32 to tmc2209".
        "in-short" if asks_how_to_join(question) || flat_words(question).iter().any(|word| matches!(word.as_str(), "to" | "with")) => Some(0.8),
        "project-cost" => Some(0.8),
        // "Arduino uno to wifi" came to a note on Wi-Fi that does not know that this board has none.
        _ if !is_a_card && names_a_board_it_leaves_out(question, answer) => Some(0.88),
        // "How many holes in breadboard" came to a note on breadboards that names no number.
        _ if !is_a_card && frames_of(question)[HOW_MUCH] && !is_told_in_numbers() => Some(0.8),
        _ => None,
    }
}

/// Whether a question names a board that Liyab does not build for, and the answer says nothing of it.
fn names_a_board_it_leaves_out(question: &str, answer: &Answer) -> bool {
    const OTHERS: [&str; 16] = [
        "uno", "nano", "mega", "leonardo", "micro", "esp8266", "nodemcu", "wemos", "attiny85", "attiny", "teensy", "microbit", "esp32cam", "pic", "stm32f4", "due",
    ];
    let said = [&answer.title, &answer.text, &answer.also].into_iter().chain(answer.rows.iter().map(|row| &row.value)).map(|words| words.to_lowercase()).collect::<Vec<_>>();
    flat_words(question).iter().any(|word| OTHERS.contains(&word.as_str()) && !said.iter().any(|words| words.contains(word.as_str())))
}

fn is_a_card(answer: &Answer) -> bool {
    let voice = answer.voice.as_deref().unwrap_or_default();
    voice != "ask/project-cost" && (voice.starts_with("ask/wire-") || voice.starts_with("ask/project-"))
}

/// Whether a question names a thing. "How do I use it" does not, and nothing that is stored can be meant.
fn names_a_thing(question: &str) -> bool {
    let what_is_asked: HashSet<&str> = picker().same_as.values().map(String::as_str).collect();
    let is_a_thing = |word: &String| !what_is_asked.contains(word.as_str()) && !matches!(word.as_str(), "work" | "make" | "need" | "good" | "start" | "help" | "thing" | "someth");
    told_words(question).iter().any(is_a_thing)
}

/// What is stored are questions of a few words, and those lie beside many a sentence that asks for something else: "how do I
/// calculate the power budget to keep this running on a LiPo battery" came to how much energy such a battery holds. So a sentence
/// is only answered with what lies as near as this.
const NEAR_A_SENTENCE: f32 = 0.8;

/// Whether a word that names something stands in none of the ways the bank is asked, or in one: "playwright", "houseplant".
pub(super) fn has_a_strange_word(question: &str) -> bool {
    let (picker, counts) = (picker(), &book().counts);
    let stands = |word: &String| {
        let stem = stem(word);
        let told = picker.same_as.get(word).or_else(|| picker.same_as.get(stem)).map_or(stem, String::as_str);
        counts.get(told).copied().unwrap_or(0)
    };
    let names = |word: &String| word.len() > 1 && !lists().little.contains(word.as_str()) && !heart::names_nothing(word) && !matches!(word.as_str(), "lia" | "liyab" | "okay");
    flat_words(question).iter().filter(|word| names(word)).any(|word| stands(word) <= 1)
}

/// "Help with i2c error" says too little for a guess: there a choice is the better answer.
fn says_little(question: &str) -> bool {
    flat_words(question).iter().any(|word| matches!(word.as_str(), "help" | "error" | "errors" | "problem" | "problems" | "issue" | "issues" | "question"))
}

/// Round 30: who names one part and what it shall do gets its wires and its lines below an answer that is words alone. "She doesn't give the
/// answer I want" was said of such ones: "using an MG996R servo with Arduino" told of its torque.
pub(super) fn with_its_lines(answer: Answer, question: &str, board: &Board) -> Answer {
    let voice = answer.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")).unwrap_or_default();
    let is_told = voice.starts_with("known-") || answers::find(voice).is_some();
    if !is_told || !answer.more.is_empty() || !answer.wires.is_empty() || answer.goes_on_from.is_some() {
        return answer;
    }
    let Some(card) = wires::beside_words(question, &answer.title, board) else { return answer };
    let Answer { more, wires, put, kit, example, practice, pins, show_board, on_a_strip, .. } = card;
    let also = format!("{} The wires and the lines below are those of its card.", answer.also).trim().to_string();
    Answer { more, wires, put, kit, example, practice, pins, show_board, on_a_strip, also, ..answer }
}

/// The bank has its say on an answer of hers. Where she asked back or stopped, what is stored is said, or shown as a guess, or stands
/// among the choices. A guess of hers gives way to what is surer, and stays below it as a row. What was read together with the
/// question before is hers alone, unless she found nothing: then the bank may offer something.
pub(super) fn weigh_in(answer: Answer, question: &str, board: &Board) -> Answer {
    if !names_a_thing(question) {
        return answer;
    }
    let Some(trust) = trust(&answer, question) else { return beside_a_note(answer, question, board) };
    let found = found(&decide::Asked::of(question, board));
    let Some(best) = found.first() else { return answer };
    let has_nothing = trust <= 0.0;
    let goes_on = answer.goes_on_from.is_some();
    let is_near = !heart::is_a_sentence(question) || best.near >= NEAR_A_SENTENCE;
    // "Help with i2c error", "help me choose between pico and esp32": who asks for a hand gets a choice, and not one line.
    let wants_a_hand = flat_words(question).iter().any(|word| word == "help");
    let is_surer = !goes_on && is_near && !wants_a_hand && best.chance > trust && (best.is_said() || best.chance >= picker().guessed && !says_little(question));
    if is_surer && is_a_card(&answer) && asks_how_to_join(question) {
        // Its wires and its lines are what was asked for. What the bank has to say on it stands below its words.
        if !best.is_said() {
            return answer;
        }
        let also = if answer.also.is_empty() { best.says().to_string() } else { format!("{} {}", answer.also, best.says()) };
        return Answer { also, guess: false, ..answer };
    }
    let offered = |but: &str| {
        let rows: Vec<_> = found.iter().filter(|one| one.chance >= picker().offered).map(Found::row).filter(|(title, _)| title != but).collect();
        rows.into_iter().take(2)
    };
    if is_surer {
        let mut said = Answer { guess: !best.is_said(), lessons: answer.lessons, ..best.reply() };
        let own = Some((answer.title.clone(), answer.title)).filter(|_| !has_nothing);
        let title = said.title.clone();
        let mut shown = BTreeSet::from([title.clone()]);
        said.related.extend(own.into_iter().chain(answer.related.into_iter().take(2)).chain(offered(&title)));
        said.related.retain(|(title, _)| shown.insert(title.clone()));
        said.related.truncate(4);
        return said;
    }
    if !has_nothing || answer.goes_on_from.is_some() && answer.voice.as_deref() == Some("ask/which-one") {
        return answer;
    }
    // Among the choices the nearest of her own stands first, unless the bank is surer of one than she was of any.
    let mut related = answer.related.clone();
    for (place, row) in offered("").enumerate() {
        if related.iter().all(|(title, _)| *title != row.0) {
            related.insert(related.len().min(place + 1), row);
        }
    }
    related.truncate(4);
    let had_none = answer.related.is_empty() && !related.is_empty() && answer.voice.as_deref() == Some("ask/nothing-near");
    let answer = if had_none { Answer { lessons: answer.lessons, rows: answer.rows, ..begun(answer.title, "unknown").in_the_manner(Manner::Unknown) } } else { answer };
    Answer { related, ..answer }
}

/// So sure has the bank to be that it has the very question, for its line to stand below a note of hers that is sure as well.
const THE_VERY_QUESTION: f32 = 0.8;

/// And so much more of what the question tells has to stand in the stored question than in the note.
const LEFT_OUT: f32 = 0.2;

/// The telling words of all that a note says and of all the ways it is asked for.
fn told_in_a_note(answer: &Answer, id: &str) -> Vec<String> {
    let mut words = vec![answer.title.as_str(), answer.text.as_str(), answer.also.as_str()];
    words.extend(answer.rows.iter().flat_map(|row| [row.name.as_str(), row.value.as_str()]));
    if let Some(note) = answers::find(id) {
        words.push(note.ask.as_str());
        words.extend(note.points.iter().map(String::as_str));
    }
    told_words(&words.join(" "))
}

/// "My multimeter is not working" came to the note on what a multimeter is, and she was sure of it. The bank has that very
/// question, and was not asked. Of 289 sure answers on ten lists that were read one by one there were 37 where the note leaves out
/// a telling word of the question and the bank has it: 10 of those notes were beside the question, and the line of the bank was
/// right at each of the ten. So it stands below the note, which stays, for it was right the other 27 times and has more to it.
fn beside_a_note(answer: Answer, question: &str, board: &Board) -> Answer {
    let voice = answer.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")).unwrap_or_default();
    let is_whole = is_a_card(&answer) || answer.put || answer.practice.is_some() || ["talk-", "known-"].iter().any(|begins| voice.starts_with(begins));
    if is_whole || answer.goes_on_from.is_some() {
        return answer;
    }
    let found = found(&decide::Asked::of(question, board));
    let is_near = |best: &&Found| !heart::is_a_sentence(question) || best.near >= NEAR_A_SENTENCE;
    let Some(best) = found.first().filter(|best| best.chance >= THE_VERY_QUESTION).filter(is_near) else { return answer };
    let (book, asked) = (book(), told_words(question));
    let stored = book.forms[best.form];
    // "Esp32 c3 i2c pins" lies beside "esp32 i2c pins", and those are other pins.
    let named = names_of(stored);
    if names_of(question).iter().any(|name| !named.contains(name)) {
        return answer;
    }
    if told_by(&asked, &told_words(stored), book).0 - told_by(&asked, &told_in_a_note(&answer, voice), book).0 < LEFT_OUT {
        return answer;
    }
    Answer { noted: Some((book.entries[best.entry].title.to_string(), best.says().to_string())), ..answer }
}

/// The nearest stored questions of the bank for a question, for study: the question as it is stored, how probable it is that it
/// asks for the same, and how near it lies.
pub(super) fn studied(asked: &decide::Asked) -> Vec<(String, f32, f32)> {
    found(asked).into_iter().map(|one| (book().forms[book().entries[one.entry].forms.start].to_string(), one.chance, one.near)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round 30: words alone, where somebody names a part and what it shall do.
    #[test]
    fn who_names_one_part_and_a_deed_gets_its_lines_below_the_words() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let told = |title: &str, question: &str| with_its_lines(begun(title, "known-1"), question, board);
        for (title, question, line) in [
            ("Using MG996R servo with Arduino", "Tower Pro MG996R high torque servo controlling using Arduino", "Servo::new("),
            ("Wiring a relay module", "Activating a Relay with Wemos D1", "relay.high();"),
            ("Turning on an Arduino LED", "Turning On Arduino LED", "Light::at("),
            ("Controlling motors with L293D", "Rotating a motor with L293D", "motor"),
            ("Debouncing", "minimal code for a button", "Button::at("),
        ] {
            let answer = told(title, question);
            assert!(answer.more.contains(line) && !answer.wires.is_empty() && answer.title == title, "{question}: {}", answer.more);
        }
        for (title, question) in [
            ("A web server on the board", "Controlling LED from web server"),
            ("A motion sensor (PIR)", "Issues with PIR Sensor triggering by itself"),
            ("A DHT22 that will not read", "DHT22 reading weird values"),
            ("How a servo works", "what does a servo do when it turns"),
            ("Servo and stepper", "using a servo and a stepper motor"),
            ("Coding an LED blink", "blink a second led"),
            ("Several buttons", "minimal code for multiple buttons"),
            ("Driving servos", "controlling 3 servos with arduino"),
            ("Power and wiring for an LED strip", "Controlling 4 LED strips"),
        ] {
            assert!(told(title, question).more.is_empty(), "{question}");
        }
    }

    #[test]
    fn the_bank_is_whole() {
        let book = book();
        assert!(book.entries.len() > 15_000, "{}", book.entries.len());
        let mut wrong = Vec::new();
        let mut seen = HashSet::new();
        for entry in &book.entries {
            let forms = &book.forms[entry.forms.clone()];
            let says = entry.says.chars().count();
            // A semicolon stands in lines of code only.
            let is_code = entry.says.contains(['(', '=', '{', '[', '<', '&']) || entry.says.contains("mod ") || entry.says.contains("use ");
            let is_plain = !entry.says.contains(['\u{2014}', '\u{2013}', '\t', '\\']) && !entry.says.contains("http") && (is_code || !entry.says.contains(';'));
            let is_named = !entry.title.is_empty() && entry.title.chars().count() <= 90;
            if !(20..=420).contains(&says) || !is_plain || !is_named || forms.is_empty() || entry.lines.is_empty() != entry.prints.is_empty() {
                wrong.push(format!("{}: {}", entry.title, entry.says));
            }
            for form in forms {
                if form.is_empty() || !seen.insert(*form) {
                    wrong.push(format!("twice or empty: {form}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{} of them: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
        let programs = book.entries.iter().filter(|entry| !entry.lines.is_empty()).count();
        assert!(programs > 500, "{programs}");
        for entry in book.entries.iter().filter(|entry| !entry.lines.is_empty()) {
            assert!(syn::parse_file(&entry.lines).is_ok(), "{}: {}", entry.title, entry.lines);
        }
    }

    #[test]
    fn the_net_of_the_bank_is_whole() {
        let picker = picker();
        assert!(picker.net.is_whole(SIGNS.len()));
        assert_eq!((picker.hers.len(), picker.frames.len()), (sense::WIDTH, FRAMES.len()));
        assert!(1.0 > picker.said && picker.said > picker.guessed && picker.guessed > picker.offered && picker.offered > 0.0);
    }

    fn asked(question: &str) -> Answer {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        ask(question, Context { board, source: "", help: None, problem: None, lesson: None })
    }

    #[test]
    fn a_row_that_offers_a_stored_question_gets_what_is_stored_with_it() {
        let book = book();
        for entry in book.entries.iter().step_by(book.entries.len() / 40) {
            let answer = stored(book.forms[entry.forms.start]).unwrap();
            assert_eq!((answer.title.as_str(), answer.also.as_str()), (entry.title, entry.says));
        }
    }

    #[test]
    fn the_bank_speaks_where_she_has_nothing_and_leaves_her_cards_alone() {
        if sense_ready().is_none() {
            eprintln!("no assets/lia-sense.bin: this build has no encoder, and the check is for one that does");
            return;
        }
        let is_stored = |answer: &Answer| answer.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/known-"));
        for question in ["hc-05 range", "linear actuator ideas", "how many holes in breadboard", "can you put buck converters in parallel"] {
            let answer = asked(question);
            assert!(is_stored(&answer) && !answer.guess && !answer.also.is_empty(), "{question}: {} {:?}", answer.title, answer.voice);
        }
        for question in ["how to wire a servo", "what is a servo", "how to blink an led using esp32", "hc-sr04 with esp32", "how to stop esp32 code"] {
            let answer = asked(question);
            assert!(!is_stored(&answer), "{question}: {} {:?}", answer.title, answer.voice);
        }
        for question in [
            "How do I calculate the power budget to keep this running on a LiPo battery?",
            "How do I check if my ESP32 wiring matches what the datasheet requires for this pinout.",
        ] {
            let answer = asked(question);
            assert!(!is_stored(&answer), "{question}: {} {:?}", answer.title, answer.voice);
        }
        for question in ["rust cast iron skillet", "best pizza in cebu", "why is my iphone power button not working", "how do I use it", "help with i2c error"] {
            let answer = asked(question);
            assert!(!is_stored(&answer), "{question}: {} {:?}", answer.title, answer.voice);
        }
    }

    /// The note was sure and beside the question, and the bank had the question itself.
    #[test]
    fn the_line_of_the_bank_stands_below_a_note_that_leaves_out_what_is_asked() {
        if sense_ready().is_none() {
            return;
        }
        for (question, wanted) in [
            ("my multimeter is not working", "battery"),
            ("what happens if a transistor fails", "open circuit"),
            ("which servo motor is best", "torque"),
        ] {
            let answer = asked(question);
            assert!(!answer.voice.unwrap_or_default().starts_with("ask/known-"), "{question}: {}", answer.title);
            let (title, words) = answer.noted.unwrap_or_default();
            assert!(!title.is_empty() && words.contains(wanted), "{question}: {} | {title}: {words}", answer.title);
        }
        // The note has all of it, the wires stand in a card, the stored question names another chip, or it is a talk.
        for question in ["how to tell if transistor is npn or pnp", "how to connect lcd display to arduino", "esp32 c3 i2c pins", "what is pwm", "thank you lia"] {
            let answer = asked(question);
            assert!(answer.noted.is_none(), "{question}: {} {:?}", answer.title, answer.noted);
        }
    }

    #[test]
    fn a_word_that_she_never_read_is_strange() {
        for question in ["how do i connect my bell pod", "how do i share a webinar", "how do I water my houseplant"] {
            assert!(has_a_strange_word(question), "{question}");
        }
        for question in ["Is it safe to power the STM32 from the USB while testing gas?", "Lia, how do I connect a servo to the Pico?", "how do i use it"] {
            assert!(!has_a_strange_word(question), "{question}");
        }
    }

    #[test]
    fn the_frames_stand_where_trust_looks_for_them() {
        for (at, name) in [(CODE, "frame code"), (WIRING, "frame wiring"), (PINOUT, "frame pinout"), (HOW_MUCH, "frame how much")] {
            assert_eq!(SIGNS[FRAMES][at], name);
            assert_eq!(format!("frame {}", picker().frames[at].0), name);
        }
        assert!(asks_how_to_join("how to use a flex sensor") && asks_how_to_join("flex sensor pinout") && !asks_how_to_join("flex sensor price"));
    }

    /// The scripts that taught the net count the signs in Python. Both must come to the same.
    #[test]
    fn the_signs_are_those_of_the_study() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../evaluation/known-reference.json")).expect("the reference reads");
        assert_eq!(cases["forms"].as_u64(), Some(forms().len() as u64), "write evaluation/known-reference.json anew with the bank");
        let number = |value: &serde_json::Value| value.as_f64().unwrap() as f32;
        for case in cases["cases"].as_array().unwrap() {
            let (question, stored) = (case["question"].as_str().unwrap(), case["stored"].as_str().unwrap());
            let others = [number(&case["others"][0]), number(&case["others"][1])];
            let mine = signs(question, stored, number(&case["near"]), others, number(&case["second"]), number(&case["hers"]));
            for (at, theirs) in case["signs"].as_array().unwrap().iter().enumerate() {
                assert!((mine[at] - number(theirs)).abs() < 2e-3, "{question} | {stored}: {} is {}, not {theirs}", SIGNS[at], mine[at]);
            }
            let chance = picker().net.chance(&mine);
            assert!((chance - number(&case["chance"])).abs() < 5e-3, "{question} | {stored}: {chance}, not {}", case["chance"]);
        }
    }

    #[test]
    fn the_numbers_are_those_of_the_bank() {
        let Some((encoder, _)) = sense_ready() else {
            eprintln!("no assets/lia-sense.bin: this build has no encoder, and the check is for one that does");
            return;
        };
        let kept = sense::known().expect("answers/known.bin reads: run liyab-check known");
        assert_eq!(kept.model, encoder.weights_sha256, "made by another encoder: run liyab-check known");
        assert_eq!(kept.len(), forms().len(), "made from another bank: run liyab-check known");
        assert_eq!(kept.texts, sense::lines_sha256(forms()), "made from another bank: run liyab-check known");
        for at in (0..forms().len()).step_by(forms().len() / 24) {
            let near = kept.nearness(&encoder.embed(forms()[at]))[at];
            assert!(near > 0.975, "{}: {near}", forms()[at]);
        }
    }
}
