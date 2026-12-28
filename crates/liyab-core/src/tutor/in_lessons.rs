//! Round 20: which lesson speaks of what was asked.
//!
//! Her notes cannot hold all that 405 lessons teach. Of 1,514 questions nobody had read before and
//! that she did not answer at once, the nearest lesson taught the very thing in half ("what is a
//! reed switch", "how do I use the plotter"). So when she asks which note is meant, or has none, she
//! names the lesson that speaks of it, and opens it at the step that does. She does not read that
//! step out as if it were an answer: a step is a piece of a demonstration, and by itself it gave the
//! thing in 28 of 100.
//!
//! What each step says is kept in the numbers of the encoder (`answers/in-lessons.bin`, written by
//! `liyab-check steps`). A straight line weighs how near the nearest step is, how far that lesson is
//! ahead of the others, how many of the telling words of the question it uses, and how good her best
//! note is. It was fitted to the grades of a language model (`training/in-lessons.json`); the study is
//! `docs/research/31-lia-weighs-the-signs.md`.

use super::decide::Asked;
use super::*;
use crate::sense;
use serde::Deserialize;

/// A lesson that speaks of what was asked.
#[derive(Clone, Copy)]
pub struct InLesson {
    pub lesson: &'static lessons::Lesson,
    /// The step to begin at, counted from nought.
    pub step: usize,
    /// How probable it is that the lesson teaches the thing.
    pub teaches: f32,
}

impl std::fmt::Debug for InLesson {
    /// Which lesson and where, and not every word of it.
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "{} at step {} ({:.2})", self.lesson.id, self.step + 1, self.teaches)
    }
}

/// How many lessons are weighed: those whose nearest step is nearest.
const WEIGHED: usize = 5;

/// What a question and a lesson are measured by, in the order of the line.
const NAMES: [&str; 8] =
    ["nearness", "margin", "in_lesson", "in_title", "in_step", "best_note", "word_count", "workshop"];
const MANY: usize = NAMES.len();

/// The line that weighs the measurements, and from where on a lesson is named.
#[derive(Deserialize)]
struct Line {
    names: Vec<String>,
    middle: Vec<f32>,
    spread: Vec<f32>,
    weight: Vec<f32>,
    bias: f32,
    /// From here on she says that a lesson speaks of it.
    speaks: f32,
    /// From here on it stands beside what else she offers.
    offered: f32,
    /// A lesson whose nearest step is further off than this has no more than a word in common with the question.
    near: f32,
}

fn line() -> &'static Line {
    static READ: OnceLock<Line> = OnceLock::new();
    READ.get_or_init(|| {
        let line: Line = serde_json::from_str(include_str!("../../training/in-lessons.json")).expect("training/in-lessons.json");
        assert_eq!(line.names, NAMES, "the line was fitted on other measurements");
        line
    })
}

impl Line {
    fn teaches(&self, measures: &[f32; MANY]) -> f32 {
        let sum: f32 = measures
            .iter()
            .enumerate()
            .map(|(at, measure)| self.weight[at] * ((measure - self.middle[at]) / self.spread[at]).clamp(-6.0, 6.0))
            .sum();
        1.0 / (1.0 + (-(sum + self.bias)).exp())
    }
}

/// The title of its lesson and what it says, for every step of the course in order: what
/// `answers/in-lessons.bin` is made from.
pub fn step_texts() -> Vec<(String, String)> {
    lessons::all()
        .iter()
        .flat_map(|lesson| lesson.steps.iter().map(|step| (lesson.title.clone(), step.say.clone())))
        .collect()
}

/// The words the course uses, each in the form the router knows it by.
struct Course {
    /// For each lesson every word it uses, and those of its title.
    lessons: Vec<(BTreeSet<String>, BTreeSet<String>)>,
    /// The words of every step, in the order of `step_texts`.
    steps: Vec<BTreeSet<String>>,
    /// How much a word tells: the fewer lessons use it, the more.
    tells: BTreeMap<String, f32>,
    /// What a word tells that no lesson uses.
    unknown: f32,
}

