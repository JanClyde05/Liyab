//! A word that is typed to the board: "turn on the light when i type on", "send a command to blink the led", "type the letter
//! a to start the motor". The word stands in the program, and its opposite beside it where there is one.
//!
//! Round 24, 27 December 2026. That any line comes at all is a cause like the others and stands in `wishes.toml`.

use super::*;

pub(super) struct Command {
    /// What is typed. Without one she takes the word that fits what it does.
    word: Option<String>,
    deed: Deed,
}

const TYPES: &str = "type types typed typing send sends enter enters write writes";
const WHO: &str = "i you we user users someone somebody he she they";
const KEYS: &str = "letter word text key number character command";
/// Behind the word: where it is typed.
const THERE: &str = "in on into over from through via by with the my a serial monitor computer laptop pc console terminal keyboard usb port tab";
/// These say that something is typed, and not what.
const NO_WORD: &str = "something anything stuff things text data message messages command commands input line lines it key keys letter letters number numbers character word words the a an my to in on_the
    and then when serial computer keyboard value values";

/// The word behind "type", and how many words that takes: "i type the letter a in the serial monitor".
fn typed_in(words: &[String]) -> Option<(String, usize)> {
    let mut at = words.iter().take_while(|word| is_in(word, WHO)).count();
    if !words.get(at).is_some_and(|word| is_in(word, TYPES)) {
        return None;
    }
    // "When i enter the room" is about a door.
    let may_be_a_door = is_in(&words[at], "enter enters");
    at += 1;
    // "The letter a": behind such a word an "a" is the letter itself, and no article.
    let has_an_article = words.get(at).is_some_and(|word| is_in(word, "the a an"));
    let key_at = at + usize::from(has_an_article);
    let names_a_key = words.get(key_at).is_some_and(|word| is_in(word, KEYS));
    at = if names_a_key { key_at + 1 } else { key_at };
    let word = words.get(at)?;
    let is_a_letter = names_a_key && word.len() == 1;
    let is_a_word = word.len() <= 12 && word.chars().all(char::is_alphanumeric) && (is_a_letter || !is_in(word, NO_WORD));
    // "When I type on the keyboard" says where, and not what.
    let says_where = is_in(word, "on in") && words.get(at + 1).is_some_and(|next| is_in(next, THERE));
    if !is_a_word || says_where || (may_be_a_door && !names_a_key && opposite(word).is_none()) {
        return None;
    }
    at += 1;
    at += words[at..].iter().take_while(|word| is_in(word, THERE)).count();
    Some((word.clone(), at))
}

/// "Wait for me to type start": the word that has to come, and nothing said beside it.
pub(super) fn word_awaited(words: &[String]) -> Option<String> {
    let from = words.iter().take_while(|word| is_in(word, "for until to me the a") || is_in(word, WHO)).count();
    let rest: Vec<String> = words[from..].iter().filter(|word| *word != "to").cloned().collect();
    typed_in(&rest).filter(|(_, long)| rest[*long..].iter().all(|word| is_in(word, ASK))).map(|(word, _)| word)
}

/// "The serial input is 1", "it receives go".
fn received_in(words: &[String]) -> Option<(String, usize)> {
    let is_heard = has("serial input", words) && has("is equals gets receives reads", words);
    let from = words.iter().position(|word| is_in(word, "is equals receives gets reads"))?;
    let word = words.get(from + 1)?;
    let is_known = words[..from].iter().all(|word| is_in(word, "the a serial input text line command monitor message port it"));
    (is_heard && is_known && word.len() <= 12 && !is_in(word, NO_WORD)).then(|| (word.clone(), from + 2))
}

pub(super) fn command_in(question: &str) -> Option<Command> {
    if question.len() > 140 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let words = words_in(question);
    let is_no_order = has(REFUSED, &words) || words.first().is_some_and(|first| is_in(first, "is are will was has my why how"));
    if words.len() > 20 || is_no_order || has("while every until till startup phone web page wifi bluetooth remote", &words) {
        return None;
    }
    let deed_of_it = |words: &[String]| deeds_in(words, false).filter(|deeds| deeds.len() == 1).and_then(|deeds| deeds.into_iter().next());
    // "Turn on the led when i type on", and the other way round.
    if let Some(at) = words.iter().position(|word| word == "when") {
        let (before, behind) = (&words[..at], &words[at + 1..]);
        let (word, long) = typed_in(behind).or_else(|| received_in(behind))?;
        let rest = &behind[long..];
        let deed_words = if before.iter().all(|word| is_in(word, ASK)) { rest } else if rest.is_empty() { before } else { return None };
        return deed_of_it(deed_words).map(|deed| Command { word: Some(word), deed });
    }
    // "Type the letter a to turn off."
    let from = words.iter().take_while(|word| is_in(word, ASK) && !is_in(word, "to")).count();
    let rest = &words[from..];
    if let Some((word, long)) = typed_in(rest).filter(|(_, long)| rest.get(*long).is_some_and(|word| word == "to")) {
        if !is_in(&word, "command commands signal") {
            return deed_of_it(&rest[long + 1..]).map(|deed| Command { word: Some(word), deed });
        }
    }
    // "Send a command to turn on the led", "send the command blink".
    let at = words.iter().position(|word| is_in(word, "command commands"))?;
    let leads_there = words[..at].iter().all(|word| is_in(word, ASK) || is_in(word, "send sends type types enter use using serial"));
    let deed_words: Vec<String> = words[at + 1..].iter().skip_while(|word| is_in(word, "to that")).cloned().collect();
    (leads_there && has("send sends type types enter", &words)).then_some(())?;
    deed_of_it(&deed_words).map(|deed| Command { word: None, deed })
}

