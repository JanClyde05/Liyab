//! A name and what it is given: `let x := 5;`, `let int x = 5;`, `let list = {1, 2, 3};`.

use super::*;

/// Words that stand where Rust has its `=`.
const WORDS_FOR_EQUALS: [&str; 8] = ["is", "be", "equal", "equals", "becomes", "become", "gets", "to"];

const ONE_EQUALS: &str = "One `=` between the name and its value.";
const LET_MAKES_IT: &str = "`let` makes a new name.";

/// Where the name stands behind a `let`.
fn name_behind_let(line: &Written) -> Option<usize> {
    let head = line.head();
    let begins = matches!(line.word(head), "let" | "const" | "static");
    let name = head + 1 + usize::from(line.word(head + 1) == "mut");
    (begins && line.is(name, Is::Word)).then_some(name)
}

/// Whether a value that can be told for one begins here: `5`, `"on"`, `-3`, `true`, `list.len()`.
pub(super) fn is_a_value(line: &Written, at: usize) -> bool {
    let word = line.word(at);
    let next = line.word(at + 1);
    let is_a_constant = word.len() > 1 && word.chars().all(|letter| letter.is_uppercase() || letter == '_');
    match word {
        "true" | "false" | "(" => true,
        "-" | "&" | "!" => is_a_value(line, at + 1),
        "[" => line.partner(at).is_some_and(|close| close > at + 1),
        _ if line.is(at, Is::Number) || line.is(at, Is::Text) => true,
        _ if !line.is(at, Is::Word) || line.is_a_word_of_rust(at) => false,
        _ => is_a_constant || matches!(next, "." | "(" | "::") || line.has_name(word),
    }
}

/// `mut count = 5;`, `mut let count = 5;`, `let count: mut i32 = 5;`.
pub(super) fn let_before_mut(line: &Written) -> Option<Anew> {
    let says = "`let` first, then `mut`, then the name.";
    let head = line.head();
    if line.word(head) == "mut" && line.is(head + 1, Is::Word) {
        let put = match line.word(head + 1) {
            "let" => line.put(head, head + 2, "let mut"),
            _ => line.before(head, "let "),
        };
        return several(line, words::LET_BEFORE_MUT, vec![put], says);
    }
    let name = name_behind_let(line)?;
    let equals = line
        .find(name, line.count(), |word| word == "=")
        .unwrap_or(line.count());
    let at = line.find(name + 1, equals, |word| word == "mut")?;
    let is_out_of_place = at == name + 1 || line.word(at - 1) == ":";
    let puts = vec![line.before(name, "mut "), line.out(at, at + 1)];
    is_out_of_place.then(|| several(line, words::LET_BEFORE_MUT, puts, says))?
}

/// `let count := 5;`, `count becomes 5;`, `set count to 5;`, `count: int = 5;`.
pub(super) fn with_equals(line: &Written) -> Option<Anew> {
    match name_behind_let(line) {
        Some(name) => a_new_name_gets_it(line, name),
        None if is_in_code(line) => a_name_gets_it(line),
        None => None,
    }
}

/// How many pieces stand here in the place of the `=`.
fn in_place_of_equals(line: &Written, at: usize) -> Option<usize> {
    if matches!(line.word(at), ":=" | "<-" | "==" | "===" | "=>" | "->") {
        return Some(1);
    }
    if line.word(at) == ":" && line.word(at + 1) == "=" {
        return Some(2);
    }
    let long = (at..line.count())
        .take_while(|at| line.is_one_of(*at, &WORDS_FOR_EQUALS))
        .count();
    (long > 0).then_some(long)
}

fn a_new_name_gets_it(line: &Written, name: usize) -> Option<Anew> {
    let next = name + 1;
    let with = |put: Put| several(line, words::EQUALS_ALONE, vec![put], ONE_EQUALS);
    if let Some(long) = in_place_of_equals(line, next) {
        return with(line.put_apart(next, next + long, "="));
    }
    if line.find(next, line.count(), |word| word == "=").is_some() {
        return None;
    }
    if line.word(next) != ":" {
        // `let list[3];` is another habit.
        let is_near = line.word(next) == "[" && !line.stands_apart(next);
        return (is_a_value(line, next) && !is_near).then(|| with(line.gap(name, next, " = ")))?;
    }
    if is_a_value(line, next + 1) && a_type(line.word(next + 1)).is_none() {
        return with(line.put_apart(next, next + 1, "="));
    }
    let link = (next + 2..line.count()).find_map(|at| Some((at, in_place_of_equals(line, at)?)));
    link.and_then(|(at, long)| with(line.put_apart(at, at + long, "=")))
}

