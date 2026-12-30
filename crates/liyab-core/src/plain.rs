//! What a plain value of Rust can be asked: a text, a list, a number, an `Option`.
//!
//! The parts of the libraries say what they can be told (`kit_guide`), and after `board.led.` the
//! editor shows it. A text, a list and a number stand in a sketch just as often, and after
//! `text.` nothing was offered: whoever did not know the word `trim` had to look for it somewhere
//! else. "We should have options there too for code suggestions for syntax", the owner wrote on
//! 15 December 2026, "as not all will know the syntax at the start".
//!
//! What kind of value stands before the dot is worked out from the sketch, as far as that goes
//! without a compiler: from the type that is written, from what a name was made from, from what a
//! function of the libraries gives. Where that comes to nothing, nothing is offered.
//!
//! Every word stands here as a sketch writes it, and `liyab-check recipes` builds each of them for
//! every board. All are in the part of Rust that needs no operating system.

use syn::{BinOp, Expr, GenericArgument, Lit, Member, Pat, PathArguments, Type, UnOp};

use crate::edit;
use crate::peek::{self, wordy, Index};
use crate::room;

/// What kind of value something is, as far as its words depend on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sort {
    /// `&str`.
    Text,
    /// `heapless::String`: a text with room that can be filled.
    LongerText,
    /// `[u8; 4]` and `&[u8]`.
    List(Box<Sort>),
    /// `heapless::Vec`: a list with room that can be filled.
    LongerList(Box<Sort>),
    /// A whole number, and whether it can be below zero, where that is known: `0` alone does not say.
    Whole(Option<bool>),
    /// `f32`.
    Fraction,
    /// `char`.
    Letter,
    /// `bool`.
    YesNo,
    /// `Option`: there may be none.
    Maybe(Box<Sort>),
    /// `Result`: it may have failed.
    Outcome(Box<Sort>),
    /// One value after another, as `iter()` and `chars()` give them.
    Row(Box<Sort>),
    /// Several in round brackets: `(u8, bool)`.
    Several(Vec<Sort>),
    /// A part of the libraries or of the sketch, which has words of its own.
    Part(String),
    Unknown,
}

/// One word that a kind of value can be asked.
pub struct Word {
    pub name: &'static str,
    /// As a sketch writes it, with a value that fits: `contains("on")`. The bench builds this.
    pub written: &'static str,
    pub says: &'static str,
    /// What is put in, with `~` where the cursor is left.
    pub put: &'static str,
    /// What the same thing is called elsewhere: `length`, `append`.
    also: &'static str,
    /// What it gives.
    gives: fn(&Sort) -> Sort,
}

const fn word(name: &'static str, written: &'static str, says: &'static str, put: &'static str, also: &'static str, gives: fn(&Sort) -> Sort) -> Word {
    Word { name, written, says, put, also, gives }
}

fn nothing(_: &Sort) -> Sort {
    Sort::Unknown
}
fn yes_or_no(_: &Sort) -> Sort {
    Sort::YesNo
}
fn count(_: &Sort) -> Sort {
    Sort::Whole(Some(false))
}
fn text(_: &Sort) -> Sort {
    Sort::Text
}
fn the_same(of: &Sort) -> Sort {
    of.clone()
}
/// One of a list, or what is inside an `Option`.
fn one(of: &Sort) -> Sort {
    of.one()
}
fn maybe_one(of: &Sort) -> Sort {
    Sort::Maybe(Box::new(of.one()))
}
/// What a closure makes out of it is not followed.
fn maybe_something(_: &Sort) -> Sort {
    Sort::Maybe(Box::new(Sort::Unknown))
}
fn a_row_of_something(_: &Sort) -> Sort {
    Sort::Row(Box::new(Sort::Unknown))
}
fn maybe_the_same(of: &Sort) -> Sort {
    Sort::Maybe(Box::new(of.clone()))
}
fn maybe_a_place(_: &Sort) -> Sort {
    Sort::Maybe(Box::new(Sort::Whole(Some(false))))
}
fn maybe_a_text(_: &Sort) -> Sort {
    Sort::Maybe(Box::new(Sort::Text))
}
fn a_row_of_them(of: &Sort) -> Sort {
    Sort::Row(Box::new(of.one()))
}
fn a_row_of_texts(_: &Sort) -> Sort {
    Sort::Row(Box::new(Sort::Text))
}
fn a_row_of_letters(_: &Sort) -> Sort {
    Sort::Row(Box::new(Sort::Letter))
}
fn a_row_of_bytes(_: &Sort) -> Sort {
    Sort::Row(Box::new(Sort::Whole(Some(false))))
}
fn a_row_of_lists(of: &Sort) -> Sort {
    Sort::Row(Box::new(Sort::List(Box::new(of.one()))))
}
fn a_row_with_places(of: &Sort) -> Sort {
    Sort::Row(Box::new(Sort::Several(vec![Sort::Whole(Some(false)), of.one()])))
}
fn whether_it_went_well(_: &Sort) -> Sort {
    Sort::Outcome(Box::new(Sort::Unknown))
}

/// What a text can be asked, and a `heapless::String` as well.
const OF_A_TEXT: &[Word] = &[
    word("len", "len()", "How many bytes it takes. A plain letter is one.", "len()~", "length size count strlen", count),
    word("trim", "trim()", "The text without blanks and line ends around it.", "trim()~", "strip chomp", text),
    word("contains", "contains(\"on\")", "Whether a piece of text, or a letter, is in it.", "contains(\"~\")", "includes has indexof strstr", yes_or_no),
    word("starts_with", "starts_with(\"led\")", "Whether it begins with that.", "starts_with(\"~\")", "startswith begins", yes_or_no),
    word("ends_with", "ends_with(\"on\")", "Whether it ends with that.", "ends_with(\"~\")", "endswith", yes_or_no),
    word("parse", "parse::<i32>()", "The number that is written in it, as a Result: it may be none.", "parse::<i32>()~", "toint tofloat atoi int number", a_number_that_was_read),
    word("split", "split(' ')", "Its pieces, one after another, cut where that letter stands.", "split('~')", "strtok tokenize explode", a_row_of_texts),
    word("split_once", "split_once('=')", "What stands before the first of that letter, and what stands behind it.", "split_once('~')", "", two_texts),
    word("split_whitespace", "split_whitespace()", "Its words, one after another.", "split_whitespace()~", "words", a_row_of_texts),
    word("lines", "lines()", "Its lines, one after another.", "lines()~", "readlines", a_row_of_texts),
    word("chars", "chars()", "Its letters, one after another.", "chars()~", "letters charat", a_row_of_letters),
    word("bytes", "bytes()", "Its bytes, one after another.", "bytes()~", "getbytes", a_row_of_bytes),
    word("find", "find('=')", "The place where that begins, or None.", "find('~')", "indexof index position search", maybe_a_place),
    word("strip_prefix", "strip_prefix(\"led \")", "The rest behind that beginning, or None when it begins otherwise.", "strip_prefix(\"~\")", "remove removeprefix", maybe_a_text),
    word("strip_suffix", "strip_suffix(\"on\")", "The rest before that end, or None when it ends otherwise.", "strip_suffix(\"~\")", "removesuffix", maybe_a_text),
    word("get", "get(0..3)", "A piece of it, from one place up to another, or None when it is shorter.", "get(0..~)", "substring substr slice mid", maybe_a_text),
    word("is_empty", "is_empty()", "Whether there is nothing in it.", "is_empty()~", "isempty empty", yes_or_no),
    word("eq_ignore_ascii_case", "eq_ignore_ascii_case(\"ON\")", "Whether it is the same text, large or small letters aside.", "eq_ignore_ascii_case(\"~\")", "equalsignorecase", yes_or_no),
    word("as_bytes", "as_bytes()", "Its bytes as a list, for what sends bytes.", "as_bytes()~", "tobytes", a_list_of_bytes),
];

