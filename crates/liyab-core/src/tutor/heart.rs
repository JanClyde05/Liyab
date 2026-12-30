//! The heart of a long question: what is asked, without what leads up to it, without the clauses that only say why or when, and
//! without the little words.
//!
//! Round 28, 30 December 2026. Students type whole sentences: "How do I connect an LED to my ESP32 without frying it?" The note
//! on it stood first and she asked back, for no question she remembers lies near that sentence, and many lie near "how to
//! connect led to esp32". Of 47 whole sentences she had asked back on, the short reading made her sure of 8, and 6 of these were
//! right. So a question she has no sure answer to is read once more by its heart, and what that finds is shown as what it is: her
//! best guess, with the other choices below it.

use serde::Deserialize;
use std::sync::OnceLock;

/// What leads up to a question, and what stands in its place. A bar parts words that may stand there, a word with a mark at its
/// end may be missing. A star in the second field keeps the last word that fitted, and two stars keep the first one too.
const LEADS_UP: &[(&str, &str)] = &[
    ("hey|hi|hello|ok|okay|so|and|but|um|well|please", ""),
    ("quick question", ""),
    ("lia", ""),
    ("can|could|would|will you|u please|kindly? help? me? to? understand|figure|find|know|learn|see out? how|why|what|which|where|when|if|whether", "*"),
    ("can|could|would|will you|u please|kindly? tell|show|teach|explain to? me how|why|what|which|where|when|if|whether", "*"),
    ("can|could|would|will you|u please|kindly? explain how|why|what|which|where|when", "*"),
    ("can|could|would|will you|u please|kindly? explain|describe to? me?", "what is"),
    ("can|could|would|will you|u please|kindly? help me to? with?", "how to"),
    ("can|could|would|will you|u please|kindly? tell|show|teach|give me", ""),
    ("can|could|would|will you|u please|kindly?", ""),
    ("i just? want|need|like|wanted|trying|have to know|understand|learn|find|figure|see out? how|why|what|which|where|when|if|whether", "*"),
    ("i am|would trying|like to know|understand|learn|find|figure|see out? how|why|what|which|where|when|if|whether", "*"),
    ("i do not know|understand|get how|why|what|which|where|when", "*"),
    ("i don't|dont know|understand|get how|why|what|which|where|when", "*"),
    ("i am trying|looking|going to", "how to"),
    ("i'm trying|looking|going to", "how to"),
    ("i am|was not? sure|unsure|confused|wondering|curious about? how|why|what|which|where|when|if|whether", "*"),
    ("i'm not? sure|unsure|confused|wondering|curious about? how|why|what|which|where|when|if|whether", "*"),
    ("i just? want|need|wanted|have to", "how to"),
    ("i would like to", "how to"),
    ("i just? want|need", ""),
    ("what is|are the best|right|correct|proper|easiest|simplest|safest|fastest|cleanest|usual|recommended way|method|approach|ways to|of|for", "how to"),
    ("what|what's is? a|an good|safe|reliable|simple|easy|clean way to|of|for", "how to"),
    ("is there a|an|any good|safe|reliable|simple|easy|clean|better|quick? way|method to|of|for", "how to"),
    ("is it possible|ok|okay|safe|fine|allowed|bad|better for? me? to", "can i"),
    ("is it possible|ok|okay|safe|fine|allowed|bad|better if i", "can i"),
    ("is it a good idea to", "can i"),
    ("do|does|will|would|should i|we really|actually|still? need|have to", "do i need to"),
    ("do|does i|we really|actually|still? need", "do i need"),
    ("how do|can|should|would|could|shall|might|did i|we|you|one actually|really|best|properly|safely|correctly|reliably?", "how to"),
    ("where|when do|can|should|would|could i|we|you", "first to"),
    ("why is|are|does|do|did|has|have|was|were my|the|our|this|that", "first two"),
    ("tell|show|teach me", ""),
    ("explain to? me? how|why|what", "*"),
];

