//! Round 20: which note answers a question, how sure that is, and what she does with that.
//!
//! Until now a note was said when its words fitted and one question it declares came within 0.82 of
//! what was asked. Two marks, each a yes or a no. On questions about the course that let one in seven
//! through, and nearly nine in ten of those answers helped; the other six were turned away, and for
//! four of them she had a note that would have helped.
//!
//! Here every sign counts for as much as it is worth. A language model graded more than a hundred
//! thousand pairs of a question and a note, and its grades were set against 628 graded by hand
//! (knowledge distillation: the large model is the teacher, and what runs here learns from its
//! grades). From those pairs a small net learned how 35 measurements of a question and a note go
//! together: 32 units, twelve hundred numbers. It gives the probability that the note helps. A
//! straight line through the same measurements was nearly as good and served first; what the net
//! adds is that a sign may count for less when another speaks against it. She then has three
//! replies and not two:
//!
//! - sure: she says the note;
//! - fairly sure: she asks which of up to three notes is meant;
//! - neither: she says that she has no note on it, with what is nearest.
//!
//! The study is `docs/research/31-lia-weighs-the-signs.md`. The weights are `training/decide.json`,
//! the graded questions `training/taught.tsv`.

use super::*;
use crate::sense::{self, Taught};
use serde::Deserialize;
use std::collections::VecDeque;
use std::sync::Mutex;

/// How many notes are weighed: the first by their words, by the questions they declare, and by what
/// they say.
const BY_WORDS: usize = 12;
const BY_MEANING: usize = 8;

/// How surely a grade says that a note helps, and that it does not.
const HELPS: f32 = 0.84;
const DOES_NOT: f32 = 0.2;
/// The nearness of a question that is not there.
const FAR: f32 = 0.2;
/// Round 28: a note that helped with fewer graded questions than these is new, as long as none of them lies near. The net had
/// only learned from notes that were graded many times. That no graded question lies near speaks against such a note, and it
/// says nothing about one that was written yesterday: where a new note helped, she believed it with 0.04. So a second net was
/// taught with the grades of a part of the notes hidden, and it weighs the new notes. The others keep the first one.
const KNOWN_BY: usize = 5;
/// From here on a question is one that a note declares, but for a mark or the size of a letter. The
/// pairs the rule was fitted on hold none of these, and the note is as sure as a note can be.
const DECLARED_ITSELF: f32 = 0.985;
const AS_SURE_AS_CAN_BE: f32 = 0.97;

/// Below this a note is not even near: nothing is shown under "what is the capital of France".
const STILL_NEAR: f32 = 0.1;

/// Round 21: how many of the first notes the judge reads together with the question, as many as were
/// graded for the line that weighs its word; and below what the first of them is not worth its time.
const READ_TOGETHER: usize = 4;
const NOT_WORTH_READING: f32 = 0.06;

/// What a question is, worked out once for all the notes it is held against.
pub(super) struct Asked<'a> {
    pub model: &'a Model,
    /// Its words, with the slips of the keys put right.
    pub mended: BTreeSet<String>,
    /// Every word in order, in small letters.
    pub words: Vec<String>,
    pub fits: Vec<Fit>,
    /// The question as it is read, with the slips put right.
    read_as: String,
    wanted: Option<Wanted>,
    pub board: &'a Board,
    /// The question in the numbers of the encoder, worked out once.
    vector: OnceLock<Option<Vec<f32>>>,
}

impl<'a> Asked<'a> {
    pub fn of(question: &str, board: &'a Board) -> Asked<'a> {
        let model = model();
        let original = terms(&join_hyphens(question));
        let read_as = mended_text(model, question);
        let mended = terms(&join_hyphens(&read_as));
        let fits = model.fits(&mended, &original);
        Asked {
            model,
            fits,
            mended,
            words: words_of(question),
            read_as,
            wanted: wanted_number(question),
            board,
            vector: OnceLock::new(),
        }
    }

    /// The question as it is read, with the slips put right.
    pub(super) fn read_as(&self) -> &str {
        &self.read_as
    }

    /// What the encoder makes of the question. Nothing in a Liyab without one.
    pub fn vector(&self) -> Option<&[f32]> {
        self.vector.get_or_init(|| sense_ready().map(|(encoder, _)| encoder.embed(&self.read_as))).as_deref()
    }

    /// What the rules of the earlier rounds hold against a note: that it leaves out a telling
    /// word, or every thing that is named; does not take up the frame of the question; is about
    /// one thing that is not named; is a recipe where a fault is told of; gives no number where
    /// one is asked for.
    pub fn against(&self, note: &Note) -> [bool; 6] {
        let shown = figures_shown(note, &self.words, self.board);
        [
            self.model.leaves_out(&self.mended, note),
            !self.model.things_left_out(&self.mended, self.model.spoken(note)).is_empty(),
            !frames_answered(self.model, &self.mended, &self.words, note),
            !names_subject(&self.words, note),
            !recipe_answers_fault(&self.words, note),
            !gives_wanted(self.wanted, &self.words, &note.id, &format!("{} {shown}", note.say)),
        ]
    }
}

/// A net of one layer: signs go in, and how probable a thing is comes out.
#[derive(Deserialize)]
pub(super) struct Net {
    /// The middle and the spread of each sign over what it learned from.
    middle: Vec<f32>,
    spread: Vec<f32>,
    /// What every unit makes of the signs, a row for each, and what it adds by itself.
    units: Vec<Vec<f32>>,
    unit_bias: Vec<f32>,
    /// What the units are worth.
    worth: Vec<f32>,
    bias: f32,
}

impl Net {
    pub(super) fn chance(&self, signs: &[f32]) -> f32 {
        // Each as so many spreads from the middle, and none so far that it speaks for all others.
        let signs: Vec<f32> =
            signs.iter().zip(self.middle.iter().zip(&self.spread)).map(|(sign, (middle, spread))| ((sign - middle) / spread).clamp(-6.0, 6.0)).collect();
        let mut sum = self.bias;
        for ((unit, bias), worth) in self.units.iter().zip(&self.unit_bias).zip(&self.worth) {
            let inside: f32 = unit.iter().zip(&signs).map(|(weight, sign)| weight * sign).sum();
            sum += worth * (inside + bias).max(0.0);
        }
        1.0 / (1.0 + (-sum).exp())
    }

