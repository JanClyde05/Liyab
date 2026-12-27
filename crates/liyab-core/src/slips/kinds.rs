//! One kind of value where another is wanted: `wait_ms("500")`, `if count {`,
//! `climate.temperature > 25`.
//!
//! The compiler calls all of it `E0308` and names the two kinds under the place: "expected `u32`,
//! found `&str`". What to say follows from these two. What to put in depends on where the wanted
//! one comes from: the type that is written behind the name, the other side of a comparison, or
//! the function the value is handed to.

use super::calls::{self, Asked};
use super::sketch::{self, bracket_around, is_a_name, is_one_piece, names_in, places_of, plain_type, set_in_of};
use super::sums::Sum;
use super::*;
use crate::elsewhere::{kept, kept_steps};
use crate::kit_guide::{handle, Kind};
use crate::project::KIT_LIBRARIES;

pub(super) fn found(slip: &Slip) -> Option<Found> {
    if slip.begins("arguments to this") {
        return takes::scale_without_ranges(slip).or_else(|| each_argument(slip));
    }
    at_one_place(slip)
}

/// Several values of one call are of the wrong kind: `Ultrasonic::new(5, 4)`.
fn each_argument(slip: &Slip) -> Option<Found> {
    let wrong = || slip.marks.iter().filter(|mark| wanted_and_found(&mark.label).is_some());
    let said: Vec<Found> = wrong().filter_map(|mark| at_one_place(&slip.at(mark))).collect();
    let first = said.first()?;
    let mut changes = Vec::new();
    let mut says = "";
    for one in &said {
        if let Mend::Own(fix) = &one.mend {
            changes.extend(fix.changes.iter().cloned());
            says = &fix.says;
        }
    }
    let is_all_of_it = said.len() == wrong().count() && said.iter().all(|one| matches!(one.mend, Mend::Own(_)));
    let mend = if is_all_of_it { own(changes, says) } else { Mend::Drop };
    let Some(help) = first.help else {
        return only(mend);
    };
    // The first of them wrote its own line into its words. Here every line counts.
    let lines: Vec<String> = match &mend {
        Mend::Own(fix) => fix
            .shown(slip.sheet.known.text())
            .into_iter()
            .map(|(_, line)| line)
            .collect(),
        _ => Vec::new(),
    };
    let lines: Vec<String> = lines.iter().map(|line| line.trim().to_string()).collect();
    let can_be_read = |line: &String| is_readable(line) && !line.contains('`');
    if (2..=3).contains(&lines.len()) && lines.iter().all(can_be_read) {
        let mut steps = help.try_this.to_vec();
        steps[0] = kept(format!("Write {}.", things::in_a_row(&lines)));
        let help = Help {
            try_this: kept_steps(steps),
            ..help
        };
        return say(help, mend);
    }
    say_with_line(slip, help, mend)
}

fn at_one_place(slip: &Slip) -> Option<Found> {
    let (wanted, found) = wanted_and_found(slip.label).unwrap_or(("", ""));
    let kinds = Kinds {
        slip,
        wanted,
        found,
        want: sort_of(wanted),
        have: sort_of(found),
        because: because(slip),
    };
    // Each looks for one kind of slip, and the first that finds its own speaks.
    let rules: [&dyn Fn() -> Option<Found>; 25] = [
        &|| takes::a_constants_name(slip),
        &|| takes::a_baud_rate_first(slip),
        &|| pins::for_the_board(slip, wanted, found),
        &|| pins::a_list_wanted(slip, found),
        &|| pins::both_in_a_list(slip, wanted, found),
        &|| in_another_language(slip),
        &|| kinds.a_range_to_random(),
        &|| kinds.one_of_a_list_by_chance(),
        &|| kinds.main_ends(),
        &|| kinds.handed_back(),
        &|| kinds.branches(),
        &|| kinds.lent_or_not(),
        &|| kinds.given_with_a_sign(),
        &|| kinds.pins(),
        &|| kinds.other_length(),
        &|| kinds.a_function_itself(),
        &|| kinds.a_text_for_bytes(),
        &|| kinds.a_text_or_a_letter(),
        &|| kinds.a_truth(),
        &|| kinds.may_be_missing(),
        &|| kinds.may_be_missing_where_it_is_wanted(),
        &|| kinds.tenths(),
        &|| kinds.numbers(),
        &|| kinds.a_part_itself(),
        &|| kinds.gives_nothing(),
    ];
    rules.iter().find_map(|rule| rule())
}

// ----------------------------------------------------------------------------- kinds of values

/// What sort of value a type holds, as far as the words for a slip depend on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sort {
    Whole,
    Fraction,
    Text,
    Letter,
    Truth,
    /// `()`: what a step gives that only does something.
    Nothing,
    /// An `Option`: there may be no value.
    Maybe,
    /// A `Result`: it may have gone wrong.
    Outcome,
    Tenths,
    /// The function itself, not what it gives.
    Function,
    /// An array, a slice or a tuple.
    Row,
    Other,
}

pub(super) fn sort_of(kind: &str) -> Sort {
    let kind = bare_kind(kind);
    match kind {
        "integer" | "{integer}" => Sort::Whole,
        "floating-point number" | "{float}" | "f32" | "f64" => Sort::Fraction,
        "str" => Sort::Text,
        "char" => Sort::Letter,
        "bool" => Sort::Truth,
        "()" => Sort::Nothing,
        "Tenths" => Sort::Tenths,
        _ if size_of(kind).is_some() => Sort::Whole,
        _ if kind.starts_with("Option<") => Sort::Maybe,
        _ if kind.starts_with("Result<") => Sort::Outcome,
        _ if is_a_function(kind) => Sort::Function,
        _ if kind.starts_with(['[', '(']) => Sort::Row,
        _ => Sort::Other,
    }
}

fn is_a_function(kind: &str) -> bool {
    kind.starts_with("fn ") || kind.starts_with("fn(")
}

/// A type without what stands before its name: `Option<u32>` for
/// `&'static mut core::option::Option<u32>`.
pub(super) fn bare_kind(kind: &str) -> &str {
    let mut kind = kind.trim();
    loop {
        let before = kind;
        kind = kind.strip_prefix('&').unwrap_or(kind).trim_start();
        if kind.starts_with('\'') {
            // How long it is lent, up to the space.
            kind = kind.split_once(' ').map_or("", |(_, rest)| rest);
        }
        kind = kind.strip_prefix("mut ").unwrap_or(kind).trim_start();
        if kind == before {
            break;
        }
    }
    if kind.starts_with(['[', '(', '{']) || is_a_function(kind) {
        return kind;
    }
    let head = kind.split('<').next().unwrap_or(kind);
    let from = head.rfind("::").map_or(0, |at| at + 2);
    &kind[from..]
}

/// The name of a type alone: `Bme280` for `liyab::parts::Bme280<&liyab::I2c>`.
pub(super) fn short(kind: &str) -> &str {
    let bare = bare_kind(kind);
    if sort_of(kind) == Sort::Other {
        plain_type(bare)
    } else {
        bare
    }
}

/// The type inside an `Option` or a `Result`.
pub(super) fn inner(kind: &str) -> &str {
    let Some((_, inside)) = bare_kind(kind).split_once('<') else {
        return "";
    };
    let mut open = 0;
    let mut last = ' ';
    for (at, letter) in inside.char_indices() {
        match letter {
            '<' | '(' | '[' => open += 1,
            '>' if last == '-' => {}
            '>' | ')' | ']' | ',' if open == 0 => return inside[..at].trim(),
            '>' | ')' | ']' => open -= 1,
            _ => {}
        }
        last = letter;
    }
    inside.trim()
}

/// The part of the libraries a type is. Nothing for a type the sketch makes itself.
pub(super) fn thing_of(slip: &Slip, kind: &str) -> Option<&'static str> {
    let name = short(kind);
    let mut words = KIT_LIBRARIES.iter().map(|library| library.word);
    words.find(|word| *word == name && *word != "Line" && !slip.sheet.known.makes(name))
}

/// The two kinds in "expected `u32`, found `&str`".
pub(super) fn wanted_and_found(label: &str) -> Option<(&str, &str)> {
    let (wanted, found) = label.strip_prefix("expected ")?.split_once(", found ")?;
    Some((wanted.trim_matches('`'), found.trim_matches('`')))
}

// ------------------------------------------------------------------------------------ numbers

/// A plain whole number as it stands in a sketch.
pub(super) fn whole_of(value: &str) -> Option<i64> {
    let digits = value.trim().replace('_', "");
    let bare = digits.strip_prefix('-').unwrap_or(&digits);
    let is_plain = !bare.is_empty() && bare.chars().all(|letter| letter.is_ascii_digit());
    digits.parse().ok().filter(|_| is_plain)
}

/// A plain number with a point.
pub(super) fn fraction_of(value: &str) -> Option<f64> {
    let digits = value.trim().replace('_', "");
    let (whole, part) = digits.strip_prefix('-').unwrap_or(&digits).split_once('.')?;
    let are_digits = |text: &str| text.chars().all(|letter| letter.is_ascii_digit());
    digits
        .parse()
        .ok()
        .filter(|_| !whole.is_empty() && are_digits(whole) && are_digits(part))
}