/// Clauses that only say why, when or for whom. They go with everything behind them, as long as something is left to ask.
const SIDE: &[&str] = &[
    "without any|a|the|it|my|getting",
    "without ~ing",
    "before i|we|it|the|my|~ing",
    "after i|we|too",
    "because|although",
    "so that|i|it|we",
    "even though|when|if",
    "or if|is|can|do|does|should|will",
    "for my|this|our|the|a|these @",
    "in my|this|our|the project|code|sketch|program|setup|build|design|system",
    "if i|we am|are|want|use|have|need|only|do|don't|plan",
    "instead of just|using|doing|having|the|a|~ing",
    "rather than just|using|doing|having|the|a|~ing",
    "to get started",
    "to maximize|minimize|avoid|prevent|protect|verify|ensure",
    "to stop|keep the|it",
    "to make sure",
];
/// And clauses that may hold the thing itself: "what does it mean when the port is busy". They go only when two words are left
/// that name something.
const MAY_HOLD_IT: &[&str] = &[
    "when|whenever|once|while i|we|it|the|my|they|there|this|that|reading|using|running",
    "as soon as",
    "if the|my|it|there|this|that",
    "after the|a|my|it|every|each",
    "that|which uses|use|has|have|will|can|runs|works",
];
/// What a thing is for, where that tells nothing: "for my school project".
const WHAT_FOR: &str = "project projects class classes lab school homework assignment thesis build design setup system prototype demo exhibit";

/// Words that add nothing to what is asked.
const LITTLE: &str = "actually really exactly just simple basic properly safely please correctly reliably reliable currently even also still \
    very quite simply easily again only maybe right now here best my the this a an some your our these those that its";
const ASKS: &str = "how why what which where when can could do does did is are should will would who am may";
/// Words that name nothing. What is left of a question must hold others.
const NAMES_NOTHING: &str = "to i we it me you of in on for with and or from at by there need use using get make know mean means check handle \
    buy add want have has going go keep be if not any way thing things something work works working tell show help write read put set new \
    next much many";

fn stands_in(list: &str, word: &str) -> bool {
    list.split_ascii_whitespace().any(|other| other == word)
}

/// Whether one word is what a place of a pattern asks for.
fn is_one_of(place: &str, word: &str) -> bool {
    place.split('|').any(|wanted| match wanted.strip_prefix('~') {
        Some(ending) => word.len() > ending.len() + 2 && word.ends_with(ending),
        None => wanted == word,
    })
}

/// How many words a pattern takes from the front, when it fits.
fn taken_by(pattern: &[&str], words: &[&str]) -> Option<usize> {
    let Some((place, rest)) = pattern.split_first() else { return Some(0) };
    if *place == "@" {
        // Up to two words, and then what tells nothing: "for my little school project".
        return (0..=2).find(|at| words.get(*at).is_some_and(|word| stands_in(WHAT_FOR, word))).map(|at| at + 1);
    }
    let may_be_missing = place.strip_suffix('?');
    let fits = words.first().is_some_and(|word| is_one_of(may_be_missing.unwrap_or(place), word));
    let with_it = fits.then(|| taken_by(rest, &words[1..])).flatten().map(|taken| taken + 1);
    with_it.or_else(|| may_be_missing.and_then(|_| taken_by(rest, words)))
}

/// Of several sentences the last one that asks. "I am building a rover, how do I steer it" is two sentences as well.
fn what_asks(text: &str) -> &str {
    let mut pieces = Vec::new();
    let mut from = 0;
    for (at, _) in text.match_indices(['.', '?', '!']) {
        if text[at + 1..].starts_with(char::is_whitespace) {
            pieces.push(text[from..=at].trim());
            from = at + 1;
        }
    }
    pieces.push(text[from..].trim());
    pieces.retain(|piece| !piece.is_empty());
    let begins_so = |piece: &str| {
        let first = piece.split_whitespace().next().unwrap_or_default().trim_matches(',').to_lowercase();
        stands_in(ASKS, &first)
    };
    if pieces.len() > 1 {
        return pieces.iter().rev().find(|piece| piece.ends_with('?') || begins_so(piece)).copied().unwrap_or(text);
    }
    let behind_a_mark = text.match_indices([',', ':']).map(|(at, _)| text[at + 1..].trim_start()).find(|rest| begins_so(rest) && rest.split_whitespace().count() >= 3);
    behind_a_mark.unwrap_or(text)
}