/// What only a text with room can be told.
const OF_A_LONGER_TEXT: &[Word] = &[
    word("push_str", "push_str(\"on\")", "Adds a text at its end. An Err when there is no room left.", "push_str(\"~\")", "append concat add strcat", whether_it_went_well),
    word("push", "push('a')", "Adds one letter at its end. An Err when there is no room left.", "push('~')", "append add", whether_it_went_well),
    word("as_str", "as_str()", "The same as a plain text, to hand it on.", "as_str()~", "c_str tostring", text),
    word("clear", "clear()", "Takes everything out.", "clear()~", "empty reset", nothing),
    word("pop", "pop()", "Takes the last letter out and gives it, or None.", "pop()~", "removelast", maybe_a_letter),
    word("truncate", "truncate(3)", "Keeps that many bytes from its beginning.", "truncate(~)", "cut shorten", nothing),
    word("capacity", "capacity()", "How many bytes there is room for.", "capacity()~", "maxsize", count),
];

/// What a list can be asked, and a `heapless::Vec` as well.
const OF_A_LIST: &[Word] = &[
    word("len", "len()", "How many values it has.", "len()~", "length size count sizeof", count),
    word("iter", "iter()", "Its values, one after another, for a loop or a sum.", "iter()~", "foreach each values", a_row_of_them),
    word("iter_mut", "iter_mut()", "Its values one after another, and each can be changed.", "iter_mut()~", "", a_row_of_them),
    word("contains", "contains(&5)", "Whether a value is in it.", "contains(&~)", "includes has in indexof", yes_or_no),
    word("first", "first()", "The first value, or None when the list is empty.", "first()~", "front begin", maybe_one),
    word("last", "last()", "The last value, or None when the list is empty.", "last()~", "back end", maybe_one),
    word("get", "get(2)", "The value at that place, or None when the list is shorter. Counting begins at 0.", "get(~)", "at index", maybe_one),
    word("sort_unstable", "sort_unstable()", "Puts the values in order, the smallest first. The list has to be mut.", "sort_unstable()~", "sort order", nothing),
    word("reverse", "reverse()", "Turns the order round. The list has to be mut.", "reverse()~", "flip", nothing),
    word("swap", "swap(0, 1)", "Lets two values change places.", "swap(~, 0)", "exchange", nothing),
    word("fill", "fill(0)", "Puts the same value in every place.", "fill(~)", "memset set", nothing),
    word("rotate_left", "rotate_left(1)", "Moves every value to the left, and the first ones to the end.", "rotate_left(~)", "shift", nothing),
    word("windows", "windows(2)", "Every two that stand beside each other, one pair after another.", "windows(~)", "pairs neighbours neighbors", a_row_of_lists),
    word("chunks", "chunks(2)", "The list in pieces of that many values.", "chunks(~)", "split batch", a_row_of_lists),
    word("copy_from_slice", "copy_from_slice(&[1, 2, 3])", "Copies another list of the same length into this one.", "copy_from_slice(&~)", "memcpy copy", nothing),
    word("is_empty", "is_empty()", "Whether there is nothing in it.", "is_empty()~", "isempty empty", yes_or_no),
];

/// What only a list with room can be told.
const OF_A_LONGER_LIST: &[Word] = &[
    word("push", "push(5)", "Adds a value at its end. An Err when there is no room left.", "push(~)", "append add push_back", whether_it_went_well),
    word("pop", "pop()", "Takes the last value out and gives it, or None.", "pop()~", "removelast pop_back", maybe_one),
    word("clear", "clear()", "Takes everything out.", "clear()~", "empty reset", nothing),
    word("remove", "remove(0)", "Takes the value at that place out, and the ones behind it move up.", "remove(~)", "erase delete", one),
    word("insert", "insert(0, 5)", "Puts a value in at that place. An Err when there is no room left.", "insert(~, 0)", "", whether_it_went_well),
    word("extend_from_slice", "extend_from_slice(&[1, 2])", "Adds all values of another list at its end.", "extend_from_slice(&~)", "addall append concat", whether_it_went_well),
    word("retain", "retain(|one| *one > 3)", "Keeps the values for which that is true.", "retain(|one| *one > ~)", "filter removeif", nothing),
    word("truncate", "truncate(2)", "Keeps that many values from the beginning.", "truncate(~)", "resize", nothing),
    word("is_full", "is_full()", "Whether there is no room left.", "is_full()~", "", yes_or_no),
    word("capacity", "capacity()", "How many values there is room for.", "capacity()~", "maxsize", count),
];

/// What every whole number can be asked.
const OF_A_WHOLE: &[Word] = &[
    word("min", "min(100)", "The smaller of the two: never more than that.", "min(~)", "atmost limit", the_same),
    word("max", "max(1)", "The larger of the two: never less than that.", "max(~)", "atleast", the_same),
    word("clamp", "clamp(0, 100)", "Holds it between a smallest and a largest value.", "clamp(~, 100)", "constrain limit", the_same),
    word("pow", "pow(2)", "Itself times itself, that many times.", "pow(~)", "power square", the_same),
    word("abs_diff", "abs_diff(5)", "How far it is from another number.", "abs_diff(~)", "distance difference", count),
    word("saturating_sub", "saturating_sub(1)", "Takes away and stops at the smallest value instead of a panic.", "saturating_sub(~)", "minus subtract", the_same),
    word("saturating_add", "saturating_add(1)", "Adds and stops at the largest value instead of a panic.", "saturating_add(~)", "plus", the_same),
    word("wrapping_add", "wrapping_add(1)", "Adds and begins again at the bottom past the largest value.", "wrapping_add(~)", "overflow", the_same),
    word("wrapping_sub", "wrapping_sub(1)", "Takes away and begins again at the top below the smallest value.", "wrapping_sub(~)", "", the_same),
    word("checked_div", "checked_div(2)", "Divides, and gives None when that number is 0.", "checked_div(~)", "divide", maybe_the_same),
    word("rem_euclid", "rem_euclid(10)", "What is left after dividing, never below zero.", "rem_euclid(~)", "mod modulo", the_same),
    word("isqrt", "isqrt()", "The whole number whose square comes nearest from below.", "isqrt()~", "sqrt root", the_same),
    word("count_ones", "count_ones()", "How many of its bits are 1.", "count_ones()~", "popcount bits", count),
    word("to_be_bytes", "to_be_bytes()", "Its bytes as a list, the largest first, as most chips send them.", "to_be_bytes()~", "highbyte", a_list_of_bytes),
    word("to_le_bytes", "to_le_bytes()", "Its bytes as a list, the smallest first.", "to_le_bytes()~", "lowbyte", a_list_of_bytes),
];

/// What only a number can be asked that may be below zero.
const BELOW_ZERO: &[Word] = &[
    word("abs", "abs()", "Without its minus.", "abs()~", "absolute fabs", the_same),
    word("signum", "signum()", "-1, 0 or 1: whether it is below, at or above zero.", "signum()~", "sign", the_same),
    word("is_negative", "is_negative()", "Whether it is below zero.", "is_negative()~", "", yes_or_no),
    word("unsigned_abs", "unsigned_abs()", "Without its minus, as a number that cannot be below zero.", "unsigned_abs()~", "", count),
];