/// `2` for `2.0`. Nothing for a number that really has a fraction.
pub(super) fn without_fraction(value: &str) -> Option<String> {
    fraction_of(value).filter(|number| number.fract() == 0.0)?;
    Some(value.trim().split('.').next().unwrap_or("").to_string())
}

/// How many bits a whole number has, and whether it goes below zero.
pub(super) fn size_of(kind: &str) -> Option<(u32, bool)> {
    let bits = match kind.get(1..)? {
        "8" => 8,
        "16" => 16,
        "32" | "size" => 32,
        "64" => 64,
        "128" => 128,
        _ => return None,
    };
    match kind.as_bytes()[0] {
        b'u' => Some((bits, false)),
        b'i' => Some((bits, true)),
        _ => None,
    }
}

/// Whether one type has room for every value of another.
pub(super) fn fits(from: &str, into: &str) -> bool {
    match (size_of(from), size_of(into)) {
        (Some((from, false)), Some((into, true))) => from < into,
        (Some((from, one)), Some((into, other))) => one == other && from <= into,
        _ => false,
    }
}

/// Whether a type can hold this number.
pub(super) fn holds_number(kind: &str, number: i64) -> bool {
    let number = i128::from(number);
    match size_of(kind) {
        Some((bits, true)) => bits > 64 || number.unsigned_abs() <= (1 << (bits - 1)) - u128::from(number >= 0),
        Some((bits, false)) => number >= 0 && (bits > 64 || number < 1 << bits),
        None => false,
    }
}

/// A number as another kind of number: `count as u32`, `(a * 2) as u32`.
pub(super) fn turned(value: &str, kind: &str) -> String {
    let value = value.trim();
    if is_one_piece(value) {
        format!("{value} as {kind}")
    } else {
        format!("({value}) as {kind}")
    }
}

/// The value itself where only a loan of it is at hand: `count` for `&count`, `*which` for a name
/// that holds one, and `*which` too for `&which`, which is the loan of a loan.
pub(super) fn itself(value: &str, kind: &str) -> String {
    let without_a_loan = |lent: &str| {
        let inside = lent.trim_start().strip_prefix('&')?.trim_start();
        Some(inside.strip_prefix("mut ").unwrap_or(inside).trim_start().to_string())
    };
    let (mut value, mut kind) = (value.trim().to_string(), kind.to_string());
    let mut stars = 0;
    while let Some(inside) = without_a_loan(&kind) {
        kind = inside;
        match without_a_loan(&value).filter(|_| stars == 0) {
            Some(inside) => value = inside,
            None => stars += 1,
        }
    }
    let stars = "*".repeat(stars);
    if stars.is_empty() || is_one_piece(&value) {
        format!("{stars}{value}")
    } else {
        format!("{stars}({value})")
    }
}

/// A number as another kind. A star needs no brackets: it holds tighter than `as`.
pub(super) fn as_kind(value: &str, kind: &str) -> String {
    let name = value.trim_start_matches('*');
    if name.len() < value.len() && is_one_piece(name) {
        format!("{value} as {kind}")
    } else {
        turned(value, kind)
    }
}

/// The same at the mark, in brackets where the letters behind it would be read as part of the
/// type: `(count as u32) < 5`.
pub(super) fn turned_here(slip: &Slip, value: &str, kind: &str) -> String {
    let turned = turned(value, kind);
    if slip.behind().trim_start().starts_with(['<', '.']) {
        format!("({turned})")
    } else {
        turned
    }
}

/// A number with a fraction: `25.0` for `25`, `count as f32` for a name.
pub(super) fn with_fraction(value: &str, sort: Sort) -> String {
    let value = value.trim();
    if sort == Sort::Fraction {
        value.to_string()
    } else if whole_of(value).is_some() {
        format!("{value}.0")
    } else {
        turned(value, "f32")
    }
}

/// What to know about a number that becomes another kind of number.
pub(super) fn what_is_lost(from: &str, into: &str) -> String {
    let (from_bits, from_signed) = size_of(from).unwrap_or((32, true));
    let (into_bits, into_signed) = size_of(into).unwrap_or((32, true));
    if fits(from, into) {
        format!("Every `{from}` fits into `{into}`.")
    } else if from_signed && !into_signed && from_bits <= into_bits {
        "Be sure it is not below zero: it would become a huge number.".into()
    } else {
        format!("Be sure it fits: what is too large for `{into}` is cut off without a word.")
    }
}

/// The type two whole numbers can be compared in when only one of them is turned.
pub(super) fn in_common<'k>(left: &'k str, right: &'k str) -> Option<&'k str> {
    let (left_bits, left_signed) = size_of(left)?;
    let (right_bits, right_signed) = size_of(right)?;
    if left_signed == right_signed {
        return Some(if right_bits > left_bits { right } else { left });
    }
    let (signed, bits, other) = if left_signed {
        (left, left_bits, right_bits)
    } else {
        (right, right_bits, left_bits)
    };
    (bits >= 32 && bits >= other).then_some(signed)
}

// ------------------------------------------------------------------------- where it comes from

/// Why the wanted kind is wanted.
enum Because<'a> {
    /// The type is written behind the name: `let pause: u32 = 0.5;`.
    Written(&'a Mark),
    /// The other side of a comparison has it.
    Compared(&'a Mark),
    /// The function takes it.
    Handed(&'a Mark),
    /// The name had such a value before.
    FirstValue,
    /// The function promises it.
    Returned,
    /// The value before the sign has it: `share + offset`.
    Reckoned,
    Other,
}

fn because<'a>(slip: &Slip<'a>) -> Because<'a> {
    let marks = slip.marks;
    let saying = |part: &str| marks.iter().find(|mark| !mark.primary && mark.label.contains(part));
    if let Some(mark) = marks
        .iter()
        .find(|mark| !mark.primary && mark.label == "expected due to this")
    {
        return Because::Written(mark);
    }
    if let Some(mark) = saying("expected because this is") {
        return Because::Compared(mark);
    }
    if let Some(mark) = saying("arguments to this ") {
        return Because::Handed(mark);
    }
    if slip.begins("arguments to this ") {
        if let Some(mark) = marks.iter().find(|mark| mark.primary) {
            return Because::Handed(mark);
        }
    }
    if saying("expected due to this value").is_some() {
        return Because::FirstValue;
    }
    if saying("return type").is_some() {
        return Because::Returned;
    }
    let before = cut(&slip.bare(), 1, slip.column);
    let before = before.trim_end();
    let before = before.strip_suffix('=').unwrap_or(before);
    if before.ends_with(['+', '-', '*', '/', '%']) {
        return Because::Reckoned;
    }
    Because::Other
}

/// The letters a mark covers, when they stand on one line.
pub(super) fn text_of(mark: &Mark) -> String {
    if mark.line == mark.end_line {
        cut(&mark.source, mark.column, mark.end_column)
    } else {
        String::new()
    }
}

/// What the compiler's only change puts in.
pub(super) fn put_of<'a>(slip: &Slip<'a>) -> Option<&'a str> {
    match slip.fix?.changes.as_slice() {
        [change] => Some(&change.put),
        _ => None,
    }
}

/// Whether the compiler proposes to take just this out.
pub(super) fn takes_out(slip: &Slip, what: &str) -> bool {
    let Some([change]) = slip.fix.map(|fix| fix.changes.as_slice()) else {
        return false;
    };
    change.put.is_empty()
        && change.line == change.end_line
        && cut(slip.sheet.line(change.line), change.column, change.end_column).trim() == what
}

/// `on` for `"on"`, `a` for `'a'`: what stands between the marks of a text or a letter.
pub(super) fn unquoted(value: &str) -> Option<&str> {
    let value = value.trim();
    let inside = |mark: char| value.strip_prefix(mark)?.strip_suffix(mark);
    inside('"').or_else(|| inside('\''))
}

/// The opposite of a yes or no.
pub(super) fn not(value: &str) -> String {
    let value = value.trim();
    match value.strip_prefix('!') {
        Some(rest) => rest.to_string(),
        None if is_one_piece(value) => format!("!{value}"),
        None => format!("!({value})"),
    }
}

/// `true` or `false` for the ways it is written elsewhere: `1`, `"on"`, `"true"`.
pub(super) fn truth_in(value: &str) -> Option<bool> {
    let value = unquoted(value).unwrap_or(value).to_lowercase();
    match value.as_str() {
        "1" | "true" | "on" | "high" | "yes" => Some(true),
        "0" | "false" | "off" | "low" | "no" => Some(false),
        _ => None,
    }
}

// ------------------------------------------------------------------------ words for this sketch

/// The longest piece of the sketch that can be read in a step.
const READABLE: usize = 48;

/// Whether a value of the sketch can stand in a sentence.
pub(super) fn is_readable(value: &str) -> bool {
    !value.is_empty() && value.chars().count() <= READABLE && !value.contains('`')
}

/// The words for a call without its brackets: `milsec`, `blink.is_due`.
pub(super) fn brackets_missing(call: &str) -> Help {
    let call = call.trim();
    let word = call.rsplit(['.', ':']).next().unwrap_or(call);
    if !is_a_name(word) || !is_readable(call) {
        return words::BRACKETS_MISSING;
    }
    let takes_something = kit_guide::named(word)
        .first()
        .is_some_and(|known| calls::takes(known) > 0);
    let step = if takes_something {
        format!("Write `{call}(...)`, with what it takes between the brackets.")
    } else {
        format!("Write `{call}()`.")
    };
    let means = format!(
        "`{word}` names what is to be done, and round brackets say: do it now. They stand there even when there is \
         nothing to put between them."
    );
    Help {
        title: sketch::titled(
            format!("`{word}` is asked with brackets: `{word}()`"),
            words::BRACKETS_MISSING.title,
        ),
        means: kept(means),
        try_this: kept_steps(vec![kept(step)]),
        ..words::BRACKETS_MISSING
    }
}

