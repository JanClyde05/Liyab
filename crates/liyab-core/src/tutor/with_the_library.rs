//! Round 30: "how do I code a servo using the Liyab library".
//!
//! The owner asked her for a servo and an OLED this way on 1 January 2027, and did not get what he wanted. She read the word "library" as a question
//! about the library, and gave the sheet of its words, or a note, where a program was asked for. Of 112 parts that have a program, those who asked
//! without that word got it every time. With "how do I write a program for X with the Liyab libraries" 6 of 100 got it.
//!
//! In such a question the library is what the program is to be written with, and every line she shows is written with it. So these words are taken
//! off before the question is read. Who asks for the library itself, "which library for the OLED" and "what is in the Liyab library", is left alone.

use super::wires::{is_in, parts, plain};
use super::*;

/// Words that say what something is made with.
const WITH: &str = "using with via through gamit gamiton ginamit use";
/// Words that say where a thing stands, which may be the library.
const IN: &str = "in from on by of for under sa ng nga at";
const ARTICLES: &str = "the a an my your this our its ang mga lias new built builtin own";
const LIBRARY: &str = "library libraries lib libs librarys libary libraries' prelude kit crate crates package packages";
const ITS_MAKER: &str = "liyab liyabs";
/// What may stand between her name and the word for the library, and right behind it.
const BESIDE_IT: &str = "rust embedded ide app own";
/// Words that ask for lines to run.
const CODE: &str = "code codes coding sketch sketches program programs programming example examples sample samples lines snippet script";
/// A question that begins so asks about something, and does not ask for something to be made.
const ABOUT_IT: &str = "is are does do did was were has have which what whats why when who whose where";
/// Words that leave nothing to look for when no other stands beside them.
const SAYS_NOTHING: &str = "how do i we you can could should would to a an the my this that it its me us for of in on and or with please help want need like use using make \
    makes making write writing create creating build building give show teach tell learn start begin get do does is are be was were will what whats which work works working \
    something anything everything stuff things thing code codes coding sketch sketches program programs programming example examples sample samples lines snippet script lia liyab \
    install installing import importing include including add adding open find see read download update wrong error errors problem problems good better best new all many much more \
    paano pano mag gumawa ng ang sa ba po unsaon";

/// A question without the words that say "with the Liyab library". Nothing where it has none, or where the library is what is asked about.
pub(super) fn taken_off(question: &str) -> Option<String> {
    if question.len() > 240 || question.contains(['`', '{', ';']) {
        return None;
    }
    let tokens: Vec<&str> = question.split_whitespace().collect();
    let words: Vec<String> = tokens.iter().map(|token| bare(token)).collect();
    let (from, to, with) = phrase_in(&words)?;
    // A mark at the end of the phrase belongs to the question.
    let mark: String = tokens[to - 1].chars().rev().take_while(|letter| matches!(letter, '?' | '!' | '.')).collect();
    let mut rest: Vec<&str> = tokens[..from].iter().chain(&tokens[to..]).copied().collect();
    // "Code for a servo, using the Liyab library": the comma before it goes with it.
    if let Some(last) = from.checked_sub(1).and_then(|at| rest.get_mut(at)) {
        *last = last.trim_end_matches([',', ':', '-']);
    }
    let rest = format!("{}{}", rest.join(" ").trim(), mark);
    let left = plain(&rest);
    let says = |list: &str| left.iter().any(|word| is_in(word, list));
    if left.iter().all(|word| is_in(word, SAYS_NOTHING)) {
        return None;
    }
    // "Can I upload Arduino code with Liyab" asks what Liyab can do, and not how a program is written.
    let names_the_library = words[from..to].iter().any(|word| is_in(word, LIBRARY));
    let asks_whether = !names_the_library && matches!(words[0].as_str(), "can" | "could" | "may") && words.get(1).is_some_and(|word| matches!(word.as_str(), "i" | "we" | "one"));
    if asks_whether {
        return None;
    }
    let asks_about = words.first().is_some_and(|word| is_in(word, ABOUT_IT)) && !says(CODE);
    // "How many words does the library have" begins with how, and asks about it as well.
    let counts = words.windows(2).any(|pair| pair[0] == "how" && matches!(pair[1].as_str(), "many" | "much" | "big" | "old"));
    // "The Liyab library for the servo": with no word for "with", it has to be plain that a program is wanted.
    let is_plain = with || says(CODE) || (is_asked_for(&left) && parts().named_in(&left).is_some());
    (!asks_about && !counts && is_plain).then_some(rest)
}