/// The word that fits what it does, where nobody says one.
fn word_for(deed: &Deed) -> String {
    match (&deed.thing, deed.act) {
        (Thing::Blink { .. } | Thing::Strip { blinks: Some(_), .. }, _) => "blink".into(),
        (Thing::Buzzer, _) => "beep".into(),
        (Thing::Tune, _) => "play".into(),
        (Thing::Restart, _) => "restart".into(),
        (Thing::Color { at }, _) => pieces().color[*at].name.split(' ').next().unwrap_or("color").into(),
        (Thing::Servo { opens, .. }, act) if !opens.starts_with("servo") => if act == Act::Off { "close" } else { "open" }.into(),
        (_, Act::Off) => "off".into(),
        (_, Act::Toggle) => "change".into(),
        (_, Act::On | Act::Both) => "on".into(),
        _ => "go".into(),
    }
}

fn opposite(word: &str) -> Option<&'static str> {
    const PAIRS: [(&str, &str); 7] = [("on", "off"), ("1", "0"), ("high", "low"), ("start", "stop"), ("open", "close"), ("yes", "no"), ("go", "stop")];
    PAIRS.iter().find_map(|(one, other)| if word == *one { Some(*other) } else if word == *other { Some(*one) } else { None })
}

pub(super) fn command_made(command: &Command, draft: &mut Draft) -> Option<Made> {
    let Command { word, deed } = command;
    // A text on a display and a slow fade take their time, and have a program of their own. And a strip that a word switches
    // to and fro has to keep in mind whether it is on.
    if matches!(deed.thing, Thing::Shown { .. } | Thing::Fade { .. } | Thing::Print) || (matches!(deed.thing, Thing::Strip { .. }) && deed.act == Act::Toggle) {
        return None;
    }
    let word = word.clone().unwrap_or_else(|| word_for(deed));
    let lines = lines_of(deed, &Times::default(), "", draft);
    let (does, undoes) = match deed.act {
        Act::Off => (&lines.off, &lines.on),
        Act::Toggle if !lines.toggle.is_empty() => (&lines.toggle, &String::new()),
        _ => (&lines.on, &lines.off),
    };
    let does = does.clone();
    let mut choice = format!("if line.is(\"{word}\") {{\n{}}}", moved_in(&does, 1));
    let back = opposite(&word).filter(|_| !undoes.is_empty());
    if let Some(back) = back {
        choice.push_str(&format!(" else if line.is(\"{back}\") {{\n{}}}", moved_in(undoes, 1)));
        draft.say(&format!("Type {word} or {back} in the Serial tab and press Enter. Large and small letters are the same to it."));
    } else {
        draft.say(&format!("Type {word} in the Serial tab and press Enter. Large and small letters are the same to it."));
    }
    let round = joined(&[format!("if let Some(line) = heard() {{\n{}}}", moved_in(&choice, 1)), wait(10)]);
    let mut code = draft.setup.clone();
    code.push(format!("loop {{\n{}}}", moved_in(&round, 1)));
    let said = if deed.act == Act::Toggle { lines.said.replace(" goes on", " goes on or off").replace(" runs", " starts or stops") } else { lines.said };
    Some(Made { title: format!("When you type {word}, {said}"), voice: "wish-moment", code: code.join("\n"), lesson: "the-board-listens" })
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    [
        "turn on the light when i type on",
        "if i type start turn on the motor",
        "type the letter a to turn off the led",
        "send a command to blink the led",
        "send a command to beep",
        "send a command to open the door",
        "send a command to toggle the relay",
        "restart the board when the serial input is 1",
    ]
    .into_iter()
    .filter_map(|wish| Some((wish.to_string(), command_made(&command_in(wish)?, &mut Draft::on(on))?.code)))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<Answer> {
        answer(question, boards::find("esp32-c3-supermini").unwrap())
    }

    #[test]
    fn a_word_that_is_typed_stands_in_the_program() {
        for (question, title, piece) in [
            ("turn on the light when i type on", "When you type on, the light goes on", "if line.is(\"on\") {\n            board.led.on();\n        } else if line.is(\"off\") {\n            board.led.off();"),
            ("turn on the light when i send high", "When you type high, the light goes on", "else if line.is(\"low\")"),
            ("if i type start turn on the motor", "When you type start, the motor runs", "motor.high();"),
            ("type the letter a to turn off the led", "When you type a, the light goes off", "if line.is(\"a\") {\n            board.led.off();"),
            ("send a command to blink the led", "When you type blink, the light blinks", "if line.is(\"blink\") {"),
            ("send command to turn on the led", "When you type on, the light goes on", "if let Some(line) = heard() {"),
            ("send command to turn relay on", "When you type on, the relay goes on", "relay.high();"),
            ("send the command turn on the red led", "When you type on, the LED goes on", "lamp.on();"),
            ("restart the board when the serial input is 1", "When you type 1, the board restarts", "restart();"),
            ("turn on the light when i enter the letter x", "When you type x, the light goes on", "if line.is(\"x\") {"),
            // These two are no typing.
            ("blink the led when i enter the room", "When somebody moves, the light blinks", "motion.is_high()"),
            ("play a soft click when input high", "When the pin is high, it beeps", "buzzer.beep();"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
        }
        for question in ["how do i send a command to the board", "what happens when i type on"] {
            assert!(on(question).is_none(), "{question}: {}", on(question).unwrap().title);
        }
        // Any line at all is a cause like the others.
        assert_eq!(on("blink the led when i type something").unwrap().title, "When a line comes from the computer, the light blinks");
    }
}