/// What stands in for a value that is not there.
fn stand_in(kind: &str) -> Option<&'static str> {
    match sort_of(kind) {
        Sort::Whole => Some("0"),
        Sort::Fraction => Some("0.0"),
        Sort::Truth => Some("false"),
        Sort::Text => Some("\"\""),
        _ => None,
    }
}

/// What to call the value once it is out of its `Option`.
pub(super) fn name_for(value: &str, kind: &str) -> String {
    let name = if is_a_name(value) {
        value.to_string()
    } else if value.contains("distance") || value.contains("echo") {
        "far".into()
    } else if value.ends_with(".number()") {
        "number".into()
    } else if short(kind) == "Line" {
        "line".into()
    } else if sort_of(kind) == Sort::Letter {
        "letter".into()
    } else if sort_of(kind) == Sort::Other {
        handle(short(kind))
    } else {
        "value".into()
    };
    // A part is asked for something, and most of what it does changes it.
    let is_a_part = KIT_LIBRARIES
        .iter()
        .any(|library| library.word == short(kind) && library.word != "Line");
    if is_a_part {
        format!("mut {name}")
    } else {
        name
    }
}

/// The words for a value that is still in its `Option` or `Result`, with the way to get at this
/// one.
pub(super) fn still_inside(value: &str, kind: &str) -> Help {
    let (general, case) = if sort_of(kind) == Sort::Outcome {
        (words::STILL_IN_RESULT, "Ok")
    } else {
        (words::STILL_INSIDE, "Some")
    };
    let value = value.trim();
    if !is_readable(value) || !is_one_piece(value) {
        return general;
    }
    let inside = inner(kind);
    let name = name_for(value, inside);
    let mut steps = vec![kept(format!(
        "Take it out where it is there: `if let {case}({name}) = {value} {{ ... }}`."
    ))];
    if let Some(nothing) = stand_in(inside) {
        steps.push(kept(format!(
            "Or say what counts when there is none: `{value}.unwrap_or({nothing})`."
        )));
    }
    Help {
        try_this: kept_steps(steps),
        ..general
    }
}

/// A comparison with a value that may be missing, asked in one go: `let Some(far) =
/// sonar.distance_cm() && far < 10` for a whole `if`, `sonar.distance_cm().is_some_and(|far| far
/// < 10)` for a part of one. No value counts as no: with `unwrap_or(0)` no echo would be very near.
pub(super) fn asked_while_inside(slip: &Slip, left: &str, kind: &str, sign: &str, right: &str) -> Option<String> {
    let (case, question) = if sort_of(kind) == Sort::Outcome {
        ("Ok", "is_ok_and")
    } else {
        ("Some", "is_some_and")
    };
    let taken = names_in(right);
    let first = name_for(left, inner(kind));
    let name = [first.as_str(), "value", "answer"]
        .into_iter()
        .find(|name| !taken.iter().any(|taken| taken == name))?;
    let is_the_whole_question = slip.source.trim() == format!("if {left} {sign} {right} {{");
    Some(if is_the_whole_question {
        format!("let {case}({name}) = {left} && {name} {sign} {right}")
    } else {
        format!("{left}.{question}(|{name}| {name} {sign} {right})")
    })
}

/// The words of a part that give a reading, as they are asked of it: `knob.kilo()`.
fn readings(part: &str) -> Vec<&'static str> {
    let words = kit_guide::part(part).map_or(&[][..], |part| part.words.as_slice());
    words
        .iter()
        .filter(|word| word.kind == Kind::Does && word.written.contains(" -> ") && calls::takes(word) == 0)
        .map(|word| word.name.as_str())
        .collect()
}

/// Whether a part measures something that can be asked for.
pub(super) fn reads_something(part: &str) -> bool {
    !readings(part).is_empty()
}

/// The words for a part that stands where its reading is meant.
pub(super) fn reading_of(part: &'static str, value: &str) -> Help {
    let value = value.trim();
    let asked: Vec<String> = readings(part)
        .iter()
        .take(3)
        .map(|word| format!("`{value}.{word}()`"))
        .collect();
    let Some((last, others)) = asked.split_last().filter(|_| is_readable(value)) else {
        return words::READING;
    };
    let choice = if others.is_empty() {
        last.clone()
    } else {
        format!("{} or {last}", others.join(", "))
    };
    Help {
        try_this: kept_steps(vec![kept(format!("Ask for the reading: {choice}."))]),
        lesson: Some(things::lesson_of(part)),
        ..words::READING
    }
}

// --------------------------------------------------------------------------------- the rules

/// `while 1 {` and its like: the line is written in another language, and is read whole.
fn in_another_language(slip: &Slip) -> Option<Found> {
    let said = slip.read().filter(|said| said.shape && said.line.is_some())?;
    slip.in_rust(said)
}

/// A place, the kind that is wanted there and the kind that stands there.
struct Kinds<'s, 'a> {
    slip: &'s Slip<'a>,
    wanted: &'a str,
    found: &'a str,
    want: Sort,
    have: Sort,
    because: Because<'a>,
}

