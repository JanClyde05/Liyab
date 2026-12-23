//! What is handed over, and how a thing is asked: `wait_ms 500;`, `board->led.on();`,
//! `println!("Count: %d" % count);`.

use super::*;

const PRINTS: [&str; 8] = [
    "println", "print", "eprintln", "eprint", "panic", "format", "write", "writeln",
];

// ------------------------------------------------------------------------------ values side by side

/// Whether a value ends here and the next begins, with nothing between them.
fn is_side_by_side(line: &Written, at: usize) -> bool {
    const LINKS: [&str; 16] = [
        "and", "or", "is", "not", "than", "to", "from", "times", "mod", "plus", "minus", "equals", "equal", "div",
        "step", "by",
    ];
    let next = at + 1;
    let is_a_name = line.is(next, Is::Word) && !line.is_a_word_of_rust(next);
    let begins = line.is(next, Is::Number) || line.is(next, Is::Text) || is_a_name;
    line.ends_a_value(at) && begins && !line.is_one_of(at, &LINKS) && !line.is_one_of(next, &LINKS)
}

/// Values with or without a comma between them: the first piece of each and the one behind it.
fn each_value(line: &Written, from: usize, behind: usize) -> Vec<(usize, usize)> {
    let mut values = Vec::new();
    for (from, behind) in line.split(from, behind, &[",", ";"]) {
        let mut begins = from;
        let mut at = from;
        while at < behind {
            let ends = line.partner(at).unwrap_or(at);
            if ends + 1 < behind && is_side_by_side(line, ends) {
                values.push((begins, ends + 1));
                begins = ends + 1;
            }
            at = ends + 1;
        }
        if begins < behind {
            values.push((begins, behind));
        }
    }
    values
}

/// `board.led.color(255 0 0);`, `[1; 2; 3]`, `add(1; 2)`.
pub(super) fn commas_between(line: &Written) -> Option<Anew> {
    let makes_something = |at: usize| {
        matches!(
            line.word(at),
            "fn" | "struct" | "enum" | "impl" | "trait" | "use" | "for" | "#"
        )
    };
    if (0..line.opens()).any(makes_something) {
        return None;
    }
    let mut puts = Vec::new();
    for open in 0..line.count() {
        let holds_values = matches!(line.word(open), "(" | "[") || line.is_of_a_struct(open);
        let Some(close) = line.partner(open).filter(|_| holds_values) else {
            continue;
        };
        let mut semicolons = Vec::new();
        let mut at = open + 1;
        while at < close {
            let ends = line.partner(at).unwrap_or(at);
            if line.word(at) == ";" {
                semicolons.push(at);
            } else if ends + 1 < close && is_side_by_side(line, ends) {
                puts.push(line.gap(ends, ends + 1, ", "));
            }
            at = ends + 1;
        }
        // `[0; 10]` says ten zeros, and a semicolon before the `)` belongs behind it.
        if line.word(open) != "[" || semicolons.len() > 1 {
            let out_of_place = semicolons.into_iter().filter(|at| at + 1 < close);
            puts.extend(out_of_place.map(|at| line.put(at, at + 1, ",")));
        }
    }
    several(line, words::COMMA_BETWEEN, puts, "A comma stands between the values.")
}

/// `fn add(a: i32 b: i32)`, `fn add(a: i32; b: i32)`: the names a function takes.
pub(super) fn commas_between_names(line: &Written) -> Option<Anew> {
    let open = line.find(0, line.count(), |word| word == "fn")? + 2;
    let close = line.partner(open)?;
    let mut puts = Vec::new();
    for name in open + 2..close {
        if !line.is(name, Is::Word) || line.word(name + 1) != ":" {
            continue;
        }
        let begins = name - usize::from(line.word(name - 1) == "mut");
        match line.word(begins - 1) {
            "(" | "," => {}
            ";" => puts.push((line.column(begins - 1), line.column(begins), ", ".to_string())),
            _ => puts.push(line.gap(begins - 1, begins, ", ")),
        }
    }
    several(line, words::COMMA_BETWEEN, puts, "A comma stands between the names.")
}

// ---------------------------------------------------------------------------------- printing

/// How many values a text has places for.
fn places_in(said: &str) -> usize {
    let mut in_order = 0;
    let mut by_number = 0;
    let mut rest = said;
    while let Some(open) = rest.find('{') {
        rest = &rest[open + 1..];
        if let Some(behind) = rest.strip_prefix('{') {
            rest = behind;
            continue;
        }
        let Some(close) = rest.find('}') else {
            break;
        };
        let name = rest[..close].split(':').next().unwrap_or_default().trim();
        if name.is_empty() {
            in_order += 1;
        } else if let Ok(number) = name.parse::<usize>() {
            by_number = by_number.max(number + 1);
        }
        rest = &rest[close + 1..];
    }
    in_order.max(by_number)
}

