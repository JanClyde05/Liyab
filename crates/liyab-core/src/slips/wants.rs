//! What a place asks of the value that stands in it.
//!
//! `{}` wants a value that can be shown, `for` a row of values, the brackets of a list a place
//! that is counted in `usize`. The compiler calls all of this `E0277` and speaks of traits that
//! are not implemented. A beginner has no traits yet, but has a place and a value. So the words
//! here are about these two, and the line is written as it was most likely meant.

use super::calls::Asked;
use super::kinds::{
    as_kind, asked_with_is, bare_kind, brackets_missing, fraction_of, holds_number, inner, is_readable, itself,
    name_for, parts_of_a_reading, question_in, question_of, reading_of, reads_something, short, sort_of, still_inside,
    text_of, thing_of, unquoted, what_is_lost, whole_of, without_fraction, Sort,
};
use super::names::brackets_at;
use super::sketch::{arguments, bracketed, is_a_name, is_one_piece, places_of, value_before};
use super::*;
use crate::kit_guide::Kind;

pub(super) fn found(slip: &Slip) -> Option<Found> {
    const RULES: [fn(&Slip) -> Option<Found>; 15] = [
        nothing_can_fail,
        looked_at_right_here,
        another_kind,
        a_place,
        shown,
        bits_of_a_whole,
        gone_through,
        a_pin_of_the_chip,
        repeated,
        in_order,
        gathered,
        shared,
        held_with_a_loan,
        a_future,
        a_skill_of_its_own,
    ];
    RULES.iter().find_map(|rule| rule(slip))
}

// ------------------------------------------------------------------------------ what they share

const CUT_OFF: &str = "The fraction is cut off: 3.9 becomes 3.";
const SAME_NUMBER: &str = "The same number, to count with.";

/// A value written anew in the middle of a line: in brackets where what stands around it would
/// otherwise take hold of its last piece alone.
fn in_its_place(slip: &Slip, from: usize, to: usize, put: String) -> Change {
    let bare = slip.bare();
    let before = cut(&bare, 1, from);
    let behind = cut(&bare, to, usize::MAX);
    let is_held = before.ends_with(['-', '!', '&', '*']) || behind.trim_start().starts_with(['.', '<', '?', '[']);
    let put = if is_held && !is_one_piece(&put) {
        format!("({put})")
    } else {
        put
    };
    slip.sheet.change(slip.line, from, to, put)
}

/// The kinds a kind is put together from: `()` and `I2cError` for `Result<(), I2cError>`, `u8`
/// for `[u8; 4]`.
fn kinds_inside(kind: &str) -> Vec<&str> {
    let kind = bare_kind(kind);
    let mut parts = Vec::new();
    let mut open = 0;
    let mut from = 0;
    let mut last = ' ';
    for (at, letter) in kind.char_indices() {
        match letter {
            '<' | '(' | '[' | '{' => {
                open += 1;
                if open == 1 {
                    from = at + 1;
                }
            }
            '>' if last == '-' => {}
            '>' | ')' | ']' | '}' => {
                open -= 1;
                if open == 0 {
                    parts.push(&kind[from..at]);
                    break;
                }
            }
            ',' if open == 1 => {
                parts.push(&kind[from..at]);
                from = at + 1;
            }
            // How many there are says nothing about what they are.
            ';' if open == 1 => {
                parts.push(&kind[from..at]);
                break;
            }
            _ => {}
        }
        last = letter;
    }
    let mut kinds: Vec<&str> = parts.into_iter().map(str::trim).collect();
    kinds.retain(|kind| !kind.is_empty() && !kind.starts_with('\''));
    kinds
}

/// Whether `{}` shows this kind of thing.
fn has_a_look(slip: &Slip, kind: &str) -> bool {
    match sort_of(kind) {
        Sort::Whole | Sort::Fraction | Sort::Text | Sort::Letter | Sort::Truth | Sort::Tenths => true,
        Sort::Other => {
            let name = short(kind);
            let shown = ["Line", "Climate", "Time", "Date", "Place", "Degrees"];
            let is_the_kits = shown.contains(&name) && !slip.sheet.known.makes(name);
            is_the_kits || bare_kind(kind).starts_with("impl Display")
        }
        _ => false,
    }
}

/// Whether `{:?}` shows this kind of thing.
fn has_a_look_in_code(slip: &Slip, kind: &str) -> bool {
    const SHOWN: [&str; 14] = [
        "Place",
        "Degrees",
        "Climate",
        "Weather",
        "Motion",
        "IrCode",
        "Time",
        "Date",
        "I2cError",
        "ParseIntError",
        "ParseFloatError",
        "ParseBoolError",
        "Ordering",
        "Duration",
    ];
    match sort_of(kind) {
        Sort::Whole | Sort::Fraction | Sort::Text | Sort::Letter | Sort::Truth | Sort::Tenths | Sort::Nothing => true,
        Sort::Function => false,
        Sort::Maybe | Sort::Outcome | Sort::Row => {
            let inside = kinds_inside(kind);
            !inside.is_empty() && inside.iter().all(|kind| has_a_look_in_code(slip, kind))
        }
        Sort::Other => {
            let name = short(kind);
            if name.starts_with("Range") {
                return kinds_inside(kind).iter().all(|kind| has_a_look_in_code(slip, kind));
            }
            if slip.sheet.known.makes(name) {
                return slip.sheet.derives(name).iter().any(|skill| skill == "Debug");
            }
            SHOWN.contains(&name)
        }
    }
}

// ----------------------------------------------------------------------------------- one by one