impl<'a> Kinds<'_, 'a> {
    /// What stands at the place.
    fn value(&self) -> String {
        self.slip.marked().trim().to_string()
    }

    /// The other side of the comparison this value stands in, and the sign between the two.
    fn comparison(&self) -> Option<(&'a Mark, String)> {
        const SIGNS: [&str; 6] = ["==", "!=", "<", ">", "<=", ">="];
        let Because::Compared(mark) = self.because else {
            return None;
        };
        if mark.end_line != self.slip.line || mark.line != mark.end_line || mark.end_column > self.slip.column {
            return None;
        }
        let sign = cut(self.slip.source, mark.end_column, self.slip.column);
        let sign = sign.trim().to_string();
        SIGNS.contains(&sign.as_str()).then_some((mark, sign))
    }

    /// The sum at the place, when it stands on one line.
    fn sum_at_the_place(&self) -> Option<Sum> {
        let slip = self.slip;
        let kind = if self.found.contains("integer") {
            "{integer}"
        } else {
            self.found
        };
        let told = |_: usize, _: usize| Some(kind.to_string());
        (slip.end_line == slip.line)
            .then(|| Sum::between(slip, slip.column, slip.end_column, &told))
            .flatten()
    }

    /// In brackets where the letters behind the place would take a part of it.
    fn set_apart(&self, put: String) -> String {
        if self.slip.behind().trim_start().starts_with(['<', '.']) {
            format!("({put})")
        } else {
            put
        }
    }

    /// `random(list)`: a number is drawn, and it says which of the list it is.
    fn one_of_a_list_by_chance(&self) -> Option<Found> {
        let slip = self.slip;
        let value = self.value();
        let list = value.trim_start_matches('&');
        if self.want != Sort::Whole || !self.found.trim_start_matches('&').starts_with('[') || !is_a_name(list) {
            return None;
        }
        let bare = slip.bare();
        let ('(', open) = bracket_around(&bare, slip.column)? else {
            return None;
        };
        if !cut(&bare, 1, open).ends_with("random") {
            return None;
        }
        let (_, to) = names::brackets_at(slip, open)?;
        let put = format!("{list}[random({list}.len() as u32) as usize]");
        let change = slip.sheet.change(slip.line, open - "random".len(), to, put);
        say_with_line(
            slip,
            elsewhere::RANDOM,
            own(vec![change], "The number says which place of the list it is."),
        )
    }

    /// The change that writes a whole comparison anew.
    fn compared_anew(&self, mark: &Mark, put: String) -> Change {
        let slip = self.slip;
        slip.sheet.change(mark.line, mark.column, slip.end_column, put)
    }

    /// Whether the value is one of a list that is written down here: `[1, "two"]`.
    fn is_in_a_list(&self) -> bool {
        let bare = self.slip.bare();
        let Some(('[', open)) = bracket_around(&bare, self.slip.column) else {
            return false;
        };
        let before = cut(&bare, 1, open);
        !before.ends_with(|letter: char| letter.is_alphanumeric() || matches!(letter, '_' | ')' | ']'))
    }

    // --------------------------------------------------------------------- functions and `main`

    /// `main` comes to an end, or hands something back.
    fn main_ends(&self) -> Option<Found> {
        const STAYS: &str = "The program stays here once it is done.";
        if self.wanted != "!" {
            return None;
        }
        let slip = self.slip;
        let sheet = &slip.sheet;
        let endless = (1..=sheet.count()).filter(|line| sheet.bare(*line).contains("-> !"));
        let is_the_only_one = endless.count() == 1;
        let Some((first, last)) = sheet.main().filter(|_| is_the_only_one) else {
            return say(words::MAIN_ENDS, Mend::Drop);
        };
        let line = slip.line;
        let written = sheet.bare(line).trim();
        if first < line && line <= last && (written.starts_with("return") || written == slip.marked().trim()) {
            let anew = format!("{}loop {{}}", set_in_of(sheet.line(line)));
            return say(words::MAIN_ENDS, own(vec![sheet.line_anew(line, &anew)], STAYS));
        }
        let goes_on = |line: &usize| {
            let is_endless = matches!(
                sheet.bare(*line).trim(),
                "while true {" | "while (true) {" | "while 1 == 1 {"
            );
            let is_left = |inside: usize| !places_of(sheet.bare(inside), "break").is_empty();
            is_endless && !(*line..=sheet.last_of(*line)).any(is_left)
        };
        if let Some(line) = (first..=last).find(goes_on) {
            let anew = format!("{}loop {{", set_in_of(sheet.line(line)));
            let help = Help {
                try_this: &["Write `loop {`: Rust knows of it that it never ends, and of `while true {` it does not."],
                ..words::MAIN_ENDS
            };
            let mend = own(
                vec![sheet.line_anew(line, &anew)],
                "The same, and it is known never to end.",
            );
            return say(help, mend);
        }
        if last > first && sheet.bare(last).trim() == "}" {
            let anew = format!("{}    loop {{}}", set_in_of(sheet.line(last)));
            return say(words::MAIN_ENDS, own(vec![sheet.before_line(last, &anew)], STAYS));
        }
        say(words::MAIN_ENDS, Mend::Drop)
    }

    /// What a function hands back, and what its first line says about it.
    fn handed_back(&self) -> Option<Found> {
        let slip = self.slip;
        if put_of(slip).is_some_and(|put| put.trim_start().starts_with("-> ")) {
            return say_with_line(slip, words::NO_RETURN_TYPE, Mend::Keep);
        }
        slip.mark_saying("implicitly returns")?;
        if takes_out(slip, ";") {
            return say(words::LAST_SEMICOLON, Mend::Keep);
        }
        say(words::NOTHING_HANDED_BACK, Mend::Drop)
    }

    /// The branches of a `match` or an `if` that give values of different kinds.
    fn branches(&self) -> Option<Found> {
        let slip = self.slip;
        if !slip.has("incompatible types") {
            return None;
        }
        let mend = if takes_out(slip, ";") { Mend::Keep } else { Mend::Drop };
        let lesson = if slip.has("`match`") {
            "match"
        } else {
            "choosing-and-repeating"
        };
        let help = Help {
            lesson: Some(lesson),
            ..words::TWO_KINDS
        };
        say(help, mend)
    }

    /// `blink(board.led)` where the function only borrows, and `wait_ms(&pause)` where it wants
    /// the number itself.
    fn lent_or_not(&self) -> Option<Found> {
        let slip = self.slip;
        let value = self.value();
        if let Some(found) = self.compared_with_a_lent_one() {
            return Some(found);
        }
        // `let word: str = "on";`: the text is right, and its kind is written without the `&`.
        if self.wanted == "str" && self.have == Sort::Text {
            let changes = match self.because {
                Because::Written(mark) if text_of(mark) == "str" => {
                    vec![slip.sheet.change(mark.line, mark.column, mark.column, "&")]
                }
                _ => lending::texts_held(&slip.sheet),
            };
            let says = "The text stays where it is, and the name points to it.";
            let mend = if changes.is_empty() {
                Mend::Keep
            } else {
                own(changes, says)
            };
            return say_with_line(slip, words::LENT_TEXT, mend);
        }
        if matches!(put_of(slip), Some("&mut " | "&")) {
            return say_with_line(slip, words::LEND, Mend::Keep);
        }
        if slip.label.contains("types differ in mutability") {
            let lent = value.strip_prefix('&').filter(|value| !value.starts_with("mut "));
            let change = lent.map(|value| slip.at_mark(format!("&mut {}", value.trim_start())));
            return say_with_line(slip, words::LEND, own_if(change, "Lent, and it may be changed."));
        }
        if let (Some(part), true) = (thing_of(slip, self.wanted), self.found.starts_with("&mut ")) {
            if short(self.found) == part {
                return self.taken_whole(part);
            }
        }
        if put_of(slip) == Some("*") {
            return say_with_line(slip, words::POINTS_TO, Mend::Keep);
        }
        if takes_out(slip, "&") || takes_out(slip, "&mut") {
            return say_with_line(slip, words::ITSELF_WANTED, Mend::Keep);
        }
        if self.found.strip_prefix('&') == Some(self.wanted) && is_one_piece(&value) {
            let mend = own(vec![slip.before_mark("*")], "The number behind the name.");
            return say_with_line(slip, words::POINTS_TO, mend);
        }
        None
    }

    /// `for step in steps.iter() { if step > 5 {`: the compiler would write `&5`, which compares
    /// two places. What is meant is the number behind the name.
    fn compared_with_a_lent_one(&self) -> Option<Found> {
        let is_plain = matches!(self.want, Sort::Whole | Sort::Fraction | Sort::Truth | Sort::Letter);
        if !is_plain || self.want != self.have || self.found.starts_with('&') {
            return None;
        }
        let stars = self.wanted.chars().take_while(|letter| *letter == '&').count();
        let (mark, _) = self.comparison().filter(|_| stars > 0)?;
        let change = self
            .slip
            .sheet
            .change(mark.line, mark.column, mark.column, "*".repeat(stars));
        let mend = own_if(
            Some(change).filter(|_| is_one_piece(&text_of(mark))),
            "The number behind the name.",
        );
        say_with_line(self.slip, words::POINTS_TO, mend)
    }

    /// A function that takes the whole part where it is only lent: `fn blink(lamp: Light)`
    /// called with `&mut board.led`. The function's own line is the one to mend.
    fn taken_whole(&self, part: &str) -> Option<Found> {
        let sheet = &self.slip.sheet;
        let help = Help {
            try_this: kept_steps(vec![kept(format!(
                "Let the function borrow it: `&mut {part}` in its first line, where it says `{part}`."
            ))]),
            ..words::LEND
        };
        let changes = || {
            let Because::Handed(mark) = self.because else {
                return None;
            };
            let line = sheet.function_line(&text_of(mark))?;
            let bare = sheet.bare(line);
            let [column] = places_of(bare, part)[..] else {
                return None;
            };
            let before = cut(bare, 1, column);
            let name = before.trim_end().strip_suffix(':')?;
            let mut changes = vec![sheet.change(line, column, column, "&mut ")];
            // `mut lamp: Light` becomes `lamp: &mut Light`.
            let name = name.trim_end();
            let bare_name = name.trim_end_matches(|letter: char| letter.is_alphanumeric() || letter == '_');
            if let Some(rest) = bare_name.strip_suffix("mut ") {
                let from = rest.chars().count() + 1;
                changes.push(sheet.change(line, from, from + "mut ".len(), ""));
            }
            Some(changes)
        };
        let mend = own(
            changes().unwrap_or_default(),
            "The function borrows it, and you keep it.",
        );
        say_with_line(self.slip, help, mend)
    }

    // ------------------------------------------------------------------------------- parts

    /// `board.led = true;`: a part is told what to do, it is not given a value.
    fn given_with_a_sign(&self) -> Option<Found> {
        let slip = self.slip;
        let part = thing_of(slip, self.wanted)?;
        let (path, column) = given_to(slip)?;
        let value = self.value();
        let asked = Asked {
            word: "write".into(),
            inside: Some(value),
            long: 0,
        };
        let help = Help {
            lesson: Some(things::lesson_of(part)),
            ..words::SET_NOT_GIVEN
        };
        let change = calls::in_its_words(part, &asked).map(|written| {
            let put = format!("{path}.{written}");
            slip.sheet.change(slip.line, column, slip.end_column, put)
        });
        say_with_line(slip, help, own_if(change, "The same, asked with a dot."))
    }

    /// `Servo::new(5)`: a part is given the pin itself, not its number.
    fn pins(&self) -> Option<Found> {
        let slip = self.slip;
        if thing_of(slip, self.wanted) != Some("Pin") || self.have != Sort::Whole {
            return None;
        }
        let value = self.value();
        let called = match self.because {
            Because::Handed(mark) => text_of(mark),
            _ => String::new(),
        };
        if called == "Light::at" && (value == "LED" || things::is_on_a_board("led", slip, &value)) {
            return say(words::LIGHT_ON_THE_BOARD, Mend::Drop);
        }
        if called == "Button::at" && (value == "BUTTON" || things::is_on_a_board("button", slip, &value)) {
            return say(words::BUTTON_ON_THE_BOARD, Mend::Drop);
        }
        let bare = slip.bare();
        let places = match bracket_around(&bare, slip.column) {
            Some(('[', open)) if self.is_in_a_list() => sketch::values_in(&bare, open),
            _ => vec![(slip.column, slip.end_column)],
        };
        let changes: Option<Vec<Change>> = places
            .into_iter()
            .map(|(from, to)| {
                let pin = names::as_a_pin_of_the_board(slip, &cut(slip.source, from, to))?;
                Some(slip.sheet.change(slip.line, from, to, pin))
            })
            .collect();
        let mend = own(changes.unwrap_or_default(), "The board hands the pin over.");
        say_with_line(slip, words::PIN_NOT_NUMBER, mend)
    }

    /// A part where what it measures is meant: `wait_ms(knob)`.
    fn a_part_itself(&self) -> Option<Found> {
        let part = thing_of(self.slip, self.found)?;
        if matches!(self.want, Sort::Other | Sort::Maybe | Sort::Outcome | Sort::Function) {
            return None;
        }
        let value = self.value();
        let is_a_knob = part == "Analog" && self.want == Sort::Whole && is_one_piece(&value);
        let change = is_a_knob.then(|| self.slip.behind_mark(".kilo()"));
        let mend = own_if(change, "From 0 to 1000, as far as the knob is turned.");
        say(reading_of(part, &value), mend)
    }

    /// `let far: u32 = servo.turn_to(90, 500);`: what only does something gives no value. And
    /// `if board.led.on() == true {` switches where it means to ask.
    fn gives_nothing(&self) -> Option<Found> {
        if self.want == Sort::Nothing {
            let (mark, sign) = self.comparison()?;
            let asked = question_in(&text_of(mark))?;
            let truth = truth_in(&self.value()).filter(|_| matches!(sign.as_str(), "==" | "!="));
            let change = truth.map(|truth| {
                let put = if truth == (sign == "==") { asked } else { not(&asked) };
                self.compared_anew(mark, put)
            });
            return say_with_line(
                self.slip,
                words::ASKS_WITH_IS,
                own_if(change, "This asks, and changes nothing."),
            );
        }
        let is_a_call = self.have == Sort::Nothing && self.value().ends_with(')');
        is_a_call.then(|| say(words::GIVES_NOTHING, Mend::Drop))?
    }

    // ------------------------------------------------------------------- lists and functions

    fn other_length(&self) -> Option<Found> {
        let label = self.slip.label;
        let is_of_a_list = label.starts_with("expected an array with ");
        if !is_of_a_list && !label.starts_with("expected a tuple with ") {
            return None;
        }
        let is_a_length = put_of(self.slip).is_some_and(|put| whole_of(put).is_some());
        let mend = if is_of_a_list && is_a_length {
            Mend::Keep
        } else {
            Mend::Drop
        };
        say_with_line(self.slip, words::OTHER_LENGTH, mend)
    }

    /// `let now: u64 = milsec;`: the function, not what it gives.
    fn a_function_itself(&self) -> Option<Found> {
        if self.have != Sort::Function {
            return None;
        }
        let value = self.value();
        let mend = if put_of(self.slip) == Some("()") {
            Mend::Keep
        } else if kit_guide::named(&value).iter().any(|word| calls::takes(word) == 0) {
            own(vec![self.slip.behind_mark("()")], "With brackets it is asked.")
        } else {
            Mend::Drop
        };
        say(brackets_missing(&value), mend)
    }

    // -------------------------------------------------------------------- texts and letters

    /// `module.write("AT")`: a serial port sends bytes with this word, and a text with another.
    fn a_text_for_bytes(&self) -> Option<Found> {
        let Because::Handed(mark) = self.because else {
            return None;
        };
        if bare_kind(self.wanted) != "[u8]" || self.have != Sort::Text || text_of(mark) != "write" {
            return None;
        }
        let slip = self.slip;
        let bare = slip.sheet.bare(mark.line);
        let dot = mark.column.checked_sub(1)?;
        let from = sketch::value_before(bare, dot)?;
        let made = slip.sheet.made(&cut(bare, from, dot), mark.line)?;
        (things::kind_of(&made.value) == Some("Serial")).then_some(())?;
        let mend = own(vec![slip.in_place_of(mark, "print")], "It sends the letters of a text.");
        say_with_line(slip, words::BYTES_WANTED, mend)
    }

    fn a_text_or_a_letter(&self) -> Option<Found> {
        let slip = self.slip;
        let value = self.value();
        match (self.want, self.have) {
            (Sort::Whole | Sort::Fraction, Sort::Text) => self.a_text_for_a_number(&value),
            (Sort::Whole | Sort::Fraction, Sort::Letter) => self.a_letter_for_a_number(&value),
            (Sort::Text, Sort::Whole | Sort::Fraction | Sort::Tenths | Sort::Truth) => {
                if self.is_in_a_list() {
                    return say(words::LIST_OF_ONE_KIND, Mend::Drop);
                }
                let is_plain = whole_of(&value).is_some() || fraction_of(&value).is_some();
                let change = is_plain.then(|| slip.at_mark(format!("\"{value}\"")));
                say_with_line(slip, words::TEXT_WANTED, own_if(change, "The digits as a text."))
            }
            (Sort::Text, Sort::Letter) | (Sort::Letter, Sort::Text) => {
                say_with_line(slip, words::TWO_MARKS, other_marks(slip, &value))
            }
            (Sort::Text, Sort::Text) => {
                let Because::Written(mark) = self.because else {
                    return None;
                };
                let is_a_text = self.wanted == "str" && text_of(mark) == "str";
                let change = is_a_text.then(|| slip.in_place_of(mark, "&str"));
                say_with_line(slip, words::TEXT_FOR_GOOD, own_if(change, "A text that is lent."))
            }
            (Sort::Text, _) if short(self.found) == "Line" => {
                let mend = own(vec![slip.behind_mark(".text()")], "The text of the line.");
                say_with_line(slip, words::LINE_IS, mend)
            }
            (_, Sort::Text) if short(self.wanted) == "Line" => {
                let line = slip
                    .mark_saying("this expression has type")
                    .filter(|mark| mark.line == mark.end_line && is_one_piece(&text_of(mark)));
                let change = line.map(|mark| {
                    slip.sheet
                        .change(mark.end_line, mark.end_column, mark.end_column, ".text()")
                });
                say_with_line(
                    slip,
                    words::LINE_IS,
                    own_if(change, "The text of the line is compared."),
                )
            }
            _ => None,
        }
    }

    /// `wait_ms("500")`, `[1, "two"]` and a name that holds a text.
    fn a_text_for_a_number(&self, value: &str) -> Option<Found> {
        let slip = self.slip;
        let Some(text) = unquoted(value) else {
            return say(elsewhere::TEXT_TO_NUMBER, Mend::Drop);
        };
        let whole = whole_of(text).filter(|number| *number >= 0 || !self.wanted.starts_with('u'));
        let number = match self.want {
            Sort::Whole => whole.map(|_| text.trim().to_string()),
            _ => whole
                .map(|_| format!("{}.0", text.trim()))
                .or_else(|| fraction_of(text).map(|_| text.trim().to_string())),
        };
        if number.is_some() || whole_of(text).is_some() || fraction_of(text).is_some() {
            let change = number.map(|number| slip.at_mark(number));
            let mend = own_if(change, "The number itself, without quotation marks.");
            return say_with_line(slip, words::NUMBER_IN_QUOTES, mend);
        }
        if self.is_in_a_list() {
            return say(words::LIST_OF_ONE_KIND, Mend::Drop);
        }
        say(words::NUMBER_WANTED, Mend::Drop)
    }

    /// `'5'` where 5 is meant, and `'a'` where the number of the letter is.
    fn a_letter_for_a_number(&self, value: &str) -> Option<Found> {
        let slip = self.slip;
        let is_a_digit = unquoted(value).and_then(whole_of).is_some();
        let is_asked_as_a_letter = self.wanted == "u8" && (!is_a_digit || self.comparison().is_some());
        if is_a_digit && !is_asked_as_a_letter && self.want == Sort::Whole {
            let digit = unquoted(value).unwrap_or(value);
            let mend = own(vec![slip.at_mark(digit)], "The number itself, without quotation marks.");
            return say_with_line(slip, words::NUMBER_IN_QUOTES, mend);
        }
        let change = (is_asked_as_a_letter && value.starts_with('\'')).then(|| slip.before_mark("b"));
        say_with_line(
            slip,
            words::LETTER_AS_NUMBER,
            own_if(change, "The number of this letter."),
        )
    }

    // ------------------------------------------------------------------------- true and false

    fn a_truth(&self) -> Option<Found> {
        if self.want != Sort::Truth {
            return None;
        }
        let slip = self.slip;
        let value = self.value();
        if put_of(slip).is_some_and(|put| put.trim() == "=") {
            return say_with_line(slip, words::ONE_EQUALS, Mend::Keep);
        }
        if let Some(truth) = truth_in(&value) {
            return self.a_truth_in_other_words(truth);
        }
        match self.have {
            Sort::Whole | Sort::Fraction => return self.a_number_for_a_truth(&value),
            Sort::Nothing => return say_with_line(slip, words::ASKS_WITH_IS, asked_with_is(slip, &value)),
            Sort::Maybe | Sort::Outcome => return self.a_truth_that_may_be_missing(&value),
            _ => {}
        }
        let part = thing_of(slip, self.found);
        if let Some(question) = part.and_then(question_of) {
            let mend = own(
                vec![slip.behind_mark(question)],
                "Asked like this, it answers with yes or no.",
            );
            return say_with_line(slip, words::TRUTH_WANTED, mend);
        }
        match part {
            Some(part) => say(reading_of(part, &value), Mend::Drop),
            None => say(words::TRUTH_WANTED, Mend::Drop),
        }
    }

    /// `is_pressed() == 1`, `set(1)`, `lit == "true"`.
    fn a_truth_in_other_words(&self, truth: bool) -> Option<Found> {
        let slip = self.slip;
        let help = if self.have == Sort::Whole {
            words::NOT_TRUE_OR_FALSE
        } else {
            words::TRUTH_WANTED
        };
        let Some((mark, sign)) = self.comparison() else {
            let says = if truth {
                "`true` is on, or yes."
            } else {
                "`false` is off, or no."
            };
            return say_with_line(slip, help, own(vec![slip.at_mark(truth.to_string())], says));
        };
        let asked = text_of(mark);
        let put = match sign.as_str() {
            "==" if truth => asked,
            "!=" if !truth => asked,
            "==" | "!=" => not(&asked),
            _ => return say(help, Mend::Drop),
        };
        let mend = own(vec![self.compared_anew(mark, put)], "It is true or false already.");
        say_with_line(slip, help, mend)
    }

    /// `if count {`, `board.led.set(knob.kilo())`.
    fn a_number_for_a_truth(&self, value: &str) -> Option<Found> {
        const READINGS: [&str; 4] = [".kilo()", ".milVolts()", ".microVolts()", ".lux()"];
        let slip = self.slip;
        if READINGS.iter().any(|word| value.ends_with(word)) && is_readable(value) {
            let step = format!("Write what you want to know about it: `{value} > 500`.");
            let help = Help {
                try_this: kept_steps(vec![kept(step)]),
                ..words::NOT_TRUE_OR_FALSE
            };
            return say(help, Mend::Drop);
        }
        let zero = if self.have == Sort::Fraction { "0.0" } else { "0" };
        let put = match value.strip_prefix('!') {
            Some(rest) => format!("{rest} == {zero}"),
            // Rust reads `bits & 1 != 0` rightly, and people do not.
            None if value.contains(['&', '|', '^', '<', '>']) => format!("({value}) != {zero}"),
            None => format!("{value} != {zero}"),
        };
        let mend = own(vec![slip.at_mark(put)], "True for everything but 0, as C takes it.");
        say_with_line(slip, words::NOT_TRUE_OR_FALSE, mend)
    }

    /// `if sonar.distance_cm() {`, `if heard() {`.
    fn a_truth_that_may_be_missing(&self, value: &str) -> Option<Found> {
        let slip = self.slip;
        let is_an_outcome = self.have == Sort::Outcome;
        let help = still_inside(value, self.found);
        if short(inner(self.found)) == "Line" {
            // Asking whether there is a line takes the line away.
            let before = slip.before();
            let is_a_question = ["if", "while"].iter().any(|word| before.trim_end().ends_with(word));
            let change = is_a_question.then(|| slip.at_mark(format!("let Some(line) = {value}")));
            return say_with_line(slip, help, own_if(change, "The line gets a name and can be asked."));
        }
        if !is_one_piece(value) {
            return say(help, Mend::Drop);
        }
        if sort_of(inner(self.found)) == Sort::Truth {
            let mend = own(vec![slip.behind_mark(".unwrap_or(false)")], "No answer counts as no.");
            return say(help, mend);
        }
        let (question, says) = if is_an_outcome {
            (".is_ok()", "True when it went well.")
        } else {
            (".is_some()", "True when there is a value.")
        };
        say_with_line(slip, words::TRUTH_WANTED, own(vec![slip.behind_mark(question)], says))
    }

    // ----------------------------------------------------------------- what may not be there

    /// An `Option` or a `Result` is wanted, and a plain value stands there.
    fn may_be_missing_where_it_is_wanted(&self) -> Option<Found> {
        if !matches!(self.want, Sort::Maybe | Sort::Outcome) || matches!(self.have, Sort::Maybe | Sort::Outcome) {
            return None;
        }
        let slip = self.slip;
        let value = self.value();
        let inside = inner(self.wanted);
        if let Some((mark, sign)) = self.comparison() {
            if !matches!(sign.as_str(), "==" | "!=") {
                return self.compared_while_inside(mark, &sign, &value);
            }
        }
        if self.have == Sort::Row {
            return self.taken_apart_too_early();
        }
        if self.have == Sort::Letter && inside == "u8" {
            // What comes over a wire is a number, and `b'A'` is the one of this letter.
            let is_plain = value.len() == 3 && value.is_ascii();
            let change = is_plain.then(|| slip.at_mark(format!("Some(b{value})")));
            let says = "The number of the letter, and only when one has come.";
            return say_with_line(slip, words::LETTER_THAT_CAME, own_if(change, says));
        }
        let is_what_is_inside = short(self.found) == short(inside)
            || matches!(self.found, "integer" | "floating-point number") && self.have == sort_of(inside);
        let case = if self.want == Sort::Outcome { "Ok" } else { "Some" };
        let change = is_what_is_inside.then(|| slip.at_mark(format!("{case}({value})")));
        say_with_line(
            slip,
            words::SOME_WANTED,
            own_if(change, "The value, wrapped as it is wanted."),
        )
    }

    /// `if sonar.distance_cm() < 10 {`: the value is taken out and compared in one line.
    fn compared_while_inside(&self, mark: &Mark, sign: &str, right: &str) -> Option<Found> {
        let slip = self.slip;
        let left = text_of(mark);
        let inside = inner(self.wanted);
        let help = still_inside(&left, self.wanted);
        if self.have != sort_of(inside) || !is_one_piece(&left) {
            return say(help, Mend::Drop);
        }
        let put = asked_while_inside(slip, &left, self.wanted, sign, right)?;
        let mend = own(
            vec![self.compared_anew(mark, put)],
            "When there is no value, the answer is no.",
        );
        say_with_line(slip, help, mend)
    }

    /// `let (warm, damp) = dht.read();`: first out of the `Option`, then into its parts.
    fn taken_apart_too_early(&self) -> Option<Found> {
        let inside = short(inner(self.wanted));
        let Some(step) = parts_of_a_reading(inside) else {
            return say(still_inside("", self.wanted), Mend::Drop);
        };
        let help = Help {
            try_this: kept_steps(vec![step]),
            ..still_inside("", self.wanted)
        };
        say(help, Mend::Drop)
    }

    /// The value is still in its `Option` or `Result` where a plain one is wanted.
    fn may_be_missing(&self) -> Option<Found> {
        if !matches!(self.have, Sort::Maybe | Sort::Outcome) || matches!(self.want, Sort::Maybe | Sort::Outcome) {
            return None;
        }
        let slip = self.slip;
        let value = self.value();
        let inside = inner(self.found);
        let help = still_inside(&value, self.found);
        if !is_one_piece(&value) || self.comparison().is_some() {
            return say(help, Mend::Drop);
        }
        let nothing = stand_in(inside);
        let is_the_same = short(inside) == short(self.wanted)
            || matches!(self.wanted, "integer" | "floating-point number") && self.want == sort_of(inside);
        let put = match nothing {
            Some(nothing) if is_the_same => Some(format!(".unwrap_or({nothing})")),
            Some("0") if fits(inside, self.wanted) || (inside, self.wanted) == ("u32", "i32") => {
                Some(format!(".unwrap_or(0) as {}", self.wanted))
            }
            // Below zero there is nothing in a `u32`, and turned as it is it would be huge.
            Some("0") if size_of(inside).is_some_and(|(_, signed)| signed) && self.wanted == "u32" => {
                Some(".unwrap_or(0).max(0) as u32".into())
            }
            _ => None,
        };
        let says = match nothing {
            Some(nothing) => format!("`{nothing}` counts when there is no value. Change it to what suits you."),
            None => String::new(),
        };
        let change = match self.is_used_up_by_the_loop(&value) {
            Some(made) => put.and_then(|put| self.taken_out_there(&value, made, &put)),
            None => put.map(|put| slip.behind_mark(put)),
        };
        say(help, own_if(change, says))
    }

    /// The line above the loop that makes a `Result` which cannot be copied, as `parse` gives it.
    /// Taking the value out uses it up, so in the second round there would be none.
    fn is_used_up_by_the_loop(&self, value: &str) -> Option<usize> {
        let sheet = &self.slip.sheet;
        let made = sheet
            .made(value, self.slip.line)
            .filter(|_| self.found.contains("Parse"))?;
        let place = sheet.loop_around(self.slip.line)?;
        (made.word == "let" && made.line < place).then_some(made.line)
    }

    /// The value taken out on the line that makes the name, when it is only used here.
    fn taken_out_there(&self, name: &str, line: usize, put: &str) -> Option<Change> {
        let sheet = &self.slip.sheet;
        let bare = sheet.bare(line).trim_end();
        let (made, _) = bare.split_once('=')?;
        let can_be_taken = bare.ends_with(");") && !made.contains(':') && sheet.places_of(name).len() == 2;
        let at = bare.chars().count();
        can_be_taken.then(|| sheet.change(line, at, at, put))
    }

    // ------------------------------------------------------------------------------- numbers

    /// `random(1..6)`: it takes how many numbers there are, not from where to where.
    fn a_range_to_random(&self) -> Option<Found> {
        let Because::Handed(mark) = self.because else {
            return None;
        };
        if text_of(mark) != "random" || !short(self.found).starts_with("Range") {
            return None;
        }
        let slip = self.slip;
        let value = self.value();
        let (first, last) = value.split_once("..")?;
        let (last, more) = match last.strip_prefix('=') {
            Some(last) => (last.trim(), 1),
            None => (last.trim(), 0),
        };
        let first = if first.trim().is_empty() { "0" } else { first.trim() };
        let behind = slip.behind();
        let spaces = behind.chars().take_while(|letter| letter.is_whitespace()).count();
        let rest = behind.trim_start().strip_prefix(')');
        let change = rest.filter(|_| !last.is_empty() && mark.line == slip.line).map(|rest| {
            let anew = elsewhere::from_and_below(first, last, more);
            let before = cut(slip.source, 1, mark.column);
            let is_held = before.trim_end().ends_with(['-', '*', '/', '%', '!', '&'])
                || rest.trim_start().starts_with(['*', '/', '%', '.', '?'])
                || rest.trim_start().starts_with("as ");
            let put = if is_held && anew.contains(' ') {
                format!("({anew})")
            } else {
                anew
            };
            slip.sheet
                .change(slip.line, mark.column, slip.end_column + spaces + 1, put)
        });
        let says = if more == 0 {
            "From the first up to, and not including, the last: that is what `..` means."
        } else {
            "From the first up to the last, both among them."
        };
        say_with_line(slip, elsewhere::RANDOM, own_if(change, says))
    }

    /// `climate.temperature > 25`, `let warm: f32 = climate.temperature;`.
    fn tenths(&self) -> Option<Found> {
        const SAYS: &str = "The measured value with its fraction, `23.4`.";
        let slip = self.slip;
        let is_a_number = |sort: Sort| matches!(sort, Sort::Whole | Sort::Fraction);
        let value = self.value();
        if self.want == Sort::Tenths && is_a_number(self.have) {
            let Some((mark, _)) = self.comparison() else {
                return say(words::TENTHS, Mend::Drop);
            };
            let asked = slip
                .sheet
                .change(mark.end_line, mark.end_column, mark.end_column, ".dec()");
            let number = slip.at_mark(with_fraction(&value, self.have));
            return say_with_line(slip, words::TENTHS, own(vec![asked, number], SAYS));
        }
        if self.have != Sort::Tenths || !is_a_number(self.want) || !is_one_piece(&value) {
            return None;
        }
        if let Some((mark, _)) = self.comparison() {
            let number = with_fraction(&text_of(mark), self.want);
            let number = if number.contains(" as ") {
                format!("({number})")
            } else {
                number
            };
            let changes = vec![slip.in_place_of(mark, number), slip.behind_mark(".dec()")];
            return say_with_line(slip, words::TENTHS, own(changes, SAYS));
        }
        let (put, says) = match (self.want, size_of(self.wanted)) {
            (Sort::Fraction, _) => (".dec()".to_string(), SAYS),
            (_, Some((32, true)) | None) => (".whole()".to_string(), "Whole degrees, without the fraction."),
            (_, Some((_, true))) => (
                format!(".whole() as {}", self.wanted),
                "Whole degrees, without the fraction.",
            ),
            _ => (
                format!(".whole().max(0) as {}", self.wanted),
                "Whole degrees. Below zero counts as 0.",
            ),
        };
        say_with_line(slip, words::TENTHS, own(vec![slip.behind_mark(put)], says))
    }

    fn numbers(&self) -> Option<Found> {
        if self.wanted.contains('&') || self.found.contains('&') {
            return None;
        }
        match (self.want, self.have) {
            (Sort::Whole, Sort::Fraction) => self.a_fraction_for_a_whole(),
            (Sort::Fraction, Sort::Whole) => self.a_whole_for_a_fraction(),
            (Sort::Whole, Sort::Whole) => self.two_sizes(),
            (Sort::Whole | Sort::Fraction, Sort::Truth) => self.a_truth_for_a_number(),
            _ => None,
        }
    }

    /// `let bright: u8 = board.led.is_on();`, `if count == true {`.
    fn a_truth_for_a_number(&self) -> Option<Found> {
        let slip = self.slip;
        let value = self.value();
        let written = truth_in(&value).filter(|_| matches!(value.as_str(), "true" | "false"));
        if let (Some((mark, sign)), Some(truth)) = (self.comparison(), written) {
            let zero = if self.want == Sort::Fraction { "0.0" } else { "0" };
            let put = match sign.as_str() {
                "==" | "!=" if truth == (sign == "==") => format!("{} != {zero}", text_of(mark)),
                "==" | "!=" => format!("{} == {zero}", text_of(mark)),
                _ => return say(words::NOT_TRUE_OR_FALSE, Mend::Drop),
            };
            let mend = own(
                vec![self.compared_anew(mark, put)],
                "True for everything but 0, as C takes it.",
            );
            return say_with_line(slip, words::NOT_TRUE_OR_FALSE, mend);
        }
        let kind = if size_of(self.wanted).is_some() {
            self.wanted
        } else {
            "u32"
        };
        let change = (self.want == Sort::Whole).then(|| slip.at_mark(turned_here(slip, &value, kind)));
        say_with_line(slip, words::TRUTH_COUNTED, own_if(change, "1 for true, 0 for false."))
    }

    fn a_whole_for_a_fraction(&self) -> Option<Found> {
        let slip = self.slip;
        let value = self.value();
        let kind = if self.wanted == "f64" { "f64" } else { "f32" };
        // `let half: f32 = count / 2;`: what is behind the point is gone before it can be kept.
        let sum = self.sum_at_the_place().filter(Sum::loses_something);
        if let Some(put) = sum.and_then(|sum| sum.with_fractions(slip, kind)) {
            let mend = own(
                vec![slip.at_mark(self.set_apart(put))],
                "Counted with a fraction from the start.",
            );
            return say_with_line(slip, words::FRACTION_WANTED, mend);
        }
        let put = if whole_of(&value).is_some() {
            format!("{value}.0")
        } else {
            turned_here(slip, &value, kind)
        };
        let mend = own(vec![slip.at_mark(put)], "The same number, as one with a fraction.");
        say_with_line(slip, words::FRACTION_WANTED, mend)
    }

    /// `wait_ms(0.5)`, `let volts: u32 = 3.3;`, `if share == 0.5 {`.
    fn a_fraction_for_a_whole(&self) -> Option<Found> {
        let slip = self.slip;
        let value = self.value();
        if let Some(whole) = without_fraction(&value) {
            let mend = own(vec![slip.at_mark(whole)], "The same number, as a whole one.");
            return say_with_line(slip, words::WHOLE_WANTED, mend);
        }
        let is_plain = fraction_of(&value).is_some();
        let has_a_size = size_of(self.wanted).is_some();
        if let Some((mark, sign)) = self.comparison() {
            let left = turned(&text_of(mark), "f32");
            let put = format!("({left}) {sign} {value}");
            let mend = own(vec![self.compared_anew(mark, put)], "Both sides with a fraction.");
            return say_with_line(slip, words::MIXED, mend);
        }
        match self.because {
            Because::Written(mark) if is_plain => {
                let change = (!self.is_a_time()).then(|| slip.in_place_of(mark, "f32"));
                return say(
                    words::WHOLE_WANTED,
                    own_if(change, "`f32` is the type of a number with a fraction."),
                );
            }
            Because::Handed(mark) if is_plain => {
                let called = text_of(mark);
                return self
                    .in_hundredths(mark, &called, &value)
                    .or_else(|| say(words::WHOLE_WANTED, self.in_thousandths(&called, &value)));
            }
            Because::FirstValue => {
                let help = Help {
                    try_this: &["If it shall hold a fraction, let it begin with one: `let mut count = 0.0;`."],
                    ..words::WHOLE_WANTED
                };
                return say(help, Mend::Drop);
            }
            _ => {}
        }
        if is_plain {
            return say_with_line(
                slip,
                words::WHOLE_WANTED,
                own_if(self.a_list_of_fractions(), "A list of numbers with a fraction."),
            );
        }
        let change = has_a_size.then(|| slip.at_mark(turned_here(slip, &value, self.wanted)));
        let mend = own_if(change, "The fraction is cut off: 3.9 becomes 3.");
        say(words::WHOLE_WANTED, mend)
    }

    /// Whether the name that is made here is handed to a wait later on, which counts in whole
    /// thousandths.
    fn is_a_time(&self) -> bool {
        const TIMES: [&str; 4] = ["wait_ms", "wait_us", "ms", "set_ms"];
        let bare = self.slip.bare();
        let names = names_in(&bare);
        let Some(name) = names
            .iter()
            .find(|name| !matches!(name.as_str(), "let" | "mut" | "const" | "static"))
        else {
            return false;
        };
        let sheet = &self.slip.sheet;
        (1..=sheet.count()).any(|line| {
            TIMES
                .iter()
                .any(|time| sheet.bare(line).contains(&format!("{time}({name}")))
        })
    }

    /// `led.brightness(0.5)`, `lamp.percent(12.5)` and `motor.speed(0.6)`: a share is a whole number
    /// of a hundred here, and elsewhere it often goes from 0.0 to 1.0.
    fn in_hundredths(&self, mark: &Mark, called: &str, value: &str) -> Option<Found> {
        const SHARES: [&str; 4] = ["percent", "brightness", "speed", "ramp_to"];
        let word = called.rsplit(['.', ':']).next().unwrap_or(called);
        let is_one = SHARES.contains(&word) && project::uses_kit(self.slip.sheet.known.text());
        let share = fraction_of(value).filter(|_| is_one)?;
        let is_whole = |number: f64| (number - number.round()).abs() < 1e-6;
        let whole = |number: f64| (number.round() as i64).to_string();
        let (changes, says) = if share.abs() <= 1.0 {
            let put = whole(share * 100.0);
            let says = format!("All of it is 100, so {value} of it is {put}.");
            (vec![self.slip.at_mark(put)], says)
        } else if word == "percent" && called == word && is_whole(share * 10.0) && share <= 100.0 {
            let put = whole(share * 10.0);
            let says = format!("`kilo` goes to 1000: {value} of 100 is {put} of 1000.");
            (vec![self.slip.in_place_of(mark, "kilo"), self.slip.at_mark(put)], says)
        } else {
            let put = whole(share);
            let says = format!("The next whole number: {value} is about {put}.");
            (vec![self.slip.at_mark(put)], says)
        };
        say_with_line(self.slip, words::SHARE_IS_WHOLE, own(changes, says))
    }

    /// `wait_ms(0.5)` was meant in seconds.
    fn in_thousandths(&self, called: &str, value: &str) -> Mend {
        let is_a_time = ["wait_ms", "Every::ms"].contains(&called) || called.ends_with("set_ms");
        let seconds = fraction_of(value).filter(|seconds| is_a_time && *seconds > 0.0 && *seconds < 1.0);
        let whole = seconds
            .map(|seconds| seconds * 1000.0)
            .filter(|whole| (whole - whole.round()).abs() < 1e-6);
        let Some(whole) = whole else {
            return Mend::Drop;
        };
        let whole = whole.round() as u32;
        let says = format!("{value} seconds are {whole} thousandths of a second.");
        own(vec![self.slip.at_mark(whole.to_string())], says)
    }

    /// `let list: [i32; 3] = [1.5, 2.0, 3.5];`: the type of the list is the one to change.
    fn a_list_of_fractions(&self) -> Option<Change> {
        let slip = self.slip;
        if !self.is_in_a_list() || size_of(self.wanted).is_none() {
            return None;
        }
        let bare = slip.bare();
        let written = format!("[{};", self.wanted);
        let at = bare.find(&written)?;
        let from = bare[..at].chars().count() + 2;
        Some(
            slip.sheet
                .change(slip.line, from, from + self.wanted.chars().count(), "f32"),
        )
    }

    /// `let since: u32 = milsec();`, `wait_ms(count)` for an `i32`, `if share > middle {`.
    fn two_sizes(&self) -> Option<Found> {
        let slip = self.slip;
        let value = self.value();
        if size_of(self.wanted).is_none() || size_of(self.found).is_none() {
            return None;
        }
        // `board.output(5u32)`: a number without a kind is of the one that is wanted.
        let alone = pins::without_its_kind(&value);
        if alone != value && whole_of(alone).is_some_and(|number| holds_number(self.wanted, number)) {
            let mend = own(
                vec![slip.at_mark(alone)],
                "Without a kind behind it, the number is of the one that is wanted here.",
            );
            return say_with_line(slip, words::TWO_SIZES, mend);
        }
        if let Because::Written(mark) = self.because {
            let is_a_time = ["milsec(", "microsec("].iter().any(|clock| value.contains(clock));
            if is_a_time && self.found == "u64" && text_of(mark) == self.wanted {
                let mend = own(
                    vec![slip.in_place_of(mark, "u64")],
                    "The clock counts in `u64`: a `u32` of thousandths is full after 49 days.",
                );
                return say_with_line(slip, words::TWO_SIZES, mend);
            }
        }
        if let Some(mend) = self.of_this_kind_from_the_start(&value) {
            return say(words::TWO_SIZES, mend);
        }
        if let Some((mark, sign)) = self.comparison() {
            let left = text_of(mark);
            let Some(kind) = in_common(self.wanted, self.found) else {
                return say(words::TWO_SIZES, Mend::Drop);
            };
            let (put, says) = if kind == self.wanted {
                let right = turned_here(slip, &value, kind);
                (format!("{left} {sign} {right}"), what_is_lost(self.found, kind))
            } else {
                let left = turned(&left, kind);
                (format!("({left}) {sign} {value}"), what_is_lost(self.wanted, kind))
            };
            return say_with_line(slip, words::TWO_SIZES, own(vec![self.compared_anew(mark, put)], says));
        }
        // In a sum the first value sets the type, and turning the second can lose more than it
        // seems: that is for the person to decide.
        if matches!(self.because, Because::Reckoned) && !fits(self.found, self.wanted) {
            return say(words::TWO_SIZES, Mend::Drop);
        }
        // `let both: u32 = red + green;` with two `u8`: it is cut off before it gets room.
        let is_small = size_of(self.found).is_some_and(|(bits, _)| bits < 32) && fits(self.found, self.wanted);
        let sum = self.sum_at_the_place().filter(|sum| is_small && sum.how_many() > 1);
        if let Some(put) = sum.and_then(|sum| sum.in_a_bigger_kind(slip, self.wanted)) {
            let mend = own(
                vec![slip.at_mark(self.set_apart(put))],
                "Made bigger first, and then counted with.",
            );
            return say_with_line(slip, words::TWO_SIZES, mend);
        }
        let change = slip.at_mark(turned_here(slip, &value, self.wanted));
        let mend = own(vec![change], what_is_lost(self.found, self.wanted));
        say_with_line(slip, words::TWO_SIZES, mend)
    }

    /// `const PAUSE: i32 = 500;` that is only used in `wait_ms(PAUSE)` can be a `u32` at once.
    fn of_this_kind_from_the_start(&self, name: &str) -> Option<Mend> {
        let sheet = &self.slip.sheet;
        if !is_a_name(name) || sheet.places_of(name).len() != 2 {
            return None;
        }
        let made = sheet.made(name, self.slip.line)?;
        let (kind, column) = made.kind.as_ref().filter(|(kind, _)| kind == self.found)?;
        let number = whole_of(&made.value).filter(|_| made.word != "fn")?;
        if !holds_number(self.wanted, number) {
            return None;
        }
        let change = sheet.change(made.line, *column, column + kind.chars().count(), self.wanted);
        let says = format!(
            "`{name}` is used only here, so it can be a `{}` from the start.",
            self.wanted
        );
        Some(own(vec![change], says))
    }
}