/// `println!("Count: " count);`, `println!("Count: %d" % count);`, `println!("{}".format(count));`.
pub(super) fn printed_values(line: &Written) -> Option<Anew> {
    let is_a_print =
        |open: &usize| line.word(*open) == "(" && line.word(open - 1) == "!" && PRINTS.contains(&line.word(open - 2));
    let open = (2..line.count()).find(is_a_print)?;
    let close = line.partner(open)?;
    let at = match line.word(open - 2) {
        "write" | "writeln" => line.find(open + 1, close, |word| word == ",")? + 1,
        _ => open + 1,
    };
    let next = at + 1;
    if !line.is(at, Is::Text) || next >= close {
        return None;
    }
    let inside = line.word(at).strip_prefix('"')?.strip_suffix('"')?;
    let with = |said: &str, values: &[String]| {
        let values: String = values.iter().map(|value| format!(", {value}")).collect();
        let put = line.put(at, close, format!("\"{said}\"{values}"));
        several(
            line,
            words::PRINT_COMMA,
            vec![put],
            "First the text, then the values, each behind a comma.",
        )
    };
    if line.word(next) == "%" {
        let (from, behind) = match line.is_in_brackets(next + 1, close) {
            true => (next + 2, close - 1),
            false => (next + 1, close),
        };
        let values = line.split(from, behind, &[","]);
        let values: Vec<String> = values.iter().map(|(from, behind)| line.raw(*from, *behind)).collect();
        // `println!("Count: {}" % count);` has its places already.
        let as_it_is = (places_in(inside) == values.len()).then(|| inside.to_string());
        return match as_it_is.or_else(|| elsewhere::with_marks_of_rust(inside, values.len())) {
            Some(said) => with(&said, &values),
            None => only_words(words::PRINT_COMMA),
        };
    }
    let is_format =
        line.word(next) == "." && line.word(next + 1) == "format" && line.partner(next + 2) == Some(close - 1);
    let (from, behind) = if is_format {
        (next + 3, close - 1)
    } else if line.word(next) == ";" {
        (next + 1, close)
    } else if line.begins_a_value(next) && line.word(next) != "[" {
        (next, close)
    } else {
        return None;
    };
    let parts = each_value(line, from, behind);
    let is_text = |part: &(usize, usize)| part.1 == part.0 + 1 && line.is(part.0, Is::Text);
    let is_in_pieces = parts.iter().any(is_text);
    let mut said = inside.to_string();
    let mut values: Vec<String> = Vec::new();
    let mut has_marks = false;
    for part in &parts {
        let value = line.raw(part.0, part.1);
        if is_text(part) {
            said.push_str(value.trim_matches('"'));
            continue;
        }
        // `"Say "on" now"`: the word between the two texts is no name of the sketch.
        if is_in_pieces && part.1 == part.0 + 1 && line.is(part.0, Is::Word) && !line.has_name(line.word(part.0)) {
            said.push_str(&format!("\\\"{value}\\\""));
            has_marks = true;
            continue;
        }
        if places_in(&said) <= values.len() {
            let is_apart = is_in_pieces || said.is_empty() || said.ends_with(' ');
            said.push_str(if is_apart { "{}" } else { " {}" });
        }
        values.push(value);
    }
    if has_marks {
        let values: String = values.iter().map(|value| format!(", {value}")).collect();
        let put = line.put(at, close, format!("\"{said}\"{values}"));
        return several(
            line,
            words::QUOTE_IN_TEXT,
            vec![put],
            "The backslash keeps the mark in the text.",
        );
    }
    with(&said, &values)
}

// ------------------------------------------------------------------------------------- calls

/// Whether the sketch makes a function of this name on another line.
fn is_a_function(line: &Written, name: &str) -> bool {
    let makes_it = |number: usize| {
        let names = sketch::names_in(line.sheet.bare(number));
        number != line.line && names.windows(2).any(|pair| pair[0] == "fn" && pair[1] == name)
    };
    (1..=line.sheet.count()).any(makes_it)
}

