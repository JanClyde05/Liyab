//! What could be written at a place of a sketch: the words the editor offers as a
//! student types.
//!
//! Nobody knows the words of a library on the first day. After `board.led.` the editor
//! shows what a light can be told and asked, each with the sentence its source has over
//! it. A word begun alone is offered the names made in the sketch, the words of the
//! libraries, the words of Rust and a few whole shapes, such as a loop with its brackets.
//! A word that is nothing here but is close to one that is, or that means one, is offered
//! that one: `togle` is offered `toggle`, and `millis`, the word of the Arduino IDE, is
//! offered `milsec`. The owner typed `color()` on 15 December 2026, when the word was
//! `colour`, and nothing told him. Since that afternoon the word is `color`, as he
//! writes it, and it is whoever types `colour` that is offered the other.
//!
//! Nothing is guessed. What is offered is what the libraries and the sketch hold, read
//! from their source (`peek`, `kit_guide`), and the shapes written out below.

use crate::edit::{self, Region};
use crate::kit_guide;
use crate::peek::{self, Index, Place};
use crate::plain;

/// What a word that is offered is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A function of a part, asked of one that exists: `toggle`.
    Does,
    /// A value a part holds: `led`.
    Holds,
    /// A function that makes a part, or one of the things it can be: `new`.
    Makes,
    /// A function that stands alone, or a macro: `wait_ms`, `println!`.
    Alone,
    /// A part: `Servo`.
    Part,
    /// A fixed value: `PIN_A`.
    Fixed,
    /// A name made in the sketch.
    Name,
    /// A word of Rust: `mut`.
    Word,
    /// A whole shape of Rust, with its brackets: a loop, an `if`.
    Shape,
}

/// One word that is offered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub kind: Kind,
    pub name: String,
    /// As a sketch writes it: `light.color(red: u8, green: u8, blue: u8)`.
    pub written: String,
    /// What it does, in the first sentence its source has over it.
    pub says: String,
    /// What is put in for it. A line break in it is a new line of the sketch.
    pub put: String,
    /// How far into what is put in the cursor is left, in bytes.
    pub cursor: usize,
    /// It does not begin with what was typed, but is close to it.
    pub near: bool,
}

/// The words offered at a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggested {
    /// Where the word that is being typed begins and ends, in bytes of the sketch.
    pub from: usize,
    pub to: usize,
    /// Whose words they are, when they are those of a part: `Light`.
    pub of: String,
    pub items: Vec<Suggestion>,
}

/// The words of Rust that are offered. Not all of them: the ones a sketch is written with.
const WORDS: &[(&str, &str)] = &[
    ("let", "Makes a name for a value."),
    ("mut", "After let: the value may be changed later."),
    ("const", "A fixed value with a name, known when the program is built."),
    ("static", "A value that lives as long as the program."),
    ("fn", "Begins a function."),
    ("return", "Gives a value back from a function before its end."),
    ("if", "Runs a block when its condition is true."),
    ("else", "The block that runs when the condition of an if is not true."),
    ("loop", "Runs a block again and again, for ever or until break."),
    ("while", "Runs a block for as long as its condition is true."),
    ("for", "Runs a block once for each of a row of values."),
    ("in", "Between the name and the row of values of a for."),
    ("break", "Leaves the loop it is in."),
    ("continue", "Goes on with the next round of the loop."),
    ("match", "Chooses among several cases by the value it is given."),
    ("struct", "A part of your own: several values under one name."),
    ("enum", "A value that is one of several named things."),
    ("impl", "The functions of a part."),
    ("use", "Brings a name in from a library."),
    ("true", "Yes, as a value."),
    ("false", "No, as a value."),
    ("u8", "A whole number from 0 to 255."),
    ("u16", "A whole number from 0 to 65535."),
    ("u32", "A whole number from 0 to about four thousand million."),
    ("i32", "A whole number that can be below zero."),
    ("f32", "A number with a fraction."),
    ("bool", "True or false."),
    ("usize", "A whole number as large as the chip counts in: for places in a list."),
];