/// `wait_ms(5)?`: the mark for "hand the failure on" behind something that cannot fail.
fn nothing_can_fail(slip: &Slip) -> Option<Found> {
    if !slip.begins("the `?` operator can only be applied") {
        return None;
    }
    let mend = if slip.marked().ends_with('?') {
        let last = slip.end_column - 1;
        own(
            vec![slip.sheet.change(slip.line, last, slip.end_column, "")],
            "It is simply done.",
        )
    } else {
        Mend::Drop
    };
    say(words::NOTHING_CAN_FAIL, mend)
}

/// `match sensor.read()? {` in `main`: the line deals with a missing value itself.
fn looked_at_right_here(slip: &Slip) -> Option<Found> {
    if !slip.begins("the `?` operator can only be used in a function") {
        return None;
    }
    let bare = slip.bare();
    let last = slip.end_column - 1;
    let before = cut(&bare, 1, last);
    let behind = cut(&bare, slip.end_column, usize::MAX);
    let code = before.trim_start();
    let takes_it_apart = ["let Some(", "let Ok(", "if let ", "while let "]
        .iter()
        .any(|word| code.starts_with(word));
    let looks_at_it = code.starts_with("match ") || code.contains("= match ");
    let ends_there = matches!(behind.trim(), "{" | "else {") || behind.trim_start().starts_with("else {");
    if cut(&bare, last, slip.end_column) != "?" || !ends_there || !(takes_it_apart || looks_at_it) {
        return None;
    }
    let change = slip.sheet.change(slip.line, last, slip.end_column, "");
    let mend = own(vec![change], "The line looks at both cases itself.");
    say_with_line(slip, words::NO_QUESTION_MARK, mend)
}

/// What is turned into another kind here, and the columns the turning is written in:
/// `milsec().into()`, `u8::from(count)`.
fn turning(slip: &Slip) -> Option<(String, usize, usize)> {
    let word = slip.marked();
    if word == "into" {
        let dot = slip.column.checked_sub(1)?;
        let from = value_before(&slip.bare(), dot)?;
        let asked = Asked::of(&format!(".into{}", slip.behind()))?;
        return Some((cut(slip.source, from, dot), from, dot + asked.long));
    }
    if !slip.behind().starts_with("::from(") {
        return None;
    }
    let (inside, behind) = brackets_at(slip, slip.column + word.chars().count() + "::from".len())?;
    Some((inside, slip.column, behind))
}

/// A number, a letter or a text that is to become another kind with `into()` or `from()`. Rust
/// has these two only where nothing can get lost. Elsewhere the turning is written out.
fn another_kind(slip: &Slip) -> Option<Found> {
    let (into, from) = slip.name(0).strip_suffix('>')?.split_once(": From<")?;
    let (value, begins, ends) = turning(slip)?;
    let number = itself(&value, from);
    let write = |put: String, says: &str| own(vec![in_its_place(slip, begins, ends, put)], says);
    match (sort_of(into), sort_of(from)) {
        (Sort::Whole, Sort::Whole) => {
            let lost = what_is_lost(bare_kind(from), into);
            only(write(as_kind(&number, into), &lost))
        }
        (Sort::Whole, Sort::Letter) => only(write(as_kind(&number, into), "The number of the letter: 65 for `A`.")),
        (Sort::Whole, Sort::Fraction) => only(write(as_kind(&number, into), CUT_OFF)),
        (Sort::Fraction, Sort::Whole | Sort::Fraction) => {
            let mend = write(as_kind(&number, into), "An `f32` keeps about seven digits.");
            say_with_line(slip, elsewhere::CAST, mend)
        }
        (Sort::Letter, Sort::Whole) => {
            let letter = format!("{} as char", as_kind(&number, "u8"));
            let mend = write(letter, "The letter with this number: 65 gives `A`.");
            say_with_line(slip, elsewhere::CAST, mend)
        }
        (Sort::Whole | Sort::Fraction, Sort::Text) => {
            let (put, says) = out_of_a_text(value.trim(), into);
            say_with_line(slip, elsewhere::TEXT_TO_NUMBER, write(put, &says))
        }
        (Sort::Fraction, Sort::Tenths) => {
            let mend = write(
                format!("{}.dec()", value.trim()),
                "The measured value with its fraction, `23.4`.",
            );
            say_with_line(slip, words::TENTHS, mend)
        }
        (Sort::Whole, Sort::Tenths) if into == "i32" => {
            let mend = write(format!("{}.whole()", value.trim()), "The whole part: 23 for 23.4.");
            say_with_line(slip, words::TENTHS, mend)
        }
        (Sort::Whole, Sort::Tenths) => say(words::TENTHS, Mend::Drop),
        (_, Sort::Maybe | Sort::Outcome) => say(still_inside(&value, from), Mend::Drop),
        _ => None,
    }
}

/// A number out of a text: the digits themselves when they stand here, else what `parse` reads.
fn out_of_a_text(value: &str, into: &str) -> (String, String) {
    let takes_a_fraction = sort_of(into) == Sort::Fraction;
    let nothing = if takes_a_fraction { "0.0" } else { "0" };
    if let Some(digits) = unquoted(value).map(str::trim) {
        if whole_of(digits).is_some_and(|number| holds_number(into, number)) {
            return (format!("{digits}_{into}"), SAME_NUMBER.into());
        }
        if takes_a_fraction && whole_of(digits).is_some() {
            return (format!("{digits}.0_{into}"), SAME_NUMBER.into());
        }
        if takes_a_fraction && fraction_of(digits).is_some() {
            return (format!("{digits}_{into}"), SAME_NUMBER.into());
        }
    }
    let read = if is_one_piece(value) {
        value.to_string()
    } else {
        format!("({value})")
    };
    (
        format!("{read}.parse::<{into}>().unwrap_or({nothing})"),
        format!("`{nothing}` counts when it is no number."),
    )
}

