//! Round 25: what each line of a few lines does, in words.
//!
//! "Explain the code", "what does the second line do": she shows lines all day long and could not say what one of them does.
//! The words of the Liyab libraries are told by their own source (`kit_guide.rs`), and the forms of Rust that a first
//! program is made of are told here. A line that none of this knows is left out, and where half of the lines would be left
//! out she does not try.

use super::*;
use crate::kit_guide::{self, Kind};

/// A line of a program, and what it does. The words begin with the line itself, between backticks.
pub(super) struct Told {
    /// Which line it is among those that are not empty, counted from one.
    pub number: usize,
    pub words: String,
}

/// The name of a thing a program makes, and which part of the libraries it is.
type Things = BTreeMap<String, &'static str>;

/// What the lines do, from the top. None where fewer than two thirds of them can be told.
pub(super) fn told(lines: &str) -> Option<Vec<Told>> {
    // What every sketch has from the start.
    let mut things: Things = [("board", "Board"), ("led", "Light"), ("button", "Button")]
        .into_iter()
        .map(|(name, part)| (name.to_string(), leaked(part)))
        .collect();
    let mut found = Vec::new();
    let mut silent = 0;
    for (at, line) in lines.lines().filter(|line| !line.trim().is_empty()).enumerate() {
        let (code, remark) = without_remark(line.trim());
        if code.is_empty() || code.chars().all(|letter| matches!(letter, '}' | ')' | ']' | ';' | ',' | '{' | '(')) {
            continue;
        }
        match of_a_line(code, remark, &mut things) {
            Some(words) => found.push(Told { number: at + 1, words }),
            None => silent += 1,
        }
    }
    (!found.is_empty() && found.len() >= 2 * silent).then_some(found)
}

/// The code of a line, and the remark behind it.
fn without_remark(line: &str) -> (&str, &str) {
    let mut in_text = false;
    let mut before = ' ';
    for (at, letter) in line.char_indices() {
        if letter == '"' && before != '\\' {
            in_text = !in_text;
        }
        if !in_text && line[at..].starts_with("//") {
            return (line[..at].trim_end(), line[at..].trim_start_matches('/').trim());
        }
        before = letter;
    }
    (line, "")
}

/// The first sentence of a text, without its full stop, and with a small letter where it begins with an ordinary word.
fn first_sentence(says: &str) -> String {
    let whole = says.split("\n\n").next().unwrap_or(says);
    let mut end = whole.len();
    for (at, _) in whole.match_indices(['.', ':']) {
        // "3.3 V" and "i.e." go on.
        if whole[at + 1..].starts_with(' ') || at + 1 == whole.len() {
            end = at;
            break;
        }
    }
    let sentence = whole[..end].trim();
    let first = sentence.split(' ').next().unwrap_or("");
    let is_ordinary = first.chars().skip(1).all(|letter| letter.is_lowercase() || letter == '\'');
    let mut letters = sentence.chars();
    match letters.next().filter(|_| is_ordinary) {
        Some(letter) => letter.to_lowercase().chain(letters).collect(),
        None => sentence.to_string(),
    }
}

/// A piece of a line, cut where it grows too long to be read in a sentence.
fn shown(code: &str) -> String {
    const MOST: usize = 44;
    let code = code.trim().trim_end_matches(['{', ';']).trim_end();
    if code.chars().count() <= MOST {
        return format!("`{code}`");
    }
    let end = code.char_indices().nth(MOST - 1).map_or(code.len(), |(at, _)| at);
    let end = code[..end].rfind([' ', ',', '(', '.']).filter(|at| *at > 12).unwrap_or(end);
    format!("`{}…`", code[..end].trim_end_matches(['(', ',', '.', ' ']))
}

/// The word of the libraries a call ends in: `servo.turn_to(90, 500)` is `turn_to` of a servo.
fn word_of(call: &str, things: &Things) -> Option<&'static kit_guide::Word> {
    let before = call.split('(').next()?.trim();
    let mut pieces: Vec<&str> = before.split("::").flat_map(|piece| piece.split('.')).map(str::trim).collect();
    let name = pieces.pop()?;
    let known = kit_guide::named(name);
    let owner = pieces.last().copied().unwrap_or("");
    let named = |word: &&'static kit_guide::Word| {
        let is_of = |part: &str| word.owner == part;
        things.get(owner).is_some_and(|part| is_of(part)) || is_of(owner) || kit_guide::handle(&word.owner).rsplit('.').next() == Some(owner)
    };
    let first = known.iter().copied().find(named);
    match first {
        Some(word) => Some(word),
        // A word that only one part has needs no name before it to be known. One without a part stands alone.
        None if known.len() == 1 && (known[0].owner.is_empty() == pieces.is_empty()) => Some(known[0]),
        None => None,
    }
}

