//! A struct and what belongs to it: its parts with their kinds, the functions in its `impl`
//! block, and how one is made.

use super::kinds::{fraction_of, whole_of};
use super::sketch::{arguments, bracket_around, bracketed, names_in, places_of};
use super::*;

pub(super) fn found(slip: &Slip) -> Option<Found> {
    a_function_outside(slip)
        .or_else(|| a_function_in_a_struct(slip))
        .or_else(|| values_in_the_plan(slip))
        .or_else(|| made_by_order(slip))
}

/// The type whose `impl` block a line stands in.
pub(super) fn type_around(sheet: &Sheet, line: usize) -> Option<String> {
    let is_around =
        |first: &usize| sheet.bare(*first).trim_start().starts_with("impl") && sheet.last_of(*first) >= line;
    let first = (1..line).rev().find(is_around)?;
    names_in(sheet.bare(first)).pop()
}

/// `Spot { x: 3, y: 4 }` from the values in their order.
pub(super) fn with_its_parts(sheet: &Sheet, kind: &str, values: &[String]) -> Option<String> {
    let parts = sheet.inside_of("struct", kind)?;
    if parts.is_empty() || parts.len() != values.len() {
        return None;
    }
    let given: Vec<String> = parts
        .iter()
        .zip(values)
        .map(|(part, value)| format!("{part}: {value}"))
        .collect();
    Some(format!("{kind} {{ {} }}", given.join(", ")))
}

/// Whether what follows these letters stands between the braces of `Rect { ... }`.
pub(super) fn is_in_a_struct(before: &str) -> bool {
    let mut closed = 0usize;
    for (at, letter) in before.char_indices().rev() {
        match letter {
            '}' => closed += 1,
            '{' if closed > 0 => closed -= 1,
            '{' => {
                let is_no_letter = |letter: char| !(letter.is_alphanumeric() || letter == '_');
                let kind = before[..at].trim_end().rsplit(is_no_letter).next().unwrap_or("");
                return kind.starts_with(char::is_uppercase);
            }
            _ => {}
        }
    }
    false
}

/// `fn area(&self) -> i32 {` with no `impl` block around it.
fn a_function_outside(slip: &Slip) -> Option<Found> {
    if !slip.has("parameter is only allowed in associated functions") {
        return None;
    }
    let mend = match in_its_impl(slip) {
        Some(changes) => own(changes, "The block says whose function it is."),
        None => Mend::Drop,
    };
    say(words::FUNCTION_IN_IMPL, mend)
}

fn in_its_impl(slip: &Slip) -> Option<Vec<Change>> {
    let sheet = &slip.sheet;
    let first = sheet.function_of(slip.line)?;
    let last = sheet.last_of(first);
    let mut parts: Vec<String> = Vec::new();
    for line in first..=last {
        let bare = sheet.bare(line);
        for column in places_of(bare, "self") {
            let behind = cut(bare, column + "self".len(), usize::MAX);
            let Some(asked) = behind.strip_prefix('.') else {
                continue;
            };
            let part = names_in(asked).into_iter().next()?;
            if !asked.strip_prefix(part.as_str())?.starts_with('(') && !parts.contains(&part) {
                parts.push(part);
            }
        }
    }
    let has_them_all = |name: &String| {
        let inside = sheet.inside_of("struct", name).unwrap_or_default();
        parts.iter().all(|part| inside.contains(part))
    };
    let types: Vec<String> = sheet.types("struct").into_iter().filter(has_them_all).collect();
    let [kind] = types.as_slice() else {
        return None;
    };
    let has_code = |line: &usize| !sheet.line(*line).trim().is_empty();
    let mut changes = vec![sheet.change(first, 1, 1, format!("impl {kind} {{\n    "))];
    changes.extend(
        (first + 1..=last)
            .filter(has_code)
            .map(|line| sheet.change(line, 1, 1, "    ")),
    );
    changes.push(sheet.before_line(last + 1, "}"));
    Some(changes)
}

/// A function between the parts of a struct, as in C++ or Java.
fn a_function_in_a_struct(slip: &Slip) -> Option<Found> {
    if !slip.has("functions are not allowed in struct definitions") {
        return None;
    }
    let says = "The struct ends behind its parts, and the `impl` block holds what it can do.";
    say(words::FUNCTION_IN_STRUCT, own_if(out_of_the_struct(slip), says))
}

fn out_of_the_struct(slip: &Slip) -> Option<Change> {
    let sheet = &slip.sheet;
    let mark = slip.mark_saying("while parsing this struct")?;
    let name = cut(sheet.bare(mark.line), mark.column, mark.end_column);
    let last = sheet.last_of(mark.line);
    let mut line = slip.line;
    while line < last {
        let bare = sheet.bare(line).trim();
        if bare.contains("fn ") {
            line = sheet.last_of(line) + 1;
        } else if bare.is_empty() || bare.starts_with("#[") {
            line += 1;
        } else {
            // A part behind the functions: where the struct would end is not plain.
            return None;
        }
    }
    let belongs_to_it = |line: &usize| {
        let line = sheet.line(*line).trim_start();
        line.starts_with("//") || line.starts_with("#[")
    };
    let first = (mark.line + 1..slip.line)
        .rev()
        .take_while(belongs_to_it)
        .last()
        .unwrap_or(slip.line);
    let ends = format!("}}\n\nimpl {name} {{");
    Some(match sheet.line(first - 1).trim().is_empty() {
        true => sheet.line_anew(first - 1, &ends),
        false => sheet.before_line(first, &ends),
    })
}