/// `call blink();`, `fn blink();`: a word before the name of the function.
pub(super) fn called_with_a_word(line: &Written) -> Option<Anew> {
    const MAKES: [&str; 5] = ["fn", "func", "function", "fun", "def"];
    const CALLS: [&str; 7] = ["call", "run", "do", "execute", "exec", "invoke", "perform"];
    let head = line.head();
    let name = head + 1;
    let makes = line.is_one_of(head, &MAKES);
    let has_a_block = line.opens() < line.count() || line.a_brace_follows();
    let is_a_name = line.is(name, Is::Word) && !line.is_a_word_of_rust(name);
    if !makes && !line.is_one_of(head, &CALLS) || !is_a_name || has_a_block || line.stands_in().is_none() {
        return None;
    }
    let is_of_the_sketch = is_a_function(line, line.word(name));
    let mut puts = vec![line.out(head, name)];
    match line.word(name + 1) {
        "(" if is_of_the_sketch || !makes => {}
        "." if !makes => {}
        ";" | "" if is_of_the_sketch => puts.push(line.behind(name, "()")),
        _ => return None,
    }
    several(line, words::CALL_BY_NAME, puts, "The name and its brackets are enough.")
}

/// How many values can be handed over to this word. Nothing when it takes none or cannot be called.
fn callable(line: &Written, at: usize) -> Option<usize> {
    let word = line.word(at);
    let before = at.checked_sub(1).map_or("", |before| line.word(before));
    if !line.is(at, Is::Word) || matches!(before, "fn" | "use" | "let" | "mut" | "::" | "const" | "static") {
        return None;
    }
    let known = kit_guide::named(word);
    let most = |kind: kit_guide::Kind| {
        known
            .iter()
            .filter(|it| it.kind == kind)
            .map(|it| calls::takes(it))
            .max()
    };
    let many = if before == "." {
        most(kit_guide::Kind::Does)
    } else if matches!(word, "println" | "print") {
        Some(2)
    } else if line.has_name(word) {
        None
    } else if stands_alone(word) {
        most(kit_guide::Kind::Alone)
    } else {
        let made = line.sheet.function_line(word).filter(|made| *made != line.line)?;
        let bare = line.sheet.bare(made);
        let (inside, _) = sketch::bracketed(&bare[bare.find('(')?..])?;
        Some(sketch::arguments(&inside).len())
    };
    many.filter(|many| *many > 0)
}

/// `wait_ms 500;`, `wait_ms{500};`, `wait_ms[500];`, `wait_ms = 500;`, `wait_ms 500);`.
pub(super) fn call_brackets(line: &Written) -> Option<Anew> {
    const HEADS: [&str; 9] = ["if", "while", "for", "match", "fn", "use", "struct", "enum", "impl"];
    if line.is_one_of(line.head(), &HEADS) {
        return None;
    }
    let puts = (line.head()..line.count()).find_map(|at| in_round_brackets(line, at, callable(line, at)?))?;
    several(
        line,
        words::CALL_BRACKETS,
        puts,
        "What is handed over stands in round brackets.",
    )
}

fn in_round_brackets(line: &Written, at: usize, many: usize) -> Option<Vec<Put>> {
    let is_a_print = matches!(line.word(at), "println" | "print");
    let has_its_mark = is_a_print && line.word(at + 1) == "!";
    let last = at + usize::from(has_its_mark);
    let mark = if is_a_print && !has_its_mark { "!" } else { "" };
    let next = last + 1;
    let sign = line.word(next);
    if matches!(sign, "{" | "[") {
        let close = line.partner(next)?;
        let ends_there = matches!(line.word(close + 1), "" | ";" | ")" | "," | ".");
        let is_a_block = line.find(next + 1, close, |word| word == ";").is_some();
        let inside = line.raw(next + 1, close);
        let puts = vec![
            line.gap(last, next, ""),
            line.put(next, close + 1, format!("{mark}({inside})")),
        ];
        return (ends_there && !is_a_block).then_some(puts);
    }
    let from = match sign {
        "=" | ":" => next + 1,
        "(" => return None,
        _ if given::is_a_value(line, next) => next,
        _ => return None,
    };
    let is_the_end = |word: &str| matches!(word, ";" | ")" | "}") || word == "," && many == 1;
    let ends = line.find(from, line.count(), is_the_end).unwrap_or(line.count());
    if from >= ends {
        return None;
    }
    let is_opened = (0..ends).any(|open| line.partner(open) == Some(ends));
    let close = if line.word(ends) == ")" && !is_opened { "" } else { ")" };
    Some(vec![
        line.gap(last, from, format!("{mark}(")),
        line.behind(ends - 1, close),
    ])
}

/// `wait_ms(500;)`.
pub(super) fn semicolon_outside(line: &Written) -> Option<Anew> {
    if line.word(line.head()) == "for" {
        return None;
    }
    let is_inside = |at: &usize| line.word(*at) == ";" && line.word(at + 1) == ")";
    let mut puts: Vec<Put> = (1..line.count())
        .filter(is_inside)
        .map(|at| line.out(at, at + 1))
        .collect();
    let last = line.count() - 1;
    if !puts.is_empty() && line.word(last) == ")" {
        puts.push(line.behind(last, ";"));
    }
    several(
        line,
        words::SEMICOLON_OUTSIDE,
        puts,
        "The bracket closes first, then comes the semicolon.",
    )
}