fn course() -> &'static Course {
    static READ: OnceLock<Course> = OnceLock::new();
    READ.get_or_init(|| {
        let mut in_lessons = Vec::new();
        let mut steps = Vec::new();
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for lesson in lessons::all() {
            let title = terms(&lesson.title);
            let mut every = terms(&lesson.about);
            every.extend(title.iter().cloned());
            for step in &lesson.steps {
                let words = terms(&join_hyphens(&step.say));
                every.extend(words.iter().cloned());
                steps.push(words);
            }
            for word in &every {
                *seen.entry(word.clone()).or_default() += 1;
            }
            in_lessons.push((every, title));
        }
        let count = in_lessons.len() as f32 + 1.0;
        Course {
            lessons: in_lessons,
            steps,
            tells: seen.into_iter().map(|(word, lessons)| (word, (count / (lessons as f32 + 0.5)).ln())).collect(),
            unknown: (count / 0.5).ln(),
        }
    })
}

/// The lessons that may speak of it, with what they are measured by.
fn measured(asked: &Asked, best_note: f32) -> Vec<(InLesson, [f32; MANY])> {
    let (Some(spoken), Some(vector)) = (sense::in_lessons(), asked.vector()) else {
        return Vec::new();
    };
    let near = spoken.nearness(vector);
    if near.len() != course().steps.len() {
        return Vec::new();
    }
    // Every lesson of this board by its nearest step.
    let mut found: Vec<(usize, usize, usize, f32)> = Vec::new();
    let mut begins = 0;
    for (at, lesson) in lessons::all().iter().enumerate() {
        let steps = &near[begins..begins + lesson.steps.len()];
        let best = steps.iter().enumerate().max_by(|one, other| one.1.total_cmp(other.1));
        // The lesson about asking her has questions about everything in it, and teaches none of it.
        let is_about_her = lesson.id == "lia-and-ask" && !asked.words.iter().any(|word| word == "lia" || word == "ask");
        if let Some((step, nearness)) = best.filter(|_| lesson.fits(asked.board.family) && !is_about_her) {
            found.push((at, begins, step, *nearness));
        }
        begins += lesson.steps.len();
    }
    found.sort_by(|one, other| other.3.total_cmp(&one.3).then(one.0.cmp(&other.0)));
    let (first, second) = (found.first().map_or(0.0, |one| one.3), found.get(1).map_or(0.0, |one| one.3));
    let words = &asked.mended;
    let tells = |word: &String| course().tells.get(word).copied().unwrap_or(course().unknown);
    let all: f32 = words.iter().map(tells).sum::<f32>().max(1e-3);
    let share = |of: &dyn Fn(&String) -> bool| words.iter().filter(|word| of(word)).map(tells).sum::<f32>() / all;
    found
        .into_iter()
        .take(WEIGHED)
        .map(|(at, begins, step, nearness)| {
            let lesson = &lessons::all()[at];
            let (every, title) = &course().lessons[at];
            let own = &course().steps[begins + step];
            let measures = [
                nearness,
                nearness - if nearness >= first { second } else { first },
                share(&|word| every.contains(word)),
                share(&|word| title.contains(word)),
                share(&|word| own.contains(word) || title.contains(word)),
                best_note,
                (words.len() as f32).ln_1p(),
                f32::from(u8::from(lesson.is_workshop())),
            ];
            let opens_at = begin_at(lesson, step, &near[begins..begins + lesson.steps.len()]);
            // Round 22: "When will the rain stop?" was sent to the lesson of the rain sensor, for two words.
            let teaches = if nearness < line().near { 0.0 } else { line().teaches(&measures) };
            (InLesson { lesson, step: opens_at, teaches }, measures)
        })
        .collect()
}

/// Whether a step only asks: its words are the question of its quiz. Before most quizzes she tells
/// something first.
fn only_asks(step: &lessons::Step) -> bool {
    step.say.trim_end().ends_with('?')
}