/// `struct Rect { width = 3, }`: values where the kinds belong.
fn values_in_the_plan(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let mark = slip
        .mark_saying("while parsing this struct")
        .filter(|_| slip.has("expected `:`, found `=`"))?;
    let name = cut(sheet.bare(mark.line), mark.column, mark.end_column);
    if sheet.type_line("struct", &name) != Some(mark.line) {
        return None;
    }
    let lines = (mark.line + 1..sheet.last_of(mark.line)).filter(|line| sheet.bare(*line).contains('='));
    let changes: Option<Vec<Change>> = lines.map(|line| as_a_kind(sheet, line)).collect();
    let says = "The kinds of these values. What each one holds is said where one is made.";
    say(words::STRUCT_NAMES_KINDS, own(changes.unwrap_or_default(), says))
}

/// `width = 3,` as a part of the plan: `width: i32,`.
fn as_a_kind(sheet: &Sheet, line: usize) -> Option<Change> {
    let bare = sheet.bare(line);
    let sign = bare.chars().position(|letter| letter == '=')? + 1;
    let from = cut(bare, 1, sign).trim_end().chars().count() + 1;
    let to = bare.trim_end().chars().count() + 1;
    let value = cut(sheet.line(line), sign + 1, to);
    let value = value.trim().trim_end_matches([',', ';']).trim();
    let kind = if whole_of(value).is_some() {
        "i32"
    } else if fraction_of(value).is_some() {
        "f32"
    } else if value.starts_with('"') {
        "&'static str"
    } else if value.starts_with('\'') {
        "char"
    } else if matches!(value, "true" | "false") {
        "bool"
    } else {
        return None;
    };
    Some(sheet.change(line, from, to, format!(": {kind},")))
}

/// `Spot { 3, 4 }`: the values in their order, without the names of the parts.
fn made_by_order(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let mark = slip
        .mark_saying("while parsing this struct")
        .filter(|mark| mark.line == slip.line)?;
    let name = cut(sheet.bare(slip.line), mark.column, mark.end_column);
    let begins_a_value = |letter: char| letter.is_ascii_digit() || matches!(letter, '"' | '\'' | '-' | '(');
    let is_a_value = slip.source.chars().nth(slip.column - 1).is_some_and(begins_a_value);
    let is_of_the_sketch = sheet.type_line("struct", &name).is_some_and(|line| line != slip.line);
    if !slip.has("expected identifier, found") || !is_a_value || !is_of_the_sketch {
        return None;
    }
    let behind = cut(slip.source, mark.end_column, usize::MAX);
    let spaces = behind.chars().take_while(|letter| *letter == ' ').count();
    let change = bracketed(behind.trim_start()).and_then(|(inside, taken)| {
        let made = with_its_parts(sheet, &name, &arguments(&inside))?;
        Some(sheet.change(slip.line, mark.column, mark.end_column + spaces + taken, made))
    });
    say_with_line(
        slip,
        words::PARTS_BY_NAME,
        own_if(change, "Each value with the name of its part."),
    )
}

/// `println!("{width}")` in a function of a struct: between the braces stands a plain name only.
pub(super) fn a_part_in_a_text(slip: &Slip) -> Option<Found> {
    if !slip.advises("available field in a format string") {
        return None;
    }
    let says = "Between the braces of a text stands a plain name. What belongs to `self` stands behind the text.";
    say_with_line(
        slip,
        words::SELF_NEEDED,
        own(behind_the_text(slip).unwrap_or_default(), says),
    )
}

fn behind_the_text(slip: &Slip) -> Option<Vec<Change>> {
    let sheet = &slip.sheet;
    let parts = sheet.inside_of("struct", &type_around(sheet, slip.line)?)?;
    let (_, open) = bracket_around(sheet.bare(slip.line), slip.column)?;
    let (_, taken) = bracketed(&cut(slip.source, open, usize::MAX))?;
    let close = open + taken - 1;
    let letters: Vec<char> = slip.source.chars().collect();
    let mut shown: Vec<(usize, String)> = Vec::new();
    let mut has_an_empty_place = false;
    for at in open..close - 1 {
        if letters[at] != '{' || letters[at - 1] == '{' || letters[at + 1] == '{' {
            continue;
        }
        let belongs_to_it = |letter: &&char| letter.is_alphanumeric() || **letter == '_';
        let name: String = letters[at + 1..].iter().take_while(belongs_to_it).collect();
        if name.is_empty() {
            has_an_empty_place = true;
        } else if parts.contains(&name) {
            shown.push((at + 2, name));
        }
    }
    let mut changes = Vec::new();
    let mut handed: Vec<String> = Vec::new();
    for (column, name) in shown {
        let one = match has_an_empty_place {
            true => format!("{name} = self.{name}"),
            false => format!("self.{name}"),
        };
        if !has_an_empty_place {
            changes.push(sheet.change(slip.line, column, column + name.chars().count(), ""));
        }
        if !has_an_empty_place || !handed.contains(&one) {
            handed.push(one);
        }
    }
    if handed.is_empty() {
        return None;
    }
    changes.push(sheet.change(slip.line, close, close, format!(", {}", handed.join(", "))));
    Some(changes)
}
