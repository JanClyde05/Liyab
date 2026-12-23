//! What stands between braces, one part to a line or all in one: the parts of a `struct`, the
//! cases of an `enum` or a `match`, the values of a list.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    /// Names with their types: the inside of a `struct`.
    Types,
    /// Names with their values: `Spot { x: 1 }`.
    Values,
    /// The cases of a `match`.
    Cases,
    /// The cases of an `enum`, or a list.
    Others,
}

/// What a bracket holds. Nothing for a block of code.
fn held_by(line: &Written, open: usize) -> Option<Held> {
    match line.word(open) {
        "[" => return Some(Held::Others),
        "{" if line.is_of_a_struct(open) => return Some(Held::Values),
        "{" => {}
        _ => return None,
    }
    let begins = (0..open)
        .rev()
        .find(|at| matches!(line.word(*at), "{" | "}" | ";"))
        .map_or(0, |at| at + 1);
    let mut before: Vec<String> = (begins..open).map(|at| line.word(at).to_string()).collect();
    if before.is_empty() {
        // The brace stands on a line of its own.
        let above = code_above(line.sheet, line.line);
        before = above.map_or_else(Vec::new, |above| sketch::names_in(line.sheet.bare(above)));
    }
    let kinds = [("struct", Held::Types), ("enum", Held::Others), ("match", Held::Cases)];
    kinds
        .into_iter()
        .find(|(word, _)| before.iter().any(|it| it == word))
        .map(|(_, held)| held)
}

/// What has to change in one part, the comma left aside, and the habit behind it.
fn inside_anew(line: &Written, held: Held, from: usize, behind: usize) -> (Option<Help>, Vec<Put>) {
    let as_it_is = (None, Vec::new());
    match held {
        Held::Types => {
            let is_before_the_name = |at: &usize| matches!(line.word(*at), "pub" | "let" | "mut");
            let name = from + (from..behind).take_while(is_before_the_name).count();
            let shown = if line.word(from) == "pub" { "pub " } else { "" };
            let Some(anew) = blocks::what_is_taken(line, name, behind) else {
                return as_it_is;
            };
            let anew = format!("{shown}{}", anew.replace(": &str", ": &'static str"));
            if anew.contains(": &[") || anew == line.raw(from, behind) {
                return as_it_is;
            }
            (Some(words::TYPE_BEHIND), vec![line.put(from, behind, anew)])
        }
        Held::Values => {
            let has_a_colon = line.find(from, behind, |word| word == ":").is_some();
            match line.find(from + 1, behind, |word| word == "=") {
                Some(at) if !has_a_colon => (Some(words::FIELD_WITH_COLON), vec![line.gap(at - 1, at + 1, ": ")]),
                _ => as_it_is,
            }
        }
        Held::Cases => {
            if line.find(from, behind, |word| word == "=>").is_some() {
                return as_it_is;
            }
            let Some(at) = line.find(from + 1, behind, |word| matches!(word, "->" | ":" | "=")) else {
                return as_it_is;
            };
            let mut puts = vec![line.put_apart(at, at + 1, "=>")];
            match line.word(from) {
                "case" if at > from + 1 => puts.push((line.column(from), line.column(from + 1), String::new())),
                "default" | "else" if at == from + 1 => puts.push(line.put(from, from + 1, "_")),
                _ => {}
            }
            (Some(words::MATCH_ARROW), puts)
        }
        Held::Others => as_it_is,
    }
}

/// The lines below a bracket that each begin a part, with whether it ends on the same line, and
/// whether one more stands before the closing bracket. None when nothing closes it.
fn parts_below<'a>(line: &Written<'a>, number: usize) -> (Vec<(Written<'a>, bool)>, bool) {
    let mut parts = Vec::new();
    let mut depth = 1i32;
    for below in number + 1..=line.sheet.count() {
        let Some(row) = Written::of(line.slip, line.sheet, below) else {
            continue;
        };
        let begins_a_part = depth == 1;
        for at in 0..row.count() {
            match row.word(at) {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return (parts, begins_a_part && at > 0);
            }
        }
        if begins_a_part {
            parts.push((row, depth == 1));
        }
    }
    (Vec::new(), false)
}

/// Semicolons for commas, commas that are missing, and the other slips in the lines of a `struct`,
/// an `enum`, a `match` or a list: all of them at once.
pub(super) fn lines_of_a_list(line: &Written) -> Option<Anew> {
    let last = line.count() - 1;
    let (number, column) = match line.word(last) {
        "{" | "[" => (line.line, line.column(last)),
        _ => line.stands_in()?,
    };
    let around = Written::of(line.slip, line.sheet, number)?;
    let open = around.at_column(column).filter(|open| open + 1 == around.count())?;
    let held = held_by(&around, open)?;
    let (parts, has_more) = parts_below(line, number);
    let mut help = None;
    let mut lines = Vec::new();
    for (at, (part, is_whole)) in parts.iter().enumerate() {
        if part.word(0) == "#" {
            continue;
        }
        let last = part.count() - 1;
        let has_a_sign = matches!(part.word(last), "," | ";");
        let behind = if has_a_sign { last } else { last + 1 };
        let (why, mut puts) = inside_anew(part, held, 0, behind);
        let is_a_block = held == Held::Cases && part.word(last) == "}";
        let has_another = has_more || at + 1 < parts.len();
        if part.word(last) == ";" {
            puts.push(part.put(last, last + 1, ","));
        } else if *is_whole && has_another && !has_a_sign && !is_a_block {
            puts.push(part.behind(last, ","));
        }
        if !puts.is_empty() {
            help = help.or(why);
            lines.push((part.line, part.with(puts)));
        }
    }
    (!lines.is_empty()).then(|| Anew {
        help: help.unwrap_or(words::COMMA_AFTER_EACH),
        lines,
        added: Vec::new(),
        says: "Every part is written alike, with a comma behind it.",
    })
}

/// The same in one line: `Spot { x = 1 }`, `struct Spot { x i32; y i32 }`.
pub(super) fn field_with_colon(line: &Written) -> Option<Anew> {
    let mut help = None;
    let mut puts = Vec::new();
    for open in 1..line.count() {
        let Some(close) = line.partner(open).filter(|_| line.word(open) == "{") else {
            continue;
        };
        let Some(held) = held_by(line, open) else {
            continue;
        };
        for (from, behind) in line.split(open + 1, close, &[",", ";"]) {
            let (why, anew) = inside_anew(line, held, from, behind);
            help = help.or(why);
            puts.extend(anew);
            if line.word(behind) == ";" {
                puts.push(line.put(behind, behind + 1, ","));
            }
        }
    }
    let help = help.unwrap_or(words::COMMA_AFTER_EACH);
    several(line, help, puts, "Every part is written alike, with a comma behind it.")
}