/// What a number with a fraction can be asked without a library.
const OF_A_FRACTION: &[Word] = &[
    word("min", "min(100.0)", "The smaller of the two: never more than that.", "min(~)", "atmost limit", the_same),
    word("max", "max(0.0)", "The larger of the two: never less than that.", "max(~)", "atleast", the_same),
    word("clamp", "clamp(0.0, 100.0)", "Holds it between a smallest and a largest value.", "clamp(~, 100.0)", "constrain limit", the_same),
    word("abs", "abs()", "Without its minus.", "abs()~", "absolute fabs", the_same),
    word("is_nan", "is_nan()", "Whether it is no number, as after 0.0 / 0.0.", "is_nan()~", "isnan", yes_or_no),
    word("to_radians", "to_radians()", "From degrees to radians, which sin and cos want.", "to_radians()~", "radians", the_same),
    word("to_degrees", "to_degrees()", "From radians to degrees.", "to_degrees()~", "degrees", the_same),
    word("total_cmp", "total_cmp(&1.5)", "Which of two is larger, for sorting a list of such numbers.", "total_cmp(&~)", "compare", nothing),
];

/// And what `micromath` adds, once `use micromath::F32Ext;` stands at the top.
const WITH_MICROMATH: &[Word] = &[
    word("round", "round()", "The nearest whole number, still as an f32.", "round()~", "", the_same),
    word("floor", "floor()", "The whole number below it.", "floor()~", "", the_same),
    word("ceil", "ceil()", "The whole number above it.", "ceil()~", "", the_same),
    word("sqrt", "sqrt()", "Its square root.", "sqrt()~", "root", the_same),
    word("sin", "sin()", "Its sine. The angle is in radians.", "sin()~", "sine", the_same),
    word("cos", "cos()", "Its cosine. The angle is in radians.", "cos()~", "cosine", the_same),
    word("tan", "tan()", "Its tangent. The angle is in radians.", "tan()~", "", the_same),
    word("atan2", "atan2(1.0)", "The angle of a point, from its two distances.", "atan2(~)", "", the_same),
    word("powi", "powi(2)", "Itself times itself, that many times.", "powi(~)", "pow power square", the_same),
    word("ln", "ln()", "Its natural logarithm.", "ln()~", "log", the_same),
];

/// What a letter can be asked.
const OF_A_LETTER: &[Word] = &[
    word("is_ascii_digit", "is_ascii_digit()", "Whether it is one of 0 to 9.", "is_ascii_digit()~", "isdigit isnumber", yes_or_no),
    word("to_digit", "to_digit(10)", "The number it stands for, or None: '7' gives 7.", "to_digit(10)~", "toint number", maybe_a_place),
    word("is_alphabetic", "is_alphabetic()", "Whether it is a letter.", "is_alphabetic()~", "isalpha isletter", yes_or_no),
    word("is_whitespace", "is_whitespace()", "Whether it is a blank, a tab or a line end.", "is_whitespace()~", "isspace isblank", yes_or_no),
    word("to_ascii_uppercase", "to_ascii_uppercase()", "The large letter of it.", "to_ascii_uppercase()~", "toupper uppercase upper", the_same),
    word("to_ascii_lowercase", "to_ascii_lowercase()", "The small letter of it.", "to_ascii_lowercase()~", "tolower lowercase lower", the_same),
    word("is_ascii_uppercase", "is_ascii_uppercase()", "Whether it is a large letter.", "is_ascii_uppercase()~", "isupper", yes_or_no),
];

/// What yes or no can be asked.
const OF_YES_OR_NO: &[Word] = &[
    word("then_some", "then_some(5)", "Some of that value when it is true, and None when it is not.", "then_some(~)", "", nothing),
];

/// What an `Option` can be asked.
const OF_AN_OPTION: &[Word] = &[
    word("is_some", "is_some()", "Whether there is a value.", "is_some()~", "exists present hasvalue", yes_or_no),
    word("is_none", "is_none()", "Whether there is none.", "is_none()~", "isnull missing", yes_or_no),
    word("unwrap_or", "unwrap_or(0)", "The value, or that one when there is none.", "unwrap_or(~)", "default getordefault orelse", one),
    word("unwrap_or_default", "unwrap_or_default()", "The value, or 0, an empty text or false when there is none.", "unwrap_or_default()~", "", one),
    word("map", "map(|value| value + 1)", "Changes the value when there is one, and leaves None as it is.", "map(|value| value~)", "transform", maybe_something),
    word("is_some_and", "is_some_and(|value| value > 3)", "Whether there is a value and that is true of it.", "is_some_and(|value| value > ~)", "", yes_or_no),
    word("filter", "filter(|value| *value > 3)", "Keeps the value only when that is true of it.", "filter(|value| *value > ~)", "", the_same),
    word("take", "take()", "Takes the value out and leaves None there.", "take()~", "", the_same),
    word("ok_or", "ok_or(\"nothing came\")", "A Result: the value, or that as the reason why there is none.", "ok_or(\"~\")", "", an_outcome_of_it),
    word("unwrap", "unwrap()", "The value itself. The program stops when there is none.", "unwrap()~", "value", one),
    word("expect", "expect(\"no value\")", "The value itself. The program stops with those words when there is none.", "expect(\"~\")", "", one),
];

/// What a `Result` can be asked.
const OF_A_RESULT: &[Word] = &[
    word("is_ok", "is_ok()", "Whether it went well.", "is_ok()~", "success", yes_or_no),
    word("is_err", "is_err()", "Whether it failed.", "is_err()~", "failed iserror error", yes_or_no),
    word("ok", "ok()", "The value as an Option: None when it failed.", "ok()~", "", maybe_one),
    word("unwrap_or", "unwrap_or(0)", "The value, or that one when it failed.", "unwrap_or(~)", "default orelse", one),
    word("unwrap_or_default", "unwrap_or_default()", "The value, or 0, an empty text or false when it failed.", "unwrap_or_default()~", "", one),
    word("map", "map(|value| value + 1)", "Changes the value when it went well, and leaves the error as it is.", "map(|value| value~)", "transform", whether_it_went_well),
    word("map_err", "map_err(|_| \"it failed\")", "Changes the error, and leaves the value as it is.", "map_err(|_| \"~\")", "", the_same),
    word("unwrap", "unwrap()", "The value itself. The program stops when it failed.", "unwrap()~", "value", one),
    word("expect", "expect(\"it failed\")", "The value itself. The program stops with those words when it failed.", "expect(\"~\")", "", one),
];

/// What can be asked of values that come one after another.
const OF_A_ROW: &[Word] = &[
    word("enumerate", "enumerate()", "Each value with its place: (0, first), (1, second).", "enumerate()~", "index withindex", a_row_with_places),
    word("map", "map(|one| one * 2)", "Makes something else out of each value.", "map(|one| one~)", "transform foreach", a_row_of_something),
    word("filter", "filter(|one| **one > 3)", "Only the values for which that is true.", "filter(|one| **one > ~)", "where", the_same),
    word("sum", "sum::<i32>()", "All of them added up. The kind of number has to be said.", "sum::<i32>()~", "total add", a_number_of_that_kind),
    word("min", "min()", "The smallest, or None when there is none.", "min()~", "smallest", maybe_one),
    word("max", "max()", "The largest, or None when there is none.", "max()~", "largest", maybe_one),
    word("count", "count()", "How many there are.", "count()~", "len length size", count),
    word("rev", "rev()", "The last one first.", "rev()~", "reverse reversed", the_same),
    word("take", "take(3)", "Only the first so many.", "take(~)", "first limit", the_same),
    word("skip", "skip(1)", "Without the first so many.", "skip(~)", "drop", the_same),
    word("step_by", "step_by(2)", "Every second one, or every third.", "step_by(~)", "stride", the_same),
    word("any", "any(|one| *one > 3)", "Whether that is true of one of them.", "any(|one| *one > ~)", "some", yes_or_no),
    word("all", "all(|one| *one > 0)", "Whether that is true of every one.", "all(|one| *one > ~)", "every", yes_or_no),
    word("position", "position(|one| *one == 3)", "The place of the first for which that is true, or None.", "position(|one| *one == ~)", "indexof findindex", maybe_a_place),
    word("find", "find(|one| **one > 3)", "The first for which that is true, or None.", "find(|one| **one > ~)", "search", maybe_one),
    word("zip", "zip([1, 2, 3])", "Goes through two lists side by side.", "zip(~)", "together", a_row_of_something),
    word("fold", "fold(0, |sum, one| sum + one)", "Goes through all of them and keeps one value on the way.", "fold(0, |sum, one| sum + one~)", "reduce accumulate", nothing),
    word("last", "last()", "The last one, or None.", "last()~", "", maybe_one),
    word("nth", "nth(2)", "The one at that place, or None. Counting begins at 0.", "nth(~)", "at get", maybe_one),
    word("next", "next()", "The next one, or None at the end. The row has to be a mut name.", "next()~", "", maybe_one),
];

