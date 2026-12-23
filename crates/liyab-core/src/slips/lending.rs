//! What a function is handed: a copy, the thing itself, or a loan of it. And the copies that a
//! `for` hands out of a list.

use super::sketch::{arguments, bracket_around, bracketed, is_a_name, names_in, places_of, value_before};
use super::takes::{beginnings, made_to_change};
use super::*;

/// The signs that give a name a new value, with the space behind them.
const SETS: [&str; 6] = ["= ", "+= ", "-= ", "*= ", "/= ", "%= "];

/// One value that a function of the sketch takes.
struct Given {
    function: String,
    /// The line the function begins on.
    line: usize,
    /// Which of its values it is, counted from zero.
    which: usize,
    name: String,
    kind: String,
    /// The columns `name: Kind` stands at in that line: the first, and the one behind it.
    from: usize,
    to: usize,
}

impl Given {
    fn of(sheet: &Sheet, line: usize, function: &str, which: usize) -> Option<Given> {
        let bare = sheet.bare(line);
        let open = places_of(bare, function).first()? + function.chars().count();
        let (inside, taken) = bracketed(&cut(bare, open, usize::MAX))?;
        let all = arguments(&inside);
        let written = all.get(which)?;
        let (name, kind) = written.split_once(':')?;
        let name = name.trim();
        let name = name.strip_prefix("mut ").unwrap_or(name).trim();
        let kind = kind.trim();
        let back = cut(bare, open + taken, usize::MAX);
        let hands_it_back = back
            .split_once("->")
            .is_some_and(|(_, back)| names_in(back).iter().any(|word| word == kind));
        let is_a_method = names_in(all.first()?).iter().any(|word| word == "self");
        if is_a_method || hands_it_back || !is_a_name(name) || kind.starts_with('&') {
            return None;
        }
        let from = *beginnings(bare, open)?.get(which)?;
        Some(Given {
            function: function.to_string(),
            line,
            which,
            name: name.to_string(),
            kind: kind.to_string(),
            from,
            to: from + written.chars().count(),
        })
    }

    /// The value lent instead of given: in the function's own line and in every call.
    fn lent(&self, slip: &Slip) -> Option<Vec<Change>> {
        let sheet = &slip.sheet;
        let mut is_changed = names::library(&self.kind).is_some() && self.kind != "I2c";
        for line in self.line..=sheet.last_of(self.line) {
            let bare = sheet.bare(line);
            for column in places_of(bare, &self.name) {
                if line == self.line && column < self.to {
                    continue;
                }
                // Handed on as a whole: that is not for here.
                let behind = cut(bare, column + self.name.chars().count(), usize::MAX);
                let asked = behind.strip_prefix('.')?;
                let word = names_in(asked).into_iter().next()?;
                let rest = asked[word.len()..].trim_start();
                let gets_a_value = SETS.iter().any(|sign| rest.starts_with(sign));
                let may_change_it = sheet
                    .function_line(&word)
                    .is_some_and(|line| sheet.bare(line).contains("&mut self"));
                is_changed |= gets_a_value || may_change_it;
            }
        }
        let loan = if is_changed { "&mut " } else { "&" };
        let anew = format!("{}: {loan}{}", self.name, self.kind);
        let mut changes = vec![sheet.change(self.line, self.from, self.to, anew)];
        changes.extend(self.in_every_call(slip, loan, false)?);
        Some(changes)
    }