    /// Whether every part of it is there for so many signs.
    #[cfg(test)]
    pub(super) fn is_whole(&self, signs: usize) -> bool {
        let of_signs = self.middle.len() == signs && self.spread.len() == signs && self.units.iter().all(|unit| unit.len() == signs);
        let of_units = !self.units.is_empty() && self.unit_bias.len() == self.units.len() && self.worth.len() == self.units.len();
        of_signs && of_units && self.spread.iter().all(|spread| *spread > 0.0)
    }
}

/// The net that weighs the measurements, and where the three replies begin.
#[derive(Deserialize)]
struct Rule {
    names: Vec<String>,
    #[serde(flatten)]
    net: Net,
    /// How quickly a graded question counts for less the further it is away.
    kernel: f32,
    /// Where the three replies begin when the net decides alone.
    #[serde(flatten)]
    bars: Bars,
}

/// Where the three replies begin, on the scale of how probable it is that the first note helps.
#[derive(Clone, Copy, Deserialize)]
struct Bars {
    /// From here on she says the note.
    sure: f32,
    /// From here on she asks which one is meant.
    fair: f32,
    /// What a note needs to be offered beside another.
    offered: f32,
}

/// The bars that hold in this Liyab: those of the judge where it is heard, and of the net otherwise.
fn bars() -> Bars {
    second().map_or(rule().bars, |(_, second)| second.bars)
}

/// The measurements, in the order of the rule. The first 24 speak of a question and a note, and the
/// rest of how that note stands among the others, and of what was graded beside the question. The last one says whether the
/// note was ever graded, and so which of the two nets weighs it: both read the ones before it.
const NAMES: [&str; 36] = [
    "declared", "declared_margin", "declared_top3", "note_text", "note_text_margin", "yes", "no", "yes_minus_no",
    "evidence", "evidence_weight", "words_score", "covers", "words_margin", "first_by_words", "against_0", "against_1",
    "against_2", "against_3", "against_4", "against_5", "why_and_recipe", "recipe", "told_of", "word_count",
    "yes_margin", "evidence_margin", "evidence_narrow", "evidence_wide", "helped_near", "not_helped_near",
    "nearest_taught", "best_evidence", "place_by_evidence", "place_by_declared", "place_by_text", "graded_before",
];
const MANY: usize = NAMES.len();
/// Where it stands whether the note was graded before. The nets read what comes before it.
const GRADED_BEFORE: usize = MANY - 1;
/// Where the measurements stand that others are made from.
const DECLARED: usize = 0;
const NOTE_TEXT: usize = 3;
const YES: usize = 5;
const EVIDENCE: usize = 8;

fn rule() -> &'static Rule {
    static READ: OnceLock<Rule> = OnceLock::new();
    READ.get_or_init(|| read_rule(include_str!("../../training/decide.json")))
}

/// The net for the notes that are new: it learned to judge by what is left when nothing was graded.
fn rule_for_new() -> &'static Rule {
    static READ: OnceLock<Rule> = OnceLock::new();
    READ.get_or_init(|| read_rule(include_str!("../../training/decide-new.json")))
}

fn read_rule(file: &str) -> Rule {
    let rule: Rule = serde_json::from_str(file).expect("a net of training/");
    assert_eq!(rule.names, NAMES[..GRADED_BEFORE], "the rule was fitted on other measurements");
    rule
}

/// Round 21: what the word of the judge is worth beside that of the net. The judge is a second network,
/// which reads the question and the note together and gives one number (`sense::judge`). It sees what the
/// signs cannot: that a note is about the same thing and does not say what is asked. Four numbers are weighed:
/// what the net makes of the note, what the judge does, and how far each puts it ahead of the best of the
/// others.
///
/// Round 29: until then a line weighed them, the same at every question. Where graded questions lie near, the net
/// knows more than the judge, and at a sentence of a class it is the other way round. So a small net weighs them
/// now, and sees seven of the measurements too (`docs/research/round29/line.py`).
#[derive(Deserialize)]
struct Second {
    /// The judge it was fitted with, by the SHA-256 of its weights.
    judge: String,
    signs: Vec<String>,
    #[serde(flatten)]
    net: Net,
    /// Where the three replies begin when it is heard.
    #[serde(flatten)]
    bars: Bars,
}

/// The measurements that tell how much the net can know of a question: how near graded ones lie and what they come
/// to, how long it is, whether the note was graded before, and what the note declares.
const TELL_MORE: [&str; 7] =
    ["nearest_taught", "evidence_weight", "best_evidence", "word_count", "graded_before", "declared", "yes_minus_no"];

/// The signs of the net that weighs the two, in their order.
fn signs_of_both() -> Vec<&'static str> {
    [&["net", "judge", "net_ahead", "judge_ahead"][..], &TELL_MORE].concat()
}

fn told_more(measures: &[f32; MANY]) -> [f32; TELL_MORE.len()] {
    static PLACES: OnceLock<[usize; TELL_MORE.len()]> = OnceLock::new();
    PLACES.get_or_init(|| TELL_MORE.map(|name| NAMES.iter().position(|other| *other == name).expect("a measurement"))).map(|at| measures[at])
}

/// The judge and the line that weighs its word. None in a Liyab without it, or with another judge than the
/// line was fitted with: the net then decides alone, as it did in Round 20.
fn second() -> Option<(&'static sense::Encoder, &'static Second)> {
    static READ: OnceLock<Option<Second>> = OnceLock::new();
    let judge = sense::judge()?;
    let second = READ.get_or_init(|| serde_json::from_str(include_str!("../../training/judge.json")).ok()).as_ref()?;
    (second.judge == judge.weights_sha256 && second.signs == signs_of_both()).then_some((judge, second))
}