fn a_number_that_was_read(_: &Sort) -> Sort {
    Sort::Outcome(Box::new(Sort::Whole(None)))
}
fn a_number_of_that_kind(of: &Sort) -> Sort {
    match of.one() {
        Sort::Fraction => Sort::Fraction,
        _ => Sort::Whole(None),
    }
}
fn two_texts(_: &Sort) -> Sort {
    Sort::Maybe(Box::new(Sort::Several(vec![Sort::Text, Sort::Text])))
}
fn a_list_of_bytes(_: &Sort) -> Sort {
    Sort::List(Box::new(Sort::Whole(Some(false))))
}
fn maybe_a_letter(_: &Sort) -> Sort {
    Sort::Maybe(Box::new(Sort::Letter))
}
fn an_outcome_of_it(of: &Sort) -> Sort {
    Sort::Outcome(Box::new(of.one()))
}

impl Sort {
    /// One value of it: of a list, of a row, or what is inside an `Option` or a `Result`.
    fn one(&self) -> Sort {
        match self {
            Sort::List(one) | Sort::LongerList(one) | Sort::Row(one) | Sort::Maybe(one) | Sort::Outcome(one) => (**one).clone(),
            Sort::Text | Sort::LongerText => Sort::Text,
            _ => Sort::Unknown,
        }
    }

    /// What it is called over the words that are offered.
    pub fn name(&self) -> &'static str {
        match self {
            Sort::Text => "text (&str)",
            Sort::LongerText => "String",
            Sort::List(_) => "list",
            Sort::LongerList(_) => "Vec",
            Sort::Whole(_) => "whole number",
            Sort::Fraction => "number with a fraction (f32)",
            Sort::Letter => "letter (char)",
            Sort::YesNo => "bool",
            Sort::Maybe(_) => "Option",
            Sort::Outcome(_) => "Result",
            Sort::Row(_) => "row of values (an iterator)",
            Sort::Several(_) | Sort::Part(_) | Sort::Unknown => "",
        }
    }

    /// What it can be asked, the words used most first. `with_micromath` is whether the sketch brings in what `f32` lacks here.
    pub fn words(&self, with_micromath: bool) -> Vec<&'static Word> {
        let tables: &[&'static [Word]] = match self {
            Sort::Text => &[OF_A_TEXT],
            Sort::LongerText => &[OF_A_LONGER_TEXT, OF_A_TEXT],
            Sort::List(_) => &[OF_A_LIST],
            Sort::LongerList(_) => &[OF_A_LONGER_LIST, OF_A_LIST],
            Sort::Whole(Some(true)) => &[BELOW_ZERO, OF_A_WHOLE],
            Sort::Whole(_) => &[OF_A_WHOLE],
            Sort::Fraction if with_micromath => &[OF_A_FRACTION, WITH_MICROMATH],
            Sort::Fraction => &[OF_A_FRACTION],
            Sort::Letter => &[OF_A_LETTER],
            Sort::YesNo => &[OF_YES_OR_NO],
            Sort::Maybe(_) => &[OF_AN_OPTION],
            Sort::Outcome(_) => &[OF_A_RESULT],
            Sort::Row(_) => &[OF_A_ROW],
            Sort::Several(_) | Sort::Part(_) | Sort::Unknown => &[],
        };
        tables.iter().flat_map(|table| table.iter()).collect()
    }
}

impl Word {
    /// Whether some letters begin a name that the same thing has elsewhere: `leng` for `len`, `appe` for `push`.
    pub fn is_called(&self, typed: &str) -> bool {
        let typed: String = typed.to_ascii_lowercase().chars().filter(|letter| *letter != '_').collect();
        typed.len() >= 3 && self.also.split(' ').any(|name| !name.is_empty() && name.replace('_', "").starts_with(&typed))
    }
}

/// The type a text writes, as a kind of value.
fn of_the_type(written: &str) -> Sort {
    syn::parse_str::<Type>(written.trim()).map_or(Sort::Unknown, |kind| of_type(&kind))
}

fn of_type(kind: &Type) -> Sort {
    match kind {
        Type::Reference(lent) => of_type(&lent.elem),
        Type::Paren(inner) => of_type(&inner.elem),
        Type::Group(inner) => of_type(&inner.elem),
        Type::Array(list) => Sort::List(Box::new(of_type(&list.elem))),
        Type::Slice(list) => Sort::List(Box::new(of_type(&list.elem))),
        Type::Tuple(several) if !several.elems.is_empty() => Sort::Several(several.elems.iter().map(of_type).collect()),
        Type::ImplTrait(given) => {
            // `impl Iterator<Item = u8>`.
            let item = given.bounds.iter().find_map(|bound| {
                let syn::TypeParamBound::Trait(named) = bound else {
                    return None;
                };
                let last = named.path.segments.last().filter(|last| last.ident == "Iterator")?;
                let PathArguments::AngleBracketed(inside) = &last.arguments else {
                    return None;
                };
                inside.args.iter().find_map(|argument| match argument {
                    GenericArgument::AssocType(item) if item.ident == "Item" => Some(of_type(&item.ty)),
                    _ => None,
                })
            });
            item.map_or(Sort::Unknown, |item| Sort::Row(Box::new(item)))
        }
        Type::Path(path) => path.path.segments.last().map_or(Sort::Unknown, |last| of_segment(last)),
        _ => Sort::Unknown,
    }
}

/// `Option<u8>`, `heapless::Vec<u8, 8>` and `u16`, by the last word of the path.
fn of_segment(last: &syn::PathSegment) -> Sort {
    let inside = || {
        let first = match &last.arguments {
            PathArguments::AngleBracketed(inside) => inside.args.iter().find_map(|argument| match argument {
                GenericArgument::Type(kind) => Some(of_type(kind)),
                _ => None,
            }),
            _ => None,
        };
        Box::new(first.unwrap_or(Sort::Unknown))
    };
    match last.ident.to_string().as_str() {
        "str" => Sort::Text,
        "String" => Sort::LongerText,
        "Vec" => Sort::LongerList(inside()),
        "Option" => Sort::Maybe(inside()),
        "Result" => Sort::Outcome(inside()),
        "char" => Sort::Letter,
        "bool" => Sort::YesNo,
        "f32" | "f64" => Sort::Fraction,
        "u8" | "u16" | "u32" | "u64" | "u128" | "usize" => Sort::Whole(Some(false)),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" => Sort::Whole(Some(true)),
        name if name.starts_with(|letter: char| letter.is_ascii_uppercase()) => Sort::Part(name.to_string()),
        _ => Sort::Unknown,
    }
}

/// How far one name is followed through the names it was made from.
const DEEP: usize = 8;

/// A sketch, and what is looked up in it and in the libraries.
struct Reader<'a> {
    index: &'a Index,
    source: &'a str,
}