fn a_name_gets_it(line: &Written) -> Option<Anew> {
    let count = line.count();
    let has_set = line.is_one_of(0, &["set"]) && line.is(1, Is::Word);
    let from = usize::from(has_set);
    if !line.is(from, Is::Word) || line.is_a_word_of_rust(from) {
        return None;
    }
    // Python names a type like this, and makes the name with it.
    if line.word(1) == ":" && line.word(3) == "=" && line.is(2, Is::Word) {
        let kind = a_type(line.word(2)).filter(|kind| *kind != line.word(2));
        let mut puts = vec![line.before(0, "let ")];
        puts.extend(kind.map(|kind| line.put(2, 3, kind)));
        return several(line, elsewhere::NEW_NAME, puts, LET_MAKES_IT);
    }
    let is_a_link = |at: &usize| match line.word(*at) {
        ":=" | "<-" => true,
        ":" => line.word(at + 1) == "=",
        "=" => has_set,
        _ => line.is_one_of(*at, &WORDS_FOR_EQUALS),
    };
    let at = (from + 1..count).find(is_a_link)?;
    let behind = at + in_place_of_equals(line, at).unwrap_or(1);
    let place = line.raw(from, at);
    if !sketch::is_one_piece(&place) || stands_alone(line.word(from)) || !is_a_value(line, behind) {
        return None;
    }
    let is_made = at > from + 1 || line.has_name(line.word(from));
    let (help, begins, says) = match is_made {
        true => (words::EQUALS_ALONE, "", ONE_EQUALS),
        false => (elsewhere::NEW_NAME, "let ", LET_MAKES_IT),
    };
    let puts = vec![
        (line.column(0), line.column(from), begins.to_string()),
        line.put_apart(at, behind, "="),
    ];
    several(line, help, puts, says)
}

/// `let int count = 5;`, `let count i32 = 5;`, `let count as i32 = 5;`, `i32 count = 5;`.
pub(super) fn type_behind(line: &Written) -> Option<Anew> {
    let says = "First the name, then a colon, then the type.";
    let Some(name) = name_behind_let(line) else {
        return from_c(line).and_then(|anew| one(line, words::TYPE_BEHIND, anew, says));
    };
    let ends = line
        .find(name, line.count(), |word| matches!(word, "=" | ";"))
        .unwrap_or(line.count());
    let words: Vec<&str> = (name..ends)
        .filter(|at| line.is(*at, Is::Word))
        .map(|at| line.word(at))
        .collect();
    let (one, two) = match words[..] {
        [one, two] if ends == name + 2 => (one, two),
        [one, "as", two] if ends == name + 3 => (one, two),
        _ => return None,
    };
    // `const int PAUSE = 500;` is C from one end to the other, and what a constant is for decides
    // about its type.
    let is_of_c = |word: &str| a_type(word).is_some_and(|kind| kind != word);
    if line.word(line.head()) != "let" && is_of_c(one) {
        return None;
    }
    let (name_of_it, kind) = match (a_type(one), a_type(two)) {
        (None, Some(kind)) => (one, kind),
        (Some(kind), None) => (two, kind),
        _ => return None,
    };
    let put = line.put(name, ends, format!("{name_of_it}: {kind}"));
    several(line, words::TYPE_BEHIND, vec![put], says)
}

/// `i32 count = 5;` read as if it were C, with C's word for the type.
fn from_c(line: &Written) -> Option<String> {
    const IN_C: [(&str, &str); 12] = [
        ("i32", "int"),
        ("u32", "uint32_t"),
        ("u8", "uint8_t"),
        ("i8", "int8_t"),
        ("u16", "uint16_t"),
        ("i16", "int16_t"),
        ("u64", "uint64_t"),
        ("i64", "int64_t"),
        ("usize", "size_t"),
        ("f32", "float"),
        ("f64", "double"),
        ("str", "String"),
    ];
    let head = line.head();
    let (_, in_c) = IN_C.iter().find(|(rust, _)| *rust == line.word(head))?;
    let makes_a_name = line.is(head + 1, Is::Word) && matches!(line.word(head + 2), "=" | ";" | "[");
    if !makes_a_name || !is_in_code(line) {
        return None;
    }
    let as_in_c = line.with(vec![line.put(head, head + 1, *in_c)]);
    elsewhere::read(&as_in_c, line.sheet.known, line.line)?.line
}

