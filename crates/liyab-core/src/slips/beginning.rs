//! The lines every sketch begins with: the mark above `main`, the line of `main` itself, and
//! what is brought along from elsewhere: `setup` and `loop`, `return`, `exit`.

use super::sketch::{bracketed, bracketed_bare, names_in, set_in_of};
use super::written::RUST;
use super::*;

/// The rules in order. The first that knows the slip answers.
pub(super) fn found(slip: &Slip) -> Option<Found> {
    marked_twice(slip)
        .or_else(|| a_mark(slip))
        .or_else(|| nothing_is_awaited(slip))
        .or_else(|| the_board_comes_inside(slip))
        .or_else(|| setup_and_loop(slip))
        .or_else(|| a_remark_left_open(slip))
}

/// `#[entry]` on two lines.
fn marked_twice(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let mark = sheet.bare(slip.line).trim();
    if !slip.has("must have signature") || !mark.starts_with("#[") || !mark.ends_with(']') {
        return None;
    }
    let is_empty = |line: &usize| sheet.bare(*line).trim().is_empty();
    let is_the_same = |line: &usize| sheet.bare(*line).trim() == mark;
    let above = (1..slip.line).rev().find(|line| !is_empty(line)).filter(is_the_same);
    let below = (slip.line + 1..=sheet.count())
        .find(|line| !is_empty(line))
        .filter(is_the_same);
    above.or(below)?;
    say(
        words::MARKED_TWICE,
        own(vec![sheet.line_out(slip.line)], "Once is enough."),
    )
}

/// `[entry]` and `#![entry]` above a function.
fn a_mark(slip: &Slip) -> Option<Found> {
    const OF_THE_SKETCH: [&str; 3] = ["no_std", "no_main", "feature"];
    const PARTS: [&str; 11] = [
        "fn ", "pub ", "async ", "unsafe ", "struct ", "enum ", "static ", "const ", "impl ", "#[", "[",
    ];
    let sheet = &slip.sheet;
    let mark = sheet.bare(slip.line).trim();
    let below = (slip.line + 1..=sheet.count())
        .map(|line| sheet.bare(line).trim())
        .find(|code| !code.is_empty())?;
    if !mark.ends_with(']') || !PARTS.iter().any(|part| below.starts_with(part)) {
        return None;
    }
    let begins_a_word = |inside: &str| inside.starts_with(|letter: char| letter.is_ascii_alphabetic());
    let is_a_mark = slip.has("expected item, found `[`") && mark.strip_prefix('[').is_some_and(begins_a_word);
    let is_for_all = slip.has("inner attribute is not permitted")
        && mark
            .strip_prefix("#![")
            .is_some_and(|inside| !OF_THE_SKETCH.iter().any(|word| inside.starts_with(word)));
    let change = if is_a_mark {
        slip.before_mark("#")
    } else if is_for_all {
        sheet.change(slip.line, slip.column + 1, slip.column + 2, "")
    } else {
        return None;
    };
    say_with_line(
        slip,
        words::MARK_WRITTEN,
        own(vec![change], "It is about what stands right below it."),
    )
}

/// `async fn main() -> ! {` in a sketch with the Liyab libraries.
fn nothing_is_awaited(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let is_asked = slip.has("the spawner") || slip.has("must have signature");
    if !is_asked || !project::uses_kit(sheet.known.text()) || sheet.has("embassy") {
        return None;
    }
    let (line, _) = sheet.main()?;
    let bare = sheet.bare(line);
    let column = bare[..bare.find("async fn main")?].chars().count() + 1;
    let change = sheet.change(line, column, column + "async ".len(), "");
    say_with_line(
        slip,
        words::MAIN_ASYNC,
        own(vec![change], "`wait_ms` and the parts of the board wait by themselves."),
    )
}