/// What stands before the dot that the word at `from` is asked of. `Unknown` where there is no dot, or where it cannot be worked out.
pub fn before_the_dot(index: &Index, from: usize) -> Sort {
    let source = index.text(peek::SKETCH);
    let from = edit::settled(source, from);
    let Some(chain) = peek::asked_of(source, from) else {
        return Sort::Unknown;
    };
    // After `2.` a number is being typed, and no word.
    let is_a_figure = chain.bytes().all(|byte| byte.is_ascii_digit() || byte == b'_');
    if is_a_figure || chain == "self" || !room::fits(&source[..from]) {
        return Sort::Unknown;
    }
    let begins = source[..from].rfind(chain.as_str()).unwrap_or(from);
    room::with_room(|| {
        let reader = Reader { index, source };
        syn::parse_str::<Expr>(&chain).map_or(Sort::Unknown, |asked| reader.of(&asked, begins, DEEP))
    })
    .unwrap_or(Sort::Unknown)
}

impl Reader<'_> {
    /// What kind of value some Rust comes to, at a place of the sketch.
    fn of(&self, what: &Expr, at: usize, deep: usize) -> Sort {
        if deep == 0 {
            return Sort::Unknown;
        }
        let next = |inner: &Expr| self.of(inner, at, deep - 1);
        match what {
            Expr::Lit(literal) => of_literal(&literal.lit),
            Expr::Paren(inner) => next(&inner.expr),
            Expr::Group(inner) => next(&inner.expr),
            Expr::Reference(lent) => next(&lent.expr),
            Expr::Unary(sign) => match sign.op {
                UnOp::Neg(_) => match next(&sign.expr) {
                    Sort::Whole(_) => Sort::Whole(Some(true)),
                    other => other,
                },
                _ => next(&sign.expr),
            },
            Expr::Cast(made) => of_type(&made.ty),
            Expr::Array(list) => Sort::List(Box::new(list.elems.first().map_or(Sort::Unknown, next))),
            Expr::Repeat(list) => Sort::List(Box::new(next(&list.expr))),
            Expr::Tuple(several) if !several.elems.is_empty() => Sort::Several(several.elems.iter().map(next).collect()),
            Expr::Range(range) => Sort::Row(Box::new(range.start.as_deref().map_or(Sort::Unknown, next))),
            Expr::Binary(both) => match both.op {
                BinOp::Eq(_) | BinOp::Ne(_) | BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_) | BinOp::And(_) | BinOp::Or(_) => Sort::YesNo,
                // `2 * width`: the side that says more of its kind.
                _ => match next(&both.left) {
                    Sort::Unknown | Sort::Whole(None) => match next(&both.right) {
                        Sort::Unknown => next(&both.left),
                        right => right,
                    },
                    left => left,
                },
            },
            Expr::Index(place) => {
                let list = next(&place.expr);
                match (&*place.index, list) {
                    (Expr::Range(_), Sort::LongerList(one)) => Sort::List(one),
                    (Expr::Range(_), Sort::LongerText) => Sort::Text,
                    (Expr::Range(_), list) => list,
                    (_, Sort::List(one) | Sort::LongerList(one)) => *one,
                    _ => Sort::Unknown,
                }
            }
            Expr::Field(field) => match (next(&field.base), &field.member) {
                (Sort::Part(part), Member::Named(name)) => self.held(&part, &name.to_string()),
                (Sort::Several(all), Member::Unnamed(place)) => all.get(place.index as usize).cloned().unwrap_or(Sort::Unknown),
                _ => Sort::Unknown,
            },
            Expr::MethodCall(call) => {
                let said = call.turbofish.as_ref().and_then(|kinds| {
                    kinds.args.iter().find_map(|argument| match argument {
                        GenericArgument::Type(kind) => Some(of_type(kind)),
                        _ => None,
                    })
                });
                self.asked(&next(&call.receiver), &call.method.to_string(), said)
            }
            Expr::Call(call) => self.called(call, at, deep),
            Expr::Path(path) => self.named(&path.path, at, deep),
            Expr::Struct(made) => made.path.segments.last().map_or(Sort::Unknown, |last| Sort::Part(last.ident.to_string())),
            Expr::Try(tried) => next(&tried.expr).one(),
            Expr::If(either) => self.last_of(&either.then_branch, at, deep),
            Expr::Block(block) => self.last_of(&block.block, at, deep),
            Expr::Match(cases) => cases.arms.iter().map(|case| next(&case.body)).find(|sort| *sort != Sort::Unknown).unwrap_or(Sort::Unknown),
            _ => Sort::Unknown,
        }
    }

    /// What a block comes to: its last line, where no semicolon stands behind it.
    fn last_of(&self, block: &syn::Block, at: usize, deep: usize) -> Sort {
        match block.stmts.last() {
            Some(syn::Stmt::Expr(last, None)) => self.of(last, at, deep - 1),
            _ => Sort::Unknown,
        }
    }

    /// What a function of a part, or a word of a plain value, gives.
    fn asked(&self, of: &Sort, name: &str, said: Option<Sort>) -> Sort {
        if let Sort::Part(part) = of {
            return self.index.of_a_part(part, name).map_or(Sort::Unknown, |found| given(&found.head, &found.owner));
        }
        match (name, said) {
            // It says itself of what kind: `parse::<f32>()`, `sum::<u32>()`.
            ("parse", Some(kind)) => return Sort::Outcome(Box::new(kind)),
            ("sum" | "product", Some(kind)) => return kind,
            ("clone" | "copied" | "cloned" | "as_ref" | "as_mut" | "to_owned" | "by_ref" | "peekable" | "inspect", _) => return of.clone(),
            ("into_iter", _) if !matches!(of, Sort::Row(_)) => return Sort::Row(Box::new(of.one())),
            ("as_slice" | "as_mut_slice", _) => return Sort::List(Box::new(of.one())),
            _ => {}
        }
        of.words(true).into_iter().find(|word| word.name == name).map_or(Sort::Unknown, |word| (word.gives)(of))
    }

    /// What a part holds under a name: `reading.celsius`.
    fn held(&self, part: &str, name: &str) -> Sort {
        let Some(found) = self.index.of_a_part(part, name) else {
            return Sort::Unknown;
        };
        // `pub celsius: f32, pub humidity: f32`: the head of a field goes on to the end of its part.
        found.head.split_once(':').map_or(Sort::Unknown, |(_, kind)| with_its_owner(of_the_type(&pieces(kind)[0]), &found.owner))
    }

    /// `random(6)`, `Some(5)`, `heapless::Vec::<u8, 8>::new()`, `Board::start()`.
    fn called(&self, call: &syn::ExprCall, at: usize, deep: usize) -> Sort {
        let Expr::Path(path) = &*call.func else {
            return Sort::Unknown;
        };
        let first = || Box::new(call.args.first().map_or(Sort::Unknown, |argument| self.of(argument, at, deep - 1)));
        let segments: Vec<&syn::PathSegment> = path.path.segments.iter().collect();
        let Some(last) = segments.last() else {
            return Sort::Unknown;
        };
        let name = last.ident.to_string();
        let Some(owner) = segments.len().checked_sub(2).and_then(|at| segments.get(at)) else {
            return match name.as_str() {
                "Some" => Sort::Maybe(first()),
                "Ok" => Sort::Outcome(first()),
                "Err" => Sort::Outcome(Box::new(Sort::Unknown)),
                _ => self.function(&name),
            };
        };
        let is_of = of_segment(owner);
        match (owner.ident.to_string().as_str(), name.as_str()) {
            ("str", "from_utf8") => Sort::Outcome(Box::new(Sort::Text)),
            ("cmp", "min" | "max") | ("mem", "take" | "replace") => *first(),
            ("Vec" | "String", "new") => is_of,
            ("Vec" | "String", "from_slice" | "from_str" | "try_from") => Sort::Outcome(Box::new(is_of)),
            _ => match is_of {
                Sort::Whole(_) | Sort::Fraction if name.ends_with("_radix") || name == "try_from" => Sort::Outcome(Box::new(is_of)),
                Sort::Whole(_) | Sort::Fraction => is_of,
                Sort::Part(part) => self.index.of_a_part(&part, &name).map_or(Sort::Unknown, |found| given(&found.head, &part)),
                // `liyab::milsec()`: the path says where, and not whose.
                _ => self.function(&name),
            },
        }
    }

    /// What a function gives that stands alone, in the sketch or in the libraries.
    fn function(&self, name: &str) -> Sort {
        let found = self.index.standing_alone().find(|found| found.name == name && found.kind == peek::Kind::Function);
        found.map_or(Sort::Unknown, |found| given(&found.head, ""))
    }

    /// A name: of something made above, or of a fixed value.
    fn named(&self, path: &syn::Path, at: usize, deep: usize) -> Sort {
        let segments: Vec<String> = path.segments.iter().map(|segment| segment.ident.to_string()).collect();
        match segments.as_slice() {
            [name] if name == "None" => Sort::Maybe(Box::new(Sort::Unknown)),
            [name] => match self.made_above(name, at, deep) {
                Some(sort) => sort,
                // `const PAUSE: u32 = 500`.
                None => {
                    let fixed = self.index.standing_alone().find(|found| found.name == *name && matches!(found.kind, peek::Kind::Constant | peek::Kind::Static));
                    let kind = fixed.and_then(|found| found.head.split_once(':')).map(|(_, rest)| rest.split('=').next().unwrap_or(""));
                    kind.map_or(Sort::Unknown, of_the_type)
                }
            },
            [.., owner, name] => match owner.as_str() {
                "consts" => Sort::Fraction,
                _ => match path.segments.iter().rev().nth(1).map(of_segment) {
                    Some(number @ (Sort::Whole(_) | Sort::Fraction)) => number,
                    Some(Sort::Part(part)) if self.index.of_a_part(&part, name).is_some() => Sort::Part(part),
                    _ => Sort::Unknown,
                },
            },
            [] => Sort::Unknown,
        }
    }

    /// The nearest line above a place that makes a name, and what it makes it from: a `let`, what a pattern takes out of something, the
    /// turn of a `for`, or something that is handed to the function. `None` when nothing above makes it.
    fn made_above(&self, name: &str, at: usize, deep: usize) -> Option<Sort> {
        let above = &self.source[..edit::settled(self.source, at)];
        let mut end = above.len();
        while end > 0 {
            let begin = above[..end].rfind('\n').map_or(0, |line_end| line_end + 1);
            let line = &above[begin..end];
            let code = line.split("//").next().unwrap_or("");
            if says(code, name) {
                if let Some(sort) = self.made_in(code, begin, above.len(), name, deep) {
                    return Some(sort);
                }
            }
            let is_a_function = code.trim_start().trim_start_matches("pub ").trim_start_matches("async ").starts_with("fn ");
            if is_a_function {
                // Nothing above is in reach. What the function is handed may stand on the lines behind.
                return self.handed(begin, name);
            }
            end = begin.saturating_sub(1);
            if begin == 0 {
                break;
            }
        }
        None
    }

    /// Whether one line makes the name, and what it is then. `until` is the place that is looked from: what is not finished before it
    /// is being typed, and makes nothing yet.
    fn made_in(&self, code: &str, begin: usize, until: usize, name: &str, deep: usize) -> Option<Sort> {
        // `let name: u8 = 5;`, `let Some(name) = read() else {`, `if let Some(name) = read() {`.
        for (place, _) in code.match_indices("let ").collect::<Vec<_>>().into_iter().rev() {
            if place > 0 && wordy(code.as_bytes()[place - 1]) {
                continue;
            }
            let from = begin + place + 4;
            let Some((pattern, sign, behind)) = parted(&self.source[from..], &[":", "=", ";"]) else {
                continue;
            };
            if !says(pattern, name) {
                continue;
            }
            let pattern = Pat::parse_single_text(pattern)?;
            let behind = &self.source[from + behind..];
            if sign == ":" {
                let (kind, ..) = parted(behind, &["=", ";"])?;
                return taken_out(&pattern, &of_the_type(kind), name);
            }
            if sign != "=" {
                return Some(Sort::Unknown);
            }
            let is_a_question = code[..place].trim_end().ends_with("if") || code[..place].trim_end().ends_with("while");
            let ends: &[&str] = if is_a_question { &["{", "&&"] } else { &[";", " else "] };
            let from_there = self.source.len() - behind.len();
            let Some((made, ..)) = parted(behind, ends).filter(|(made, ..)| from_there + made.len() <= until) else {
                continue;
            };
            let sort = syn::parse_str::<Expr>(made.trim()).map_or(Sort::Unknown, |made| self.of(&made, begin + place, deep - 1));
            return taken_out(&pattern, &sort, name);
        }
        // `for (at, name) in list.iter().enumerate() {`.
        let turns = code.find("for ").filter(|place| *place == 0 || !wordy(code.as_bytes()[place - 1])).map(|place| begin + place + 4);
        let turn = turns.and_then(|from| parted(&self.source[from..], &[" in "]).map(|(pattern, _, behind)| (pattern, from + behind)));
        if let Some((pattern, from)) = turn.filter(|(pattern, _)| says(pattern, name)) {
            let (row, ..) = parted(&self.source[from..], &["{"])?;
            let sort = syn::parse_str::<Expr>(row.trim()).map_or(Sort::Unknown, |row| self.of(&row, begin, deep - 1));
            return taken_out(&Pat::parse_single_text(pattern)?, &sort.one(), name);
        }
        // `Some(name) => ...`, one of the cases of a `match` above.
        if let Some((case, _)) = code.split_once("=>") {
            let case = case.split(" if ").next().unwrap_or(case).trim();
            if says(case, name) {
                let above = &self.source[..begin];
                let opens = above.rfind("match ")?;
                let (asked, ..) = parted(&self.source[opens + 6..], &["{"])?;
                let sort = syn::parse_str::<Expr>(asked.trim()).map_or(Sort::Unknown, |asked| self.of(&asked, opens, deep - 1));
                return taken_out(&Pat::parse_single_text(case)?, &sort, name);
            }
        }
        // `list.iter().map(|name| `: one of what stands before the dot.
        let opens = code.match_indices('|').map(|(place, _)| place).collect::<Vec<_>>();
        for pair in opens.windows(2) {
            let between = &code[pair[0] + 1..pair[1]];
            if !says(between, name) || between.contains(['(', ')']) && !between.trim().starts_with(['(', '&']) {
                continue;
            }
            let before = code[..pair[0]].trim_end();
            let called = before.strip_suffix('(')?;
            let word = called.rfind('.').map(|dot| (dot + 1, called[dot + 1..].trim()))?;
            let chain = peek::asked_of(self.source, begin + word.0)?;
            let of = syn::parse_str::<Expr>(&chain).map_or(Sort::Unknown, |of| self.of(&of, begin, deep - 1));
            return taken_out(&Pat::parse_single_text(between)?, &of.one(), name);
        }
        None
    }

    /// What a function is handed under a name: `fn show(name: &str, times: u8)`.
    fn handed(&self, begin: usize, name: &str) -> Option<Sort> {
        let head = &self.source[begin..];
        let opens = head.find('(')?;
        let (inside, ..) = parted(&head[opens + 1..], &[")"])?;
        pieces(inside).iter().find_map(|piece| {
            let (handed, kind) = piece.split_once(':')?;
            (handed.trim().trim_start_matches("mut ").trim() == name).then(|| of_the_type(kind))
        })
    }
}