// -------------------------------------------------------------------------------------- dots

const ONE: &str = "One dot stands between the two.";

/// `board->led.on();`, `board led.on();`, `board.led.on.();`.
pub(super) fn one_dot(line: &Written) -> Option<Anew> {
    let is_before_brackets = |at: &usize| line.word(*at) == "." && line.word(at + 1) == "(";
    let mut puts: Vec<Put> = (1..line.count())
        .filter(is_before_brackets)
        .map(|at| line.out(at, at + 1))
        .collect();
    puts.extend(dots(line, &["->", "..", ":", ",", ""]));
    several(line, words::ONE_DOT, puts, ONE)
}

/// `board..led.on();`, which the parser reads as a range.
pub(super) fn two_dots_for_one(line: &Written) -> Option<Anew> {
    several(line, words::ONE_DOT, dots(line, &[".."]), ONE)
}

/// Dots for what stands between a thing and what is asked of it. An empty sign is a mere gap.
fn dots(line: &Written, between: &[&str]) -> Vec<Put> {
    let board = line.sheet.board().map(|(name, _)| name);
    let is_in_brackets = |at: usize| {
        let is_around = |open: usize| line.partner(open).is_none_or(|close| close > at);
        (0..at).any(|open| matches!(line.word(open), "(" | "[") && is_around(open))
    };
    let mut puts = Vec::new();
    let mut at = 0;
    while at < line.count() {
        let is_asked_of = at
            .checked_sub(1)
            .is_some_and(|before| matches!(line.word(before), "." | "::"));
        let is_a_thing = line.is(at, Is::Word) && !line.is_a_word_of_rust(at) && line.has_name(line.word(at));
        if !is_a_thing || is_asked_of {
            at += 1;
            continue;
        }
        let is_the_board = board.as_deref() == Some(line.word(at));
        let mut last = at;
        loop {
            let brackets = line
                .partner(last + 1)
                .filter(|_| matches!(line.word(last + 1), "(" | "["));
            if let Some(close) = brackets.filter(|_| !line.stands_apart(last + 1)) {
                last = close;
                continue;
            }
            let sign = line.word(last + 1);
            if sign == "." && line.is(last + 2, Is::Word) {
                last += 2;
                continue;
            }
            let is_a_sign = matches!(sign, "->" | ".." | ":" | ",") && between.contains(&sign);
            let next = last + 1 + usize::from(is_a_sign);
            let name = line.word(next);
            let goes_on = matches!(line.word(next + 1), "(" | "." | "->" | "..");
            let is_asked = stands_behind_a_dot(name) && !line.has_name(name) && goes_on;
            let is_a_dot = line.is(next, Is::Word)
                && match sign {
                    "->" if is_a_sign => true,
                    ".." if is_a_sign => is_asked || is_the_board && last == at,
                    ":" | "," if is_a_sign => is_asked && !is_in_brackets(last),
                    _ => !is_a_sign && between.contains(&"") && is_asked && name != "is",
                };
            if !is_a_dot {
                break;
            }
            puts.push(line.gap(last, next, "."));
            last = next;
        }
        at = last + 1;
    }
    puts
}

// ------------------------------------------------------------------------------- the end of a line

fn is_balanced(line: &Written) -> bool {
    let opened = (0..line.count()).filter(|at| matches!(line.word(*at), "(" | "[" | "{"));
    let closed = (0..line.count())
        .filter(|at| matches!(line.word(*at), ")" | "]" | "}"))
        .count();
    let pairs: Option<Vec<usize>> = opened.map(|at| line.partner(at)).collect();
    pairs.is_some_and(|pairs| pairs.len() == closed)
}

/// `board.led.on(),`, `wait_ms(500).`, `let count = 5:`.
pub(super) fn ends_with_semicolon(line: &Written) -> Option<Anew> {
    const HEADS: [&str; 14] = [
        "if", "while", "for", "loop", "else", "match", "fn", "struct", "enum", "elif", "case", "default", "impl", "use",
    ];
    let last = line.count() - 1;
    let help = match line.word(last) {
        "," | "." => words::ENDS_WITH_SEMICOLON,
        ":" => words::SEMICOLON_NOT_COLON,
        _ => return None,
    };
    let is_a_line = last > 0 && line.ends_a_value(last - 1) && is_balanced(line) && is_in_code(line);
    if !is_a_line || line.is_one_of(line.head(), &HEADS) {
        return None;
    }
    let (from, to, _) = line.out(last, last + 1);
    several(
        line,
        help,
        vec![(from, to, ";".to_string())],
        "The line ends with a semicolon.",
    )
}