/// The brackets of a list with something between them that counts no places: `pauses[which]`
/// with a `u32`.
fn a_place(slip: &Slip) -> Option<Found> {
    const COUNTED: &str = "A place is a whole number, counted from 0.";
    if !slip.has("cannot be indexed by") {
        return None;
    }
    let (list, kind) = (slip.name(0), slip.name(1));
    let marked = slip.marked();
    let value = marked.trim();
    if short(kind).starts_with("Range") {
        if sort_of(inner(kind)) != Sort::Whole {
            return None;
        }
        let mend = match ends_in_usize(value) {
            Some(put) => own(vec![slip.at_mark(put)], what_is_lost(inner(kind), "usize")),
            None => Mend::Drop,
        };
        return say_with_line(slip, words::INDEX_USIZE, mend);
    }
    if sort_of(list) == Sort::Text {
        return say(words::LETTER_OF_TEXT, Mend::Drop);
    }
    match sort_of(kind) {
        Sort::Whole if bare_kind(kind) == "usize" => {
            let mend = own(
                vec![slip.at_mark(itself(value, kind))],
                "The number itself, not the loan of it.",
            );
            say_with_line(slip, words::POINTS_TO, mend)
        }
        Sort::Whole => {
            let put = as_kind(&itself(value, kind), "usize");
            let mend = own(vec![slip.at_mark(put)], what_is_lost(bare_kind(kind), "usize"));
            say_with_line(slip, words::INDEX_USIZE, mend)
        }
        Sort::Fraction => {
            let mend = if let Some(whole) = without_fraction(value) {
                own(vec![slip.at_mark(whole)], COUNTED)
            } else if fraction_of(value).is_some() {
                Mend::Drop
            } else {
                own(vec![slip.at_mark(as_kind(&itself(value, kind), "usize"))], CUT_OFF)
            };
            say_with_line(slip, words::WHOLE_WANTED, mend)
        }
        Sort::Text => {
            let digits = unquoted(value).filter(|digits| whole_of(digits).is_some_and(|number| number >= 0));
            let mend = own_if(digits.map(|digits| slip.at_mark(digits)), SAME_NUMBER);
            say_with_line(slip, words::NUMBER_WANTED, mend)
        }
        Sort::Truth => {
            let mend = own(
                vec![slip.at_mark(as_kind(&itself(value, kind), "usize"))],
                "`false` is place 0, `true` is place 1.",
            );
            say_with_line(slip, words::INDEX_USIZE, mend)
        }
        Sort::Maybe | Sort::Outcome => say(still_inside(value, kind), Mend::Drop),
        _ => None,
    }
}

/// The ends of a row of places, each of them counted in `usize`: `0..count as usize`.
fn ends_in_usize(value: &str) -> Option<String> {
    let at = value.find("..")?;
    let points = if value[at..].starts_with("..=") { "..=" } else { ".." };
    let end = |end: &str| {
        let end = end.trim();
        if end.is_empty() || whole_of(end).is_some() {
            Some(end.to_string())
        } else {
            is_one_piece(end).then(|| format!("{end} as usize"))
        }
    };
    let first = end(&value[..at])?;
    let last = end(&value[at + points.len()..])?;
    Some(format!("{first}{points}{last}"))
}

// ------------------------------------------------------------------------- shown between braces

/// A value in a `{}` or a `{:?}`, and the braces that are to show it.
struct Shown<'s, 'a> {
    slip: &'s Slip<'a>,
    /// What it is, as the compiler writes it.
    kind: &'a str,
    /// What it is called in the sketch: `sonar.distance_cm()`, `far`.
    value: String,
    /// The braces. They stand in the text, and the value mostly behind it.
    braces: &'a Mark,
    /// Whether the value stands between the braces itself: `{far}`.
    within: bool,
    /// Whether it was to be shown as code, with `{:?}`.
    as_code: bool,
}

fn shown(slip: &Slip) -> Option<Found> {
    let shown = Shown::of(slip)?;
    let rules: [&dyn Fn() -> Option<Found>; 10] = [
        &|| shown.nothing(),
        &|| shown.a_function(),
        &|| shown.a_line(),
        &|| shown.may_be_missing(),
        &|| shown.may_have_gone_wrong(),
        &|| shown.several_at_once(),
        &|| shown.one_by_one(),
        &|| shown.a_type_of_the_sketch(),
        &|| shown.a_part(),
        &|| shown.something_else(),
    ];
    rules.iter().find_map(|rule| rule())
}

/// The braces as they show code: `{:?}` for `{}`, `{far:?}` for `{far}`.
fn braces_for_code(braces: &str) -> String {
    let open = braces.strip_suffix('}').unwrap_or(braces);
    if open.ends_with('?') {
        braces.to_string()
    } else if open.contains(':') {
        format!("{open}?}}")
    } else {
        format!("{open}:?}}")
    }
}

/// The braces as they show a text: `{}` for `{:?}`.
fn plain_braces(braces: &str) -> String {
    braces.replace(['#', '?'], "").replace(":}", "}")
}

/// The values a reading of the kit is made of, with their kinds: `temperature` and `Tenths`.
fn values_of(slip: &Slip, kind: &str) -> Vec<(&'static str, &'static str)> {
    let name = short(kind);
    if slip.sheet.known.makes(name) {
        return Vec::new();
    }
    let words = kit_guide::part(name).map_or(&[][..], |part| part.words.as_slice());
    words
        .iter()
        .filter(|word| word.kind == Kind::Holds)
        .filter_map(|word| Some((word.name.as_str(), word.written.split_once(": ")?.1)))
        .collect()
}