/// `fn main(mut board: Board) -> ! {`.
fn the_board_comes_inside(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let asked = ["argument type must be", "must have signature", "the spawner"];
    if !asked.iter().any(|part| slip.has(part)) || !project::uses_kit(sheet.known.text()) {
        return None;
    }
    let (line, _) = sheet.main()?;
    let bare = sheet.bare(line);
    let behind = &bare[bare.find("fn main")? + "fn main".len()..];
    let (inside, _) = bracketed_bare(behind.trim_start())?;
    if inside.trim().is_empty() || !bare.trim_end().ends_with('{') {
        return None;
    }
    let set_in = set_in_of(bare);
    let mut anew = format!("{set_in}fn main() -> ! {{");
    if sheet.board().is_none() {
        let is_its_name = |name: &String| !matches!(name.as_str(), "mut" | "_" | "Board");
        let name = names_in(&inside)
            .into_iter()
            .find(is_its_name)
            .filter(|_| inside.contains("Board"));
        let name = name.unwrap_or_else(|| "board".to_string());
        anew.push_str(&format!("\n{set_in}    let mut {name} = Board::start();"));
    }
    say(
        words::MAIN_TAKES_NOTHING,
        own(vec![sheet.line_anew(line, &anew)], "The board is started inside."),
    )
}

/// One of the two functions of an Arduino sketch.
struct Part {
    /// The line with its name.
    first: usize,
    /// The line with its opening brace: the same one, or the one below.
    opens: usize,
    /// The line with its closing brace.
    last: usize,
    /// What it does, when all of it stands on one line.
    inside: Option<String>,
}

impl Part {
    fn of(sheet: &Sheet, name: &str) -> Option<Part> {
        let begins = |line: &usize| {
            let bare = sheet.bare(*line).trim_start();
            let behind = bare.strip_prefix("fn ").or_else(|| bare.strip_prefix("void "));
            let behind = behind.and_then(|rest| rest.trim_start().strip_prefix(name));
            behind.is_some_and(|rest| rest.trim_start().starts_with('('))
        };
        let first = (1..=sheet.count()).find(begins)?;
        let opens = (first..=sheet.count().min(first + 1)).find(|line| sheet.bare(*line).contains('{'))?;
        let last = sheet.last_of(first);
        let is_only = |line: usize, brace: &str| sheet.bare(line).trim() == brace;
        if opens > first && !is_only(opens, "{") || last > opens && !is_only(last, "}") {
            return None;
        }
        let line = sheet.line(opens);
        let inside = match last == opens {
            true => Some(line.get(line.find('{')? + 1..line.rfind('}')?)?.trim().to_string()),
            false => None,
        };
        Some(Part {
            first,
            opens,
            last,
            inside,
        })
    }
}

/// `setup` and `loop` of an Arduino sketch as two functions.
fn setup_and_loop(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    if sheet.main().is_some() {
        return None;
    }
    let setup = Part::of(sheet, "setup")?;
    let again = Part::of(sheet, "loop")?;
    if ![setup.first, again.first].contains(&slip.line) {
        return None;
    }
    let mend = match in_one_main(sheet, &setup, &again) {
        Some(changes) => own(changes, "`setup` stands above the `loop`, and both are in `main`."),
        None => Mend::Drop,
    };
    say(elsewhere::ONE_BEGINNING, mend)
}