/// `auto keys = Keypad::new(` and `Serial.println(`: a line of another language that goes on below.
pub(super) fn goes_on_below(line: &Written) -> Option<Anew> {
    let head = line.head();
    let last = line.count() - 1;
    if !matches!(line.word(last), "(" | "[") {
        return None;
    }
    let prints = line.word(head) == "Serial" && line.word(head + 1) == "." && head + 3 == last;
    if prints && matches!(line.word(head + 2), "println" | "print") {
        let put = line.put(head, last, format!("{}!", line.word(head + 2)));
        return several(line, elsewhere::SERIAL_PRINT, vec![put], "The same, by its name here.");
    }
    let makes_a_name = line.is(head + 1, Is::Word) && line.word(head + 2) == "=";
    if !line.is_one_of(head, &["auto", "var", "val"]) || !makes_a_name {
        return None;
    }
    let anew = line.with(vec![line.put(head, head + 1, "let")]);
    let anew = names::with_its_mut(line.sheet, line.line, anew);
    one(line, words::LET, anew, "A new name begins with `let`.")
}

// ------------------------------------------------------------------------------------- lists

/// `let list = {1, 2, 3};`, `let list[3] = [1, 2, 3];`, `let list: i32[3] = [1, 2, 3];`.
pub(super) fn list_in_square_brackets(line: &Written) -> Option<Anew> {
    let mut puts = in_braces(line);
    puts.extend(length_behind_the_name(line));
    puts.extend(types_of_lists(line));
    several(line, elsewhere::ARRAY, puts, "A list stands in square brackets.")
}

/// Square brackets for the braces around values.
fn in_braces(line: &Written) -> Vec<Put> {
    let mut lists: Vec<usize> = Vec::new();
    let mut puts = Vec::new();
    for open in 1..line.count() {
        let Some(close) = line.partner(open).filter(|_| line.word(open) == "{") else {
            continue;
        };
        let stands_for_a_value = match line.word(open - 1) {
            "=" | "(" | "," | "return" | "[" | "&" => true,
            "{" => lists.contains(&(open - 1)),
            _ => false,
        };
        let is_code = |word: &str| matches!(word, ":" | ";" | "=" | "=>");
        let holds_values =
            line.split(open + 1, close, &[","]).len() > 1 && line.find(open + 1, close, is_code).is_none();
        if stands_for_a_value && holds_values {
            lists.push(open);
            puts.push((line.column(open), line.column(open + 1), "[".to_string()));
            puts.push(line.gap(close - 1, close, ""));
            puts.push(line.put(close, close + 1, "]"));
        }
    }
    puts
}

/// `let list[3] = …`: C says behind the name how long a list is.
fn length_behind_the_name(line: &Written) -> Vec<Put> {
    let Some(name) = name_behind_let(line) else {
        return Vec::new();
    };
    let equals = line
        .find(name, line.count(), |word| word == "=")
        .unwrap_or(line.count());
    let open = line
        .find(name + 1, equals, |word| word == "[" || word == ":")
        .filter(|at| line.word(*at) == "[");
    let is_whole = open
        .and_then(|open| line.partner(open))
        .is_some_and(|close| close + 1 == equals);
    let Some(open) = open.filter(|open| is_whole && equals < line.count() && line.is(open - 1, Is::Word)) else {
        return Vec::new();
    };
    let mut puts = vec![line.out(open, equals)];
    if open == name + 2 && a_type(line.word(name)).is_some() {
        puts.push(line.out(name, name + 1));
    }
    puts
}