impl<'s, 'a> Shown<'s, 'a> {
    fn of(slip: &'s Slip<'a>) -> Option<Self> {
        if !slip.has("doesn't implement") {
            return None;
        }
        let as_code = match bare_kind(slip.name(1)) {
            "Display" => false,
            "Debug" => true,
            _ => return None,
        };
        let marked = slip.marked();
        let within = marked.strip_prefix('{').and_then(|rest| rest.strip_suffix('}'));
        let braces = match within {
            Some(_) => slip.marks.iter().find(|mark| mark.primary)?,
            None => slip.mark_saying("formatting parameter")?,
        };
        let value = match within {
            Some(inside) => inside.split(':').next().unwrap_or("").trim().to_string(),
            None => marked.trim().to_string(),
        };
        Some(Self {
            slip,
            kind: slip.name(0),
            value,
            braces,
            within: within.is_some(),
            as_code,
        })
    }

    /// The braces written anew.
    fn braced(&self, put: String) -> Change {
        let braces = self.braces;
        self.slip
            .sheet
            .change(braces.line, braces.column, braces.end_column, put)
    }

    /// Shown as code, with `{:?}`.
    fn in_code(&self) -> Change {
        self.braced(braces_for_code(&text_of(self.braces)))
    }

    /// Another value in the place of this one. One that stands between the braces goes behind the
    /// text: `println!("{}", lamp.is_on())` for `println!("{lamp}")`.
    fn another(&self, value: String) -> Option<Vec<Change>> {
        let slip = self.slip;
        if !self.within {
            return Some(vec![slip.at_mark(value)]);
        }
        let braces = self.braces;
        let letters: Vec<char> = slip.sheet.bare(braces.line).chars().collect();
        let end = (braces.end_column - 1..letters.len()).find(|at| letters[*at] != '"')?;
        if letters[end] != ')' {
            return None;
        }
        let empty = text_of(braces).replacen(&self.value, "", 1);
        let behind = slip.sheet.change(braces.line, end + 1, end + 1, format!(", {value}"));
        Some(vec![self.braced(empty), behind])
    }

    /// The braces and the values that show something of this kind that goes by this name.
    fn look(&self, kind: &str, name: &str) -> Option<(String, String)> {
        let braces = text_of(self.braces);
        if has_a_look(self.slip, kind) {
            return Some((plain_braces(&braces), name.to_string()));
        }
        let values = values_of(self.slip, kind);
        if !values.is_empty() && !self.within {
            // `{:?}` would show a temperature as the tenths it is kept in: `Tenths(234)`.
            let places: Vec<&str> = values
                .iter()
                .map(|(_, kind)| if has_a_look(self.slip, kind) { "{}" } else { "{:?}" })
                .collect();
            let asked: Vec<String> = values.iter().map(|(value, _)| format!("{name}.{value}")).collect();
            return Some((places.join(" "), asked.join(", ")));
        }
        has_a_look_in_code(self.slip, kind).then(|| (braces_for_code(&braces), name.to_string()))
    }

    /// The line that prints, for a value of this kind under this name. Nothing when the line does
    /// more than print.
    fn printed(&self, kind: &str, name: &str) -> Option<String> {
        let slip = self.slip;
        let bare = slip.bare();
        let alone = bare.trim();
        let prints = alone.starts_with("println!(") || alone.starts_with("print!(");
        let braces = self.braces;
        if !prints || !alone.ends_with(");") || alone.matches(';').count() != 1 || braces.line != slip.line {
            return None;
        }
        let (shape, values) = self.look(kind, name)?;
        let mut line = slip.source.to_string();
        if !self.within {
            line = format!(
                "{}{values}{}",
                cut(&line, 1, slip.column),
                cut(&line, slip.end_column, usize::MAX)
            );
        }
        // The braces stand before the value, so their columns still hold.
        let line = format!(
            "{}{shape}{}",
            cut(&line, 1, braces.column),
            cut(&line, braces.end_column, usize::MAX)
        );
        Some(line.trim().to_string())
    }

    /// Printed only where there is a value.
    fn where_it_is_there(&self, inside: &str) -> Option<Change> {
        let name = name_for(&self.value, inside);
        let plain = name.strip_prefix("mut ").unwrap_or(&name);
        let line = self.printed(inside, plain)?;
        let opens = format!("if let Some({plain}) = {}", self.value);
        Some(self.slip.sheet.in_a_block(self.slip.line, &opens, &line))
    }

    /// `println!("{}", wait_ms(5))`: it does something and gives nothing.
    fn nothing(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Nothing {
            return None;
        }
        if question_in(&self.value).is_some() && !self.within {
            return say(words::NOTHING_TO_SHOW, asked_with_is(self.slip, &self.value));
        }
        let general = words::NOTHING_TO_SHOW;
        let is_a_call = self.value.ends_with(')') && is_readable(&self.value);
        let help = if is_a_call {
            Help {
                try_this: kept_steps(vec![kept(format!("Write it on a line of its own: `{};`.", self.value))]),
                ..general
            }
        } else {
            general
        };
        say(help, Mend::Drop)
    }

    /// `println!("{}", milsec)`: the function itself, not what it gives.
    fn a_function(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Function {
            return None;
        }
        let called = format!("{}()", self.value);
        let changes = self.another(called).filter(|_| self.kind.trim().starts_with("fn()"));
        say(
            brackets_missing(&self.value),
            own(changes.unwrap_or_default(), "It is asked, and its answer is shown."),
        )
    }