/// Takes away what leads up to the question, again and again: "Lia, can you tell me how do I".
fn without_what_leads_up(words: &mut Vec<String>) {
    for _ in 0..6 {
        let small: Vec<&str> = words.iter().map(String::as_str).collect();
        let found = LEADS_UP.iter().find_map(|(pattern, into)| {
            let places: Vec<&str> = pattern.split(' ').collect();
            let taken = taken_by(&places, &small)?;
            // Something must be left to ask, and a rule that changes nothing is none.
            let into: Vec<String> = match *into {
                "*" => vec![small[taken - 1].to_string()],
                "first to" => vec![small[0].to_string(), "to".to_string()],
                "first two" => small[..2].iter().map(|word| word.to_string()).collect(),
                words => words.split_whitespace().map(str::to_string).collect(),
            };
            let changes = into.iter().map(String::as_str).ne(small[..taken].iter().copied());
            (changes && small.len() >= taken + 2).then_some((taken, into))
        });
        let Some((taken, into)) = found else { return };
        words.splice(..taken, into);
    }
}

/// Whether a word names nothing: "how", "really", "the", "need".
pub(super) fn names_nothing(word: &str) -> bool {
    [LITTLE, ASKS, NAMES_NOTHING].iter().any(|list| stands_in(list, word))
}

fn names_something(words: &[String]) -> usize {
    words.iter().filter(|word| !names_nothing(word)).count()
}

/// The words of a question in small letters, without the marks round them.
fn plain(text: &str) -> Vec<String> {
    let is_mark = |letter: char| matches!(letter, ',' | '.' | '?' | '!' | ':' | ';' | '"' | '(' | ')');
    text.split_whitespace().map(|word| word.trim_matches(is_mark).to_lowercase().replace('\u{2019}', "'")).filter(|word| !word.is_empty()).collect()
}

/// Whether somebody wrote a whole sentence, and not the few words that one types into a search box: six words or more, one that
/// speaks or asks, and one that names something. "I have a problem and need help" names nothing.
pub(super) fn is_a_sentence(question: &str) -> bool {
    const SPEAKS: &str = "i i'm i've my me we our you your it it's isn't doesn't don't won't can't aren't";
    const SAYS_LITTLE: &str = "help error errors problem problems issue issues question questions code program project sketch lia liyab";
    let words = plain(question);
    let speaks = words.iter().any(|word| stands_in(SPEAKS, word) || stands_in(ASKS, word));
    let names: Vec<String> = words.iter().filter(|word| !stands_in(SAYS_LITTLE, word)).cloned().collect();
    words.len() >= 6 && speaks && names_something(&names) >= 1
}

/// Whether a sentence is one of her world, by the numbers the encoder gives it. "What are the steps for sewing a button onto a
/// shirt" has a button in it, and she has notes on those. Learned from 14,530 questions of students, makers and forums and from
/// 5,429 of daily life. On 120 of those and 200 of a class that it had not seen, it let 14 through and turned 9 away. Where a word
/// stands in it that she has never read, "how do I connect my bell pod", it has to be surer.
pub(super) fn is_of_her_world(vector: &[f32], has_a_strange_word: bool) -> bool {
    #[derive(Deserialize)]
    struct Hers {
        /// From here on a sentence is hers.
        bar: f32,
        /// And from here on one with a strange word in it.
        strange: f32,
        bias: f32,
        line: Vec<f32>,
    }
    static READ: OnceLock<Hers> = OnceLock::new();
    let hers = READ.get_or_init(|| serde_json::from_str(include_str!("../../training/hers.json")).expect("training/hers.json"));
    let length = vector.iter().map(|number| number * number).sum::<f32>().sqrt().max(1e-9);
    hers.line.iter().zip(vector).map(|(weight, number)| weight * number).sum::<f32>() / length + hers.bias >= if has_a_strange_word { hers.strange } else { hers.bar }
}

