//! "When will the rain stop?", "What is the voltage in this wall outlet?", "Print a photo in full color": what no notebook about boards tells.
//!
//! Round 30, 1 January 2027. Each of the three has a word that her notes know well, rain, voltage and print, and so she guessed at two of them
//! and asked back about the third. What makes them strange is not a word but what they want: the future, a number that only a hand at the
//! spot can measure, and paper. So each of the three kinds is known by its form, and every other word of it has to belong to that form:
//! "tell me when the rain stops" is a wish for a rain sensor, and "what is the voltage of a USB port" has an answer.

use super::wires::{is_in, plain};
use super::*;

/// What comes and goes without any board.
const COMES_BY_ITSELF: &str = "rain snow storm typhoon thunderstorm flood fog summer winter spring autumn sunrise sunset moon eclipse christmas easter halloween birthday weekend holiday holidays vacation semester class classes lecture exam exams quiz \
    graduation bus train plane flight ferry taxi package parcel delivery mail payday salary movie concert game election war";
/// And how its time is asked for.
const OF_ITS_TIME: &str = "when will does do is are the a an my our this that next it stop stops start starts begin begins end ends come comes arrive arrives leave leaves over finish finishes finally be here back today tonight tomorrow week month year \
    full new please tell me know going to get gets exactly rain snow";

/// A question for the voltage of an outlet, which she can neither see nor measure.
const AN_OUTLET: &str = "outlet outlets mains";
const AT_AN_OUTLET: &str = "what whats is the how much many voltage volt volts current amps ampere amperes power watts there in of at from a an this that my our your wall electric electrical electricity house home room kitchen here now right \
    does have has give gives come comes out outlet outlets mains socket";

/// What is printed on paper.
const ON_PAPER: &str = "photo photos photograph photographs document documents pdf pdfs poster posters flyer flyers homework essay thesis resume";
const IN_PRINT: &str = "print prints printing please can could you i want to a an the my this that these for me us in on with and or full color colors colour black white glossy paper a4 a3 copy copies of one two three both sides sided";

/// Whether a question wants what stands in no notebook about boards.
fn is_elsewhere(question: &str) -> bool {
    let words = plain(question);
    if words.len() > 14 || question.contains(['`', '{', '(', '=', ';']) {
        return false;
    }
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    let is_a_number = |word: &str| word.bytes().all(|byte| byte.is_ascii_digit());
    let only = |lists: &[&str]| words.iter().all(|word| is_a_number(word) || lists.iter().any(|list| is_in(word, list)));
    let begins = |list: &str| words.first().is_some_and(|word| is_in(word, list));
    let of_the_future = begins("when") && says(COMES_BY_ITSELF) && only(&[COMES_BY_ITSELF, OF_ITS_TIME]);
    let of_an_outlet = begins("what whats how") && says(AN_OUTLET) && says("voltage volt volts current amps ampere amperes power watts") && only(&[AT_AN_OUTLET]);
    let on_paper = says("print prints printing") && says(ON_PAPER) && only(&[ON_PAPER, IN_PRINT]);
    of_the_future || of_an_outlet || on_paper
}

/// That she has no note on it, where it is none of hers.
pub(super) fn reply(question: &str) -> Option<Answer> {
    is_elsewhere(question).then(|| begun("I have no note on that yet", "nothing-near").in_the_manner(Manner::Unknown))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_no_board_can_tell_is_not_guessed_at() {
        for question in [
            "When will the rain stop?",
            "when does the bus arrive",
            "when is the next full moon",
            "when will my package arrive",
            "when is the exam",
            "What is the voltage in this wall outlet?",
            "how many volts does a wall outlet have",
            "Print a photo in full color",
            "can you print my homework on paper please",
            "print 2 copies of this document",
        ] {
            assert!(reply(question).is_some(), "{question}");
        }
        for question in [
            "tell me when the rain stops",
            "when does the rain sensor go low",
            "turn on the light at sunset",
            "when will my task run",
            "when does the timer start",
            "when is an interrupt called",
            "when is drop called",
            "what is the voltage of a usb port",
            "what is the voltage in this circuit",
            "how do i measure the voltage of a wall outlet",
            "can i plug the esp32 into a wall outlet",
            "print a picture on the oled",
            "print the temperature in color",
            "how to print in full color on the tft",
            "print a document on a thermal printer",
            "print hello world",
        ] {
            assert!(reply(question).is_none(), "{question}");
        }
    }
}