    /// A typed line and what `hex` and its like give: a text, shown with `{}`.
    fn a_line(&self) -> Option<Found> {
        if !self.as_code || !has_a_look(self.slip, self.kind) {
            return None;
        }
        if self.slip.rendered.contains("required for `Option<") {
            // `println!("{:?}", heard())`: the line is still in its `Option`.
            let help = still_inside(&self.value, &format!("Option<{}>", self.kind));
            return say(help, own_if(self.where_it_is_there(self.kind), WHEN_THERE));
        }
        let plain = self.braced(plain_braces(&text_of(self.braces)));
        say_with_line(self.slip, words::SHOWN_PLAINLY, own(vec![plain], "The text as it is."))
    }

    /// An `Option`: printed where there is a value.
    fn may_be_missing(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Maybe {
            return None;
        }
        let inside = inner(self.kind);
        let general = words::OPTION_NOT_SHOWN;
        let help = if is_readable(&self.value) && is_one_piece(&self.value) {
            let name = name_for(&self.value, inside);
            let step = format!(
                "Print it where it is there: `if let Some({name}) = {} {{ ... }}`.",
                self.value
            );
            Help {
                try_this: kept_steps(vec![kept(step), general.try_this[0]]),
                ..general
            }
        } else {
            general
        };
        if let Some(change) = self.where_it_is_there(inside) {
            return say(help, own(vec![change], WHEN_THERE));
        }
        let in_code = has_a_look_in_code(self.slip, inside).then(|| self.in_code());
        say(
            help,
            own_if(in_code, "Shows `Some(...)` with the value in it, or `None`."),
        )
    }

    /// A `Result`: shown with what went wrong.
    fn may_have_gone_wrong(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Outcome {
            return None;
        }
        let general = words::RESULT_NOT_SHOWN;
        let is_plain = is_readable(&self.value) && is_one_piece(&self.value);
        let help = if is_plain && sort_of(inner(self.kind)) == Sort::Nothing {
            // There is no value in it, only the news whether it worked.
            let step = format!("Ask whether it worked: `if {}.is_ok() {{ ... }}`.", self.value);
            Help {
                try_this: kept_steps(vec![general.try_this[0], kept(step)]),
                ..general
            }
        } else {
            general
        };
        let in_code = has_a_look_in_code(self.slip, self.kind).then(|| self.in_code());
        say(help, own_if(in_code, "Shows `Ok(...)`, or the reason in `Err(...)`."))
    }

    /// A list, a pair or a range: shown whole.
    fn several_at_once(&self) -> Option<Found> {
        let is_a_range = short(self.kind).starts_with("Range");
        if sort_of(self.kind) != Sort::Row && !is_a_range {
            return None;
        }
        if self.as_code || !has_a_look_in_code(self.slip, self.kind) {
            return say(words::NOT_PRINTED, Mend::Drop);
        }
        let is_a_list = bare_kind(self.kind).starts_with('[');
        let help = if is_a_list {
            words::LIST_NOT_SHOWN
        } else {
            Help {
                title: "Several values in one are shown with `{:?}`",
                ..words::LIST_NOT_SHOWN
            }
        };
        say_with_line(self.slip, help, own(vec![self.in_code()], "Shows all of it at once."))
    }

    /// What hands out its values one after the other: `bus.scan()`, `word.chars()`.
    fn one_by_one(&self) -> Option<Found> {
        const ROWS: [&str; 24] = [
            "Iter",
            "IterMut",
            "IntoIter",
            "Chars",
            "CharIndices",
            "Bytes",
            "Split",
            "SplitWhitespace",
            "SplitAsciiWhitespace",
            "Lines",
            "Map",
            "Filter",
            "FilterMap",
            "Enumerate",
            "Zip",
            "Rev",
            "Take",
            "Skip",
            "StepBy",
            "Chain",
            "Copied",
            "Cloned",
            "Windows",
            "Chunks",
        ];
        let name = short(self.kind);
        let is_unnamed = bare_kind(self.kind).starts_with("impl Iterator");
        if !ROWS.contains(&name) && !is_unnamed || self.slip.sheet.known.makes(name) {
            return None;
        }
        // `list.iter()`: the list itself is shown whole.
        let inside = kinds_inside(self.kind);
        let list = self
            .value
            .strip_suffix(".iter()")
            .filter(|_| name == "Iter" && !self.within);
        if let Some(list) = list.filter(|_| inside.iter().all(|kind| has_a_look_in_code(self.slip, kind))) {
            let changes = vec![self.in_code(), self.slip.at_mark(list)];
            return say_with_line(self.slip, words::ROW_NOT_SHOWN, own(changes, "Shows the whole list."));
        }
        let of_the_item = bare_kind(self.kind)
            .split_once("Item = ")
            .map(|(_, item)| item.split(['>', ' ']).next().unwrap_or(""));
        let (one, kind) = match (name, of_the_item) {
            ("Chars", _) => ("letter", "char"),
            ("Bytes", _) => ("byte", "u8"),
            ("Split" | "SplitWhitespace" | "SplitAsciiWhitespace", _) => ("word", "&str"),
            ("Lines", _) => ("line", "&str"),
            (_, Some(kind)) if self.value.contains("scan") => ("address", kind),
            (_, Some(kind)) => ("value", kind),
            _ => return say(words::ROW_NOT_SHOWN, Mend::Drop),
        };
        let line = self.printed(kind, one).filter(|_| !self.within);
        let opens = format!("for {one} in {}", self.value);
        let change = line.map(|line| self.slip.sheet.in_a_block(self.slip.line, &opens, &line));
        say(
            words::ROW_NOT_SHOWN,
            own_if(change, "Each one is printed on a line of its own."),
        )
    }