/// "How to", "can you make", "paano": somebody wants a thing done.
fn is_asked_for(words: &[String]) -> bool {
    const MAKES: &str = "make makes making write create build give show teach control run drive use move turn read get paano pano unsaon";
    words.first().is_some_and(|word| matches!(word.as_str(), "how" | "can" | "could" | "paano" | "pano" | "unsaon" | "i" | "help" | "please") || is_in(word, MAKES))
}

/// A word without the marks round it, in small letters: "Liyab's" is "liyabs".
fn bare(token: &str) -> String {
    token.to_lowercase().chars().filter(|letter| letter.is_alphanumeric()).collect()
}

/// Where the words "using the Liyab library" stand, as a range of words, and whether they begin with a word for "with".
fn phrase_in(words: &[String]) -> Option<(usize, usize, bool)> {
    (0..words.len()).find_map(|from| {
        let skip = |mut at: usize, list: &str| {
            while words.get(at).is_some_and(|word| is_in(word, list)) {
                at += 1;
            }
            at
        };
        let one = |at: usize, list: &str| words.get(at).is_some_and(|word| is_in(word, list));
        let with = one(from, WITH);
        let has_a_head = with || one(from, IN);
        // "How do I use the Liyab library" has it for its thing, and nothing is made with it.
        let is_the_deed = words[from] == "use" && from > 0 && !matches!(words[from - 1].as_str(), "and" | "but" | "to");
        if is_the_deed {
            return None;
        }
        let head = if has_a_head { from + 1 } else { from };
        let at = skip(head, ARTICLES);
        // "Using the library" says it as well, and "in the library" does not.
        if with && one(at, LIBRARY) && !one(at + 1, "of ng from for sa") {
            return Some((from, skip(at + 1, "of from"), true)).filter(|(_, to, _)| *to == at + 1);
        }
        // "Using the library of Liyab".
        if one(at, LIBRARY) && one(at + 1, "of ng from sa in") {
            let maker = skip(at + 2, ARTICLES);
            if one(maker, ITS_MAKER) {
                return Some((from, skip(maker + 1, BESIDE_IT), with));
            }
        }
        if !one(at, ITS_MAKER) {
            return None;
        }
        let library = skip(at + 1, BESIDE_IT);
        if one(library, LIBRARY) {
            return Some((from, library + 1, with));
        }
        // "Using Liyab" and "in Liyab IDE": without the word for the library it has to have its head.
        (with && words[from] != "use").then_some((from, library, true))
    })
}

/// Words that point to what was spoken of before, or add to it: "add a buzzer to the code", "the same with a servo".
const GOES_ON: &str = "it its that thats this these those them they same instead also too add added adding both another other again more now but then yung ito iyan yan kini kana";

/// Whether a question names its own part and asks for the wires or the code of it, and points to nothing that was said before. It stands by itself in
/// a talk then: "make me a servo motor code", asked second, had been read on from the question before, and came to a note without a line of code.
pub(super) fn stands_by_itself(read: &str, board: &Board) -> bool {
    let mut words = plain(read);
    // "Write a code that uses a BH1750": this "that" points to nothing.
    while let Some(at) = words.windows(2).position(|pair| pair[0] == "that" && is_in(&pair[1], "use uses read reads show shows control controls can will turn turns make makes blink blinks")) {
        words.remove(at);
    }
    let names_its_own = || [wires::answer, pairs::with_code, wires::of_the_part].into_iter().any(|answers| answers(read, board).is_some());
    // "Give me an example with leds", behind a question about state machines: it is an example of that.
    let is_an_example_of_it = words.windows(2).any(|pair| is_in(&pair[0], "example examples sample samples") && is_in(&pair[1], "with using on"));
    // "With a button", behind "blink an LED": a piece of a sentence wants the rest of it.
    let is_a_piece = words.first().is_some_and(|word| is_in(word, "with without using on over by plus"));
    !is_an_example_of_it && !is_a_piece && !words.iter().any(|word| is_in(word, GOES_ON)) && names_its_own()
}