/// `board.led` in `board.led = true;`, and the column it begins in.
fn given_to(slip: &Slip) -> Option<(String, usize)> {
    let before = cut(&slip.bare(), 1, slip.column);
    let path = before.trim_end().strip_suffix('=')?;
    if path.ends_with(['=', '!', '<', '>', '+', '-', '*', '/', '%', '&', '|', '^']) {
        return None;
    }
    let from = path.rfind(['{', ';']).map_or(0, |at| at + 1);
    let written = path[from..].trim();
    let is_a_path = !written.is_empty() && written.split('.').all(is_a_name);
    let behind = slip.behind();
    let is_all_of_it = matches!(behind.trim_start().chars().next(), Some(';' | '}'));
    if !is_a_path || !is_all_of_it {
        return None;
    }
    let spaces = path[from..].chars().take_while(|letter| letter.is_whitespace()).count();
    Some((written.to_string(), path[..from].chars().count() + spaces + 1))
}

/// A text with the marks of a letter, and the other way round.
pub(super) fn other_marks(slip: &Slip, value: &str) -> Mend {
    if slip.fix.is_some() {
        return Mend::Keep;
    }
    let inside = unquoted(value).filter(|inside| !inside.contains(['"', '\'', '\\']));
    let put = inside.and_then(|inside| {
        if value.starts_with('\'') {
            Some(format!("\"{inside}\""))
        } else {
            (inside.chars().count() == 1).then(|| format!("'{inside}'"))
        }
    });
    own_if(put.map(|put| slip.at_mark(put)), "The same with the other marks.")
}

