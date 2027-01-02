//! Round 30: an answer as it is written down.
//!
//! "She needs a feature to not lose her chat histories", the owner, 1 January 2027. What stood in the window was one question and its answer, and the
//! next question or the end of the program took them away. Now all that is seen of an answer goes into a file with its question (`chats.rs`), and is
//! shown again as it was: the words, the wires, the table, and the lines with their buttons.
//!
//! What belongs to the sketch of that moment is left out: the line it points to, and the steps of the simulator. They would point into another sketch.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub title: String,
    pub text: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub also: String,
    /// Lines of a program, or the words of a part.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    noted: Option<(String, String)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    wires: Vec<Wire>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rows: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    bands: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lesson: Option<String>,
    /// The lessons that speak of it, each with the step it is opened at.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    lessons: Vec<(String, usize)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    library: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kit: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pins: Vec<String>,
    #[serde(skip_serializing_if = "is_not_so")]
    show_board: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    pub manner: Manner,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    related: Vec<(String, String)>,
    #[serde(skip_serializing_if = "is_not_so")]
    pub guess: bool,
    #[serde(skip_serializing_if = "is_not_so")]
    put: bool,
    /// A whole sketch, behind the board it is for.
    #[serde(skip_serializing_if = "Option::is_none")]
    sketch: Option<(String, String)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    goes_on_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    example: Option<String>,
    #[serde(skip_serializing_if = "is_not_so")]
    lines_first: bool,
}

fn is_not_so(said: &bool) -> bool {
    !said
}

impl Answer {
    /// What is written down of it.
    pub fn kept(&self) -> Kept {
        Kept {
            title: self.title.clone(),
            text: self.text.clone(),
            also: self.also.clone(),
            code: self.more.clone(),
            noted: self.noted.clone(),
            wires: self.wires.clone(),
            rows: self.rows.clone(),
            bands: self.bands.iter().map(|band| band.to_string()).collect(),
            lesson: self.lesson.map(str::to_string),
            lessons: self.lessons.iter().map(|one| (one.lesson.id.clone(), one.step)).collect(),
            library: self.library.map(|at| LIBRARIES[at].name.to_string()),
            kit: self.kit.map(|at| KIT_LIBRARIES[at].word.to_string()),
            pins: self.pins.iter().map(|pin| pin.to_string()).collect(),
            show_board: self.show_board,
            voice: self.voice.clone(),
            manner: self.manner,
            related: self.related.clone(),
            guess: self.guess,
            put: self.put,
            sketch: self.practice.as_ref().map(|practice| (practice.board_id.to_string(), practice.code.clone())),
            goes_on_from: self.goes_on_from.clone(),
            example: self.example.map(str::to_string),
            lines_first: self.lines_first,
        }
    }
}

impl Kept {
    /// The answer as it was shown, for the question it was given to. What a newer Liyab does not have any more, a lesson or a library, is left out.
    pub fn shown_again(&self, asked: &str, board: &str) -> Answer {
        const BANDS: [&str; 12] = ["black", "brown", "red", "orange", "yellow", "green", "blue", "violet", "gray", "white", "gold", "silver"];
        let board = boards::find(board);
        let pins_there: Vec<&'static str> = board.iter().flat_map(|board| board.left.iter().chain(board.right)).map(|pin| pin.name).collect();
        let mut answer = Answer {
            also: self.also.clone(),
            more: self.code.clone(),
            noted: self.noted.clone(),
            wires: self.wires.clone(),
            rows: self.rows.clone(),
            bands: self.bands.iter().filter_map(|band| BANDS.into_iter().find(|other| other == band)).collect(),
            lesson: self.lesson.as_deref().and_then(lessons::find).map(|lesson| lesson.id.as_str()),
            lessons: self.lessons.iter().filter_map(|(id, step)| Some(InLesson { lesson: lessons::find(id)?, step: *step, teaches: 1.0 })).collect(),
            library: self.library.as_ref().and_then(|name| LIBRARIES.iter().position(|library| library.name == name)),
            kit: self.kit.as_ref().and_then(|word| KIT_LIBRARIES.iter().position(|library| library.word == word)),
            pins: self.pins.iter().filter_map(|pin| pins_there.iter().copied().find(|other| other == pin)).collect(),
            show_board: self.show_board,
            voice: self.voice.clone(),
            manner: self.manner,
            related: self.related.clone(),
            guess: self.guess,
            put: self.put,
            lines_first: self.lines_first,
            example: self.example.as_ref().and_then(|id| board.and_then(|board| crate::examples::find(board.family, id))).map(|example| example.id),
            practice: self.sketch.as_ref().and_then(|(board, code)| Some(Practice { board_id: boards::find(board)?.id, code: code.clone() })),
            ..Answer::new(&self.title, &self.text)
        };
        // A question that comes next may go on from it, as it might have on that day.
        conversation::remember(&mut answer, asked, None);
        answer.goes_on_from = self.goes_on_from.clone();
        answer
    }
}

#[cfg(test)]
impl Kept {
    /// One with a title and some words, for the tests of the chats.
    pub(crate) fn titled(title: &str, text: &str) -> Kept {
        Kept { title: title.to_string(), text: text.to_string(), ..Kept::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_that_was_written_down_is_shown_as_it_was() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        for asked in [
            "how do I code a servo motor using the liyab library",
            "what is ownership",
            "show the temperature on the oled",
            "what resistor for a red led at 3.3 volts",
            "pinout of the l298n",
            "which library do i use for the oled",
            "how do I make Lia quiet",
            "what is the color code of a 220 ohm resistor",
            "my e-paper display library",
        ] {
            let answer = ask(asked, Context { board, source: "", help: None, problem: None, lesson: None });
            let line = serde_json::to_string(&answer.kept()).unwrap();
            let read: Kept = serde_json::from_str(&line).unwrap();
            assert_eq!(read, answer.kept(), "{asked}");
            let again = read.shown_again(asked, board.id);
            assert_eq!(again.kept(), answer.kept(), "{asked}");
            assert!(again.title == answer.title && again.text == answer.text && again.more == answer.more && again.practice == answer.practice, "{asked}");
        }
    }

    #[test]
    fn what_a_newer_liyab_does_not_have_is_left_out() {
        let read: Kept = serde_json::from_str(r#"{"title":"Old","text":"Words.","lesson":"no-such-lesson","kit":"NoSuchPart","manner":"wire","something":"new"}"#).unwrap();
        let again = read.shown_again("an old question", "no-such-board");
        assert!(again.title == "Old" && again.lesson.is_none() && again.kit.is_none() && again.practice.is_none());
    }
}