    fn in_every_call(&self, slip: &Slip, loan: &str, only_names: bool) -> Option<Vec<Change>> {
        let sheet = &slip.sheet;
        let mut changes: Vec<Change> = Vec::new();
        for (number, column) in sheet.places_of(&self.function) {
            let bare = sheet.bare(number);
            let open = column + self.function.chars().count();
            let is_a_call = cut(bare, open, open + 1) == "(" && !cut(bare, 1, column).ends_with('.');
            if number == self.line || !is_a_call {
                continue;
            }
            let from = *beginnings(bare, open)?.get(self.which)?;
            let handed = cut(bare, from, usize::MAX);
            let of = names_in(&handed).into_iter().next()?;
            if handed.starts_with('&') {
                return None;
            }
            if only_names {
                let is_alone = handed.strip_prefix(of.as_str())?.starts_with([',', ')']);
                let is_made_here = sheet.made(&of, number).is_some_and(|made| made.word == "let");
                if !is_alone || !is_made_here {
                    return None;
                }
            }
            let made = (loan == "&mut ").then(|| made_to_change(slip, &of, number)).flatten();
            for change in [Some(sheet.change(number, from, from, loan)), made]
                .into_iter()
                .flatten()
            {
                if !changes.contains(&change) {
                    changes.push(change);
                }
            }
        }
        (!changes.is_empty()).then_some(changes)
    }
}

/// A value handed to a function in one round of the loop, and gone in the next.
pub(super) fn given_away(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let mark = slip.mark_saying("value moved here")?;
    let bare = sheet.bare(mark.line);
    let ('(', open) = bracket_around(bare, mark.column)? else {
        return None;
    };
    let which = beginnings(bare, open)?.iter().position(|from| *from == mark.column)?;
    let function = names_in(&cut(bare, 1, open)).pop()?;
    let given = Given::of(sheet, sheet.function_line(&function)?, &function, which)?;
    let is_of_the_sketch = ["struct", "enum"]
        .iter()
        .any(|word| sheet.type_line(word, &given.kind).is_some());
    if let Some(change) = is_of_the_sketch
        .then(|| sheet.derive_above(&given.kind, "Clone, Copy"))
        .flatten()
    {
        let says = "A copy goes to the function, and the name keeps its value.";
        return say(words::NOT_COPIED, own(vec![change], says));
    }
    only(own(
        given.lent(slip)?,
        "The function borrows it, and each line that calls it lends it.",
    ))
}

/// `fn add_one(count: u32) { count += 1; }`: what is counted there is a copy.
pub(super) fn changes_a_copy(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let name = if slip.has("immutable argument") {
        slip.name(0)
    } else if slip.begins("cannot assign to") && slip.has("is not declared as mutable") {
        slip.name(1)
    } else {
        return None;
    };
    let line = sheet.function_of(slip.line)?;
    let header = sheet.bare(line);
    let function = names_in(header).into_iter().skip_while(|word| word != "fn").nth(1)?;
    let open = places_of(header, &function).first()? + function.chars().count();
    let (inside, _) = bracketed(&cut(header, open, usize::MAX))?;
    let is_it = |one: &String| names_in(one).first().is_some_and(|first| first == name);
    let which = arguments(&inside).iter().position(is_it)?;
    let given = Given::of(sheet, line, &function, which)?;
    if header.contains("->") {
        return None;
    }
    let long = name.chars().count();
    let mut changes = vec![sheet.change(line, given.from, given.to, format!("{name}: &mut {}", given.kind))];
    for number in line + 1..=sheet.last_of(line) {
        let bare = sheet.bare(number);
        let places = places_of(bare, name);
        if places.is_empty() {
            continue;
        }
        // Used in any other way it is a copy on purpose.
        let mut behind = bare.trim_start().strip_prefix(name)?;
        if behind.starts_with('[') {
            let long: usize = behind.chars().take(bracketed(behind)?.1).map(char::len_utf8).sum();
            behind = &behind[long..];
        } else if let Some(rest) = behind.strip_prefix('.') {
            behind = rest.trim_start_matches(|letter: char| letter.is_alphanumeric() || letter == '_');
        }
        if !SETS.iter().any(|sign| behind.trim_start().starts_with(sign)) {
            return None;
        }
        for column in places {
            let next = cut(bare, column + long, column + long + 1);
            if next != "[" && next != "." {
                changes.push(sheet.change(number, column, column, "*"));
            }
        }
    }
    changes.extend(given.in_every_call(slip, "&mut ", true)?);
    let says = "The function borrows it, changes it itself, and each line that calls it lends it.";
    say(words::CHANGES_A_COPY, own(changes, says))
}