    /// A `struct` or an `enum` that the sketch makes.
    fn a_type_of_the_sketch(&self) -> Option<Found> {
        let sheet = &self.slip.sheet;
        let name = short(self.kind);
        let is_an_enum = sheet.type_line("enum", name).is_some();
        if !is_an_enum && sheet.type_line("struct", name).is_none() {
            return None;
        }
        let above = sheet.derive_above(name, "Debug");
        if self.as_code {
            let help = if is_an_enum {
                Help {
                    title: "`{:?}` needs a line above the enum",
                    means: "`{:?}` shows an enum by the name of its case. Rust writes that for you as soon as \
                            `#[derive(Debug)]` stands above it.",
                    try_this: &["Put `#[derive(Debug)]` on the line above `enum`."],
                    lesson: Some("enums"),
                }
            } else {
                words::NO_DEBUG
            };
            return say(help, own_if(above, "Rust writes the way to show it by itself."));
        }
        let general = if is_an_enum {
            words::ENUM_NOT_SHOWN
        } else {
            words::NO_DISPLAY
        };
        let parts = sheet.inside_of("struct", name).unwrap_or_default();
        let help = if !is_an_enum && (1..=3).contains(&parts.len()) && is_a_name(&self.value) {
            let places = vec!["{}"; parts.len()].join(" ");
            let values: Vec<String> = parts.iter().map(|part| format!("{}.{part}", self.value)).collect();
            let step = format!("Or print its parts: `println!(\"{places}\", {});`.", values.join(", "));
            Help {
                try_this: kept_steps(vec![general.try_this[0], kept(step)]),
                ..general
            }
        } else {
            general
        };
        let is_shown_in_code = has_a_look_in_code(self.slip, self.kind);
        if !is_shown_in_code && above.is_none() {
            return say(help, Mend::Drop);
        }
        let mut changes = vec![self.in_code()];
        changes.extend(above);
        say(help, own(changes, "`{:?}` shows it with all its parts."))
    }

    /// A part of the board: it is asked for its state or for what it measures.
    fn a_part(&self) -> Option<Found> {
        let part = thing_of(self.slip, self.kind)?;
        let is_plain = is_readable(&self.value) && is_one_piece(&self.value);
        if part == "Board" {
            let help = Help {
                try_this: &["Ask one of its parts: `board.led.is_on()` or `board.button.is_pressed()`."],
                ..words::PART_SHOWN
            };
            return say(help, Mend::Drop);
        }
        if let Some(question) = question_of(part) {
            let asked = format!("{}{question}", self.value);
            let general = words::PART_SHOWN;
            let help = if is_plain {
                Help {
                    try_this: kept_steps(vec![kept(format!("Ask it: `{asked}`."))]),
                    lesson: Some(things::lesson_of(part)),
                    ..general
                }
            } else {
                general
            };
            let changes = self.another(asked).unwrap_or_default();
            return say(help, own(changes, "The answer is `true` or `false`."));
        }
        if part == "Analog" {
            let changes = self.another(format!("{}.kilo()", self.value)).unwrap_or_default();
            let help = reading_of(part, &self.value);
            return say(help, own(changes, "How far it is turned, from 0 to 1000."));
        }
        if reads_something(part) {
            return say(reading_of(part, &self.value), Mend::Drop);
        }
        say(words::NOT_PRINTED, Mend::Drop)
    }

    /// A reading that is made of several values, and whatever else has no look of its own.
    fn something_else(&self) -> Option<Found> {
        let slip = self.slip;
        let parts = parts_of_a_reading(self.kind).filter(|_| !slip.sheet.known.makes(short(self.kind)));
        let help = match parts {
            Some(step) => Help {
                try_this: kept_steps(vec![step]),
                ..words::NOT_PRINTED
            },
            None => words::NOT_PRINTED,
        };
        let is_plain = text_of(self.braces) == "{}" && is_one_piece(&self.value);
        if !values_of(slip, self.kind).is_empty() && is_plain {
            let Some((braces, values)) = self.look(self.kind, &self.value) else {
                return say(help, Mend::Drop);
            };
            let changes = vec![self.braced(braces), slip.at_mark(values)];
            return say_with_line(slip, help, own(changes, "Its values, one after the other."));
        }
        let in_code = (!self.as_code && has_a_look_in_code(slip, self.kind)).then(|| self.in_code());
        say(help, own_if(in_code, "A quick look, as a programmer sees it."))
    }
}

const WHEN_THERE: &str = "It is printed when there is a value.";

/// `{:x}` for something that is no whole number.
fn bits_of_a_whole(slip: &Slip) -> Option<Found> {
    let (kind, skill) = slip.name(0).split_once(": ")?;
    if !["LowerHex", "UpperHex", "Binary", "Octal"].contains(&bare_kind(skill)) {
        return None;
    }
    match sort_of(kind) {
        Sort::Maybe | Sort::Outcome => say(still_inside(&slip.marked(), kind), Mend::Drop),
        _ => say(words::BITS_OF_A_WHOLE, Mend::Drop),
    }
}

// ----------------------------------------------------------------------------------- rows of values