/// What a line does. The things it makes are kept by their names.
fn of_a_line(code: &str, remark: &str, things: &mut Things) -> Option<String> {
    let line = shown(code);
    let with_remark = |words: String| if remark.is_empty() || remark.len() > 70 { words } else { format!("{words}: {remark}") };
    let done = |words: String| Some(format!("{}.", with_remark(words).trim_end_matches('.')));
    let bare = code.trim_end_matches(['{', ';', ',']).trim();
    if bare == "loop" {
        return done("`loop` does what stands in it again and again, for ever".to_string());
    }
    if bare == "break" || bare.starts_with("break ") {
        return done("`break` leaves the loop".to_string());
    }
    if bare == "continue" {
        return done("`continue` goes on with the next round".to_string());
    }
    if let Some(what) = bare.strip_prefix("return") {
        return done(if what.is_empty() { "`return` leaves the function".to_string() } else { format!("{line} leaves the function and gives that back") });
    }
    if bare.starts_with("use ") {
        return done(format!("{line} makes the words of a library known here"));
    }
    if let Some(rest) = bare.strip_prefix("for ") {
        return done(of_a_for(rest, &line));
    }
    if bare.starts_with("while let ") {
        return done(format!("{line} goes round for as long as there is such a value"));
    }
    if bare.starts_with("while ") {
        return done(format!("{line} goes round for as long as that is so"));
    }
    if bare.starts_with("if let Some(") {
        return done(format!("{line} goes on only where there is a value, and gives it that name"));
    }
    if bare.starts_with("if let Ok(") {
        return done(format!("{line} goes on only where it went well, and gives the result that name"));
    }
    if bare.starts_with("if ") {
        return done(format!("{line} does what follows only when that is so"));
    }
    if bare == "} else" || bare == "else" {
        return done("`else` is what is done otherwise".to_string());
    }
    if let Some(rest) = bare.strip_prefix("} else ").or_else(|| bare.strip_prefix("else ")).filter(|rest| rest.starts_with("if ")) {
        return done(format!("{} is asked where the one above was not so", shown(&format!("else {rest}"))));
    }
    if bare.starts_with("match ") {
        return done(format!("{line} looks which of the cases fits, and does only that one"));
    }
    if let Some((case, what)) = bare.split_once(" => ") {
        let case = shown(case);
        let what = shown(what);
        return done(if case == "`_`" { format!("{case} is every other case: then {what}") } else { format!("{case} is one of the cases: then {what}") });
    }
    if let Some(rest) = bare.strip_prefix("fn ").or_else(|| bare.strip_prefix("async fn ")) {
        let name = rest.split('(').next().unwrap_or(rest);
        return done(format!("`fn {name}` begins a function: its lines run where its name is called"));
    }
    if bare.starts_with("struct ") || bare.starts_with("enum ") {
        return done(format!("{line} begins a type of your own"));
    }
    if bare.starts_with("const ") || bare.starts_with("static ") {
        return done(format!("{line} is a value with a name, fixed before the program runs"));
    }
    if let Some(rest) = bare.strip_prefix("let ") {
        return of_a_let(rest, things).and_then(done);
    }
    of_a_statement(bare, &line, things).and_then(done)
}

/// `angle in [0, 45, 90]`, `_ in 0..3`, `step in (0..=50).step_by(5)`.
fn of_a_for(rest: &str, line: &str) -> String {
    let Some((name, over)) = rest.split_once(" in ") else {
        return format!("{line} goes round once for each");
    };
    let is_a_number = |text: &str| !text.is_empty() && text.bytes().all(|digit| digit.is_ascii_digit() || digit == b'_');
    let range = over.trim_start_matches('(').split(')').next().unwrap_or(over);
    if let Some((from, to)) = range.split_once("..") {
        let (to, takes_the_last) = to.strip_prefix('=').map_or((to, false), |to| (to, true));
        let from = if from.is_empty() { "0" } else { from.trim() };
        if name.trim() == "_" && from == "0" && !takes_the_last && is_a_number(to) {
            return format!("{line} does what stands in it {to} times");
        }
        let end = if takes_the_last { format!("up to {to}, and {to} as well") } else { format!("up to {to}, but not {to} itself") };
        return format!("{line} goes round once for each number from {from} {end}");
    }
    if over.starts_with('[') {
        return format!("{line} takes each of these in turn, and calls it {}", name.trim());
    }
    format!("{line} goes round once for each of them")
}