/// `width = width;` in `fn set(&mut self, width: i32)`.
pub(super) fn set_in_self(slip: &Slip) -> Option<Found> {
    let name = slip.has("immutable argument").then(|| slip.name(0))?;
    let sheet = &slip.sheet;
    let line = sheet.function_of(slip.line)?;
    let header = sheet.bare(line);
    let parts = sheet.inside_of("struct", &structs::type_around(sheet, line)?)?;
    let has_self = names_in(header).iter().any(|word| word == "self");
    if !has_self || !parts.iter().any(|part| part == name) {
        return None;
    }
    let mut changes = vec![slip.before_mark("self.")];
    if let Some(at) = header.find("&self") {
        let column = header[..at].chars().count() + 2;
        changes.push(sheet.change(line, column, column, "mut "));
    }
    let says = "The part of the struct gets the value that was handed in.";
    say_with_line(slip, words::SELF_NEEDED, own(changes, says))
}

/// `for value in list { value += 1; }`: what changes is a copy.
pub(super) fn changed_in_a_for(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let name = slip.has("cannot assign twice").then(|| slip.name(0))?;
    let mark = slip.mark_saying("first assignment to")?;
    let bare = sheet.bare(mark.line);
    let (walks, behind) = bare.trim_start().strip_prefix("for ")?.split_once(" in ")?;
    let list = behind.trim_end().strip_suffix('{')?.trim();
    if walks.trim() != name {
        return None;
    }
    if list.contains("..") {
        return say(words::COUNTED_BY_FOR, Mend::Drop);
    }
    let is_made_here = sheet.made(list, mark.line).is_some_and(|made| made.word == "let");
    if !is_a_name(list) || !is_made_here {
        return say(words::CHANGED_IN_A_LIST, Mend::Drop);
    }
    let at = *places_of(bare, list).last()?;
    let mut changes = vec![sheet.change(mark.line, at, at, "&mut ")];
    changes.extend(made_to_change(slip, list, mark.line));
    for line in mark.line + 1..sheet.last_of(mark.line) {
        let bare = sheet.bare(line);
        for column in places_of(bare, name) {
            if cut(bare, column + name.chars().count(), column + name.chars().count() + 1) != "." {
                changes.push(sheet.change(line, column, column, "*"));
            }
        }
    }
    let says = "The list lends its values one by one, and the star reaches each of them.";
    say(words::CHANGED_IN_A_LIST, own(changes, says))
}

/// What a `for` or a `filter` lends out of a list, used as if it were the value itself.
pub(super) fn from_a_list(slip: &Slip) -> Option<Found> {
    the_pair_turned(slip)
        .or_else(|| added_up(slip))
        .or_else(|| reached_to_compare(slip))
}

/// `for (value, place) in list.iter().enumerate()`: the place comes first.
fn the_pair_turned(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let name = slip.marked();
    if !slip.label.contains("found `usize`") || !is_a_name(&name) {
        return None;
    }
    let is_around = |line: &usize| {
        let bare = sheet.bare(*line).trim_start();
        bare.starts_with("for (") && bare.contains(".enumerate()") && sheet.last_of(*line) >= slip.line
    };
    let line = (1..slip.line).rev().find(is_around)?;
    let bare = sheet.bare(line);
    let open = bare.chars().position(|letter| letter == '(')? + 1;
    let (inside, taken) = bracketed(&cut(bare, open, usize::MAX))?;
    let [first, second] = <[String; 2]>::try_from(arguments(&inside)).ok()?;
    if first != name || !is_a_name(&second) {
        return None;
    }
    let mut changes = vec![sheet.change(line, open, open + taken, format!("({second}, {first})"))];
    if bare.contains(".iter()") {
        changes.push(slip.before_mark("*"));
    }
    say(
        words::PAIR_TURNED,
        own(changes, "The place first, then what stands there."),
    )
}

