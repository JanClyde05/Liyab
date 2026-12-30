//! Problems to work out: "give me a practice problem on ohm's law", "resistor example problems with solutions".
//!
//! Round 28, 30 December 2026. A student of electronics wants solved examples before every exam, and she had none. What she can do is
//! calculate, with every step shown (`formulas.rs`). So a problem in `answers/exercises.toml` is a sentence with numbers in it and
//! the question that she works out herself: the solution is one press away, and it is right because it is no text.

use super::wires::{is_in, is_it, plain};
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    exercise: Vec<Exercise>,
}

#[derive(Deserialize)]
struct Exercise {
    names: String,
    problem: String,
    asks: String,
    values: Vec<Vec<f64>>,
}

impl Exercise {
    /// What the buttons say: "Ohm's law".
    fn subject(&self) -> &str {
        self.names.split('|').next().unwrap_or(&self.names)
    }

    fn filled(&self, text: &str, round: usize) -> String {
        let values = &self.values[round % self.values.len()];
        let mut text = text.to_string();
        for ((small, large), value) in [("{a}", "{A}"), ("{b}", "{B}"), ("{c}", "{C}")].into_iter().zip(values) {
            text = text.replace(small, &value.to_string()).replace(large, &in_thousands(value * 1000.0));
        }
        text
    }
}

/// "4,700", "100,000".
fn in_thousands(value: f64) -> String {
    let whole = value.round() as u64;
    if whole < 1000 { whole.to_string() } else { format!("{},{:03}", whole / 1000, whole % 1000) }
}

fn exercises() -> &'static [Exercise] {
    static READ: OnceLock<Vec<Exercise>> = OnceLock::new();
    READ.get_or_init(|| {
        let File { exercise } = toml::from_str(include_str!("../../answers/exercises.toml")).unwrap_or_else(|problem| panic!("answers/exercises.toml: {problem}"));
        exercise
    })
}

/// Every name as its words, the longest first.
fn names() -> &'static [(Vec<String>, usize)] {
    static READ: OnceLock<Vec<(Vec<String>, usize)>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut names: Vec<_> = exercises().iter().enumerate().flat_map(|(at, one)| one.names.split('|').map(move |name| (plain(name), at))).collect();
        names.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
        names
    })
}

/// Words for a problem to be solved, and those that say that it is to practice on and no trouble with a part.
const PROBLEMS: &str = "problem problems question questions calculation calculations exercise exercises numerical numericals quiz task tasks";
const TO_PRACTICE: &str = "example examples sample samples practice practise solved solution solutions exercise exercises numerical numericals quiz worked exam test";
const BESIDE: &str = "a an the some another one more next new of on for in about with and to from my me i we us give show tell make ask want need please can you could would let lets do solve work out answer answers \
    electronics electrical electronic physics engineering ece student students beginner beginners simple easy hard basic pdf step by it is grade class exam number";

/// The subject that a question wants a problem on, and which of its problems: "another problem on power 3".
fn asked(question: &str) -> Option<(usize, usize)> {
    let mut words = plain(question);
    let says = |words: &[String], list: &str| words.iter().any(|word| is_in(word, list));
    if words.len() > 16 || question.contains(['`', '{', '=', ';']) || !says(&words, PROBLEMS) || !says(&words, TO_PRACTICE) {
        return None;
    }
    // The number at the end says which one: the button "Another one" counts on.
    let round = words.last().and_then(|last| last.parse::<usize>().ok()).filter(|round| (1..=99).contains(round));
    if round.is_some() {
        words.pop();
    }
    let is_known = |word: &String| [PROBLEMS, TO_PRACTICE, BESIDE].iter().any(|list| is_in(word, list));
    let named = names().iter().find_map(|(name, at)| {
        let from = words.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| is_it(said, word)))?;
        let mut rest = words[..from].iter().chain(&words[from + name.len()..]);
        rest.all(is_known).then_some(*at)
    });
    // "Give me a practice problem" names no subject, and begins with the first one.
    let subject = named.or_else(|| words.iter().all(is_known).then_some(0))?;
    Some((subject, round.map_or(0, |round| round - 1)))
}

/// The question that asks for one of the problems again, as the buttons ask it.
fn asks_for(subject: usize, round: usize) -> String {
    format!("practice problem on {} {}", names().iter().filter(|(_, at)| *at == subject).map(|(words, _)| words.join(" ")).next().unwrap_or_default(), round + 1)
}

/// A problem, with the way to it one press away.
pub(super) fn answer(question: &str) -> Option<Answer> {
    let (subject, round) = asked(question)?;
    let exercise = &exercises()[subject];
    let beside = (subject + 1) % exercises().len();
    Some(Answer {
        also: exercise.filled(&exercise.problem, round),
        related: vec![
            ("The way to it".to_string(), exercise.filled(&exercise.asks, round)),
            ("Another one".to_string(), asks_for(subject, round + 1)),
            (format!("One on {}", exercises()[beside].subject()), asks_for(beside, 0)),
        ],
        ..begun(format!("A problem on {}", exercise.subject()), "to-work-out").in_the_manner(Manner::Count)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_problem_comes_with_its_numbers_and_goes_on_to_the_next() {
        for (question, title, piece) in [
            ("give me a practice problem", "A problem on Ohm's law", "3.3 volts lie across a resistor of 220 ohms"),
            ("resistor example problems with solutions", "A problem on the resistor of an LED", "10 milliamps"),
            ("transistor example problems", "A problem on the base of a transistor", "100 milliamps"),
            ("dc motor sample problems with solutions", "A problem on power", "12 volts takes 2 amperes"),
            ("voltage regulation example problems", "A problem on the heat of a regulator", "out of 12"),
            ("practice problem on voltage divider 4", "A problem on a voltage divider", "4,700 ohms down to ground"),
            ("quiz me on binary numbers exam", "A problem on binary numbers", "Write 45"),
            ("solved questions on parallel circuits", "A problem on resistors side by side", "side by side"),
        ] {
            let told = answer(question).unwrap_or_else(|| panic!("nothing for: {question}"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.also.contains(piece), "{question}: {}", told.also);
        }
        // The button asks for the next one, and the last one is followed by the first.
        let first = answer("practice problem on power").unwrap();
        let second = answer(&first.related[1].1).unwrap();
        assert!(second.title == first.title && second.also != first.also, "{}", second.also);
        for question in ["i have a problem with my dht11", "example of a transistor", "led example code", "the motor has a problem", "what is ohms law", "problem 3", "is there an example for a servo"] {
            assert!(answer(question).is_none(), "{question}");
        }
    }

    /// The way to each of them is worked out by her, so it has to be a question that she calculates.
    #[test]
    fn every_problem_can_be_worked_out() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        for exercise in exercises() {
            assert!(exercise.values.len() >= 4, "{}", exercise.names);
            for round in 0..exercise.values.len() {
                let (problem, asks) = (exercise.filled(&exercise.problem, round), exercise.filled(&exercise.asks, round));
                assert!(!problem.contains(['{', '}']) && !asks.contains(['{', '}']), "{problem} {asks}");
                let told = formulas::reply(&asks, board).unwrap_or_else(|| panic!("she does not work out: {asks}"));
                assert!(!told.rows.is_empty(), "{asks}");
            }
        }
        for subject in 0..exercises().len() {
            assert_eq!(asked(&asks_for(subject, 2)), Some((subject, 2)), "{}", asks_for(subject, 2));
        }
    }
}