/// What a name in a pattern takes out of a value: `n` of `Some(n)`, `b` of `(a, b)`. `None` when the pattern does not have the name.
fn taken_out(pattern: &Pat, of: &Sort, name: &str) -> Option<Sort> {
    match pattern {
        Pat::Ident(one) if one.ident == name => Some(of.clone()),
        Pat::Ident(one) => one.subpat.as_ref().and_then(|(_, inner)| taken_out(inner, of, name)),
        Pat::Paren(inner) => taken_out(&inner.pat, of, name),
        Pat::Reference(inner) => taken_out(&inner.pat, of, name),
        Pat::Type(typed) => taken_out(&typed.pat, &of_type(&typed.ty), name),
        Pat::Tuple(several) => several.elems.iter().enumerate().find_map(|(at, inner)| {
            let its = match of {
                Sort::Several(all) => all.get(at).cloned().unwrap_or(Sort::Unknown),
                _ => Sort::Unknown,
            };
            taken_out(inner, &its, name)
        }),
        Pat::TupleStruct(made) => {
            let is_the_value = made.path.segments.last().is_some_and(|last| last.ident == "Some" || last.ident == "Ok");
            let inner = if is_the_value { of.one() } else { Sort::Unknown };
            made.elems.iter().find_map(|pattern| taken_out(pattern, &inner, name))
        }
        Pat::Slice(list) => list.elems.iter().find_map(|inner| taken_out(inner, &of.one(), name)),
        Pat::Or(either) => either.cases.iter().find_map(|inner| taken_out(inner, of, name)),
        Pat::Struct(made) => made.fields.iter().find_map(|field| taken_out(&field.pat, &Sort::Unknown, name)),
        _ => None,
    }
}