/// The whole shapes that are offered: what is put in, with `|` where the cursor is left.
const SHAPES: &[(&str, &str, &str, &str)] = &[
    ("loop", "loop { ... }", "A loop with its brackets: what is inside runs again and again.", "loop {\n    |\n}"),
    ("if", "if condition { ... }", "An if with its brackets: what is inside runs when the condition is true.", "if | {\n    \n}"),
    ("if", "if condition { ... } else { ... }", "An if with its else: one block or the other runs.", "if | {\n    \n} else {\n    \n}"),
    ("for", "for i in 0..10 { ... }", "A loop that runs ten times, with i counting from 0 to 9.", "for i in 0..|10 {\n    \n}"),
    ("while", "while condition { ... }", "A loop that runs for as long as its condition is true.", "while | {\n    \n}"),
    ("fn", "fn name() { ... }", "A function of your own, to be called by its name.", "fn |name() {\n    \n}"),
    ("match", "match value { ... }", "A match with one case for everything else.", "match | {\n    _ => {}\n}"),
    ("let", "let mut name = 0;", "A name for a value that may change.", "let mut |name = 0;"),
    ("const", "const NAME: u32 = 0;", "A fixed value with a name, written above main.", "const |NAME: u32 = 0;"),
    ("println", "println!(\"...\")", "Writes a line to the serial monitor.", "println!(\"|\");"),
];

/// Words a student brings from elsewhere, and what the libraries call the same thing:
/// a word as Britain writes it, a word of the Arduino IDE, and the words the libraries
/// used in earlier builds. Old kit words still build but are not offered any more.
const ELSEWHERE: &[(&str, &str)] = &[
    ("colour", "color"),
    ("centre", "center"),
    ("metre", "meter"),
    ("grey", "gray"),
    ("initialise", "initialize"),
    ("neighbour", "neighbor"),
    ("millis", "milsec"),
    ("micros", "microsec"),
    ("micsec", "microsec"),
    ("per_mille", "kilo"),
    ("per_thousand", "kilo"),
    ("as_f32", "dec"),
    ("as_decimal", "dec"),
    ("milliamperes", "milAmps"),
    ("milliamps", "milAmps"),
    ("millivolts", "milVolts"),
    ("delay", "wait_ms"),
];

/// Whether a word is what the same thing is called elsewhere, or was called here before:
/// `colour`, `millis`, `delay`.
pub fn from_elsewhere(typed: &str) -> bool {
    ELSEWHERE.iter().any(|(elsewhere, _)| typed.eq_ignore_ascii_case(elsewhere))
}

/// The word of the libraries that was most likely meant by one that is not theirs: the
/// same thing as it is called elsewhere, or a word a slip of a key away. `colour` gives
/// `color`, `millis` gives `milsec`, and `togle` gives `toggle`. A word that is theirs
/// gives nothing: nothing else is meant.
pub fn meant(typed: &str) -> Option<&'static str> {
    let lower = typed.to_ascii_lowercase();
    let names = || {
        kit_guide::parts()
            .iter()
            .flat_map(|part| part.words.iter())
            .map(|word| word.name.as_str())
    };
    if lower.len() < 4 || names().any(|name| name == typed) {
        return None;
    }
    // Rust cares about capitals, even in the middle of a unit such as milAmps.
    if let Some(name) = names().find(|name| name.eq_ignore_ascii_case(typed)) {
        return Some(name);
    }
    let theirs = ELSEWHERE
        .iter()
        .find(|(elsewhere, _)| lower.contains(elsewhere))
        .map(|(elsewhere, here)| lower.replace(elsewhere, &here.to_ascii_lowercase()));
    if let Some(name) = theirs.and_then(|theirs| names().find(|name| name.eq_ignore_ascii_case(&theirs))) {
        return Some(name);
    }
    let allowed = if lower.len() >= 7 { 2 } else { 1 };
    names()
        .map(|name| (slips(&lower, &name.to_ascii_lowercase()), name))
        .filter(|(slips, _)| *slips <= allowed)
        .min_by_key(|(slips, name)| (*slips, name.len().abs_diff(lower.len())))
        .map(|(_, name)| name)
}