fn in_one_main(sheet: &Sheet, setup: &Part, again: &Part) -> Option<Vec<Change>> {
    let is_empty = |line: usize| sheet.line(line).trim().is_empty();
    let is_a_remark = |line: usize| sheet.line(line).trim_start().starts_with("//");
    let between = setup.last + 1..again.first;
    if again.first <= setup.last || !between.clone().all(|line| is_empty(line) || is_a_remark(line)) {
        return None;
    }
    let above = (1..setup.first).rev().find(|line| !is_empty(*line));
    let is_marked = above.is_some_and(|line| sheet.bare(line).trim() == "#[entry]");
    let mut changes = Vec::new();
    let mut begins = String::new();
    if !sheet.has("#![no_std]") && !sheet.has("use liyab") {
        let frame = "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n";
        if setup.first == 1 {
            begins = format!("{frame}\n");
        } else {
            changes.push(sheet.before_line(1, frame));
        }
    }
    if !is_marked {
        begins.push_str("#[entry]\n");
    }
    begins.push_str("fn main() -> ! {");
    if sheet.board().is_none() {
        begins.push_str("\n    let mut board = Board::start();");
    }
    let does = |part: &Part| part.inside.clone().filter(|inside| !inside.is_empty());
    if let Some(inside) = does(setup) {
        begins.push_str(&format!("\n    {inside}"));
    }
    changes.push(sheet.line_anew(setup.first, &begins));
    if setup.opens > setup.first {
        changes.push(sheet.line_out(setup.opens));
    }
    if setup.last > setup.opens {
        changes.push(sheet.line_out(setup.last));
    }
    changes.extend(
        between
            .filter(|line| !is_empty(*line))
            .map(|line| sheet.change(line, 1, 1, "    ")),
    );
    let mut opens = "    loop {".to_string();
    if again.last == again.opens {
        opens.push_str(
            &does(again)
                .map(|inside| format!("\n        {inside}"))
                .unwrap_or_default(),
        );
        opens.push_str("\n    }\n}");
    }
    changes.push(sheet.line_anew(again.first, &opens));
    if again.opens > again.first {
        changes.push(sheet.line_out(again.opens));
    }
    if again.last > again.opens {
        let body = again.opens + 1..again.last;
        changes.extend(
            body.filter(|line| !is_empty(*line))
                .map(|line| sheet.change(line, 1, 1, "    ")),
        );
        changes.push(sheet.line_anew(again.last, "    }\n}"));
    }
    Some(changes)
}

/// `/* light` with nothing that closes it.
fn a_remark_left_open(slip: &Slip) -> Option<Found> {
    if slip.code != "E0758" {
        return None;
    }
    let sheet = &slip.sheet;
    let strokes = if cut(slip.source, slip.column, usize::MAX).starts_with("/**") {
        3
    } else {
        2
    };
    let below = (slip.line + 1..=sheet.count())
        .map(|line| sheet.line(line).trim())
        .find(|line| !line.is_empty());
    let is_code =
        |line: &str| line.ends_with([';', '{', '}', ',', ')']) || line.starts_with("#[") || line.starts_with("//");
    let change = below
        .is_none_or(is_code)
        .then(|| sheet.change(slip.line, slip.column, slip.column + strokes, "//"));
    say(
        words::REMARK_OPEN,
        own_if(change, "A remark up to the end of the line."),
    )
}

/// Whether a line is a whole sentence, with a colon or a point in it. Code has other signs.
fn is_a_sentence(line: &str) -> bool {
    line.split_whitespace().count() >= 6
        && !line.contains([
            '(', ')', '{', '}', '[', ']', ';', '=', '"', '<', '>', '/', '*', '+', '|', '&',
        ])
}

/// A sentence without its two slashes. The words in it, such as `and`, are no slips of their own.
pub(super) fn a_sentence(slip: &Slip) -> Option<Found> {
    is_a_sentence(slip.source.trim()).then(|| words_alone(slip)).flatten()
}

/// A line of plain words that was meant as a remark: `My first sketch`.
pub(super) fn words_alone(slip: &Slip) -> Option<Found> {
    const TELLS_TO_DO: [&str; 25] = [
        "define", "include", "import", "from", "using", "void", "var", "def", "class", "function", "func", "sub",
        "begin", "end", "do", "then", "until", "repeat", "forever", "call", "print", "wait", "new", "turn", "set",
    ];
    let sheet = &slip.sheet;
    let is_outside = sheet.known.outside(slip.line) == Some(true);
    let line = slip.source.trim().trim_end_matches(['.', ',', '!', '?', ':']);
    let here: Vec<&str> = line.split_whitespace().collect();
    let first = *here.first()?;
    let is_plain = |word: &&str| {
        word.chars()
            .all(|letter| letter.is_alphanumeric() || matches!(letter, '\'' | '-' | ','))
    };
    let is_code = RUST.contains(&first)
        || elsewhere::simple_type(first).is_some()
        || elsewhere::word_of(first).is_some()
        || TELLS_TO_DO.contains(&first.to_lowercase().as_str());
    let belongs_to_code = |word: &&str| {
        let is_a_number = word.starts_with(|letter: char| letter.is_ascii_digit());
        is_a_number || sheet.known.makes(word) || is_a_word_of_the_libraries(word)
    };
    let fewest = if is_outside { 2 } else { 3 };
    let begins_with_a_letter = first.starts_with(|letter: char| letter.is_alphabetic());
    let is_a_sentence = is_a_sentence(line);
    // `Use the inner one.`: with a capital at its beginning and a point at its end it tells people.
    let begins_large = first.starts_with(|letter: char| letter.is_uppercase());
    let is_for_people = is_a_sentence && begins_large && slip.source.trim_end().ends_with('.');
    let is_code = is_code && !is_for_people;
    if here.len() < fewest || !(is_a_sentence || here.iter().all(is_plain)) || !begins_with_a_letter || is_code {
        return None;
    }
    if !is_outside && !is_a_sentence && here.iter().any(belongs_to_code) {
        return None;
    }
    let from = set_in_of(slip.source).chars().count() + 1;
    let change = sheet.change(slip.line, from, from, "// ");
    say_with_line(slip, elsewhere::REMARK, own(vec![change], "A remark, for people only."))
}

