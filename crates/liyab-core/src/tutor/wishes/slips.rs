//! "Turn on the ligt when the buton is pressed": the keys slipped, and the wish is plain all the same.
//!
//! The words of the wishes are few, so a slip is looked for among them: a letter too many, one too few, a wrong one, or two that
//! changed places. A word of English is no slip, whatever it is near to. Where more than one word may have been meant, the wish
//! itself says which: "evry second" is "every second", for "very second" is no wish.
//!
//! Round 24, 27 December 2026.

use super::*;

/// So many slips are looked at in one sentence, and so many words for each of them.
const MOST: usize = 3;

/// All the words the wishes are made of.
fn known() -> &'static BTreeSet<&'static str> {
    static WORDS: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    WORDS.get_or_init(|| {
        const TIMES: &str = "when while every each until after before then second seconds minute minutes hour hours twice three four five six seven eight nine ten twenty thirty";
        let lists = [
            ASK, SMALL, LIGHT, A_LIGHT, FADES, COLOR, BLINK, QUICK, SLOW, SOUNDS, TUNE, SWITCHED, WATERS, PLANTS, SWINGS, RESTARTS, ON, OFF, BOTH, PRINTS, PRINTED, SHOWS, OF_A_READING, ABOVE, BELOW, TIMES,
        ];
        let causes = pieces().cause.iter().flat_map(|cause| [cause.ways.as_str(), cause.beside.as_str(), cause.units.as_str()]);
        let readings = pieces().reading.iter().flat_map(|reading| [reading.ways.as_str(), reading.beside.as_str(), reading.sensors.as_str()]);
        let places = pieces().place.iter().flat_map(|place| [place.ways.as_str(), place.beside.as_str()]);
        let every = lists.into_iter().chain(causes).chain(readings).chain(places);
        every.flat_map(|list| list.split(|letter: char| !letter.is_ascii_lowercase())).filter(|word| word.len() >= 3).collect()
    })
}

/// Whether the one is the other with a letter too many, one too few, a wrong one, or two that changed places.
fn is_one_slip_from(typed: &str, meant: &str) -> bool {
    let (typed, meant) = (typed.as_bytes(), meant.as_bytes());
    let same = typed.iter().zip(meant).take_while(|(one, other)| one == other).count();
    if typed.len() == meant.len() {
        let is_swapped = same + 1 < typed.len() && typed[same] == meant[same + 1] && typed[same + 1] == meant[same] && typed[same + 2..] == meant[same + 2..];
        // Of three letters any other word is one slip away, so there only two that changed places count.
        same < typed.len() && (is_swapped || (typed.len() > 3 && same > 0 && typed[same + 1..] == meant[same + 1..]))
    } else if typed.len() == meant.len() + 1 {
        same > 0 && meant.len() > 3 && typed[same + 1..] == meant[same..]
    } else {
        typed.len() + 1 == meant.len() && same > 0 && typed.len() > 3 && typed[same..] == meant[same + 1..]
    }
}

/// The question with its slips put right, once for every word that may have been meant. Nothing where no key slipped, and
/// nothing where a text is quoted, for that is what it is.
pub(super) fn put_right(question: &str) -> Vec<String> {
    if question.len() > 160 || question.contains(['"', '`', '\u{201c}', '\u{2018}']) {
        return Vec::new();
    }
    let question = question.to_lowercase();
    // "Rung" is a word of a note about ladders, and no slip in "ring".
    let is_hers = |word: &str| is_english(word) || model().weights.contains_key(&stem(word));
    // "Wont" is "won't", and no slip of "want".
    let is_slip = |word: &str| {
        word.len() >= 3 && word.bytes().all(|letter| letter.is_ascii_lowercase()) && !known().contains(word) && !is_in(word, REFUSED) && !is_hers(word)
    };
    let (mut read, mut slips) = (vec![String::new()], 0);
    for piece in question.split_inclusive(|letter: char| !letter.is_alphanumeric()) {
        let word = piece.trim_end_matches(|letter: char| !letter.is_alphanumeric());
        let meant: Vec<&str> = if is_slip(word) { known().iter().copied().filter(|meant| is_one_slip_from(word, meant)).take(MOST).collect() } else { Vec::new() };
        if meant.is_empty() {
            read.iter_mut().for_each(|line| line.push_str(piece));
            continue;
        }
        slips += 1;
        read = read.iter().flat_map(|line| meant.iter().map(move |meant| format!("{line}{meant}{}", &piece[word.len()..]))).collect();
    }
    if slips == 0 || slips > MOST { Vec::new() } else { read }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slip_of_the_keys_changes_nothing() {
        let on = |question: &str| answer(question, boards::find("esp32-c3-supermini").unwrap()).map(|told| told.title);
        for (question, title) in [
            ("turn on the ligt when the buton is pressed", "When the button is pressed, the light goes on or off"),
            ("show the humdity on my laptop screen", "The humidity in the Serial tab"),
            ("blikn the led evry second", "Every second, the light blinks"),
            ("beep wehn it is dark", "When it is dark, it beeps"),
            ("turn on teh relay for 5 secnds", "The relay goes on for 5 seconds"),
        ] {
            assert_eq!(on(question).as_deref(), Some(title), "{question}");
        }
        // Words of English stay what they are, and so does what nobody can guess.
        for question in ["turn on the lump when the bottom is pressed", "blink the xqzt every second", "turn on the clock when it is dark", "rung in rust"] {
            assert_eq!(on(question), None, "{question}");
        }
    }

    #[test]
    fn one_slip_is_one_letter() {
        for (typed, meant) in [("ligt", "light"), ("buton", "button"), ("evry", "every"), ("lihgt", "light"), ("teh", "the"), ("relayy", "relay"), ("pimp", "pump")] {
            assert!(is_one_slip_from(typed, meant), "{typed} {meant}");
        }
        for (typed, meant) in [("cat", "can"), ("light", "light"), ("lgt", "light"), ("ump", "pump"), ("foo", "for")] {
            assert!(!is_one_slip_from(typed, meant), "{typed} {meant}");
        }
    }
}