/// How many letters have to be changed, added or taken out to make one word of another,
/// up to three. Two neighbours that changed places, as in `shwo`, are one slip and not two:
/// the fingers were quick in the wrong order once.
pub(crate) fn slips(one: &str, other: &str) -> usize {
    let (one, other): (Vec<char>, Vec<char>) = (one.chars().collect(), other.chars().collect());
    if one.len().abs_diff(other.len()) > 2 {
        return 3;
    }
    let mut two_above = vec![0; other.len() + 1];
    let mut above: Vec<usize> = (0..=other.len()).collect();
    let mut row = vec![0; other.len() + 1];
    for (i, letter) in one.iter().enumerate() {
        row[0] = i + 1;
        for (j, against) in other.iter().enumerate() {
            let changed = above[j] + usize::from(letter != against);
            row[j + 1] = changed.min(above[j + 1] + 1).min(row[j] + 1);
            if i > 0 && j > 0 && *letter == other[j - 1] && one[i - 1] == *against {
                row[j + 1] = row[j + 1].min(two_above[j - 1] + 1);
            }
        }
        std::mem::swap(&mut two_above, &mut above);
        std::mem::swap(&mut above, &mut row);
    }
    above[other.len()].min(3)
}

/// The first sentence of what is written over a thing.
fn first_sentence(says: &str) -> String {
    let first = says.split("\n\n").next().unwrap_or("");
    match first.find(". ") {
        Some(at) => first[..=at].to_string(),
        None => first.to_string(),
    }
}

/// What is put in for a word that is called, and where the cursor is left: inside its
/// brackets when it is handed something, and after them when it is not.
fn call(name: &str, written: &str) -> (String, usize) {
    match written.find('(') {
        Some(open) if written[open..].starts_with("()") => (format!("{name}()"), name.len() + 2),
        Some(_) => (format!("{name}()"), name.len() + 1),
        None => (name.to_string(), name.len()),
    }
}

fn of_the_kit(word: &kit_guide::Word) -> Suggestion {
    let kind = match word.kind {
        kit_guide::Kind::Does => Kind::Does,
        kit_guide::Kind::Holds => Kind::Holds,
        kit_guide::Kind::Makes | kit_guide::Kind::OneOf => Kind::Makes,
        kit_guide::Kind::Alone => Kind::Alone,
    };
    let (put, cursor) = match (word.kind, word.name.strip_suffix('!')) {
        // A macro is written with its mark, and takes its words in quotes.
        (_, Some(bare)) => (format!("{bare}!(\"\")"), bare.len() + 3),
        (kit_guide::Kind::Holds | kit_guide::Kind::OneOf, _) => (word.name.clone(), word.name.len()),
        _ => call(&word.name, &word.written),
    };
    Suggestion {
        kind,
        name: word.name.clone(),
        written: word.written.clone(),
        says: first_sentence(&word.says),
        put,
        cursor,
        near: false,
    }
}

fn of_the_sketch(definition: &peek::Definition) -> Suggestion {
    let (kind, put, cursor) = match definition.kind {
        peek::Kind::Function => {
            let (put, cursor) = call(&definition.name, &definition.head[definition.head.find(&definition.name).unwrap_or(0)..]);
            (Kind::Alone, put, cursor)
        }
        peek::Kind::Method => {
            let (put, cursor) = call(&definition.name, &definition.head[definition.head.find(&definition.name).unwrap_or(0)..]);
            (Kind::Does, put, cursor)
        }
        peek::Kind::Maker => {
            let (put, cursor) = call(&definition.name, &definition.head[definition.head.find(&definition.name).unwrap_or(0)..]);
            (Kind::Makes, put, cursor)
        }
        peek::Kind::Field => (Kind::Holds, definition.name.clone(), definition.name.len()),
        peek::Kind::Variant => (Kind::Makes, definition.name.clone(), definition.name.len()),
        peek::Kind::Constant | peek::Kind::Static => (Kind::Fixed, definition.name.clone(), definition.name.len()),
        peek::Kind::Macro => (Kind::Alone, format!("{}!()", definition.name), definition.name.len() + 2),
        _ => (Kind::Part, definition.name.clone(), definition.name.len()),
    };
    Suggestion {
        kind,
        name: definition.name.clone(),
        written: definition.head.clone(),
        says: definition.first_sentence().to_string(),
        put,
        cursor,
        near: false,
    }
}

/// A word that a text, a list or a number can be asked.
fn of_plain_rust(word: &plain::Word) -> Suggestion {
    Suggestion {
        kind: Kind::Does,
        name: word.name.to_string(),
        written: word.written.to_string(),
        says: word.says.to_string(),
        put: word.put.replacen('~', "", 1),
        cursor: word.put.find('~').unwrap_or(word.put.len()),
        near: false,
    }
}