/// Where the lesson is opened: at the step that speaks of the thing. In place of a step that only
/// asks it is the nearest one that tells; and a workshop has four steps, which belong together.
fn begin_at(lesson: &lessons::Lesson, nearest: usize, near: &[f32]) -> usize {
    if lesson.is_workshop() {
        return 0;
    }
    if !only_asks(&lesson.steps[nearest]) {
        return nearest;
    }
    (0..lesson.steps.len())
        .filter(|at| !only_asks(&lesson.steps[*at]))
        .max_by(|one, other| near[*one].total_cmp(&near[*other]))
        .unwrap_or(0)
}

/// The lessons that speak of what was asked, the most probable first. None in a Liyab without the
/// encoder, or whose numbers were made by another one.
pub(super) fn found(asked: &Asked, best_note: f32) -> Vec<InLesson> {
    let mut found: Vec<InLesson> = measured(asked, best_note).into_iter().map(|(lesson, _)| lesson).collect();
    found.sort_by(|one, other| other.teaches.total_cmp(&one.teaches));
    found
}

/// Whether the question asks to be taught, and not only to be told: "teach me interrupts", "a lesson
/// on MQTT", "rust async tutorial". Then she names lessons first. "Why is my reading different from the
/// tutorial" asks for none.
pub(super) fn wants_a_lesson(words: &[String]) -> bool {
    let is_lesson = |word: &str| ["lesson", "lessons", "tutorial", "tutorials"].contains(&word);
    words.windows(2).any(|two| {
        let (one, other) = (two[0].as_str(), two[1].as_str());
        (one, other) == ("teach", "me")
            || one == "learn" && ["about", "how"].contains(&other)
            || is_lesson(one) && ["on", "about", "for", "teaches", "teach", "explains", "explain", "covers"].contains(&other)
    }) || words.windows(3).any(|three| is_lesson(&three[0]) && ["is", "are"].contains(&three[1].as_str()) && ["on", "about"].contains(&three[2].as_str()))
        || words.len() >= 2
        && words.len() <= 5
        && words.last().is_some_and(|word| is_lesson(word))
        // "Next lesson" and "close my lesson" are about the lessons themselves.
        && !words.iter().any(|word| {
            [
                "next", "previous", "first", "last", "open", "close", "leave", "exit", "quit", "stop", "start", "this", "my", "resume",
                "continue", "back",
            ]
            .contains(&word.as_str())
        })
}

/// What a lesson is wanted on: "servo" for "is there a lesson about a servo?" Without this, the lesson
/// about lessons comes near. The question itself when nothing else is said in it.
pub(super) fn subject_of(question: &str) -> String {
    const ASKING: &[&str] = &[
        "a", "an", "the", "lesson", "lessons", "tutorial", "tutorials", "teach", "me", "learn", "about", "how", "to", "on",
        "for", "i", "want", "is", "there", "any", "please", "show", "give", "can", "you", "do", "have", "some", "of", "need",
        "which", "what", "where", "teaches", "covers", "cover", "explains", "explain", "speaks", "talks", "find", "does", "are", "should",
    ];
    let told: Vec<&str> = question
        .split_whitespace()
        .filter(|word| {
            let bare = word.trim_matches(|letter: char| !letter.is_alphanumeric()).to_ascii_lowercase();
            !bare.is_empty() && !ASKING.contains(&bare.as_str())
        })
        .collect();
    if told.is_empty() {
        question.to_string()
    } else {
        told.join(" ")
    }
}

/// What of these is sure enough to be named: three where lessons were asked for, two where a lesson
/// is all she has, and one beside the notes she offers.
pub(super) fn to_name(found: &[InLesson], wanted: bool) -> Vec<InLesson> {
    let most = if wanted { 3 } else { 2 };
    found.iter().filter(|one| one.teaches >= line().offered).take(most).copied().collect()
}

/// Whether the first of them is so sure that she says a lesson speaks of it.
pub(super) fn speaks(found: &[InLesson]) -> bool {
    found.first().is_some_and(|one| one.teaches >= line().speaks)
}