/// The word that asks a part for a yes or no.
pub(super) fn question_of(part: &'static str) -> Option<&'static str> {
    match part {
        "Button" => Some(".is_pressed()"),
        "Light" => Some(".is_on()"),
        "Pin" => Some(".is_high()"),
        "Every" => Some(".is_due()"),
        _ => None,
    }
}

/// What asks for the state a call would switch to: `board.led.is_on()` for `board.led.on()`.
pub(super) fn question_in(value: &str) -> Option<String> {
    let (thing, call) = value.rsplit_once('.')?;
    match call {
        "on()" => Some(format!("{thing}.is_on()")),
        "off()" => Some(not(&format!("{thing}.is_on()"))),
        "high()" => Some(format!("{thing}.is_high()")),
        "low()" => Some(format!("{thing}.is_low()")),
        _ => None,
    }
}

/// `is_on()` for `on()`: what switches answers nothing, and what asks changes nothing.
pub(super) fn asked_with_is(slip: &Slip, value: &str) -> Mend {
    own_if(
        question_in(value).map(|asked| slip.at_mark(asked)),
        "This asks, and changes nothing.",
    )
}

/// The step that takes a reading out of its `Option` and names what it holds.
pub(super) fn parts_of_a_reading(kind: &str) -> Option<&'static str> {
    let words = kit_guide::part(kind)?.words.iter();
    let parts: Vec<&str> = words
        .filter(|word| word.kind == Kind::Holds)
        .map(|word| word.name.as_str())
        .collect();
    let first = parts.first()?;
    let name = handle(kind);
    let others = match parts.get(1) {
        Some(second) => format!(" and `{name}.{second}`"),
        None => String::new(),
    };
    Some(kept(format!(
        "Take it out first: `if let Some({name}) = ... {{`. Inside, its parts are `{name}.{first}`{others}."
    )))
}