/// Whether the judge has a say in this Liyab.
pub(super) fn judge_is_heard() -> bool {
    second().is_some()
}

/// Whether a note that is as probable as this is said.
pub(super) fn is_sure(helps: f32) -> bool {
    helps >= bars().sure
}

/// The natural logarithm of how many times more probable a thing is than its opposite.
fn odds(probability: f32) -> f32 {
    let probability = probability.clamp(1e-4, 1.0 - 1e-4);
    (probability / (1.0 - probability)).ln()
}

/// How far each number is ahead of the largest of the others. A number that is alone is ahead of none.
pub(super) fn ahead(numbers: &[f32]) -> Vec<f32> {
    let (_, first, second) = two_largest(numbers);
    numbers
        .iter()
        .map(|&number| if numbers.len() < 2 { 0.0 } else { number - if number >= first { second } else { first } })
        .collect()
}

/// What the judge says of a question and each of these answers, a thread for each: it takes a fifth of a second to read one. Each has a
/// name under which its word is kept: a question is weighed more than once on its way through `ask_next`.
fn words_for(judge: &sense::Encoder, read_as: &str, answers: &[(String, String)]) -> Vec<f32> {
    const KEPT: usize = 64;
    static SAID: Mutex<VecDeque<(String, String, f32)>> = Mutex::new(VecDeque::new());
    let kept = |said: &VecDeque<(String, String, f32)>, name: &str| {
        said.iter().find(|(question, of, _)| question == read_as && of == name).map(|(_, _, word)| *word)
    };
    let known: Vec<Option<f32>> = match SAID.lock() {
        Ok(said) => answers.iter().map(|(name, _)| kept(&said, name)).collect(),
        Err(_) => vec![None; answers.len()],
    };
    let words: Vec<f32> = std::thread::scope(|scope| {
        let reading: Vec<_> = answers
            .iter()
            .zip(&known)
            .map(|((_, says), known)| match known {
                Some(word) => Err(*word),
                None => Ok(scope.spawn(move || judge.check(read_as, says))),
            })
            .collect();
        reading
            .into_iter()
            .map(|one| match one {
                Ok(reader) => reader.join().ok().flatten().unwrap_or(0.0),
                Err(word) => word,
            })
            .collect()
    });
    if let Ok(mut said) = SAID.lock() {
        for (((name, _), word), _) in answers.iter().zip(&words).zip(&known).filter(|(_, known)| known.is_none()) {
            said.push_back((read_as.to_string(), name.clone(), *word));
        }
        while said.len() > KEPT {
            said.pop_front();
        }
    }
    words
}

/// The same for whoever weighs answers that are no notes (Round 29): `sentences`. None in a Liyab without the judge.
pub(super) fn judged(read_as: &str, answers: &[(String, String)]) -> Option<Vec<f32>> {
    second().map(|(judge, _)| words_for(judge, read_as, answers))
}

/// The judge reads the question with each of the first notes, and they are put in order anew. A question
/// that a note declares itself needs no judge, and neither does one that no note comes near.
fn hear_the_judge(read_as: &str, found: &mut [Weighed]) {
    let first = found.first().map_or(0.0, |first| first.helps);
    if JUDGE_LEFT_OUT.get() || !(NOT_WORTH_READING..AS_SURE_AS_CAN_BE).contains(&first) {
        return;
    }
    let Some((judge, second)) = second() else {
        return;
    };
    let many = found.len().min(READ_TOGETHER);
    let (read, rest) = found.split_at_mut(many);
    let net: Vec<f32> = read.iter().map(|one| odds(one.helps)).collect();
    let notes: Vec<(String, String)> = read.iter().map(|one| (one.note.id.clone(), one.note.checked_text())).collect();
    let word = words_for(judge, read_as, &notes);
    for ((one, own), (net, word)) in read.iter_mut().zip(ahead(&net).iter().zip(ahead(&word))).zip(net.iter().zip(&word)) {
        let mut signs = vec![*net, *word, *own.0, own.1];
        signs.extend(one.tells);
        one.helps = second.net.chance(&signs);
    }
    in_order(read);
    // What the judge has not read stays behind what it has.
    let least = read.last().map_or(0.0, |last| last.helps);
    for one in rest {
        one.helps = one.helps.min(least);
    }
}

/// The most probable first, and those that are equal by their names.
fn in_order(found: &mut [Weighed]) {
    found.sort_by(|one, other| other.helps.total_cmp(&one.helps).then_with(|| one.note.id.cmp(&other.note.id)));
}

/// A note, and how probable it is that it helps with what was asked.
#[derive(Clone, Copy)]
pub(super) struct Weighed {
    pub note: &'static Note,
    pub helps: f32,
    /// What the net makes of the signs alone, before the judge is heard.
    by_signs: f32,
    /// What tells how much it can know of the question.
    tells: [f32; TELL_MORE.len()],
}

/// How sure the signs are of the best note, whatever the judge says: what the line of the lessons was
/// fitted with.
pub(super) fn surest_by_signs(found: &[Weighed]) -> f32 {
    found.iter().map(|one| one.by_signs).fold(0.0, f32::max)
}