/// For the study: the lessons that may speak of a question, with their measurements.
pub(super) fn studied(asked: &Asked, best_note: f32) -> Vec<serde_json::Value> {
    measured(asked, best_note)
        .into_iter()
        .map(|(one, measures)| serde_json::json!([one.lesson.id, one.step, one.teaches, measures.as_slice()]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(question: &str) -> Asked<'static> {
        Asked::of(question, crate::boards::find("esp32-c3-supermini").unwrap())
    }

    #[test]
    fn the_line_is_whole_and_it_takes_more_to_speak_than_to_offer() {
        let line = line();
        assert_eq!((line.middle.len(), line.spread.len(), line.weight.len()), (MANY, MANY, MANY));
        assert!(line.spread.iter().all(|spread| *spread > 0.0));
        assert!(1.0 > line.speaks && line.speaks > line.offered && line.offered > 0.0);
    }

    #[test]
    fn the_numbers_of_the_steps_are_of_the_lessons_as_they_are() {
        let Some(encoder) = sense::encoder() else { return };
        let spoken = sense::in_lessons().expect("answers/in-lessons.bin is made by this encoder: run liyab-check steps");
        let texts = step_texts();
        assert_eq!(
            spoken.texts,
            sense::texts_sha256(&texts),
            "a lesson changed: run liyab-check steps crates\\liyab-core\\answers\\in-lessons.bin"
        );
        assert_eq!(spoken.len(), texts.len());
        // Work out one of them again.
        let (title, says) = &texts[500];
        let near = spoken.nearness(&sense::Spoken::row(encoder, title, says))[500];
        assert!(near > 0.999, "{says}: {near}");
    }

    #[test]
    fn a_lesson_is_opened_where_it_tells_and_not_where_it_asks() {
        for lesson in lessons::all() {
            let near: Vec<f32> = (0..lesson.steps.len()).map(|at| 1.0 - at as f32 * 0.01).collect();
            for nearest in 0..lesson.steps.len() {
                let at = begin_at(lesson, nearest, &near);
                if lesson.is_workshop() {
                    assert_eq!(at, 0, "{}", lesson.id);
                } else {
                    assert!(!only_asks(&lesson.steps[at]), "{} step {}", lesson.id, at + 1);
                }
            }
        }
    }

    #[test]
    fn what_a_lesson_teaches_is_found_in_it() {
        if sense::in_lessons().is_none() {
            return;
        }
        for (question, id) in [
            ("what happens if I push to a full vec", "heapless"),
            ("how do I blink the light without a library", "your-first-light"),
            ("what does tapping on the shoulder mean", "a-button-by-interrupt"),
            ("how do I weigh something", "a-load-cell"),
        ] {
            let found = found(&asked(question), 0.3);
            assert!(found.iter().take(2).any(|one| one.lesson.id == id), "{question}: {:?}", found.iter().map(|one| &one.lesson.id).collect::<Vec<_>>());
            assert!(found.windows(2).all(|two| two[0].teaches >= two[1].teaches));
        }
    }

    #[test]
    fn who_asks_to_be_taught_is_told_from_who_speaks_of_a_lesson() {
        let wants = |question: &str| wants_a_lesson(&words_of(question));
        for question in ["teach me interrupts", "a lesson on MQTT", "rust async tutorial", "I want to learn about PWM"] {
            assert!(wants(question), "{question}");
        }
        for question in [
            "why is my reading different from the tutorial",
            "why won't my code compile after I copied it from a tutorial?",
            "what is a servo",
            "lesson",
            "next lesson",
            "close my lesson",
        ] {
            assert!(!wants(question), "{question}");
        }
        for (question, subject) in [
            ("is there a lesson about a servo?", "servo?"),
            ("teach me how to use interrupts", "use interrupts"),
            ("rust async tutorial", "rust async"),
            ("which lesson teaches functions", "functions"),
            ("what lesson explains interrupts?", "interrupts?"),
            ("a lesson", "a lesson"),
        ] {
            assert_eq!(subject_of(question), subject, "{question}");
        }
    }
}