/// `mut servo = Servo::new(board.pin(PIN_A))`, `value = knob.kilo()`.
fn of_a_let(rest: &str, things: &mut Things) -> Option<String> {
    let (is_mut, rest) = rest.strip_prefix("mut ").map_or((false, rest), |rest| (true, rest));
    let (name, value) = rest.split_once('=').map_or((rest, ""), |(name, value)| (name, value));
    let name = name.split(':').next().unwrap_or(name).trim();
    let value = value.trim();
    let begins = format!("`let {}{name}`", if is_mut { "mut " } else { "" });
    let may_change = if is_mut { ". mut says that it may change" } else { "" };
    if value.is_empty() || name.contains(['(', '{', '[']) {
        return Some(format!("{begins} gives what comes from the right side a name"));
    }
    let word = word_of(value, things);
    if let Some(word) = word {
        // What `Servo::new` makes is a servo, and what `board.analog` gives is told by the source.
        let part = kit_guide::part(&word.owner).filter(|_| word.kind == Kind::Makes);
        if let Some(part) = part {
            things.insert(name.to_string(), leaked(&part.name));
            return Some(format!("{begins} makes a {}, and calls it {name}: {}{may_change}", part.name, first_sentence(&part.says)));
        }
        if let Some(gives) = gives(word) {
            things.insert(name.to_string(), gives);
        }
        return Some(format!("{begins} keeps what `{}` gives: {}", word.name, first_sentence(&word.says)));
    }
    let is_plain = |value: &str| {
        let value = value.trim_start_matches('-');
        value.bytes().next().is_some_and(|first| first.is_ascii_digit()) && value.bytes().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, b'_' | b'.'))
    };
    if is_plain(value) || matches!(value, "true" | "false") {
        let verb = if is_mut { "begins at" } else { "is" };
        return Some(format!("{begins} is a value called {name} that {verb} {value}{may_change}"));
    }
    if value.starts_with('[') {
        return Some(format!("{begins} is a row of values called {name}{may_change}"));
    }
    if value.starts_with('"') {
        return Some(format!("{begins} is a text called {name}{may_change}"));
    }
    if value.starts_with("if ") || value.starts_with("match ") {
        return Some(format!("{begins} takes one value or another, by what is so"));
    }
    (!value.is_empty()).then(|| format!("{begins} works out {} and calls it {name}{may_change}", shown(value)))
}

/// What a word gives back, when that is a part of the libraries: `board.analog(pin) -> Analog`.
fn gives(word: &kit_guide::Word) -> Option<&'static str> {
    let given = word.written.rsplit_once("-> ")?.1;
    let given = given.trim_start_matches("Option<").trim_end_matches('>').trim_start_matches('&').trim();
    kit_guide::part(given).map(|part| part.name.as_str())
}

/// The name of a part lives as long as the program, since the guide does.
fn leaked(name: &str) -> &'static str {
    kit_guide::part(name).map_or("", |part| part.name.as_str())
}