/// What stands behind the `in` of a `for` and is no row of values: `for i in 10 {`.
fn gone_through(slip: &Slip) -> Option<Found> {
    let counts_steps = slip.name(0).strip_suffix(": Step");
    if counts_steps.is_none() && !slip.has("is not an iterator") {
        return None;
    }
    if !slip.before().trim_end().ends_with(" in") || !slip.behind().trim_start().starts_with('{') {
        return None;
    }
    if counts_steps.is_some() {
        return say(words::WHOLE_STEPS, Mend::Drop);
    }
    let kind = slip.name(0);
    let marked = slip.marked();
    let value = marked.trim();
    match sort_of(kind) {
        Sort::Whole => {
            let last = itself(value, kind);
            let is_none = whole_of(&last).is_some_and(|number| number <= 0);
            let counts = format!("It counts from 0 and stops before `{last}`.");
            let row = own(vec![slip.at_mark(format!("0..{last}"))], counts);
            say_with_line(slip, words::NOT_A_RANGE, if is_none { Mend::Drop } else { row })
        }
        Sort::Fraction => match without_fraction(value) {
            Some(last) => {
                let counts = format!("It counts from 0 and stops before `{last}`.");
                let row = own(vec![slip.at_mark(format!("0..{last}"))], counts);
                say_with_line(slip, words::NOT_A_RANGE, row)
            }
            None => say(words::WHOLE_STEPS, Mend::Drop),
        },
        Sort::Row => {
            let ends = bracketed(value).map_or_else(Vec::new, |(inside, _)| arguments(&inside));
            let are_whole = kinds_inside(kind).iter().all(|kind| sort_of(kind) == Sort::Whole);
            match ends.as_slice() {
                [first, last] if are_whole => {
                    let counts = format!("It counts from `{}` and stops before `{}`.", first.trim(), last.trim());
                    let row = own(vec![slip.at_mark(format!("{}..{}", first.trim(), last.trim()))], counts);
                    say_with_line(slip, words::FROM_AND_TO, row)
                }
                _ => say(words::ONE_THING, Mend::Drop),
            }
        }
        Sort::Text => {
            let letters = is_one_piece(value).then(|| slip.behind_mark(".chars()"));
            say_with_line(
                slip,
                words::LETTERS_ONE_BY_ONE,
                own_if(letters, "Each round has the next letter."),
            )
        }
        Sort::Truth => as_long_as(slip, value),
        Sort::Function => {
            let asked = kind.trim().starts_with("fn()").then(|| slip.behind_mark("()"));
            say(
                brackets_missing(value),
                own_if(asked, "It is asked, and `for` goes through its answer."),
            )
        }
        _ if short(kind) == "Line" && !slip.sheet.known.makes("Line") => {
            let letters = is_one_piece(value).then(|| slip.behind_mark(".text().chars()"));
            say_with_line(
                slip,
                words::LETTERS_ONE_BY_ONE,
                own_if(letters, "Each round has the next letter."),
            )
        }
        _ if short(kind).starts_with("RangeTo") => {
            let row = own(vec![slip.before_mark("0")], "A row begins with its first number.");
            say_with_line(slip, words::FROM_AND_TO, row)
        }
        _ if short(kind).starts_with("Range") => say(words::WHOLE_STEPS, Mend::Drop),
        _ => say(words::ONE_THING, Mend::Drop),
    }
}

/// `for _ in true {` is a `loop`, `for _ in running {` a `while`.
fn as_long_as(slip: &Slip, value: &str) -> Option<Found> {
    let bare = slip.bare();
    let from = *places_of(&bare, "for").first()?;
    let counts_nothing = cut(&bare, from, slip.column).split_whitespace().nth(1) == Some("_");
    if value == "true" {
        let endless = slip.sheet.change(slip.line, from, slip.end_column, "loop");
        return say_with_line(
            slip,
            elsewhere::ENDLESS,
            own(vec![endless], "It goes round without an end."),
        );
    }
    let while_true = counts_nothing.then(|| {
        slip.sheet
            .change(slip.line, from, slip.end_column, format!("while {value}"))
    });
    say_with_line(
        slip,
        words::ONE_THING,
        own_if(while_true, "It goes round as long as this is true."),
    )
}

/// `collect()` into an array, and a sum of another kind than its values.
fn gathered(slip: &Slip) -> Option<Found> {
    if slip.has("cannot be built ") {
        return say(words::COLLECT_ARRAY, Mend::Drop);
    }
    if !slip.has("cannot be made by ") {
        return None;
    }
    let (into, item) = (slip.name(0), slip.name(1));
    let one = if item.trim().starts_with('&') { "*one" } else { "one" };
    let mend = match (sort_of(into), sort_of(item)) {
        (Sort::Whole | Sort::Fraction, Sort::Whole) | (Sort::Fraction, Sort::Fraction) => own(
            vec![slip.before_mark(format!("map(|one| {one} as {into})."))],
            format!("Each value becomes an `{into}` before it is added."),
        ),
        (Sort::Whole, Sort::Fraction) => own_if(summed_first(slip, into, item), CUT_OFF),
        _ => Mend::Drop,
    };
    say(words::SUM_KIND, mend)
}

/// The sum of fractions as a whole number: `sum::<f32>() as i32`.
fn summed_first(slip: &Slip, into: &str, item: &str) -> Option<Change> {
    let word = slip.marked();
    let asked = Asked::of(&format!(".{word}{}", slip.behind()))?;
    let end = slip.column - 1 + asked.long;
    let behind = cut(&slip.bare(), end, usize::MAX);
    if asked.inside.as_deref() != Some("") || !behind.trim_start().starts_with([';', ')', ',']) {
        return None;
    }
    let item = if bare_kind(item) == "f64" { "f64" } else { "f32" };
    Some(
        slip.sheet
            .change(slip.line, slip.column, end, format!("{word}::<{item}>() as {into}")),
    )
}