/// Whether lines are what is asked for. They stand above everything else then: the owner asked for the code of a servo, and it lay under the wires,
/// where he had to look for it.
pub(super) fn asks_for_code(read: &str) -> bool {
    let words = plain(read);
    words.iter().any(|word| is_in(word, CODE)) && !words.first().is_some_and(|word| is_in(word, "why is are was does did"))
}

/// "Teach me how to code a PIR sensor", "can I get a code of PIR sensor that works", "I have a PIR sensor and I want to program it": the same wish
/// in many ways, and it is read as one of them, "code for PIR sensor". Nothing, where anything else is said, or where it is as short already.
pub(super) fn in_short(question: &str) -> Option<String> {
    const ASKS: &str = "how do i we you can could should would will to teach tell show give get got me us a an the my please help need needs want wants like write make create build generate have has it its is that which works working run \
        runs simple basic easy full complete small some any one of for with and using use in on rust embedded esp32 arduino board microcontroller just so where start learn new trying try hey hi lia quick proper";
    let words = plain(question);
    let asks = words.iter().any(|word| is_in(word, CODE));
    // "Give me an example with leds" goes on from what was spoken of, and wants it with leds.
    let is_an_example_of_it = words.windows(2).any(|pair| is_in(&pair[0], "example examples sample samples") && is_in(&pair[1], "with using on"));
    if !asks || is_an_example_of_it || !(5..=20).contains(&words.len()) || question.contains(['`', '{', '(', '=', ';']) {
        return None;
    }
    let (part, rest, _) = parts().named_in(&words)?;
    let is_all = part.has_lines() && rest.iter().all(|word| is_in(word, ASKS) || is_in(word, CODE));
    // "LED with resistor" is one name, with its small word in the middle.
    let is_of_the_name = |word: &String| !is_in(word, ASKS) && !is_in(word, CODE);
    let (first, last) = (words.iter().position(is_of_the_name)?, words.iter().rposition(is_of_the_name)?);
    is_all.then(|| format!("code for {}", words[first..=last].join(" ")))
}