/// The words that could be written at a byte of the sketch, where a word is being typed
/// or a dot was just typed. `asked` is whether the student asked for them, with
/// Ctrl+Space: then a place where nothing is typed yet is offered everything that can
/// stand there. Without it, a word that stands alone is offered only once two of its
/// letters are there: one letter says too little.
pub fn suggest(index: &Index, byte: usize, asked: bool) -> Option<Suggested> {
    let source = index.text(peek::SKETCH);
    let bytes = source.as_bytes();
    let to = edit::settled(source, byte);
    let wordy = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    // Only at the end of a word: in the middle of one, the word is there already.
    if bytes.get(to).is_some_and(|byte| wordy(*byte)) {
        return None;
    }
    let mut from = to;
    while from > 0 && wordy(bytes[from - 1]) {
        from -= 1;
    }
    let typed = &source[from..to];
    if typed.chars().next().is_some_and(|first| first.is_ascii_digit()) {
        return None;
    }
    // In a comment and between quotes, words are words and not names.
    let in_words = edit::regions(source)
        .into_iter()
        .any(|(begin, end, region)| region != Region::Code && begin < to && to <= end && !(to == end && region != Region::Comment));
    if in_words {
        return None;
    }
    let place = index.place(from);
    let mut of = String::new();
    let mut all: Vec<Suggestion> = Vec::new();
    let mut of_rust: Vec<&'static plain::Word> = Vec::new();
    if matches!(place, Place::Of(_)) {
        // A text, a list, a number, and an `Option` with a part in it: that has words of its own, and the part has none yet.
        let sort = plain::before_the_dot(index, from);
        of_rust = sort.words(source.contains("F32Ext"));
        if !of_rust.is_empty() {
            of = sort.name().to_string();
            all.extend(of_rust.iter().map(|word| of_plain_rust(word)));
        }
    }
    match &place {
        Place::Of(_) if !of_rust.is_empty() => {}
        Place::Of(part) => {
            if part.is_empty() {
                return None;
            }
            of = part.clone();
            match kit_guide::part(part) {
                Some(known) => all.extend(
                    known
                        .words
                        .iter()
                        .filter(|word| matches!(word.kind, kit_guide::Kind::Does | kit_guide::Kind::Holds))
                        .map(of_the_kit),
                ),
                // A part of the sketch's own.
                None => all.extend(
                    index
                        .of_the_part(part)
                        .filter(|definition| matches!(definition.kind, peek::Kind::Method | peek::Kind::Field))
                        .map(of_the_sketch),
                ),
            }
        }
        Place::Under(owner) => {
            of = owner.clone();
            match kit_guide::part(owner) {
                Some(known) => all.extend(
                    known
                        .words
                        .iter()
                        .filter(|word| matches!(word.kind, kit_guide::Kind::Makes | kit_guide::Kind::OneOf))
                        .map(of_the_kit),
                ),
                None => all.extend(
                    index
                        .of_the_part(owner)
                        .filter(|definition| matches!(definition.kind, peek::Kind::Maker | peek::Kind::Variant))
                        .map(of_the_sketch),
                ),
            }
            if all.is_empty() {
                return None;
            }
        }
        Place::Alone => {
            if typed.len() < 2 && !asked {
                return None;
            }
            // The names made above, the nearest first: they are what is meant most.
            for name in peek::names_above(source, from) {
                all.push(Suggestion {
                    kind: Kind::Name,
                    written: name.clone(),
                    says: "A name made in this sketch.".to_string(),
                    put: name.clone(),
                    cursor: name.len(),
                    name,
                    near: false,
                });
            }
            // What the sketch itself has: its functions, its fixed values, its parts.
            all.extend(
                index
                    .standing_alone()
                    // Nobody calls `main`: the chip does.
                    .filter(|definition| definition.in_the_sketch() && definition.kind != peek::Kind::Variable && definition.name != "main")
                    .map(of_the_sketch),
            );
            // The libraries: the words that stand alone, the parts, and the fixed
            // values of the board, such as the names of its pins.
            for part in kit_guide::parts() {
                if part.name.is_empty() {
                    all.extend(part.words.iter().map(of_the_kit));
                } else {
                    all.push(Suggestion {
                        kind: Kind::Part,
                        name: part.name.clone(),
                        written: part.name.clone(),
                        says: first_sentence(&part.says),
                        put: part.name.clone(),
                        cursor: part.name.len(),
                        near: false,
                    });
                }
            }
            all.extend(
                index
                    .standing_alone()
                    .filter(|definition| definition.file == "board.rs" && definition.kind == peek::Kind::Constant)
                    .map(of_the_sketch),
            );
            for (name, written, says, put) in SHAPES {
                let cursor = put.find('|').unwrap_or(put.len());
                all.push(Suggestion {
                    kind: Kind::Shape,
                    name: name.to_string(),
                    written: written.to_string(),
                    says: says.to_string(),
                    put: put.replacen('|', "", 1),
                    cursor,
                    near: false,
                });
            }
            for (word, says) in WORDS {
                all.push(Suggestion {
                    kind: Kind::Word,
                    name: word.to_string(),
                    written: word.to_string(),
                    says: says.to_string(),
                    put: word.to_string(),
                    cursor: word.len(),
                    near: false,
                });
            }
        }
    }
    // One name, one line, unless they are different things: `if` the word and `if`
    // the shape both stand.
    let mut seen: Vec<(String, String)> = Vec::new();
    all.retain(|one| {
        let key = (one.name.clone(), one.written.clone());
        let new = !seen.iter().any(|other| other.0 == key.0 && (other.1 == key.1 || one.kind == Kind::Name));
        if new {
            seen.push(key);
        }
        new
    });
    let lower = typed.to_ascii_lowercase();
    let mut items: Vec<Suggestion> = all
        .iter()
        .filter(|one| one.name.to_ascii_lowercase().starts_with(&lower))
        // What is typed in full is no longer offered, unless it is more than its name.
        .filter(|one| one.name != typed || one.put != one.name)
        .cloned()
        .collect();
    // What was typed with its own large and small letters comes before what only
    // matches when they are left aside.
    items.sort_by_key(|one| !one.name.starts_with(typed));
    let known = all.iter().any(|one| one.name == typed);
    if items.is_empty() && typed.len() >= 3 && !known {
        // Nothing begins so, and it is no word there is. A word that is close, or that
        // is what the same thing is called here, is what was meant.
        let theirs = ELSEWHERE
            .iter()
            .find(|(elsewhere, _)| lower.contains(elsewhere))
            .map(|(elsewhere, here)| lower.replace(elsewhere, &here.to_ascii_lowercase()));
        let mut near: Vec<(usize, Suggestion)> = all
            .iter()
            .filter(|one| !matches!(one.kind, Kind::Word | Kind::Shape))
            .filter_map(|one| {
                let name = one.name.to_ascii_lowercase();
                // `length` is `len` here, and `append` is `push`.
                let is_called_so = of_rust.iter().any(|word| word.name == one.name && word.is_called(&lower));
                let far = if is_called_so || theirs.as_deref().is_some_and(|theirs| name.starts_with(theirs)) {
                    0
                } else if name.contains(&lower) {
                    1
                } else {
                    let allowed = if lower.len() >= 6 { 2 } else { 1 };
                    let slips = slips(&lower, &name);
                    if slips > allowed {
                        return None;
                    }
                    slips + 1
                };
                Some((far, Suggestion { near: true, ..one.clone() }))
            })
            .collect();
        near.sort_by_key(|(far, _)| *far);
        items = near.into_iter().map(|(_, one)| one).collect();
    }
    if items.is_empty() {
        return None;
    }
    items.truncate(40);
    Some(Suggested { from, to, of, items })
}