/// The heart of a question. None for a short one, and where nothing can be taken away.
pub(super) fn of(question: &str) -> Option<String> {
    let whole = plain(question);
    if whole.len() < 5 {
        return None;
    }
    let mut words = plain(what_asks(question.trim()));
    without_what_leads_up(&mut words);
    for (patterns, needed) in [(SIDE, 1), (MAY_HOLD_IT, 2)] {
        for pattern in patterns {
            let places: Vec<&str> = pattern.split(' ').collect();
            let small: Vec<&str> = words.iter().map(String::as_str).collect();
            let cut = (3..small.len()).find(|at| taken_by(&places, &small[*at..]).is_some());
            if let Some(at) = cut.filter(|at| names_something(&words[..*at]) >= needed) {
                words.truncate(at);
            }
        }
    }
    let telling: Vec<String> = words.iter().filter(|word| !stands_in(LITTLE, word)).cloned().collect();
    let heart = if telling.len() >= 2 { telling } else { words };
    (heart != whole && heart.len() >= 2 && names_something(&heart) >= 1).then(|| heart.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_question_is_read_by_its_heart() {
        for (question, heart) in [
            ("How do I connect an LED to my ESP32 without frying it?", "how to connect led to esp32"),
            ("What is the best way to handle errors instead of just panicking?", "how to handle errors"),
            ("Can you help me understand how to read the chip ID to verify my connection?", "how to read chip id"),
            ("How do I save a backup of my current program before flashing?", "how to save backup of current program"),
            ("Lia, why does the sensor return garbage values even though the wiring looks correct?", "why does sensor return garbage values"),
            ("What is the best way to filter out the noise when the current is near zero?", "how to filter out noise"),
            ("My code gives a panic error on startup, what is the best way to debug this in Liyab?", "how to debug in liyab"),
            ("Is it possible to use two servos for my school project?", "can i use two servos"),
            ("I want to measure the soil. How can I read the moisture sensor so that the pump starts?", "how to read moisture sensor"),
            ("Why is my RFID reader failing to detect tags when I mount it near the metal door frame?", "why is rfid reader failing to detect tags"),
            ("Do I really need a flyback diode if I am using a MOSFET for the pump motor?", "do i need flyback diode"),
            ("Where can I buy a reliable charger board for my Li-ion setup?", "where to buy charger board"),
        ] {
            assert_eq!(of(question).as_deref(), Some(heart), "{question}");
        }
    }

    #[test]
    fn what_names_the_thing_is_never_cut_away() {
        for (question, must_hold) in [
            ("What parts do I really need to buy for a music reactive LED strip?", "led strip"),
            ("Can I use the same pin for the mic and the LED strip?", "mic"),
            ("What does it mean when the IDE says the port is busy even though I have no other windows open.", "port is busy"),
            ("What should I do if the relay clicks but the lock doesn't trigger?", "relay clicks"),
            ("What is the difference between using Embassy and the standard HAL for these sensors?", "embassy and standard hal"),
        ] {
            let heart = of(question).unwrap_or_else(|| question.to_lowercase());
            assert!(heart.contains(must_hold), "{question}: {heart}");
        }
    }

    #[test]
    fn a_sentence_is_told_from_the_words_of_a_search_box() {
        for sentence in ["Is it safe to power the STM32 from the USB while testing gas?", "why is my esp32 so hot", "My motor doesn't turn when I press the button."] {
            assert!(is_a_sentence(sentence), "{sentence}");
        }
        for words in ["esp32 relay module", "esp32 web server with relay control", "help with i2c error", "I have a problem and I need your help", "what is a servo", ""] {
            assert!(!is_a_sentence(words), "{words}");
        }
    }

    #[test]
    fn a_short_question_is_its_own_heart() {
        for question in ["servo", "what is a servo", "blink an led", "", "?", "how to wire servo"] {
            assert_eq!(of(question), None, "{question}");
        }
    }
}