/// `sum = value;` where a `for` lends the values one by one.
fn added_up(slip: &Slip) -> Option<Found> {
    const ADDED: [&str; 3] = ["sum", "total", "average"];
    const NUMBERS: [&str; 11] = [
        "{integer}",
        "{float}",
        "i32",
        "u32",
        "f32",
        "u8",
        "u16",
        "i16",
        "usize",
        "u64",
        "i64",
    ];
    let is_a_lent_number = NUMBERS
        .iter()
        .any(|kind| slip.label.contains(&format!("found `&{kind}`")));
    let before = slip.before();
    let name = before.trim().strip_suffix('=')?.trim();
    let walks = format!("for {} in ", slip.marked());
    let is_walked =
        |line: usize| slip.sheet.bare(line).trim_start().starts_with(&walks) && slip.sheet.last_of(line) >= slip.line;
    if !is_a_lent_number || !is_a_name(name) || !(1..slip.line).any(is_walked) {
        return None;
    }
    if ADDED.iter().any(|word| name.contains(word)) {
        let change = slip.sheet.change(slip.line, slip.column - 2, slip.column - 1, "+=");
        return say_with_line(
            slip,
            words::ADDS_UP,
            own(vec![change], "Every round adds one more value."),
        );
    }
    say_with_line(
        slip,
        words::POINTS_TO,
        own(vec![slip.before_mark("*")], "The star reaches the number itself."),
    )
}

/// `list.iter().filter(|value| value > 3)`: what is compared is lent.
fn reached_to_compare(slip: &Slip) -> Option<Found> {
    let wanted = *in_backticks(slip.label).first()?;
    let loans = wanted.chars().take_while(|letter| *letter == '&').count();
    let is_a_number = slip.label.ends_with("found integer") || slip.label.ends_with("found floating-point number");
    if loans == 0 || !matches!(&wanted[loans..], "_" | "{integer}" | "{float}") || !is_a_number {
        return None;
    }
    let bare = slip.bare();
    let before = cut(&bare, 1, slip.column);
    let ahead = before.trim_end();
    let sign = [">=", "<=", "==", "!=", ">", "<"]
        .into_iter()
        .find(|sign| ahead.ends_with(sign))?;
    let from = value_before(&bare, ahead.chars().count() - sign.len() + 1)?;
    let change = slip.sheet.change(slip.line, from, from, "*".repeat(loans));
    say_with_line(
        slip,
        words::POINTS_TO,
        own(vec![change], "The stars reach the number itself."),
    )
}

/// `str` without its `&`, wherever the sketch writes it: `&str`, and `&'static str` where the
/// text has to stay for good, in a struct and where a function hands it back.
pub(super) fn texts_held(sheet: &Sheet) -> Vec<Change> {
    let mut changes = Vec::new();
    for (line, column) in sheet.places_of("str") {
        let bare = sheet.bare(line);
        let before = cut(bare, 1, column);
        let before = before.trim_end();
        let is_behind_a_colon = before.ends_with([':', '[', '(', ',']) && !before.ends_with("::");
        let is_a_kind = is_behind_a_colon || before.ends_with("->") || before.ends_with("Option<");
        if !is_a_kind || cut(bare, column + 3, usize::MAX).starts_with("::") {
            continue;
        }
        let is_made_here = ["const ", "static ", "let ", "fn "]
            .iter()
            .any(|word| before.contains(word));
        let is_a_part = sheet.function_of(line).is_none() && !is_made_here;
        let put = if before.contains("->") || is_a_part {
            "&'static "
        } else {
            "&"
        };
        changes.push(sheet.change(line, column, column, put));
    }
    changes
}