/// `return;` in `main`, which nobody called.
pub(super) fn nowhere_to_return(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let (first, _) = sheet.main()?;
    if sheet.function_of(slip.line) != Some(first) {
        return None;
    }
    let mend = match sheet.loop_around(slip.line) {
        Some(line) if sheet.repeats(line) != Some("loop") => Mend::Drop,
        Some(line) if repeats_inside(sheet, line, slip) => Mend::Drop,
        Some(_) => own(vec![slip.at_mark("continue")], "On to the next round of the `loop`."),
        None => {
            let semicolon = usize::from(slip.behind().starts_with(';'));
            let change = sheet.change(slip.line, slip.column, slip.end_column + semicolon, "loop {}");
            own(vec![change], "The program stops here for good.")
        }
    };
    say(words::RETURN_IN_MAIN, mend)
}

/// Whether something else repeats between the `loop` of `main` and the place.
fn repeats_inside(sheet: &Sheet, first: usize, slip: &Slip) -> bool {
    let mut open: Vec<bool> = Vec::new();
    for line in first + 1..=slip.line {
        let bare = sheet.bare(line);
        let code = if line == slip.line {
            cut(bare, 1, slip.column)
        } else {
            bare.to_string()
        };
        let word = code
            .trim_start_matches([' ', '}'])
            .split([' ', '{'])
            .next()
            .unwrap_or("");
        let mut repeats = matches!(word, "for" | "while" | "loop");
        for letter in code.chars() {
            match letter {
                '{' => open.push(std::mem::take(&mut repeats)),
                '}' => {
                    open.pop();
                }
                _ => {}
            }
        }
    }
    open.contains(&true)
}

/// `exit(0);`
pub(super) fn nowhere_to_exit(slip: &Slip) -> Option<Found> {
    let name = slip.name(0);
    if !matches!(name, "exit" | "quit" | "abort" | "halt") || slip.sheet.function_line(name).is_some() {
        return None;
    }
    let behind = slip.behind();
    let change = bracketed(&behind).map(|(_, taken)| {
        let semicolon = usize::from(behind.chars().nth(taken) == Some(';'));
        slip.sheet
            .change(slip.line, slip.column, slip.end_column + taken + semicolon, "loop {}")
    });
    say(words::STAYS_HERE, own_if(change, "The program stays here for good."))
}

/// `end`, `fi` or `done` where Rust has a closing brace.
pub(super) fn a_word_that_closes(slip: &Slip) -> Option<Found> {
    const WORDS: [&str; 9] = [
        "end",
        "endif",
        "end if",
        "fi",
        "done",
        "endfor",
        "end for",
        "endwhile",
        "end while",
    ];
    let sheet = &slip.sheet;
    let closes = |line: &usize| {
        let word = sheet.bare(*line).trim().trim_end_matches(';').to_lowercase();
        WORDS.contains(&word.as_str()) && !sheet.known.makes(&word)
    };
    let anew = |line: usize| sheet.line_anew(line, &format!("{}}}", set_in_of(sheet.line(line))));
    let changes: Vec<Change> = (1..=sheet.count()).filter(closes).map(anew).collect();
    if changes.is_empty() {
        return None;
    }
    say(
        words::BLOCK_ENDS,
        own(changes, "The brace closes what was opened above."),
    )
}