/// Fractions that are to be sorted, or asked for the largest among them.
fn in_order(slip: &Slip) -> Option<Found> {
    let kind = slip.name(0).strip_suffix(": Ord")?;
    if sort_of(kind) != Sort::Fraction {
        return None;
    }
    let number = if bare_kind(kind) == "f64" { "f64" } else { "f32" };
    let sorted = || {
        if !["sort", "sort_unstable"].contains(&slip.marked().as_str()) {
            return None;
        }
        let asked = Asked::of(&format!(".{}{}", slip.marked(), slip.behind()))?;
        let end = slip.column - 1 + asked.long;
        let put = format!("sort_unstable_by({number}::total_cmp)");
        Some(slip.sheet.change(slip.line, slip.column, end, put))
    };
    say_with_line(
        slip,
        words::FRACTIONS_IN_ORDER,
        own_if(sorted(), "The smallest comes first."),
    )
}

// ------------------------------------------------------------------------------------ and the rest

/// The number of a pin where the crate of the chip takes the pin itself: `Output::new(8, ...)`.
fn a_pin_of_the_chip(slip: &Slip) -> Option<Found> {
    const ASKED: [&str; 7] = [
        "OutputPin",
        "InputPin",
        "AnalogPin",
        "RtcPin",
        "PeripheralInput",
        "PeripheralOutput",
        "AdcChannel",
    ];
    let (kind, skill) = slip.name(0).split_once(": ")?;
    if sort_of(kind) != Sort::Whole || !ASKED.contains(&short(skill)) || !slip.sheet.has("esp_hal") {
        return None;
    }
    let number = whole_of(&slip.marked()).filter(|number| *number >= 0);
    let handed_out = (1..slip.line).rev().find_map(|line| {
        let bare = slip.sheet.bare(line);
        let made = bare.trim_start().strip_prefix("let ")?;
        let name = made.split([' ', ':', '=']).next()?;
        (bare.contains("esp_hal::init(") && is_a_name(name)).then(|| name.to_string())
    });
    let pin = handed_out
        .zip(number)
        .map(|(name, number)| slip.at_mark(format!("{name}.GPIO{number}")));
    say_with_line(slip, words::PIN_OF_THE_CHIP, own_if(pin, "The pin with this number."))
}

/// `[Light::at(board.pin(PIN_A)); 3]`: a thing that is there once, repeated.
fn repeated(slip: &Slip) -> Option<Found> {
    let kind = slip.name(0).strip_suffix(": Copy")?;
    if !slip.behind().trim_start().starts_with(';') {
        return None;
    }
    if thing_of(slip, kind).is_some() {
        return say(words::PART_REPEATED, Mend::Drop);
    }
    let name = short(kind);
    if slip.sheet.type_line("struct", name).is_none() && slip.sheet.type_line("enum", name).is_none() {
        return None;
    }
    let above = slip.sheet.derive_above(name, "Clone, Copy");
    say(words::OWN_SKILL, own_if(above, "Now it can be written several times."))
}

/// `static BUTTON: Cell<bool>`: seen by interrupts too, and not made for it.
fn shared(slip: &Slip) -> Option<Found> {
    if !slip.has("cannot be shared between threads safely") {
        return None;
    }
    if slip.rendered.contains("NoopRawMutex") {
        let help = Help {
            try_this: &[
                "Take `CriticalSectionRawMutex` where `NoopRawMutex` stands. It keeps interrupts away for that moment.",
            ],
            ..words::SHARED_STATIC
        };
        return say(help, Mend::Drop);
    }
    say(words::SHARED_STATIC, Mend::Drop)
}

/// `fn show(word: str)`: a text and a list of any length are held with an `&`.
fn held_with_a_loan(slip: &Slip) -> Option<Found> {
    if !slip.has("the size for values of type") {
        return None;
    }
    let help = match slip.name(0) {
        "str" => {
            let says = "The text stays where it is, and the name points to it.";
            let held = lending::texts_held(&slip.sheet);
            let mend = if held.is_empty() { Mend::Keep } else { own(held, says) };
            return say_with_line(slip, words::LENT_TEXT, mend);
        }
        kind if kind.starts_with('[') => words::LENT_LIST,
        _ => return None,
    };
    say(help, Mend::Keep)
}

/// `.await` behind something that is done at once.
fn a_future(slip: &Slip) -> Option<Found> {
    if !slip.has("is not a future") {
        return None;
    }
    let waits = ["wait_ms(", "wait_us("].iter().any(|word| slip.source.contains(word));
    let help = if waits {
        words::AWAIT_NOT_NEEDED
    } else {
        words::NOT_AWAITED
    };
    say(help, without_await(slip))
}

/// The line without its only `.await`.
pub(super) fn without_await(slip: &Slip) -> Mend {
    const WORD: &str = ".await";
    let bare = slip.bare();
    let mut places = bare.match_indices(WORD);
    let (Some((at, _)), None) = (places.next(), places.next()) else {
        return Mend::Drop;
    };
    let from = bare[..at].chars().count() + 1;
    let out = slip.sheet.change(slip.line, from, from + WORD.len(), "");
    own(vec![out], "It waits by itself, and the next line comes after it.")
}

/// Whatever else a type of the sketch is to be able to do, where the compiler says that a line
/// above it is enough.
fn a_skill_of_its_own(slip: &Slip) -> Option<Found> {
    let puts_a_line = slip
        .fix
        .is_some_and(|fix| fix.changes.iter().any(|change| change.put.contains("#[derive(")));
    if !puts_a_line {
        return None;
    }
    let help = if slip.has("compare") {
        words::OWN_TYPE_COMPARED
    } else {
        words::OWN_SKILL
    };
    say(help, Mend::Keep)
}