/// A pattern that is written in a text.
trait FromText: Sized {
    fn parse_single_text(written: &str) -> Option<Self>;
}

impl FromText for Pat {
    fn parse_single_text(written: &str) -> Option<Pat> {
        use syn::parse::Parser;
        Pat::parse_multi.parse_str(written.trim()).ok()
    }
}

/// What the head of a function says it gives: `pub fn read(&mut self) -> Option<Climate>`.
fn given(head: &str, owner: &str) -> Sort {
    let Some((_, kind)) = head.split_once("->") else {
        return Sort::Unknown;
    };
    let kind = kind.split(" where ").next().unwrap_or(kind);
    with_its_owner(of_the_type(kind), owner)
}

/// `Self` is the part whose function it is.
fn with_its_owner(sort: Sort, owner: &str) -> Sort {
    let inner = |one: Box<Sort>| Box::new(with_its_owner(*one, owner));
    match sort {
        Sort::Part(name) if name == "Self" => Sort::Part(owner.to_string()),
        Sort::Maybe(one) => Sort::Maybe(inner(one)),
        Sort::Outcome(one) => Sort::Outcome(inner(one)),
        other => other,
    }
}

fn of_literal(literal: &Lit) -> Sort {
    match literal {
        Lit::Str(_) => Sort::Text,
        Lit::ByteStr(_) => Sort::List(Box::new(Sort::Whole(Some(false)))),
        Lit::Byte(_) => Sort::Whole(Some(false)),
        Lit::Char(_) => Sort::Letter,
        Lit::Bool(_) => Sort::YesNo,
        Lit::Float(_) => Sort::Fraction,
        Lit::Int(number) => match number.suffix() {
            "" => Sort::Whole(None),
            "f32" | "f64" => Sort::Fraction,
            kind => Sort::Whole(Some(kind.starts_with('i'))),
        },
        _ => Sort::Unknown,
    }
}

/// Whether a text has a name in it as a word of its own.
fn says(text: &str, name: &str) -> bool {
    let bytes = text.as_bytes();
    text.match_indices(name).any(|(at, _)| (at == 0 || !wordy(bytes[at - 1])) && bytes.get(at + name.len()).is_none_or(|byte| !wordy(*byte)))
}

/// A text up to the first of some signs that stands outside every bracket and every quote: what is before it, which sign it is, and
/// where the text goes on behind it. `None` where none of them comes.
fn parted<'a>(text: &'a str, signs: &[&'static str]) -> Option<(&'a str, &'static str, usize)> {
    let bytes = text.as_bytes();
    let mut depth = 0i32;
    let mut at = 0;
    while at < bytes.len() {
        if depth == 0 {
            // `==`, `=>`, `<=` and `::` are signs of their own.
            let is_double = |sign: &str| match sign {
                "=" => matches!(bytes.get(at + 1), Some(b'=' | b'>')) || at > 0 && matches!(bytes[at - 1], b'=' | b'!' | b'<' | b'>' | b'+' | b'-' | b'*' | b'/' | b'%'),
                ":" => bytes.get(at + 1) == Some(&b':') || at > 0 && bytes[at - 1] == b':',
                _ => false,
            };
            if let Some(sign) = signs.iter().find(|sign| bytes[at..].starts_with(sign.as_bytes()) && !is_double(sign)) {
                return Some((&text[..at], *sign, at + sign.len()));
            }
        }
        match bytes[at] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            b'"' => {
                at += 1;
                while at < bytes.len() && bytes[at] != b'"' {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
            }
            // A letter between quotes: '(' is no bracket. `'a` of a lifetime closes nowhere near.
            b'\'' if bytes.get(at + 2) == Some(&b'\'') => at += 2,
            b'\'' if bytes.get(at + 1) == Some(&b'\\') && bytes.get(at + 3) == Some(&b'\'') => at += 3,
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                while at < bytes.len() && bytes[at] != b'\n' {
                    at += 1;
                }
            }
            _ => {}
        }
        at += 1;
    }
    None
}