/// `i32[3]`, `[3]i32` and `[i32, 3]` as `[i32; 3]`.
fn types_of_lists(line: &Written) -> Vec<Put> {
    let stands_for_a_type = |at: &usize| matches!(line.word(at - 1), ":" | "->" | "&");
    (1..line.count())
        .filter(stands_for_a_type)
        .filter_map(|at| type_of_a_list(line, at))
        .collect()
}

fn type_of_a_list(line: &Written, at: usize) -> Option<Put> {
    let (kind, long, behind) = if line.word(at) == "[" {
        let close = line.partner(at)?;
        match (a_type(line.word(close + 1)), a_type(line.word(at + 1))) {
            (Some(kind), _) if close <= at + 2 => (kind, line.raw(at + 1, close), close + 2),
            (_, Some(kind)) => {
                let is_a_sign = matches!(line.word(at + 2), "," | ":");
                let long = at + 2 + usize::from(is_a_sign);
                (long + 1 == close).then(|| (kind, line.raw(long, close), close + 1))?
            }
            _ => return None,
        }
    } else {
        let kind = a_type(line.word(at))?;
        let close = line.partner(at + 1).filter(|_| line.word(at + 1) == "[")?;
        (kind, line.raw(at + 2, close), close + 1)
    };
    if !long.is_empty() {
        return Some(line.put(at, behind, format!("[{kind}; {long}]")));
    }
    let equals = line.find(behind, line.count(), |word| word == "=");
    let values = equals.and_then(|equals| Some(line.split(equals + 2, line.partner(equals + 1)?, &[","]).len()));
    let is_lent = line.word(at - 1) == "&";
    Some(line.put(
        at,
        behind,
        match values {
            Some(values) => format!("[{kind}; {values}]"),
            None if is_lent => format!("[{kind}]"),
            None => format!("&[{kind}]"),
        },
    ))
}

// ------------------------------------------------------------------------------------- `new`

/// `let servo = new Servo(9);`, `Servo servo = new Servo(9);`.
pub(super) fn made_with_new(line: &Written) -> Option<Anew> {
    let new = line.find(0, line.count(), |word| word == "new")?;
    let is_a_word_before = |at: usize| !matches!(line.word(at), "::" | "." | "fn" | "let" | "mut");
    if !line.is(new + 1, Is::Word) || !new.checked_sub(1).is_none_or(is_a_word_before) {
        return None;
    }
    let kind = line.word(new + 1);
    let is_of_the_kit = names::library(kind).is_some();
    let (handed, behind) = match line.word(new + 2) {
        "(" => {
            let close = line.partner(new + 2)?;
            let parts = line.split(new + 3, close, &[","]);
            let parts: Vec<String> = parts.iter().map(|(from, behind)| line.raw(*from, *behind)).collect();
            (parts, close + 1)
        }
        _ => (Vec::new(), new + 2),
    };
    let is_of_the_sketch = line.sheet.types("struct").iter().any(|name| name == kind);
    let has_new = is_of_the_sketch && names::is_asked_of_the_type(line.slip, "new");
    let made = match has_new {
        true => Some(format!("{kind}::new({})", handed.join(", "))),
        false if is_of_the_sketch => structs::with_its_parts(line.sheet, kind, &handed),
        false => names::making(line.slip, kind, &handed),
    };
    let by_its_parts = is_of_the_sketch && !has_new;
    let help = if by_its_parts {
        words::PARTS_BY_NAME
    } else {
        words::MADE_WITH_NEW
    };
    let Some(made) = made else {
        return only_words(if is_of_the_kit {
            names::how_it_is_made(line.slip, kind)
        } else {
            help
        });
    };
    let mut puts = vec![line.put(new, behind, made)];
    let changes = if is_of_the_kit { "mut " } else { "" };
    if new == 3 && line.is(1, Is::Word) && line.word(2) == "=" && line.word(0) == kind {
        puts.push(line.put(0, 1, format!("let {}", changes.trim_end()).trim_end()));
    } else if new == 3 && line.word(0) == "let" && line.word(1) != "mut" {
        puts.push(line.before(1, changes));
    } else if new == 2 && line.word(1) == "=" && !line.has_name(line.word(0)) {
        puts.push(line.before(0, format!("let {changes}")));
    }
    let says = if by_its_parts {
        "Each part gets its value by its name."
    } else {
        "The kind of thing is asked for a new one."
    };
    several(line, help, puts, says)
}