/// What she does with a question about something a note may be about.
#[derive(Clone)]
pub(super) enum Reply {
    Say(&'static Note),
    /// Which of these is meant? One to three notes, the most probable first.
    AskBack(Vec<&'static Note>),
    /// There is none, and these are the nearest.
    Stop(Vec<&'static Note>),
}

/// The first and the second largest number, and where the first stands.
fn two_largest(numbers: &[f32]) -> (usize, f32, f32) {
    let mut found = (0, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for (at, &number) in numbers.iter().enumerate() {
        if number > found.1 {
            found = (at, number, found.1);
        } else if number > found.2 {
            found.2 = number;
        }
    }
    found
}

/// The places of the largest numbers, the largest first.
fn largest(numbers: &[f32], most: usize) -> Vec<usize> {
    let mut places: Vec<usize> = (0..numbers.len()).collect();
    places.sort_by(|one, other| numbers[*other].total_cmp(&numbers[*one]).then(one.cmp(other)));
    places.truncate(most);
    places
}

/// The notes by their ids: where each stands in what was learned.
fn place_of(taught: &'static Taught, note: &str) -> Option<usize> {
    static PLACES: OnceLock<BTreeMap<&'static str, usize>> = OnceLock::new();
    PLACES
        .get_or_init(|| taught.notes.iter().enumerate().map(|(at, id)| (id.as_str(), at)).collect())
        .get(note)
        .copied()
}

/// How near the questions each note declares are: the nearest one, and the middle of the nearest
/// three.
fn declared_nearness(taught: &'static Taught, declared: &sense::Declared, asked: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let mut three = vec![[f32::NEG_INFINITY; 3]; taught.notes.len()];
    for (index, near) in declared.nearness_of_each(asked).into_iter().enumerate() {
        let Some(at) = place_of(taught, declared.owner(index)) else {
            continue;
        };
        let best = &mut three[at];
        if near > best[0] {
            *best = [near, best[0], best[1]];
        } else if near > best[1] {
            *best = [best[0], near, best[1]];
        } else if near > best[2] {
            best[2] = near;
        }
    }
    let first = three.iter().map(|best| if best[0].is_finite() { best[0] } else { -1.0 }).collect();
    let middle = three
        .iter()
        .map(|best| {
            let there: Vec<f32> = best.iter().copied().filter(|near| near.is_finite()).collect();
            if there.is_empty() {
                0.0
            } else {
                there.iter().sum::<f32>() / there.len() as f32
            }
        })
        .collect();
    (first, middle)
}

/// What the graded questions beside this one say of a note: the nearest it helped with, the nearest
/// it did not, and what all of them come to, each counting for less the further it is away.
struct Beside {
    yes: f32,
    no: f32,
    evidence: f32,
    weight: f32,
    narrow: f32,
    wide: f32,
    helped: u32,
    not_helped: u32,
}

impl Beside {
    /// From here on a graded question lies near.
    const NEAR: f32 = 0.6;

    fn of(grades: &[(usize, f32)], to_graded: &[f32], kernel: f32) -> Beside {
        let mut beside = Beside {
            yes: FAR,
            no: FAR,
            evidence: 0.0,
            weight: 0.0,
            narrow: 0.0,
            wide: 0.0,
            helped: 0,
            not_helped: 0,
        };
        // The same three times, over a narrow, a middle and a wide circle.
        let mut sums = [(0.0f32, 0.0f32); 3];
        for &(question, value) in grades {
            let near = to_graded[question];
            if value >= HELPS {
                beside.yes = beside.yes.max(near);
                beside.helped += u32::from(near > Self::NEAR);
            } else if value <= DOES_NOT {
                beside.no = beside.no.max(near);
                beside.not_helped += u32::from(near > Self::NEAR);
            }
            for (sum, width) in sums.iter_mut().zip([kernel / 2.0, kernel, kernel * 2.5]) {
                let weight = ((near - 1.0) / width).exp();
                sum.0 += weight * (value - 0.4);
                sum.1 += weight;
            }
        }
        let [narrow, middle, wide] = sums.map(|(sum, total)| sum / (total + 1e-3));
        (beside.narrow, beside.evidence, beside.wide) = (narrow, middle, wide);
        beside.weight = (1000.0 * sums[1].1).ln_1p();
        beside
    }
}

/// What a question asks about when it only asks what a thing is: `servo` for "what is a servo?" and
/// for "explain servos". Each word is brought to the form the router knows it by.
fn only_names(words: &[String]) -> Option<String> {
    const ASKS: &[&[&str]] = &[
        &["what", "is", "meant", "by"],
        &["what", "do", "you", "mean", "by"],
        &["what", "is"],
        &["what", "are"],
        &["what", "s"],
        &["whats"],
        &["what", "does"],
        &["what", "do"],
        &["what"],
        &["explain", "what", "is"],
        &["explain"],
        &["define"],
        &["describe"],
        &["tell", "me", "about"],
        &["meaning", "of"],
        &["the", "meaning", "of"],
    ];
    const ENDS: &[&[&str]] = &[&["stand", "for"], &["mean"], &["means"], &["exactly"], &["in", "rust"], &["again"], &["actually"]];
    let is = |words: &[String], these: &[&str]| words.len() == these.len() && words.iter().zip(these).all(|(one, other)| one == other);
    let start = ASKS.iter().filter(|frame| words.get(..frame.len()).is_some_and(|begin| is(begin, frame))).map(|frame| frame.len()).max()?;
    let mut rest = &words[start..];
    while let Some(end) = ENDS.iter().find(|end| rest.len() > end.len() && is(&rest[rest.len() - end.len()..], end)) {
        rest = &rest[..rest.len() - end.len()];
    }
    named_by(rest)
}

/// A name as it is looked up: its words without an article before them, each in the form the router
/// knows it by. Nothing for one that is too long to be a name.
fn named_by(words: &[String]) -> Option<String> {
    let words = match words {
        [first, rest @ ..] if ["a", "an", "the"].contains(&first.as_str()) && !rest.is_empty() => rest,
        _ => words,
    };
    (1..=4).contains(&words.len()).then(|| words.iter().map(|word| crate::tutor::stem(word)).collect::<Vec<_>>().join(" "))
}

/// The notes that are asked for by a name, by one of the ways they say that they are: "servo". A
/// recipe is not what somebody wants who asks what a thing is.
fn asked_by_name(words: &[String]) -> &'static [&'static Note] {
    static NAMES: OnceLock<BTreeMap<String, Vec<&'static Note>>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let mut names: BTreeMap<String, Vec<&'static Note>> = BTreeMap::new();
        for note in answers::all().iter().filter(|note| !note.put) {
            for way in note.ask.split('|') {
                let Some(name) = named_by(&words_of(way)) else { continue };
                let notes = names.entry(name).or_default();
                if !notes.iter().any(|other| other.id == note.id) {
                    notes.push(note);
                }
            }
        }
        names
    });
    only_names(words).and_then(|name| names.get(&name)).map_or(&[], Vec::as_slice)
}

/// The notes a question is near to by what it means: by the questions they declare, and by what they say.
fn near_by_meaning(asked: &Asked) -> Vec<&'static Note> {
    let (Some(taught), Some((_, declared)), Some(vector)) = (sense::taught(), sense_ready(), asked.vector()) else {
        return Vec::new();
    };
    let (near, _) = declared_nearness(taught, declared, vector);
    let says = taught.nearness_of_notes(vector);
    let places = largest(&near, BY_MEANING).into_iter().chain(largest(&says, BY_MEANING));
    places.filter_map(|at| answers::find(&taught.notes[at])).collect()
}