/// What stands between the commas of a list of types, but not between those in `Vec<u8, 8>`.
fn pieces(list: &str) -> Vec<String> {
    let mut depth = 0i32;
    let mut found = vec![String::new()];
    for letter in list.chars() {
        match letter {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                found.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(last) = found.last_mut() {
            last.push(letter);
        }
    }
    found
}

/// For the bench: each kind of value, a line that makes one under the name `it`, and every word it is asked as a statement.
pub fn lines_to_build() -> Vec<(String, String)> {
    let made: &[(Sort, &str, &str)] = &[
        (Sort::Text, "text", "let it = \"led=13 on\";"),
        (Sort::LongerText, "string", "let mut it: heapless::String<32> = heapless::String::new();"),
        (Sort::List(Box::new(Sort::Unknown)), "list", "let mut it = [3, 1, 2];"),
        (Sort::LongerList(Box::new(Sort::Unknown)), "vec", "let mut it: heapless::Vec<i32, 8> = heapless::Vec::new();\nlet _ = it.extend_from_slice(&[4, 5, 6]);"),
        (Sort::Whole(Some(false)), "u32", "let it: u32 = 25;"),
        (Sort::Whole(Some(true)), "i32", "let it: i32 = -25;"),
        (Sort::Fraction, "f32", "use micromath::F32Ext;\nlet it: f32 = 2.5;"),
        (Sort::Letter, "letter", "let it = '7';"),
        (Sort::YesNo, "bool", "let it = true;"),
        (Sort::Maybe(Box::new(Sort::Unknown)), "option", "let mut it: Option<i32> = Some(5);"),
        (Sort::Outcome(Box::new(Sort::Unknown)), "result", "let it: Result<i32, &str> = Ok(5);"),
        (Sort::Row(Box::new(Sort::Unknown)), "row", "let list = [3, 1, 2];"),
    ];
    made.iter()
        .map(|(sort, name, line)| {
            let with_micromath = *sort == Sort::Fraction;
            let mut lines = vec![line.to_string()];
            for word in sort.words(with_micromath) {
                // A row is used up by what goes through it.
                let of = if matches!(sort, Sort::Row(_)) { "list.iter()" } else { "it" };
                lines.push(format!("let _ = {of}.{};", word.written));
            }
            (format!("after a dot: {name}"), lines.join("\n"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards;

    /// What is before the dot at the end of some lines of `main`.
    fn sort_at_the_end(lines: &str) -> Sort {
        let source = format!("#![no_std]\n#![no_main]\nuse liyab::prelude::*;\n\nconst PAUSE: u32 = 500;\n\nfn half(of: u32) -> u32 {{\n    of / 2\n}}\n\n#[entry]\nfn main() -> ! {{\n    let mut board = Board::start();\n    {lines}");
        let index = Index::of(&source, boards::find("esp32-c3-supermini").unwrap());
        before_the_dot(&index, source.len())
    }

    fn whole(below_zero: bool) -> Sort {
        Sort::Whole(Some(below_zero))
    }

    #[test]
    fn what_stands_before_the_dot_is_worked_out() {
        let maybe = |inner: Sort| Sort::Maybe(Box::new(inner));
        for (lines, wanted) in [
            // What is written, and what a value is made from.
            ("let name = \"Lia\";\n    name.", Sort::Text),
            ("let name: &str = \"Lia\";\n    name.", Sort::Text),
            ("let line: heapless::String<32> = heapless::String::new();\n    line.", Sort::LongerText),
            ("let mut line = heapless::String::<32>::new();\n    line.", Sort::LongerText),
            ("let list = [3, 1, 2];\n    list.", Sort::List(Box::new(Sort::Whole(None)))),
            ("let list = [0u8; 4];\n    list[0].", whole(false)),
            ("let mut all: heapless::Vec<f32, 8> = heapless::Vec::new();\n    all.", Sort::LongerList(Box::new(Sort::Fraction))),
            ("let count = 0;\n    count.", Sort::Whole(None)),
            ("let count: i16 = 0;\n    count.", whole(true)),
            ("let level = 2.5;\n    level.", Sort::Fraction),
            ("let letter = 'a';\n    letter.", Sort::Letter),
            ("let is_on = 5 > 3;\n    is_on.", Sort::YesNo),
            ("let wide = 5 as f32;\n    wide.", Sort::Fraction),
            ("let half = PAUSE / 2;\n    half.", whole(false)),
            ("PAUSE.", whole(false)),
            ("let few = half(9);\n    few.", whole(false)),
            // What a word gives.
            ("let name = \" Lia \";\n    name.trim().", Sort::Text),
            ("let name = \"5\";\n    name.parse::<f32>().", Sort::Outcome(Box::new(Sort::Fraction))),
            ("let list = [3u16, 1];\n    list.iter().", Sort::Row(Box::new(whole(false)))),
            ("let list = [3u16, 1];\n    list.first().", maybe(whole(false))),
            ("let list = [3u16, 1];\n    list.iter().max().", maybe(whole(false))),
            ("let list = [3u16, 1];\n    let most = list.iter().max().unwrap_or(&0);\n    most.", whole(false)),
            // What the libraries give.
            ("let line = heard();\n    line.", maybe(Sort::Part("Line".to_string()))),
            ("if let Some(line) = heard() {\n        line.text().", Sort::Text),
            ("if let Some(line) = heard() {\n        line.number().", maybe(whole(true))),
            ("let now = milsec();\n    now.", whole(false)),
            ("let mut knob = board.analog(ANALOG);\n    let turned = knob.kilo();\n    turned.", whole(false)),
            ("let mut eye = Ultrasonic::new(4, 5);\n    let far = eye.distance_cm();\n    far.", maybe(whole(false))),
            ("let mut eye = Ultrasonic::new(4, 5);\n    if let Some(far) = eye.distance_cm() {\n        far.", whole(false)),
            // What a pattern takes out.
            ("let list = [3u16, 1];\n    for one in list {\n        one.", whole(false)),
            ("let list = [2.5, 1.0];\n    for (at, one) in list.iter().enumerate() {\n        one.", Sort::Fraction),
            ("let list = [2.5, 1.0];\n    for (at, one) in list.iter().enumerate() {\n        at.", whole(false)),
            ("for letter in \"Lia\".chars() {\n        letter.", Sort::Letter),
            ("let first = [1u8, 2].first();\n    match first {\n        Some(one) => one.", whole(false)),
            ("let (word, rest) = \"led=1\".split_once('=').unwrap();\n    rest.", Sort::Text),
            ("let words = \"a b\";\n    let long = words.split(' ').map(|word| word.", Sort::Text),
            // The nearest line counts, and the one that is being typed is not there yet.
            ("let size = 5u8;\n    let size = size as f32;\n    size.", Sort::Fraction),
            ("let name = \"Lia\";\n    let name = name.", Sort::Text),
        ] {
            assert_eq!(sort_at_the_end(lines), wanted, "{lines}");
        }
    }

    #[test]
    fn where_it_cannot_be_worked_out_nothing_is_said() {
        for lines in ["nobody.", "let what = made_up();\n    what.", "let what;\n    what.", "\"in quotes\" .", "let deep = deep.deep.deep;\n    deep."] {
            assert_eq!(sort_at_the_end(lines), Sort::Unknown, "{lines}");
        }
        // A part has words of its own.
        assert_eq!(sort_at_the_end("board.led."), Sort::Part("Light".to_string()));
    }

    #[test]
    fn what_a_function_is_handed_is_known_over_several_lines() {
        let source = "fn show(\n    name: &str,\n    times: u8,\n    list: &[f32],\n) {\n    times.";
        let index = Index::of(source, boards::find("esp32-c3-supermini").unwrap());
        assert_eq!(before_the_dot(&index, source.len()), whole(false));
        let source = source.replace("times.", "list.");
        let index = Index::of(&source, boards::find("esp32-c3-supermini").unwrap());
        assert_eq!(before_the_dot(&index, source.len()), Sort::List(Box::new(Sort::Fraction)));
    }

    #[test]
    fn every_word_is_written_as_it_should_be() {
        let made = [
            Sort::LongerText,
            Sort::LongerList(Box::new(Sort::Unknown)),
            whole(true),
            Sort::Fraction,
            Sort::Letter,
            Sort::YesNo,
            Sort::Maybe(Box::new(Sort::Unknown)),
            Sort::Outcome(Box::new(Sort::Unknown)),
            Sort::Row(Box::new(Sort::Unknown)),
        ];
        for sort in made {
            let words = sort.words(true);
            for word in &words {
                assert!(word.written.starts_with(word.name) && word.put.starts_with(word.name), "{}", word.name);
                assert!(word.says.len() >= 12 && word.says.len() <= 96 && word.says.ends_with('.'), "{}: {}", word.name, word.says);
                assert_eq!(word.put.matches('~').count(), 1, "{}: {}", word.name, word.put);
                // What the same thing is called elsewhere is none of the names here.
                for also in word.also.split(' ').filter(|also| !also.is_empty()) {
                    assert_ne!(also, word.name);
                }
            }
            // `heapless::String` can be told `push`, and so can `heapless::Vec`: a name stands once for each.
            let mut names: Vec<&str> = words.iter().map(|word| word.name).collect();
            names.sort_unstable();
            let all = names.len();
            names.dedup();
            assert_eq!(names.len(), all, "{sort:?}");
        }
    }

    #[test]
    fn a_name_from_elsewhere_leads_to_the_word() {
        let of = |sort: Sort, typed: &str| -> Vec<&str> { sort.words(false).into_iter().filter(|word| word.is_called(typed)).map(|word| word.name).collect() };
        assert_eq!(of(Sort::Text, "length"), ["len"]);
        assert_eq!(of(Sort::Text, "substring"), ["get"]);
        assert_eq!(of(Sort::Text, "toInt"), ["parse"]);
        assert_eq!(of(Sort::LongerList(Box::new(Sort::Unknown)), "append"), ["push", "extend_from_slice"]);
        assert_eq!(of(Sort::Maybe(Box::new(Sort::Unknown)), "isnull"), ["is_none"]);
        assert!(of(Sort::Text, "le").is_empty());
    }
}