/// "What is the syntax for a servo", "the functions of the OLED library": the words of the library of that part, each with what it does.
pub(super) fn its_words(question: &str) -> Option<Answer> {
    const WORDS: &str = "syntax syntaxes function functions method methods command commands api keyword keywords";
    const AROUND: &str = "what whats is are the a an of for in to do does i can could you use using have has with how liyab library libraries rust sketch code all list show give me available there which tell \
        about its correct right proper exact";
    let words = plain(question);
    if question.len() > 120 || question.contains(['`', '{', '(', '=', ';']) || !words.iter().any(|word| is_in(word, WORDS)) {
        return None;
    }
    let (part, rest, _) = parts().named_in(&words)?;
    let library = KIT_LIBRARIES.iter().position(|library| part.is_of_the_library(library.word))?;
    rest.iter().all(|word| is_in(word, WORDS) || is_in(word, AROUND)).then(|| part_answer(library))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_program_is_written_with_is_taken_off() {
        for (asked, left) in [
            ("how do I code a servo motor using the liyab library", "how do I code a servo motor"),
            ("How to make a code for OLED using the Liyab library?", "How to make a code for OLED?"),
            ("how do i write a program for hc-sr04 with the liyab libraries", "how do i write a program for hc-sr04"),
            ("servo code using liyab library", "servo code"),
            ("using the liyab library, how do i code a servo", "how do i code a servo"),
            ("paano mag code ng servo gamit ang liyab library", "paano mag code ng servo"),
            ("full code for oled using the library of liyab", "full code for oled"),
            ("how to code dht11 with Liyab's library", "how to code dht11"),
            ("code for buzzer, using the liyab rust library", "code for buzzer"),
            ("liyab library servo example", "servo example"),
            ("how to use servo with the liyab library", "how to use servo"),
            ("example program of oled in the liyab library", "example program of oled"),
            ("how do i connect to wifi using the liyab library", "how do i connect to wifi"),
            ("what is the code for a servo using the liyab library", "what is the code for a servo"),
        ] {
            assert_eq!(taken_off(asked).as_deref(), Some(left), "{asked}");
        }
    }

    #[test]
    fn many_ways_to_ask_for_the_code_of_a_part_are_one() {
        for (asked, read) in [
            ("teach me how to code a pir sensor", Some("code for pir sensor")),
            ("can i get a code of hc-sr04 that works", Some("code for hc sr04")),
            ("i have a rotary encoder and i want to program it", Some("code for rotary encoder")),
            ("create a sketch for a servo", Some("code for servo")),
            ("i need a code for led with resistor please", Some("code for led with resistor")),
            // Two parts, a detail, and no word for code.
            ("write a code that uses a servo and a button", None),
            ("write me a code for a servo that turns to 90 degrees", None),
            ("how do I connect a pir sensor to my board", None),
            ("why does the code for my servo not work", None),
            ("give me an example with leds", None),
        ] {
            assert_eq!(in_short(asked).as_deref(), read, "{asked}");
        }
    }

    #[test]
    fn who_asks_about_the_library_is_left_alone() {
        for asked in [
            "which library do I use for the oled",
            "what is the liyab library",
            "how do I use the liyab library",
            "how to install the liyab library",
            "what is in the liyab library",
            "what can I make with the liyab library",
            "does the dht11 work with the liyab library",
            "is there a servo in the liyab library",
            "how many parts are in the liyab library",
            "servo library",
            "how to use the servo library",
            "how do I blink a light",
            "how do I add a library",
            "why is my servo not working with the liyab library",
            "can I upload Arduino code with Liyab",
            "can i program a pic with liyab",
        ] {
            assert_eq!(taken_off(asked), None, "{asked}");
        }
    }

    #[test]
    fn code_for_a_part_is_given_however_the_library_is_named() {
        for (asked, title) in [
            ("how do I code a servo motor using the liyab library", "Servo: wires and code"),
            ("how to make a code for OLED using the liyab library", "OLED display: wires and code"),
            ("give me an example of servo with liyab library", "Servo: wires and code"),
            ("how do i write a program for a buzzer with the liyab libraries", "Buzzer: wires and code"),
            ("paano mag code ng servo gamit ang liyab library", "Servo: wires and code"),
        ] {
            let board = boards::find("esp32-c3-supermini").unwrap();
            let reply = ask(asked, Context { board, source: "", help: None, problem: None, lesson: None });
            assert_eq!(reply.title, title, "{asked}");
            assert!(reply.put && !reply.more.is_empty() && !reply.wires.is_empty(), "{asked}: {reply:?}");
        }
    }

    #[test]
    fn who_asks_for_the_words_of_a_library_gets_them() {
        for (asked, title) in [
            ("what is the syntax for servo in liyab", "Servo"),
            ("list the functions of the oled library", "Oled"),
            ("methods of the keypad", "Keypad"),
        ] {
            let reply = its_words(asked).unwrap_or_else(|| panic!("{asked}: nothing"));
            assert!(reply.title.starts_with(title) && reply.title.ends_with("a Liyab library"), "{asked}: {}", reply.title);
        }
        for asked in ["what is a function", "how do i use a servo", "what is the syntax of a loop", "why does my servo function not work"] {
            assert!(its_words(asked).is_none(), "{asked}");
        }
    }

    #[test]
    fn code_asked_for_second_is_the_code_of_its_own_part() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let cx = Context { board, source: "", help: None, problem: None, lesson: None };
        let first = ask("how do I code a servo motor using the liyab library", cx);
        for (asked, title) in [
            ("make me a servo motor code", "Servo: wires and code"),
            ("code for dht11", "DHT11: wires and code"),
            ("show me oled example code", "OLED display: wires and code"),
            ("write a code that uses bh1750", "BH1750: wires and code"),
            ("how can i make a pir sensor work with liyab", "PIR sensor: wires and code"),
            ("paano mag code ng gy 521", "MPU6050: wires and code"),
        ] {
            let reply = ask_next(asked, cx, Some(&first));
            assert_eq!(reply.title, title, "{asked}");
            assert!(reply.goes_on_from.is_none(), "{asked}");
        }
        let both = ask_next("control servo with a potentiometer", cx, Some(&first));
        assert!(both.more.contains("Servo::new") && both.more.contains("analog("), "{}: {}", both.title, both.more);
        // And what points to it still goes on from it.
        let more = ask_next("how do I make it faster", cx, Some(&first));
        assert!(more.goes_on_from.is_some() || more.title.to_lowercase().contains("servo"), "{}", more.title);
    }
}