/// Every note that may answer, with the measurements of the question and the note.
fn measured(asked: &Asked) -> Vec<(&'static Note, [f32; MANY])> {
    let (Some(taught), Some((_, declared)), Some(vector)) = (sense::taught(), sense_ready(), asked.vector()) else {
        return Vec::new();
    };
    let (near, top3) = declared_nearness(taught, declared, vector);
    let says = taught.nearness_of_notes(vector);
    let mut to_graded = taught.nearness_of_questions(vector);
    if ITSELF_LEFT_OUT.get() {
        to_graded.iter_mut().filter(|near| **near >= DECLARED_ITSELF).for_each(|near| *near = -1.0);
    }
    let ranked: Vec<(&'static Note, f32, f32)> = asked
        .fits
        .iter()
        .filter_map(|fit| match fit.intent {
            Intent::Note(note) => Some((note, fit.score, fit.covers)),
            _ => None,
        })
        .collect();
    let mut chosen: Vec<&'static Note> = Vec::new();
    let by_words = ranked.iter().take(BY_WORDS).map(|(note, _, _)| *note);
    let by_meaning = largest(&near, BY_MEANING).into_iter().chain(largest(&says, BY_MEANING));
    let by_meaning = by_meaning.filter_map(|at| answers::find(&taught.notes[at]));
    for note in by_words.chain(by_meaning).chain(asked_by_name(&asked.words).iter().copied()) {
        if !chosen.iter().any(|other| other.id == note.id) {
            chosen.push(note);
        }
    }
    let of_words = |note: &Note| ranked.iter().position(|(other, _, _)| other.id == note.id);
    let scores: Vec<f32> = chosen.iter().map(|note| of_words(note).map_or(0.0, |at| ranked[at].1)).collect();
    let (_, best_words, next_words) = two_largest(&scores);
    let (nearest, first_near, next_near) = two_largest(&near);
    let (nearest_text, first_text, next_text) = two_largest(&says);
    let is_why = asks_why(&asked.read_as);
    let tells = !told_of(&asked.read_as).is_empty();
    let kernel = rule().kernel;
    let nearest_graded = to_graded.iter().copied().fold(-1.0, f32::max);
    let mark = |yes: bool| f32::from(u8::from(yes));
    let mut out: Vec<(&'static Note, [f32; MANY])> = Vec::new();
    for note in chosen {
        let Some(at) = place_of(taught, &note.id) else {
            continue;
        };
        let place = of_words(note);
        let (score, covers) = place.map_or((0.0, 0.0), |place| (ranked[place].1, ranked[place].2));
        let other_words = if score == best_words { next_words.max(0.0) } else { best_words };
        let grades = taught.grades(at);
        let beside = Beside::of(grades, &to_graded, kernel);
        let has_helped = grades.iter().filter(|(_, value)| *value >= HELPS).count() >= KNOWN_BY;
        let is_known = has_helped || beside.helped + beside.not_helped > 0;
        let against = asked.against(note).map(mark);
        out.push((
            note,
            [
                near[at],
                near[at] - if nearest == at { next_near } else { first_near },
                top3[at],
                says[at],
                says[at] - if nearest_text == at { next_text } else { first_text },
                beside.yes,
                beside.no,
                beside.yes - beside.no,
                beside.evidence,
                beside.weight,
                score,
                covers,
                score - other_words,
                mark(place == Some(0)),
                against[0],
                against[1],
                against[2],
                against[3],
                against[4],
                against[5],
                mark(is_why && note.put),
                mark(note.put),
                mark(tells),
                (asked.mended.len() as f32).ln_1p(),
                // These two and the last four are known when every note is measured.
                0.0,
                0.0,
                beside.narrow,
                beside.wide,
                (beside.helped as f32).ln_1p(),
                (beside.not_helped as f32).ln_1p(),
                nearest_graded,
                0.0,
                0.0,
                0.0,
                0.0,
                mark(is_known),
            ],
        ));
    }
    set_against_each_other(&mut out);
    out
}

/// How each note stands among the others that may answer: how far it is ahead by what was graded,
/// and how many are before it.
fn set_against_each_other(notes: &mut [(&'static Note, [f32; MANY])]) {
    for (from, margin) in [(YES, 24), (EVIDENCE, 25)] {
        let numbers: Vec<f32> = notes.iter().map(|(_, measures)| measures[from]).collect();
        let (_, first, second) = two_largest(&numbers);
        let second = if second.is_finite() { second } else { first };
        for (_, measures) in notes.iter_mut() {
            measures[margin] = measures[from] - if measures[from] >= first { second } else { first };
            if from == EVIDENCE {
                measures[31] = first;
            }
        }
    }
    for (from, place) in [(EVIDENCE, 32), (DECLARED, 33), (NOTE_TEXT, 34)] {
        let numbers: Vec<f32> = notes.iter().map(|(_, measures)| measures[from]).collect();
        for (_, measures) in notes.iter_mut() {
            let before = numbers.iter().filter(|other| **other > measures[from] + 1e-6).count();
            measures[place] = (before as f32).ln_1p();
        }
    }
}

/// How probable it is that a note helps. A question that a note declares itself, or that only asks
/// what the thing is the note is asked for by, is that note's: the pairs the net learned from hold
/// none of these. Where two notes declare one question, the net says which comes first.
fn probability(measures: &[f32; MANY], is_named: bool) -> f32 {
    let rule = if measures[GRADED_BEFORE] > 0.5 { rule() } else { rule_for_new() };
    let helps = rule.net.chance(&measures[..GRADED_BEFORE]);
    // Round 24 tried the same for a question that was graded word for word, and took it out again: "where do I put my wifi
    // password" is as near as that to "where do I store it", and another note answers it.
    if is_named || measures[DECLARED] >= DECLARED_ITSELF {
        AS_SURE_AS_CAN_BE + 0.02 * helps
    } else {
        helps.min(AS_SURE_AS_CAN_BE)
    }
}

/// The notes that may answer, the most probable first. None in a Liyab without the encoder, or whose
/// graded questions were read by another one.
pub(super) fn weighed(asked: &Asked) -> Vec<Weighed> {
    let named = asked_by_name(&asked.words);
    let mut found: Vec<Weighed> = measured(asked)
        .into_iter()
        .map(|(note, measures)| {
            let is_named = named.iter().any(|other| other.id == note.id);
            let helps = probability(&measures, is_named);
            Weighed { note, helps, by_signs: helps, tells: told_more(&measures) }
        })
        .collect();
    in_order(&mut found);
    hear_the_judge(&asked.read_as, &mut found);
    found
}

/// What she does with them.
pub(super) fn reply(found: &[Weighed]) -> Reply {
    let bars = bars();
    let nearest = |least: f32| -> Vec<&'static Note> {
        found.iter().filter(|one| one.helps >= least).take(3).map(|one| one.note).collect()
    };
    match found {
        [first, ..] if first.helps >= bars.sure => Reply::Say(first.note),
        // Two at the least: one alone is no choice.
        [first, others @ ..] if first.helps >= bars.fair => {
            let second = others.first().map_or(first.helps, |second| second.helps);
            Reply::AskBack(nearest(bars.offered.min(second)))
        }
        _ => Reply::Stop(nearest(STILL_NEAR)),
    }
}

/// What stands for a note in the numbers of the encoder: its title and what it says.
fn as_read(note: &Note) -> String {
    format!("{}. {}", note.title, note.say)
}

/// The notes with what stands for each, and the graded questions: what `answers/taught.bin` is made
/// from.
pub fn taught_texts() -> (Vec<(String, String)>, Vec<sense::Graded>) {
    let notes = answers::all().iter().map(|note| (note.id.clone(), as_read(note))).collect();
    (notes, sense::graded_of(include_str!("../../training/taught.tsv")))
}

thread_local! {
    /// For the study only: a question that was graded itself is measured as if it had never been seen.
    static ITSELF_LEFT_OUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// For the study only: her net is measured alone.
    static JUDGE_LEFT_OUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// For the study: from now on the judge is not heard. It takes nine tenths of the time, and where thousands of questions are measured its
/// words come from a graphics card.
pub fn leave_the_judge_out() {
    JUDGE_LEFT_OUT.set(true);
}

/// For the study: from now on a question that was graded itself is measured as one that was not. Without that its own grade
/// speaks for it, and she looks surer and more often right than she is with a question nobody has asked before.
pub fn leave_itself_out() {
    ITSELF_LEFT_OUT.set(true);
}

/// For the study: what the words say of each of these notes, and of the twelve they find first; and,
/// unless only the words are wanted, what the rule makes of the question. With it come the numbers of the
/// question, as the encoder reads it.
pub fn study(question: &str, notes: &[String], board: &Board, only_words: bool) -> (serde_json::Value, Vec<f32>) {
    let in_english = taglish::in_english(question);
    let read_as = mended_text(model(), &in_english);
    let asked = Asked::of(&in_english, board);
    let mut ranked: Vec<(&'static str, f32, f32)> = Vec::new();
    for fit in &asked.fits {
        if let Intent::Note(note) = fit.intent {
            ranked.push((note.id.as_str(), fit.score, fit.covers));
        }
    }
    let first_is_no_note = asked.fits.first().is_some_and(|fit| !matches!(fit.intent, Intent::Note(_)));
    let mut wanted: Vec<&str> = notes.iter().map(String::as_str).collect();
    let by_words = ranked.iter().take(BY_WORDS).map(|(id, _, _)| *id);
    let by_meaning = near_by_meaning(&asked);
    for id in by_words.chain(by_meaning.iter().map(|note| note.id.as_str())) {
        if !wanted.contains(&id) {
            wanted.push(id);
        }
    }
    let rows: Vec<serde_json::Value> = wanted
        .into_iter()
        .filter_map(answers::find)
        .map(|note| {
            let place = ranked.iter().position(|(id, _, _)| *id == note.id);
            let (score, covers) = place.map_or((0.0, 0.0), |at| (ranked[at].1, ranked[at].2));
            serde_json::json!([
                note.id,
                place.map_or(-1, |at| at as i64),
                score,
                covers,
                asked.against(note).map(u8::from),
                u8::from(note.put),
            ])
        })
        .collect();
    let numbers = asked.vector().map_or_else(Vec::new, <[f32]>::to_vec);
    let guide = Sensed::of(&read_as).and_then(|sensed| guided_to(&in_english, &sensed)).map(|note| note.id.clone());
    if only_words {
        let words = serde_json::json!({
            "question": question,
            "read_as": read_as,
            "words": asked.mended.len(),
            "first_is_no_note": first_is_no_note,
            "told_of": told_of(&read_as).len(),
            "why": asks_why(&read_as),
            "guide": guide,
            "notes": rows,
        });
        return (words, numbers);
    }
    let named = asked_by_name(&asked.words);
    let mut chosen: Vec<(f32, serde_json::Value)> = measured(&asked)
        .into_iter()
        .map(|(note, measures)| {
            let helps = probability(&measures, named.iter().any(|other| other.id == note.id));
            (helps, serde_json::json!([note.id, helps, measures.as_slice()]))
        })
        .collect();
    chosen.sort_by(|one, other| other.0.total_cmp(&one.0));
    let best_note = chosen.first().map_or(0.0, |one| one.0);
    let chosen: Vec<serde_json::Value> = chosen.into_iter().take(6).map(|(_, row)| row).collect();
    // Round 24: and what the judge makes of them, which has the last word.
    let last: Vec<serde_json::Value> = weighed(&asked).iter().take(6).map(|one| serde_json::json!([one.note.id, one.helps, one.by_signs])).collect();
    let all = serde_json::json!({
        "question": question,
        "read_as": read_as,
        "words": asked.mended.len(),
        "first_is_no_note": first_is_no_note,
        "told_of": told_of(&read_as).len(),
        "why": asks_why(&read_as),
        "guide": guide,
        "notes": rows,
        "chosen": chosen,
        "weighed": last,
        "lessons": in_lessons::studied(&asked, best_note),
    });
    (all, numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_is_whole_and_its_three_replies_follow_each_other() {
        for rule in [rule(), rule_for_new()] {
            assert!(rule.net.is_whole(GRADED_BEFORE) && rule.kernel > 0.0);
        }
        for bars in [rule().bars, bars()] {
            assert!(1.0 > bars.sure && bars.sure > bars.fair && bars.fair >= bars.offered && bars.offered > 0.0);
        }
        for (at, name) in [(DECLARED, "declared"), (NOTE_TEXT, "note_text"), (YES, "yes"), (EVIDENCE, "evidence")] {
            assert_eq!(NAMES[at], name);
        }
    }

    #[test]
    fn what_speaks_for_a_note_makes_her_surer_of_it() {
        // A question and a note as they are in the middle, and then with more that speaks for the
        // note: a declared question that is nearer, and graded questions beside it that it helped.
        let rule = rule();
        let of = |changes: &[(&str, f32)]| {
            let mut measures = [0.0; GRADED_BEFORE];
            for (at, measure) in measures.iter_mut().enumerate() {
                let by = changes.iter().find(|(name, _)| *name == NAMES[at]).map_or(0.0, |(_, by)| *by);
                *measure = rule.net.middle[at] + by * rule.net.spread[at];
            }
            rule.net.chance(&measures)
        };
        let middle = of(&[]);
        assert!((0.1..0.9).contains(&middle), "{middle}");
        // The nearest question that a note helped moves three of the signs at once. Round 22: the first of the
        // three alone, with all that is near it unmoved, speaks for nothing, and the net that was taught with
        // strict grades knows it.
        for names in [&["declared"][..], &["yes", "yes_minus_no", "yes_margin"], &["evidence"], &["note_text"]] {
            let moved = |by: f32| of(&names.iter().map(|name| (*name, by)).collect::<Vec<_>>());
            let (less, more) = (moved(-1.0), moved(1.0));
            assert!(more > less, "{names:?}: {less} and {more}");
        }
        const FOR_IT: [&str; 11] = [
            "declared", "declared_margin", "note_text", "note_text_margin", "yes", "yes_minus_no", "evidence", "yes_margin",
            "evidence_margin", "evidence_narrow", "evidence_wide",
        ];
        let all = |by: f32| of(&FOR_IT.map(|name| (name, by)));
        assert!(all(1.5) > 3.0 * middle && all(-1.5) < middle / 3.0, "{} and {} beside {middle}", all(1.5), all(-1.5));
    }

    #[test]
    fn what_was_graded_beside_a_question_counts_by_how_near_it_is() {
        let near = [0.95, 0.3, 0.7];
        let helped = Beside::of(&[(0, 0.96), (1, 0.02)], &near, 0.04);
        assert_eq!((helped.yes, helped.no, helped.helped, helped.not_helped), (0.95, 0.3, 1, 0));
        assert!(helped.evidence > 0.5 && helped.narrow > 0.5 && helped.wide > 0.4, "{}", helped.evidence);
        let did_not = Beside::of(&[(0, 0.02), (2, 0.96)], &near, 0.04);
        assert!(did_not.evidence < -0.3 && did_not.yes == 0.7, "{}", did_not.evidence);
        let nobody = Beside::of(&[], &near, 0.04);
        assert_eq!((nobody.yes, nobody.no, nobody.evidence, nobody.weight), (FAR, FAR, 0.0, 0.0));
    }

    #[test]
    fn the_numbers_of_what_was_taught_are_of_the_notes_and_the_grades_as_they_are() {
        let Some(encoder) = sense::encoder() else { return };
        let taught = sense::taught().expect("answers/taught.bin is made by this encoder: run liyab-check taught");
        let (notes, graded) = taught_texts();
        assert_eq!(taught.model, encoder.weights_sha256);
        assert_eq!(
            taught.texts,
            sense::taught_sha256(&notes, &graded),
            "the notes or training/taught.tsv changed: run liyab-check taught crates\\liyab-core\\answers\\taught.bin"
        );
        assert_eq!((taught.notes.len(), taught.questions()), (answers::all().len(), graded.len()));
        assert!(taught.questions() >= 9000, "only {} graded questions", taught.questions());
        // Work out one of each again.
        for (says, near) in [(&notes[7].1, taught.nearness_of_notes(&encoder.embed(&notes[7].1))[7])] {
            assert!(near > 0.999, "{says}: {near}");
        }
        // Two numbers of a question share a byte, so it is not quite where it was.
        let near = taught.nearness_of_questions(&encoder.embed(&graded[11].question))[11];
        assert!(near > 0.985, "{}: {near}", graded[11].question);
    }

    #[test]
    fn how_far_each_is_ahead_of_the_best_of_the_others() {
        assert_eq!(ahead(&[3.0, 1.0, 2.0]), vec![1.0, -2.0, -1.0]);
        assert_eq!(ahead(&[2.0, 2.0]), vec![0.0, 0.0]);
        assert_eq!(ahead(&[1.5]), vec![0.0]);
        assert!(ahead(&[]).is_empty());
        assert!(odds(0.5).abs() < 1e-6 && odds(0.9) > 2.0 && odds(1.0).is_finite() && odds(0.0).is_finite());
    }

    /// The judge and the line that weighs its word belong together: a judge that is taught anew wants the line
    /// fitted again, and until then she would answer without it, unnoticed.
    #[test]
    fn the_line_was_fitted_with_the_judge_that_is_there() {
        let second: Second = serde_json::from_str(include_str!("../../training/judge.json")).expect("training/judge.json");
        assert_eq!(second.signs, signs_of_both());
        assert!(second.net.is_whole(second.signs.len()));
        // What the net says and what the judge says both speak for a note.
        let at = |of: std::ops::Range<usize>, by: f32| {
            let moved = |index: usize| if of.contains(&index) { by * second.net.spread[index] } else { 0.0 };
            second.net.chance(&(0..second.signs.len()).map(|index| second.net.middle[index] + moved(index)).collect::<Vec<f32>>())
        };
        for of in [0..4, 0..1, 1..2] {
            let [less, middle, more] = [-1.0, 0.0, 1.0].map(|by| at(of.clone(), by));
            assert!(more > middle && middle > less, "{of:?}: {less}, {middle}, {more}");
        }
        match sense::judge() {
            Some(judge) => assert_eq!(judge.weights_sha256, second.judge, "fit training/judge.json with this judge"),
            None => eprintln!("no assets/lia-check.bin: this build has no judge, and the check is for one that does"),
        }
    }

    #[test]
    fn what_the_judge_has_not_read_stays_behind_what_it_has() {
        if second().is_none() || sense::taught().is_none() {
            return;
        }
        let question = "my display stays dark, the wires are right";
        let asked = Asked::of(question, board());
        let found = weighed(&asked);
        assert!(found.len() > READ_TOGETHER);
        assert!(found.windows(2).all(|pair| pair[0].helps >= pair[1].helps), "not in order");
        // The first four are the first four of the net, in an order of their own.
        let signs = |one: &Weighed| one.by_signs;
        let least = found[..READ_TOGETHER].iter().map(signs).fold(1.0, f32::min);
        assert!(found[READ_TOGETHER..].iter().all(|one| one.by_signs <= least), "it read others than the first");
        // Asked again, the words of the judge are there already and say the same.
        let again = weighed(&asked);
        assert!(found.iter().zip(&again).all(|(one, other)| one.note.id == other.note.id && one.helps == other.helps));
    }

    #[test]
    fn two_largest_and_the_largest_agree() {
        assert_eq!(two_largest(&[0.2, 0.9, 0.5]), (1, 0.9, 0.5));
        assert_eq!(two_largest(&[0.7]), (0, 0.7, f32::NEG_INFINITY));
        assert_eq!(largest(&[0.2, 0.9, 0.5, 0.9], 3), [1, 3, 2]);
    }

    fn board() -> &'static Board {
        crate::boards::find("esp32-c3-supermini").unwrap()
    }

    fn first(question: &str) -> (&'static str, f32) {
        let question = taglish::in_english(question);
        let found = weighed(&Asked::of(&question, board()));
        (found[0].note.id.as_str(), found[0].helps)
    }

    #[test]
    fn a_question_a_note_declares_is_answered_with_that_note() {
        if sense::taught().is_none() {
            return;
        }
        for note in answers::all().iter().step_by(23) {
            let question = &note.points[0];
            let (id, helps) = first(question);
            let is_shared = answers::all().iter().filter(|other| other.points.contains(question)).count() > 1;
            assert!(id == note.id || is_shared, "{question}: {id}, not {}", note.id);
            assert!(helps >= bars().sure, "{question}: {helps}");
        }
    }

    #[test]
    fn a_question_that_only_asks_what_a_thing_is_is_told_from_others() {
        let name = |question: &str| only_names(&words_of(question));
        assert_eq!(name("What is a servo?"), name("explain servos"));
        assert_eq!(name("what does PWM stand for"), name("what's pwm exactly?"));
        assert_eq!(name("what is the never type in Rust"), name("explain the never type"));
        assert_eq!(name("what are lifetimes").as_deref(), Some(crate::tutor::stem("lifetimes").as_str()));
        // Something is asked of the thing here, and not what it is.
        for question in ["how do I use a servo", "why is my servo hot", "servo", "what is the best way to drive a servo"] {
            let named = name(question);
            assert!(named.is_none() || named.as_deref() != name("what is a servo").as_deref(), "{question}: {named:?}");
        }
    }

    #[test]
    fn what_a_thing_is_is_said_at_once() {
        if sense::taught().is_none() {
            return;
        }
        for (question, id) in [
            ("what is a servo?", "servo"),
            ("what is an LED", "led"),
            ("what's gps", "gps"),
            ("explain ota", "ota"),
            ("what are macros", "macros"),
            ("what is u8", "integers"),
            ("what does usb mean", "usb"),
            ("ano yung module", "modules"),
        ] {
            let (found, helps) = first(question);
            assert!(found == id && helps >= bars().sure, "{question}: {found} {helps}");
        }
    }

    #[test]
    fn a_question_in_taglish_finds_what_the_english_one_finds() {
        if sense::taught().is_none() {
            return;
        }
        for (taglish, english) in [
            ("ano yung pwm", "what is pwm"),
            ("bakit kailangan ng pull-up resistor sa i2c", "why does i2c need pull-up resistors"),
            ("paano gumamit ng relay sa board", "how do I use a relay"),
            ("ano pinagkaiba ng i2c at spi", "what is the difference between i2c and spi"),
        ] {
            // "On the board" may bring the wiring of a relay before the relay: it is near all the same.
            let near: Vec<&str> = weighed(&Asked::of(english, board())).iter().take(3).map(|one| one.note.id.as_str()).collect();
            assert!(near.contains(&first(taglish).0), "{taglish}: {} and not {near:?}", first(taglish).0);
        }
    }
}