/// What is put into the sketch for a word that was chosen: the text as it is to stand
/// there, each line after the first as far in as the line of the cursor, and where the
/// cursor is left, counted from where the text begins.
pub fn put_in(source: &str, from: usize, chosen: &Suggestion) -> (String, usize) {
    if !chosen.put.contains('\n') {
        return (chosen.put.clone(), chosen.cursor);
    }
    let start = edit::line_start(source, edit::line_of(source, from));
    let indent: String = source[start..].chars().take_while(|letter| *letter == ' ').collect();
    let mut out = String::new();
    let mut cursor = chosen.cursor;
    let mut at = 0;
    for (index, line) in chosen.put.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
            out.push_str(&indent);
            // Every line break before the cursor moves it by the spaces put after it.
            if at <= chosen.cursor {
                cursor += indent.len();
            }
        }
        out.push_str(line);
        at += line.len() + 1;
    }
    (out, cursor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards;

    const SKETCH: &str = "#![no_std]\n#![no_main]\nuse liyab::prelude::*;\n\nconst PAUSE: u32 = 500;\n\nfn blink_twice(light: &mut Light) {\n    light.on();\n}\n\n#[entry]\nfn main() -> ! {\n    let mut board = Board::start();\n    let mut presses = 0;\n    // board.led.\n    loop {\n        board.led.\n        wa\n    }\n}\n";

    fn at(text: &str, after: &str, asked: bool) -> Option<Suggested> {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let index = Index::of(text, board);
        let byte = text.rfind(after).unwrap() + after.len();
        suggest(&index, byte, asked)
    }

    fn names(found: &Suggested) -> Vec<&str> {
        found.items.iter().map(|one| one.name.as_str()).collect()
    }

    #[test]
    fn after_a_dot_the_words_of_the_part_are_offered() {
        let found = at(SKETCH, "        board.led.", false).unwrap();
        assert_eq!(found.of, "Light");
        let offered = names(&found);
        for word in ["on", "off", "toggle", "color", "is_on"] {
            assert!(offered.contains(&word), "{word} of {offered:?}");
        }
        // What makes a light is not asked of one that exists.
        assert!(!offered.contains(&"at"));
        // The words of before 15 December 2026 still build, and are not offered.
        for word in ["colour", "has_colour"] {
            assert!(!offered.contains(&word), "{word} of {offered:?}");
        }
        let color = found.items.iter().find(|one| one.name == "color").unwrap();
        assert_eq!(color.kind, Kind::Does);
        assert!(color.written.contains("red: u8") && color.says.ends_with('.'));
        // It is handed something: the cursor is left between its brackets.
        assert_eq!((color.put.as_str(), color.cursor), ("color()", 6));
        let on = found.items.iter().find(|one| one.name == "on").unwrap();
        assert_eq!((on.put.as_str(), on.cursor), ("on()", 4));
        // The board holds its light: a value, with no brackets.
        let text = SKETCH.replace("        board.led.\n", "        board.\n");
        let found = at(&text, "        board.", false).unwrap();
        assert_eq!(found.of, "Board");
        let led = found.items.iter().find(|one| one.name == "led").unwrap();
        assert_eq!((led.kind, led.put.as_str()), (Kind::Holds, "led"));
    }

    #[test]
    fn the_meter_offers_the_units_as_a_sketch_must_type_them() {
        let body = "let bus = board.i2c(SDA, SCL);\n        let mut meter = Ina219::new(&bus);\n        meter.";
        let sketch = SKETCH.replace("        board.led.\n", &format!("        {body}\n"));
        let found = at(&sketch, "meter.", false).unwrap();
        assert_eq!(found.of, "Ina219");
        assert_eq!(names(&found), ["milVolts", "microVolts", "milAmps", "microAmps"]);
        for (typed, wanted) in [("milliamperes", "milAmps"), ("millivolts", "milVolts"), ("microamps", "microAmps")] {
            let after = format!("meter.{typed}");
            let sketch = sketch.replace("meter.", &after);
            let found = at(&sketch, &after, false).unwrap();
            assert_eq!(found.items[0].put, format!("{wanted}()"));
        }
    }

    #[test]
    fn what_is_typed_narrows_them_and_a_word_that_is_close_is_offered() {
        let text = SKETCH.replace("        board.led.\n", "        board.led.col\n");
        let found = at(&text, "board.led.col", false).unwrap();
        assert_eq!(names(&found), ["color"]);
        assert!(!found.items[0].near);
        assert_eq!(&text[found.from..found.to], "col");
        // The word as Britain writes it, which the libraries had until the owner said on
        // 15 December 2026 that he writes color.
        let text = SKETCH.replace("        board.led.\n", "        board.led.colour\n");
        let found = at(&text, "board.led.colour", false).unwrap();
        assert_eq!(found.items[0].name, "color");
        assert!(found.items[0].near);
        // A slip of a key.
        let text = SKETCH.replace("        board.led.\n", "        board.led.togle\n");
        let found = at(&text, "board.led.togle", false).unwrap();
        assert_eq!((found.items[0].name.as_str(), found.items[0].near), ("toggle", true));
        // A word that is there in full is not offered again.
        let text = SKETCH.replace("        board.led.\n", "        board.led\n");
        assert!(at(&text, "        board.led", false).is_none());
        // The word that was meant, for whoever answers a question about it.
        assert_eq!(meant("colour"), Some("color"));
        assert_eq!(meant("has_colour"), Some("has_color"));
        assert_eq!(meant("togle"), Some("toggle"));
        assert_eq!(meant("was_presed"), Some("was_pressed"));
        assert_eq!(meant("color"), None);
        // The words of the Arduino IDE, and the ones the libraries had before.
        assert_eq!(meant("millis"), Some("milsec"));
        assert_eq!(meant("micros"), Some("microsec"));
        assert_eq!(meant("micsec"), Some("microsec"));
        assert_eq!(meant("microsec"), None);
        assert_eq!(meant("delay"), Some("wait_ms"));
        assert_eq!(meant("per_mille"), Some("kilo"));
        assert_eq!(meant("per_thousand"), Some("kilo"));
        assert_eq!(meant("milliamperes"), Some("milAmps"));
        assert_eq!(meant("milliamps"), Some("milAmps"));
        assert_eq!(meant("milamps"), Some("milAmps"));
        assert_eq!(meant("milAmps"), None);
        assert_eq!(meant("microamps"), Some("microAmps"));
        assert_eq!(meant("millivolts"), Some("milVolts"));
        assert_eq!(meant("as_f32"), Some("dec"));
        assert_eq!(meant("as_decimal"), Some("dec"));
        assert_eq!(meant("digitalWrite"), None);
        assert_eq!(meant("on"), None);
    }

    #[test]
    fn a_word_alone_is_offered_names_words_of_the_libraries_and_shapes() {
        let found = at(SKETCH, "        wa", false).unwrap();
        let offered = names(&found);
        assert!(offered.contains(&"wait_ms"), "{offered:?}");
        let wait = found.items.iter().find(|one| one.name == "wait_ms").unwrap();
        assert_eq!((wait.kind, wait.put.as_str(), wait.cursor), (Kind::Alone, "wait_ms()", 8));
        // One letter says too little, unless the words were asked for.
        let text = SKETCH.replace("        wa\n", "        w\n");
        assert!(at(&text, "        w", false).is_none());
        assert!(at(&text, "        w", true).is_some());
        // The names made above are first, and the sketch's own function is there.
        let text = SKETCH.replace("        wa\n", "        pr\n");
        let found = at(&text, "        pr", false).unwrap();
        assert_eq!(names(&found)[0], "presses");
        assert!(names(&found).contains(&"println"));
        let text = SKETCH.replace("        wa\n", "        bl\n");
        let found = at(&text, "        bl", false).unwrap();
        let blink = found.items.iter().find(|one| one.name == "blink_twice").unwrap();
        assert_eq!((blink.put.as_str(), blink.cursor), ("blink_twice()", 12));
        // The chip calls `main`, and nobody else.
        let text = SKETCH.replace("        wa\n", "        ma\n");
        assert!(at(&text, "        ma", true).is_none_or(|found| !names(&found).contains(&"main")));
        // A fixed value of the sketch, and one of the board.
        let text = SKETCH.replace("        wa\n", "        PA\n");
        assert!(names(&at(&text, "        PA", false).unwrap()).contains(&"PAUSE"));
        let text = SKETCH.replace("        wa\n", "        PIN\n");
        assert!(names(&at(&text, "        PIN", false).unwrap()).contains(&"PIN_A"));
    }

    #[test]
    fn a_shape_is_put_in_with_its_brackets_as_far_in_as_its_line() {
        let text = SKETCH.replace("        wa\n", "        lo\n");
        let found = at(&text, "        lo", false).unwrap();
        let shape = found.items.iter().find(|one| one.kind == Kind::Shape && one.name == "loop").unwrap();
        let (put, cursor) = put_in(&text, found.from, shape);
        assert_eq!(put, "loop {\n            \n        }");
        assert_eq!(&put[..cursor], "loop {\n            ");
        // The word alone is offered beside the shape.
        assert!(found.items.iter().any(|one| one.kind == Kind::Word && one.name == "loop"));
        let text = SKETCH.replace("        wa\n", "        fo\n");
        let found = at(&text, "        fo", false).unwrap();
        let shape = found.items.iter().find(|one| one.kind == Kind::Shape).unwrap();
        let (put, cursor) = put_in(&text, found.from, shape);
        assert_eq!(&put[..cursor], "for i in 0..");
        assert!(put.ends_with("\n        }"));
    }

    #[test]
    fn nothing_is_offered_where_words_are_only_words() {
        // In a comment.
        assert!(at(SKETCH, "    // board.led.", true).is_none());
        // Between quotes.
        let text = SKETCH.replace("        wa\n", "        println!(\"wa\n");
        assert!(at(&text, "println!(\"wa", true).is_none());
        // In the middle of a word.
        let index = Index::of(SKETCH, boards::find("esp32-c3-supermini").unwrap());
        let inside = SKETCH.find("presses").unwrap() + 3;
        assert!(suggest(&index, inside, true).is_none());
        // After the name of a part and two colons: what makes one.
        let text = SKETCH.replace("        wa\n", "        Servo::\n");
        let found = at(&text, "        Servo::", false).unwrap();
        assert_eq!(found.of, "Servo");
        assert!(names(&found).contains(&"new"));
        // A text, a list and a number have words of their own.
        let text = SKETCH.replace("        wa\n", "        let name = \"Lia\";\n        name.\n");
        let found = at(&text, "        name.", false).unwrap();
        assert_eq!(found.of, "text (&str)");
        let trim = found.items.iter().find(|one| one.name == "trim").unwrap();
        assert_eq!((trim.put.as_str(), trim.cursor, trim.kind), ("trim()", 6, Kind::Does));
        let contains = found.items.iter().find(|one| one.name == "contains").unwrap();
        assert_eq!((contains.put.as_str(), contains.cursor), ("contains(\"\")", 10));
        // `length` is what it is called elsewhere, and what may be there is asked whether it is.
        let text = SKETCH.replace("        wa\n", "        let name = \"Lia\";\n        name.length\n");
        let found = at(&text, "        name.length", false).unwrap();
        assert_eq!((names(&found), found.items[0].near), (vec!["len"], true));
        let text = SKETCH.replace("        wa\n", "        let line = heard();\n        line.\n");
        let found = at(&text, "        line.", false).unwrap();
        assert_eq!(found.of, "Option");
        assert!(names(&found).contains(&"unwrap_or") && !names(&found).contains(&"text"));
        // A dot after something whose part cannot be worked out offers nothing: no guess.
        let text = SKETCH.replace("        wa\n", "        mystery.\n");
        assert!(at(&text, "        mystery.", false).is_none());
    }

    #[test]
    fn a_place_inside_a_letter_or_past_the_end_is_offered_as_the_place_before_it() {
        // The cursor of the editor never stands inside a letter. A place that was kept
        // while the text changed can, and handed such a place the text was cut there,
        // which ends a program (found on 21 December 2026, by places chosen at random).
        // Every place there is, and four past the last, asked both ways.
        let text = SKETCH.replace("    // board.led.\n", "    // ni\u{f1}o \u{1f525}\n        ni\u{f1}\n");
        let index = Index::of(&text, boards::find("esp32-c3-supermini").unwrap());
        for byte in 0..text.len() + 4 {
            for asked in [false, true] {
                if let Some(found) = suggest(&index, byte, asked) {
                    assert!(found.from <= found.to && found.to <= text.len(), "at {byte}");
                    assert!(text.is_char_boundary(found.from) && text.is_char_boundary(found.to), "at {byte}");
                    for one in found.items.iter().take(4) {
                        let (put, cursor) = put_in(&text, found.from, one);
                        assert!(cursor <= put.len() && put.is_char_boundary(cursor), "at {byte}");
                    }
                }
            }
        }
        // Past the end is the end.
        let ended = format!("{}\n        wa", text.trim_end());
        let index = Index::of(&ended, boards::find("esp32-c3-supermini").unwrap());
        let at_the_end = suggest(&index, ended.len(), false).map(|found| (found.from, found.to));
        assert_eq!(suggest(&index, ended.len() + 3, false).map(|found| (found.from, found.to)), at_the_end);
        assert!(at_the_end.is_some());
    }

    #[test]
    fn two_letters_that_changed_places_are_one_slip() {
        for (one, other, wanted) in [
            ("pritnln", "println", 1),
            ("lde", "led", 1),
            ("led", "led", 0),
            ("abc", "cab", 2),
            ("on", "toggle", 3),
            ("digitalwrite", "digitalWrite", 1),
        ] {
            assert_eq!(slips(one, other), wanted, "{one} and {other}");
            assert_eq!(slips(other, one), wanted, "{other} and {one}");
        }
    }
}