/// `servo.turn_to(angle, 600)`, `count += 1`, `println!("{}", count)`.
fn of_a_statement(code: &str, line: &str, things: &Things) -> Option<String> {
    for (sign, does) in [(" += ", "adds"), (" -= ", "takes"), (" *= ", "takes"), (" /= ", "divides")] {
        if let Some((name, by)) = code.split_once(sign) {
            let (name, by) = (name.trim(), by.trim());
            return Some(match sign {
                " += " => format!("{line} {does} {by} to {name}"),
                " -= " => format!("{line} {does} {by} away from {name}"),
                " *= " => format!("{line} {does} {name} {by} times"),
                _ => format!("{line} {does} {name} by {by}"),
            });
        }
    }
    if code.starts_with("println!") || code.starts_with("print!") {
        return Some(format!("{line} writes a line to the Serial tab"));
    }
    if code.starts_with("write!") || code.contains(" write!(") {
        return Some(format!("{line} writes a text with its values put in"));
    }
    if let Some(time) = code.strip_prefix("wait_ms(").and_then(|rest| rest.strip_suffix(')')) {
        let is_a_number = time.bytes().all(|digit| digit.is_ascii_digit() || digit == b'_');
        return Some(if is_a_number { format!("{line} waits {time} milliseconds") } else { format!("{line} waits as many milliseconds as {time} says") });
    }
    let call = code.trim_start_matches("let _ = ");
    if let Some(word) = word_of(call, things).filter(|_| call.contains('(')) {
        return Some(format!("{line} {}", first_sentence(&word.says)));
    }
    if let Some((name, value)) = code.split_once(" = ").filter(|(name, _)| !name.contains(' ') && !name.contains('"')) {
        return Some(format!("{line} gives {name} a new value: {}", shown(value)));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(lines: &str) -> Vec<String> {
        told(lines).unwrap_or_default().into_iter().map(|one| format!("{} {}", one.number, one.words)).collect()
    }

    #[test]
    fn a_program_is_told_line_by_line() {
        let lines = "let mut servo = Servo::new(board.pin(PIN_A));\nloop {\n    for angle in [0, 90, 180] {\n        servo.turn_to(angle, 600);\n    }\n    wait_ms(500);\n}";
        let told = all(lines);
        assert_eq!(told.len(), 5, "{told:#?}");
        assert!(told[0].starts_with("1 `let mut servo` makes a Servo, and calls it servo: "), "{}", told[0]);
        assert_eq!(told[1], "2 `loop` does what stands in it again and again, for ever.");
        assert_eq!(told[2], "3 `for angle in [0, 90, 180]` takes each of these in turn, and calls it angle.");
        assert!(told[3].starts_with("4 `servo.turn_to(angle, 600)` turns to an angle"), "{}", told[3]);
        assert_eq!(told[4], "6 `wait_ms(500)` waits 500 milliseconds.");
    }

    #[test]
    fn a_remark_and_a_count_are_told() {
        let told = all("let mut count = 0;\nlet bright = ldr.kilo();  // 0 in the dark, 1000 in full light\nif bright < 300 {\n    count += 1;\n} else {\n    count = 0;\n}\nprintln!(\"{} // {}\", count, bright);");
        assert_eq!(told[0], "1 `let mut count` is a value called count that begins at 0. mut says that it may change.");
        assert!(told[1].ends_with(": 0 in the dark, 1000 in full light."), "{}", told[1]);
        assert_eq!(told[2], "3 `if bright < 300` does what follows only when that is so.");
        assert_eq!(told[3], "4 `count += 1` adds 1 to count.");
        assert_eq!(told[4], "5 `else` is what is done otherwise.");
        assert_eq!(told[5], "6 `count = 0` gives count a new value: `0`.");
        assert_eq!(told[6], "8 `println!(\"{} // {}\", count, bright)` writes a line to the Serial tab.");
    }

    #[test]
    fn a_range_is_told_with_its_ends() {
        assert_eq!(all("for _ in 0..3 {"), ["1 `for _ in 0..3` does what stands in it 3 times."]);
        assert_eq!(all("for n in 1..=5 {"), ["1 `for n in 1..=5` goes round once for each number from 1 up to 5, and 5 as well."]);
        assert_eq!(all("for n in (0..50).step_by(5) {"), ["1 `for n in (0..50).step_by(5)` goes round once for each number from 0 up to 50, but not 50 itself."]);
    }

    /// The lines that can be put into a sketch are the ones a student asks about. Nearly all of them can be told.
    #[test]
    fn the_lines_of_nearly_every_recipe_can_be_told() {
        let mut lost = Vec::new();
        let recipes = || answers::all().iter().filter(|note| note.put);
        for note in recipes() {
            match told(&note.more) {
                Some(found) => {
                    for one in &found {
                        assert!(one.words.starts_with('`') && one.words.ends_with('.'), "{}: {}", note.id, one.words);
                        assert!(!one.words.contains("..") || one.words.contains("`"), "{}: {}", note.id, one.words);
                    }
                }
                None => lost.push(note.id.as_str()),
            }
        }
        assert!(lost.len() * 20 <= recipes().count(), "{} cannot be told: {lost:?}", lost.len());
    }
}
