//! A sign between two values that do not go together, or in front of one it does not fit:
//! `3.3 * 2`, `line == "on"`, `total += 0.5`, and `-5` for a `u32`.
//!
//! The compiler marks the sign. For most signs the kinds of the two sides stand under the sides
//! themselves (`E0369`). For numbers (`E0277`) they stand in the words under the sign, and where
//! each side begins and ends has to be read from the line: of `a + b * 2.0` it is the `b` that is
//! multiplied, and of `a * b < 2.5` the whole of `a * b` that is compared.

use super::kinds::*;
use super::sketch::{
    arguments, arguments_bare, bracket_around, is_a_name, is_one_piece, names_in, value_before, value_behind,
};
use super::sums::{self, Sum};
use super::*;
use crate::elsewhere::{kept, kept_steps};

pub(super) fn found(slip: &Slip) -> Option<Found> {
    match slip.code {
        "E0600" => before_a_value(slip),
        "E0368" => changed_in_place(slip),
        _ => between_two(slip),
    }
}

fn between_two(slip: &Slip) -> Option<Found> {
    let sides = Sides::of(slip)?;
    // Each looks for one kind of slip, and the first that finds its own speaks.
    let rules: [&dyn Fn() -> Option<Found>; 11] = [
        &|| sides.a_function(),
        &|| sides.a_lent_number(),
        &|| sides.joined(),
        &|| sides.a_line(),
        &|| sides.may_be_missing(),
        &|| sides.tenths(),
        &|| sides.a_text(),
        &|| sides.a_truth(),
        &|| sides.numbers(),
        &|| sides.a_part(),
        &|| sides.a_type_of_the_sketch(),
    ];
    rules.iter().find_map(|rule| rule())
}

// ----------------------------------------------------------------- what belongs to which sign

/// How tightly a sign holds what stands beside it: the higher, the tighter.
fn strength(sign: &str) -> Option<u8> {
    Some(match sign {
        "*" | "/" | "%" => 9,
        "+" | "-" => 8,
        "<<" | ">>" => 7,
        "&" => 6,
        "^" => 5,
        "|" => 4,
        "==" | "!=" | "<" | ">" | "<=" | ">=" => 3,
        "&&" => 2,
        "||" => 1,
        "=" | "=>" | "+=" | "-=" | "*=" | "/=" | "%=" | ".." | "..=" => 0,
        _ => return None,
    })
}

/// The sign a line ends with.
fn sign_at_the_end(before: &str) -> Option<&str> {
    let of = |long: usize| {
        before
            .get(before.len().checked_sub(long)?..)
            .filter(|sign| strength(sign).is_some())
    };
    of(3).or_else(|| of(2)).or_else(|| of(1))
}

/// The sign a line begins with.
fn sign_at_the_beginning(rest: &str) -> Option<&str> {
    let of = |long: usize| rest.get(..long).filter(|sign| strength(sign).is_some());
    of(3).or_else(|| of(2)).or_else(|| of(1))
}

pub(super) fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// How many letters a piece of a line has.
pub(super) fn letters(piece: &str) -> usize {
    piece.chars().count()
}

/// Where the value on the left of a sign begins, and the column behind it. Nothing when it cannot
/// be told for sure.
pub(super) fn left_of(bare: &str, column: usize, own: u8) -> Option<(usize, usize)> {
    let to = letters(cut(bare, 1, column).trim_end()) + 1;
    let mut from = value_before(bare, column)?;
    loop {
        let before = cut(bare, 1, from);
        let before = before.trim_end();
        let Some(last) = before.chars().next_back() else {
            return Some((from, to));
        };
        let end = letters(before) + 1;
        if is_of_a_word(last) {
            let word = &before[before.trim_end_matches(is_of_a_word).len()..];
            match word {
                "as" => from = value_before(bare, end - letters(word))?,
                "return" | "if" | "while" | "in" | "match" | "else" => return Some((from, to)),
                _ => return None,
            }
            continue;
        }
        if last == '!' {
            from = end - 1;
            continue;
        }
        let Some(sign) = sign_at_the_end(before) else {
            // Nothing the value could belong to: a bracket, a comma, the end of a step.
            return matches!(last, '(' | '[' | '{' | ',' | ';' | '}').then_some((from, to));
        };
        if sign == "|" && own <= 4 {
            return closes_a_closures_names(before).then_some((from, to));
        }
        if strength(sign)? < own {
            return Some((from, to));
        }
        let at = end - letters(sign);
        match (value_before(bare, at), sign) {
            (Some(earlier), _) => from = earlier,
            // `*count` reaches a number through its name, and `-count` is still of its kind.
            (None, "*") => from = at,
            (None, "-") => return Some((from, to)),
            _ => return None,
        }
    }
}

/// Whether the bar a piece ends with closes the names of a closure: `filter(|step|`.
fn closes_a_closures_names(before: &str) -> bool {
    let Some((ahead, _)) = before.strip_suffix('|').and_then(|rest| rest.rsplit_once('|')) else {
        return false;
    };
    let ahead = ahead.trim_end();
    ahead.ends_with(['(', ',', '=']) || ahead.ends_with("move")
}

/// Where the value on the right of a sign begins, and the column behind it.
pub(super) fn right_of(bare: &str, column: usize, own: u8) -> Option<(usize, usize)> {
    let (from, mut to) = value_behind(bare, column)?;
    loop {
        let rest = cut(bare, to, usize::MAX);
        let next = rest.trim_start();
        let at = to + letters(&rest) - letters(next);
        if let Some(kind) = next.strip_prefix("as ") {
            let name = kind
                .trim_start()
                .split(|letter| !is_of_a_word(letter))
                .next()
                .unwrap_or("");
            to = at + letters("as ") + letters(kind) - letters(kind.trim_start()) + letters(name);
            continue;
        }
        let Some(sign) = sign_at_the_beginning(next) else {
            let goes_on = next.starts_with(|letter: char| is_of_a_word(letter) || matches!(letter, '?' | '.' | '"'));
            return (!goes_on).then_some((from, to));
        };
        if strength(sign)? <= own {
            return Some((from, to));
        }
        (_, to) = value_behind(bare, at + letters(sign))?;
    }
}

// ------------------------------------------------------------------------------ the two sides

struct Side<'a> {
    kind: &'a str,
    sort: Sort,
    /// What stands there. Empty when it cannot be told where it begins and ends.
    value: String,
    at: Option<(usize, usize)>,
}

impl<'a> Side<'a> {
    fn new(slip: &Slip, kind: &'a str, at: Option<(usize, usize)>) -> Side<'a> {
        Side {
            kind,
            sort: sort_of(kind),
            value: at.map_or(String::new(), |(from, to)| cut(slip.source, from, to)),
            at,
        }
    }

    /// Whether this is a number with nothing but digits, or a text between its marks.
    fn is_written_out(&self) -> bool {
        whole_of(&self.value).is_some() || fraction_of(&self.value).is_some() || unquoted(&self.value).is_some()
    }
}

struct Sides<'s, 'a> {
    slip: &'s Slip<'a>,
    sign: String,
    left: Side<'a>,
    right: Side<'a>,
}

impl<'s, 'a> Sides<'s, 'a> {
    fn of(slip: &'s Slip<'a>) -> Option<Self> {
        let sign = slip.marked().trim().to_string();
        let own = strength(&sign)?;
        if slip.code == "E0369" {
            let beside = || {
                slip.marks
                    .iter()
                    .filter(|mark| !mark.primary && mark.line == slip.line && mark.end_line == slip.line)
            };
            let left = beside()
                .filter(|mark| mark.end_column <= slip.column)
                .max_by_key(|mark| mark.end_column)?;
            let right = beside()
                .filter(|mark| mark.column >= slip.end_column)
                .min_by_key(|mark| mark.column)?;
            let side = |mark: &'a Mark| {
                let kind = mark.label.trim_matches('`');
                Side::new(slip, kind, Some((mark.column, mark.end_column)))
            };
            return Some(Sides {
                slip,
                sign,
                left: side(left),
                right: side(right),
            });
        }
        let kinds = slip.label.strip_prefix("no implementation for `")?;
        let kinds = &kinds[..kinds.find('`')?];
        // For all four of `<`, `>`, `<=` and `>=` the compiler writes the first.
        let (left, right) = kinds
            .split_once(&format!(" {sign} "))
            .or_else(|| kinds.split_once(" < "))?;
        let bare = slip.bare();
        Some(Sides {
            slip,
            sign,
            left: Side::new(slip, left, left_of(&bare, slip.column, own)),
            right: Side::new(slip, right, right_of(&bare, slip.end_column, own)),
        })
    }

    fn compares(&self) -> bool {
        strength(&self.sign) == Some(3)
    }

    /// `==` or `!=`.
    fn asks_for_the_same(&self) -> bool {
        matches!(self.sign.as_str(), "==" | "!=")
    }

    /// `+`, `-`, `*`, `/` or `%`, also with the `=` behind it that changes the left side.
    fn reckons(&self) -> bool {
        self.sign.starts_with(['+', '-', '*', '/', '%'])
    }

    /// `+=` and its like.
    fn changes_the_left(&self) -> bool {
        self.reckons() && self.sign.ends_with('=')
    }

    /// The side something is true of, and the other one.
    fn either(&self, is_it: impl Fn(&Side) -> bool) -> Option<(&Side<'a>, &Side<'a>)> {
        if is_it(&self.left) {
            Some((&self.left, &self.right))
        } else if is_it(&self.right) {
            Some((&self.right, &self.left))
        } else {
            None
        }
    }

    fn is_left(&self, side: &Side) -> bool {
        side.at == self.left.at
    }

    /// Whether the letters behind a side begin with `<`, which is read as a part of a type.
    fn is_before_a_smaller(&self, side: &Side) -> bool {
        if self.is_left(side) {
            return self.sign.starts_with('<');
        }
        side.at
            .is_some_and(|(_, to)| cut(&self.slip.bare(), to, usize::MAX).trim_start().starts_with('<'))
    }

    /// The sign as it is read from the other side: `10 > far` is `far < 10`.
    fn read_from(&self, side: &Side) -> &str {
        if self.is_left(side) {
            return &self.sign;
        }
        match self.sign.as_str() {
            "<" => ">",
            ">" => "<",
            "<=" => ">=",
            ">=" => "<=",
            same => same,
        }
    }

    // ---------------------------------------------------------------- what is put in its place

    /// Something else in the place of one side.
    fn becomes(&self, side: &Side, put: impl Into<String>) -> Option<Change> {
        let (from, to) = side.at?;
        Some(self.slip.sheet.change(self.slip.line, from, to, put))
    }

    /// Something behind one side.
    fn behind(&self, side: &Side, put: &str) -> Option<Change> {
        let (_, to) = side.at?;
        Some(self.slip.sheet.change(self.slip.line, to, to, put))
    }

    /// Something in the place of both sides and the sign.
    fn anew(&self, put: impl Into<String>) -> Option<Change> {
        let (from, _) = self.left.at?;
        let (_, to) = self.right.at?;
        Some(self.slip.sheet.change(self.slip.line, from, to, put))
    }

    /// A side as another kind of number, in brackets where the sign would be read as a part of
    /// the type: `(count as f32) < 2.5`.
    fn as_another(&self, side: &Side, kind: &str) -> String {
        let turned = as_kind(&itself(&side.value, side.kind), kind);
        if self.is_before_a_smaller(side) {
            format!("({turned})")
        } else {
            turned
        }
    }

    // ------------------------------------------------------------------------------ the rules

    /// `milsec - 5`: the function itself instead of what it gives.
    fn a_function(&self) -> Option<Found> {
        let (side, _) = self.either(|side| side.sort == Sort::Function)?;
        let help = brackets_missing(&side.value);
        if put_of(self.slip).is_some_and(|put| put.starts_with("()")) {
            return say_with_line(self.slip, help, Mend::Keep);
        }
        let change = side.kind.contains("fn()").then(|| self.behind(side, "()")).flatten();
        say_with_line(
            self.slip,
            help,
            own_if(change, "Asked with brackets, it gives its value."),
        )
    }

    /// `for step in steps.iter() { if step == 5 {`: the name only points to the number.
    fn a_lent_number(&self) -> Option<Found> {
        let is_plain = |side: &Side| matches!(side.sort, Sort::Whole | Sort::Fraction | Sort::Truth | Sort::Letter);
        let (side, other) = self.either(|side| side.kind.starts_with('&') && is_plain(side))?;
        if other.kind.starts_with('&') || side.sort != other.sort {
            return None;
        }
        if put_of(self.slip).is_some_and(|put| !put.is_empty() && put.chars().all(|letter| letter == '*')) {
            return say_with_line(self.slip, words::POINTS_TO, Mend::Keep);
        }
        let stars = "*".repeat(side.kind.chars().take_while(|letter| *letter == '&').count());
        let change = self
            .becomes(side, format!("{stars}{}", side.value))
            .filter(|_| is_one_piece(&side.value));
        say_with_line(
            self.slip,
            words::POINTS_TO,
            own_if(change, "The number behind the name."),
        )
    }

    /// `"count " + count`.
    fn joined(&self) -> Option<Found> {
        let is_words = |side: &Side| side.sort == Sort::Text || short(side.kind) == "Line";
        if !matches!(self.sign.as_str(), "+" | "+=") || self.either(is_words).is_none() {
            return None;
        }
        let slip = self.slip;
        if ["println!(", "print!("].iter().any(|print| slip.source.contains(print)) {
            return say(words::JOINED_WITH_PLUS, shape::each_in_its_place(slip));
        }
        say(elsewhere::SPRINTF, Mend::Drop)
    }

    /// `line == "on"`, `line > 5`.
    fn a_line(&self) -> Option<Found> {
        let slip = self.slip;
        if slip.sheet.known.makes("Line") {
            return None;
        }
        if let Some((side, other)) = self.either(|side| short(side.kind) == "Line") {
            let asked = self.asked_of_a_line(side, other).filter(|_| is_one_piece(&side.value));
            let mend = own_if(
                asked.and_then(|put| self.anew(put)),
                "The line is asked for what it holds.",
            );
            return say_with_line(slip, words::LINE_IS, mend);
        }
        let (side, other) = self.either(|side| side.sort == Sort::Maybe && short(inner(side.kind)) == "Line")?;
        let help = still_inside(&side.value, side.kind);
        // Asking takes the line away, so a second `heard()` would find nothing.
        let times = |asked: &str| -> usize {
            (1..=slip.sheet.count()).map(|line| slip.sheet.bare(line).matches(asked).count()).sum()
        };
        let is_asked_once = is_a_name(&side.value)
            || side.value == "heard()" && slip.sheet.places_of("heard").len() == 1
            || side.value.ends_with(".heard()") && times(&side.value) == 1;
        let line = Side::new(slip, "Line", None);
        let asked = self
            .asked_of_a_line(
                &Side {
                    value: "line".into(),
                    ..line
                },
                other,
            )
            .filter(|_| is_asked_once);
        let put = asked.map(|asked| {
            let is_the_whole_question =
                slip.source.trim() == format!("if {} {} {} {{", side.value, self.sign, other.value);
            if is_the_whole_question {
                format!("let Some(line) = {} && {asked}", side.value)
            } else {
                format!("{}.is_some_and(|line| {asked})", side.value)
            }
        });
        let mend = own_if(
            put.and_then(|put| self.anew(put)),
            "When no line has come, the answer is no.",
        );
        say_with_line(slip, help, mend)
    }

    /// What a line is asked instead of being compared: `line.is("on")`.
    fn asked_of_a_line(&self, line: &Side, other: &Side) -> Option<String> {
        let (name, value) = (&line.value, &other.value);
        if other.sort == Sort::Text && self.asks_for_the_same() {
            let not = if self.sign == "!=" { "!" } else { "" };
            return Some(format!("{not}{name}.is({value})"));
        }
        let is_a_number = other.sort == Sort::Whole && (whole_of(value).is_some() || other.kind == "i32");
        if !is_a_number || !self.compares() {
            return None;
        }
        let side = if self.is_left(line) || line.at.is_none() {
            &self.left
        } else {
            &self.right
        };
        let sign = self.read_from(side);
        Some(if self.asks_for_the_same() {
            format!("{name}.number() {sign} Some({value})")
        } else {
            format!("{name}.number().is_some_and(|number| number {sign} {value})")
        })
    }

    /// `if sonar.distance_cm() < 10 {`, `sonar.distance_cm() + 5`.
    fn may_be_missing(&self) -> Option<Found> {
        let is_boxed = |side: &Side| matches!(side.sort, Sort::Maybe | Sort::Outcome);
        let (side, other) = self.either(is_boxed)?;
        let help = still_inside(&side.value, side.kind);
        let inside = inner(side.kind);
        let is_of_its_kind = other.kind == inside || other.is_written_out() && sort_of(inside) == other.sort;
        if !self.compares() || !is_of_its_kind || !is_one_piece(&side.value) {
            return say(help, Mend::Drop);
        }
        let put = asked_while_inside(self.slip, &side.value, side.kind, self.read_from(side), &other.value);
        let mend = own_if(
            put.and_then(|put| self.anew(put)),
            "When there is no value, the answer is no.",
        );
        say_with_line(self.slip, help, mend)
    }

    /// `climate.temperature + 1`, `inside - outside`.
    fn tenths(&self) -> Option<Found> {
        const SAYS: &str = "The measured value with its fraction, `23.4`.";
        let (side, other) = self.either(|side| side.sort == Sort::Tenths)?;
        let slip = self.slip;
        if !is_one_piece(&side.value) {
            return say(words::TENTHS, Mend::Drop);
        }
        if other.sort == Sort::Tenths {
            let both: Option<Vec<Change>> = [side, other]
                .map(|side| self.behind(side, ".dec()"))
                .into_iter()
                .collect();
            return say_with_line(slip, words::TENTHS, own(both.unwrap_or_default(), SAYS));
        }
        if self.changes_the_left() {
            let word = match (self.left.sort, size_of(self.left.kind)) {
                (Sort::Fraction, _) => ".dec()",
                (Sort::Whole, Some((32, true)) | None) => ".whole()",
                _ => return say(words::TENTHS, Mend::Drop),
            };
            return say_with_line(slip, words::TENTHS, own_if(self.behind(&self.right, word), SAYS));
        }
        if !matches!(other.sort, Sort::Whole | Sort::Fraction) || other.at.is_none() {
            return say(words::TENTHS, Mend::Drop);
        }
        let number = with_fraction(&other.value, other.sort);
        let number = if self.is_left(other) && self.sign.starts_with('<') && number.contains(" as ") {
            format!("({number})")
        } else {
            number
        };
        let both: Option<Vec<Change>> = [self.behind(side, ".dec()"), self.becomes(other, number)]
            .into_iter()
            .collect();
        say_with_line(slip, words::TENTHS, own(both.unwrap_or_default(), SAYS))
    }

    /// `count == "5"`, `word == 5`, `"5" * 2`.
    fn a_text(&self) -> Option<Found> {
        let (side, other) = self.either(|side| side.sort == Sort::Text)?;
        let slip = self.slip;
        let digits = unquoted(&side.value).filter(|inside| whole_of(inside).is_some() || fraction_of(inside).is_some());
        match other.sort {
            Sort::Whole | Sort::Fraction => {
                if let Some(digits) = digits {
                    let mend = own_if(self.becomes(side, digits), "The same number, to count with.");
                    return say_with_line(slip, words::NUMBER_IN_QUOTES, mend);
                }
                if other.is_written_out() && unquoted(&side.value).is_none() && self.asks_for_the_same() {
                    let mend = own_if(
                        self.becomes(other, format!("\"{}\"", other.value)),
                        "The digits as a text.",
                    );
                    return say_with_line(slip, words::TEXT_WANTED, mend);
                }
                let help = if unquoted(&side.value).is_some() {
                    words::TEXT_WANTED
                } else {
                    words::NUMBER_WANTED
                };
                say(help, Mend::Drop)
            }
            Sort::Letter => {
                let written = |side: &Side, mark: char, long: bool| {
                    let inside = unquoted(&side.value).filter(|inside| long || letters(inside) == 1)?;
                    self.becomes(side, format!("{mark}{inside}{mark}"))
                };
                let change = written(other, '"', true).or_else(|| written(side, '\'', false));
                let says = "The same marks on both sides.";
                say_with_line(slip, words::TWO_MARKS, own_if(change, says))
            }
            _ => None,
        }
    }

    /// `on + 1`, where `on` is true or false.
    fn a_truth(&self) -> Option<Found> {
        let (side, other) = self.either(|side| side.sort == Sort::Truth)?;
        if other.sort != Sort::Whole || !self.reckons() || self.changes_the_left() && self.is_left(side) {
            return None;
        }
        let kind = if size_of(other.kind).is_some() {
            other.kind
        } else {
            "u32"
        };
        let change = self
            .becomes(side, turned(&side.value, kind))
            .filter(|_| !side.value.is_empty());
        say_with_line(
            self.slip,
            words::TRUTH_COUNTED,
            own_if(change, "1 for true, 0 for false."),
        )
    }

    // ------------------------------------------------------------------------------- numbers

    fn numbers(&self) -> Option<Found> {
        if !self.reckons() && !self.compares() {
            return None;
        }
        let slip = self.slip;
        match (self.left.sort, self.right.sort) {
            (Sort::Whole, Sort::Fraction) | (Sort::Fraction, Sort::Whole) => self
                .a_longer_sum()
                .or_else(|| self.where_a_whole_is_wanted())
                .or_else(|| self.whole_and_fraction()),
            (Sort::Whole, Sort::Whole) => {
                let turn = |side: &Side, kind: &str| {
                    let mend = own_if(
                        self.becomes(side, self.as_another(side, kind))
                            .filter(|_| !side.value.is_empty()),
                        what_is_lost(side.kind, kind),
                    );
                    say_with_line(slip, words::TWO_SIZES, mend)
                };
                let (left, right) = (&self.left, &self.right);
                if self.changes_the_left() {
                    return turn(right, left.kind);
                }
                match in_common(left.kind, right.kind) {
                    Some(kind) if kind == left.kind => turn(right, kind),
                    Some(kind) => turn(left, kind),
                    None => say(words::TWO_SIZES, Mend::Drop),
                }
            }
            _ => None,
        }
    }

    /// `echo * 0.034 / 2`: three numbers and more get one kind all together.
    fn a_longer_sum(&self) -> Option<Found> {
        if !matches!(self.sign.as_str(), "+" | "-" | "*" | "/") {
            return None;
        }
        let slip = self.slip;
        let told = |from: usize, to: usize| {
            let side = [&self.left, &self.right]
                .into_iter()
                .find(|side| side.at == Some((from, to)))?;
            Some(side.kind.to_string())
        };
        let sum = Sum::around(slip, &told).filter(|sum| sum.how_many() > 2)?;
        let bare = slip.bare();
        let before = cut(&bare, 1, sum.from);
        let wanted = self.kind_wanted_between(sum.from, sum.to);
        // `cm = ...;` where `cm` holds whole numbers: the rule for that speaks.
        let into = before
            .trim()
            .strip_suffix('=')
            .map(|name| name.trim_end_matches(['+', '-', '*', '/']).trim());
        if let Some(name) = into.filter(|name| is_a_name(name) && wanted.is_none()) {
            sums::kind_of(slip, name, true).filter(|kind| sort_of(kind) == Sort::Fraction)?;
        }
        let over = |put: String| slip.sheet.change(slip.line, sum.from, sum.to, put);
        if let Some(kind) = wanted.as_deref().filter(|kind| size_of(kind).is_some()) {
            if let Some(put) = sum.without_fractions(slip) {
                return say_with_line(
                    slip,
                    words::MIXED,
                    own(vec![over(put)], "All of them are whole numbers now."),
                );
            }
            let put = format!("({}) as {kind}", sum.with_fractions(slip, sum.fraction(None)?)?);
            let says = "Counted with a fraction, and cut to a whole number at the end.";
            return say_with_line(slip, words::MIXED, own(vec![over(put)], says));
        }
        let put = sum.with_fractions(slip, sum.fraction(wanted.as_deref())?)?;
        let is_smaller = cut(&bare, sum.to, usize::MAX).trim_start().starts_with('<');
        let in_brackets = is_smaller && sums::ends_in_a_type(&put);
        let mut changes = vec![over(if in_brackets { format!("({put})") } else { put })];
        changes.extend(self.compared_with_a_whole(sum.from, sum.to));
        say_with_line(
            slip,
            words::MIXED,
            own(changes, "Now every number in it has a fraction."),
        )
    }

    /// `... / 2 < 10`: the plain whole number such a sum is compared with gets a fraction too.
    fn compared_with_a_whole(&self, from: usize, to: usize) -> Option<Change> {
        let slip = self.slip;
        let bare = slip.bare();
        let behind = cut(&bare, to, usize::MAX);
        let next = behind.trim_start();
        let other = match sign_at_the_beginning(next).filter(|sign| strength(sign) == Some(3)) {
            Some(sign) => right_of(&bare, to + letters(&behind) - letters(next) + letters(sign), 3),
            None => {
                let before = cut(&bare, 1, from);
                let before = before.trim_end();
                let sign = sign_at_the_end(before).filter(|sign| strength(sign) == Some(3))?;
                left_of(&bare, letters(before) + 1 - letters(sign), 3)
            }
        };
        let (_, to) = other.filter(|(from, to)| whole_of(&cut(&bare, *from, *to)).is_some())?;
        Some(slip.sheet.change(slip.line, to, to, ".0"))
    }

    /// `count % 2.0 == 0`, `count == 5.0`, `wait_ms(1.5 * 1000)`: only whole numbers belong here,
    /// and the one with the point can be written as one.
    fn where_a_whole_is_wanted(&self) -> Option<Found> {
        let slip = self.slip;
        let (fraction, whole) = self.either(|side| side.sort == Sort::Fraction)?;
        let goes_back = self.goes_back_into(whole);
        let wanted = self
            .kind_wanted_here()
            .or_else(|| goes_back.then(|| whole.kind.to_string()));
        let wanted = wanted.filter(|kind| size_of(kind).is_some());
        let as_whole = without_fraction(&fraction.value);
        // Half of one added to a whole number and cut off again would change nothing.
        let adds = matches!(self.sign.as_str(), "+" | "-");
        let is_left_whole = self.changes_the_left() && self.is_left(whole) || goes_back && (adds || wanted.is_none());
        if let Some(number) = &as_whole {
            if self.asks_for_the_same() || self.sign == "%" || is_left_whole || wanted.is_some() && !self.compares() {
                let mend = own_if(self.becomes(fraction, number.as_str()), "Both are whole numbers.");
                return say_with_line(slip, words::MIXED, mend);
            }
        }
        if let Some(mend) = self
            .kept_with_its_fraction(whole, fraction)
            .filter(|_| adds && as_whole.is_none())
        {
            return say_with_line(slip, words::MIXED, mend);
        }
        if is_left_whole {
            let name = if is_a_name(&whole.value) {
                whole.value.as_str()
            } else {
                "count"
            };
            let step = kept(format!(
                "If it shall hold a fraction, let it begin with one: `let mut {name} = 0.0;`."
            ));
            let change = self.as_a_ratio(whole, fraction);
            // The first step makes room for the line as it will stand.
            let steps = if change.is_some() {
                vec![words::WHOLE_WANTED.try_this[0], step]
            } else {
                vec![step]
            };
            let help = Help {
                try_this: kept_steps(steps),
                ..words::WHOLE_WANTED
            };
            let mend = own_if(
                change,
                "The same with whole numbers. What is behind the point is cut off.",
            );
            return say_with_line(slip, help, mend);
        }
        let kind = wanted.filter(|_| !self.compares())?;
        // Both are written down, so the sum is known: 1.5 * 1000 is 1500.
        let value =
            |side: &Side| fraction_of(&side.value).or_else(|| whole_of(&side.value).map(|number| number as f64));
        if let (Some(left), Some(right)) = (value(&self.left), value(&self.right)) {
            let sum = match self.sign.as_str() {
                "*" => left * right,
                "/" => left / right,
                "+" => left + right,
                "-" => left - right,
                _ => return None,
            };
            let is_whole = (sum - sum.round()).abs() < 1e-6 && holds_number(&kind, sum.round() as i64);
            let mend = own_if(
                self.anew(format!("{sum:.0}")).filter(|_| is_whole),
                "The same, as a whole number.",
            );
            return say_with_line(slip, words::WHOLE_WANTED, mend);
        }
        let (left, right) = (self.with_a_fraction(&self.left)?, self.with_a_fraction(&self.right)?);
        let put = format!("({left} {} {right}) as {kind}", self.sign);
        let mend = own_if(
            self.anew(put),
            "Counted with a fraction, and cut to a whole number at the end.",
        );
        say_with_line(slip, words::MIXED, mend)
    }

    /// `let sum: i32 = count + volts;`: the new name can hold a fraction as well, when it is only
    /// shown afterwards.
    fn kept_with_its_fraction(&self, whole: &Side, fraction: &Side) -> Option<Mend> {
        let slip = self.slip;
        let sheet = &slip.sheet;
        let bare = slip.bare();
        let (from, _) = self.left.at?;
        let (_, to) = self.right.at?;
        let named = cut(&bare, 1, from);
        let named = named
            .trim()
            .strip_prefix("let ")?
            .strip_suffix('=')?
            .split(':')
            .next()?
            .trim();
        let name = named.strip_prefix("mut ").unwrap_or(named).trim();
        let made = sheet.made(name, slip.line).filter(|made| made.line == slip.line)?;
        let (kind, column) = made.kind.filter(|(kind, _)| size_of(kind).is_some())?;
        let is_only_shown = |(line, _): (usize, usize)| {
            let alone = sheet.bare(line).trim();
            line == slip.line || alone.starts_with("println!(") || alone.starts_with("print!(")
        };
        if cut(&bare, to, usize::MAX).trim() != ";" || !sheet.places_of(name).into_iter().all(is_only_shown) {
            return None;
        }
        let (wanted, says) = if fraction.kind == "f64" {
            ("f64", "`f64` is a type for numbers with a fraction.")
        } else {
            ("f32", "`f32` is the type for numbers with a fraction.")
        };
        let kind_anew = sheet.change(slip.line, column, column + letters(&kind), wanted);
        let whole_anew = self.with_a_fraction(whole).and_then(|put| self.becomes(whole, put))?;
        Some(own(vec![kind_anew, whole_anew], says))
    }

    /// `count * 1.5` as `count * 3 / 2`: whole numbers all the way.
    fn as_a_ratio(&self, whole: &Side, fraction: &Side) -> Option<Change> {
        const DOWN: u64 = 1000;
        let value = fraction_of(&fraction.value).filter(|value| *value > 0.0 && *value < 1000.0)?;
        let thousandths = value * DOWN as f64;
        let is_short = (thousandths - thousandths.round()).abs() < 1e-6;
        let has_room = whole.kind == "{integer}" || size_of(whole.kind).is_some_and(|(bits, _)| bits >= 32);
        if !is_short || !has_room || !is_a_name(&whole.value) {
            return None;
        }
        let up = thousandths.round() as u64;
        let both = common_divisor(up, DOWN);
        let (up, down) = match (self.sign.chars().next()?, up / both, DOWN / both) {
            ('*', up, down) => (up, down),
            ('/', up, down) if self.is_left(whole) => (down, up),
            _ => return None,
        };
        let name = &whole.value;
        let sum = match (up, down) {
            (1, down) => format!("{name} / {down}"),
            (up, 1) => format!("{name} * {up}"),
            (up, down) => format!("{name} * {up} / {down}"),
        };
        self.anew(if self.changes_the_left() {
            format!("{name} = {sum}")
        } else {
            sum
        })
    }

    /// `count = count + 0.5;`: what comes out goes back into the name it began with.
    fn goes_back_into(&self, side: &Side) -> bool {
        let Some((from, _)) = self.left.at else {
            return false;
        };
        let before = cut(&self.slip.bare(), 1, from);
        let into = before.trim().strip_suffix('=').map(str::trim);
        is_a_name(&side.value) && into == Some(side.value.as_str())
    }

    /// One side as a number with a fraction, beside the other one.
    fn with_a_fraction(&self, side: &Side) -> Option<String> {
        if side.value.is_empty() {
            return None;
        }
        if side.sort == Sort::Fraction {
            return Some(side.value.clone());
        }
        if whole_of(&side.value).is_some() {
            return Some(format!("{}.0", side.value));
        }
        let other = if self.is_left(side) { &self.right } else { &self.left };
        let kind = if other.kind == "f64" { "f64" } else { "f32" };
        let told = |_: usize, _: usize| Some(side.kind.to_string());
        let sum = side.at.and_then(|(from, to)| Sum::between(self.slip, from, to, &told));
        if let Some(sum) = sum.filter(Sum::loses_something) {
            let put = sum.with_fractions(self.slip, kind)?;
            let in_brackets = self.is_before_a_smaller(side) && sums::ends_in_a_type(&put);
            return Some(if in_brackets { format!("({put})") } else { put });
        }
        Some(self.as_another(side, kind))
    }

    /// `3.3 * 2`, `count * 0.5`, `volts += 1`.
    fn whole_and_fraction(&self) -> Option<Found> {
        let (whole, _) = self.either(|side| side.sort == Sort::Whole)?;
        if put_of(self.slip) == Some(".0") {
            return say_with_line(self.slip, words::MIXED, Mend::Keep);
        }
        let change = self.with_a_fraction(whole).and_then(|put| self.becomes(whole, put));
        say_with_line(self.slip, words::MIXED, own_if(change, "Now both have a fraction."))
    }

    /// The kind of value the place wants that this sum fills all by itself: `u32` in
    /// `servo.turn_to(knob.kilo() * 0.18, 20)` and in `let half: u32 = count * 0.5;`.
    fn kind_wanted_here(&self) -> Option<String> {
        let (from, _) = self.left.at?;
        let (_, to) = self.right.at?;
        self.kind_wanted_between(from, to)
    }

    fn kind_wanted_between(&self, from: usize, to: usize) -> Option<String> {
        let slip = self.slip;
        let bare = slip.bare();
        let before = cut(&bare, 1, from);
        let behind = cut(&bare, to, usize::MAX);
        let behind = behind.trim_start();
        if behind.starts_with(';') {
            let made = before.trim().strip_suffix('=')?;
            let into = made.trim_end_matches(['+', '-', '*', '/']).trim();
            if is_a_name(into) {
                return sums::kind_of(slip, into, false).filter(|kind| size_of(kind).is_some());
            }
            let is_made_here = ["let ", "const ", "static "].iter().any(|word| made.starts_with(word));
            return made
                .rsplit_once(':')
                .filter(|_| is_made_here)
                .map(|(_, kind)| kind.trim().to_string());
        }
        let ('(', open) = bracket_around(&bare, from)? else {
            return None;
        };
        if !behind.starts_with([',', ')']) || !before.trim_end().ends_with(['(', ',']) {
            return None;
        }
        let place = arguments_bare(&format!("{}x", cut(&bare, open + 1, from)))
            .len()
            .checked_sub(1)?;
        let called = cut(&bare, 1, open);
        let word = &called[called.trim_end_matches(is_of_a_word).len()..];
        kind_taken(slip, word, place)
    }

    // --------------------------------------------------------------------- parts and own types

    /// `knob > 500`, `board.button == true`.
    fn a_part(&self) -> Option<Found> {
        let slip = self.slip;
        let part_of = |side: &Side| thing_of(slip, side.kind);
        let (side, other) = self.either(|side| part_of(side).is_some())?;
        let part = part_of(side)?;
        let is_asked_whether = matches!(other.sort, Sort::Truth | Sort::Whole) && self.asks_for_the_same();
        if let (Some(question), Some(truth), true) = (question_of(part), truth_in(&other.value), is_asked_whether) {
            let asked = format!("{}{question}", side.value);
            let put = if truth == (self.sign == "==") {
                asked
            } else {
                not(&asked)
            };
            let change = self.anew(put).filter(|_| is_one_piece(&side.value));
            let mend = own_if(change, "Asked like this, it answers with yes or no.");
            return say_with_line(slip, words::TRUTH_WANTED, mend);
        }
        let help = reading_of(part, &side.value);
        if part == "Analog" && other.sort == Sort::Whole && is_one_piece(&side.value) {
            let mend = own_if(self.behind(side, ".kilo()"), "Its reading, from 0 to 1000.");
            return say_with_line(slip, help, mend);
        }
        say(help, Mend::Drop)
    }

    /// Two values of a type the sketch makes itself.
    fn a_type_of_the_sketch(&self) -> Option<Found> {
        let is_its_own = |side: &Side| self.slip.sheet.known.makes(short(side.kind));
        self.either(is_its_own).filter(|_| self.compares())?;
        say_with_line(self.slip, words::OWN_TYPE_COMPARED, Mend::Keep)
    }
}

/// The greatest number that both can be divided by.
fn common_divisor(mut one: u64, mut other: u64) -> u64 {
    while other > 0 {
        (one, other) = (other, one % other);
    }
    one
}

/// The kind of value a word of the libraries, or a function of the sketch, takes at a place.
fn kind_taken(slip: &Slip, word: &str, place: usize) -> Option<String> {
    let written = match slip.sheet.function_line(word) {
        Some(line) => slip.sheet.bare(line).to_string(),
        None => kit_guide::named(word).first()?.written.clone(),
    };
    let taken = sketch::bracketed(written.get(written.find('(')?..)?)?.0;
    let mut taken = arguments(&taken);
    taken.retain(|one| !one.ends_with("self"));
    let (_, kind) = taken.get(place)?.split_once(':')?;
    Some(kind.trim().to_string())
}

// ------------------------------------------------------------------------- one sign, one value

/// `-5` for a `u32`, `!board.led`: the sign stands in front of a value it does not fit.
fn before_a_value(slip: &Slip) -> Option<Found> {
    let kind = slip.name(1);
    let marked = slip.marked();
    let value = marked.strip_prefix(['-', '!'])?.trim_start();
    if slip.name(0) == "-" {
        below_zero(slip, value, kind)
    } else {
        the_opposite(slip, value, kind)
    }
}

fn below_zero(slip: &Slip, value: &str, kind: &str) -> Option<Found> {
    match sort_of(kind) {
        Sort::Whole => {}
        Sort::Text => {
            let digits = unquoted(value).filter(|inside| whole_of(inside).is_some() || fraction_of(inside).is_some());
            let change = digits.map(|digits| slip.at_mark(format!("-{digits}")));
            let mend = own_if(change, "The same number, to count with.");
            return say_with_line(slip, words::NUMBER_IN_QUOTES, mend);
        }
        Sort::Tenths => {
            let mend = own(
                vec![slip.behind_mark(".dec()")],
                "The measured value with its fraction, `23.4`.",
            );
            return say_with_line(slip, words::TENTHS, mend);
        }
        Sort::Maybe | Sort::Outcome => return say(still_inside(value, kind), Mend::Drop),
        Sort::Function => return say(brackets_missing(value), Mend::Drop),
        _ => return None,
    }
    let (bits, _) = size_of(kind)?;
    let before = slip.before();
    let made = before.trim().strip_suffix('=').map(str::trim_end);
    if let (Some(made), Some(number)) = (made, whole_of(value)) {
        // `let offset: u32 = -5;`: the type is what has to change.
        let name = names_in(made)
            .into_iter()
            .find(|name| !matches!(name.as_str(), "let" | "mut" | "const" | "static"))?;
        let (written, column) = slip
            .sheet
            .made(&name, slip.line)
            .filter(|made| made.line == slip.line)?
            .kind?;
        let signed = [("i8", 8), ("i16", 16), ("i32", 32), ("i64", 64)]
            .into_iter()
            .find(|(signed, has)| *has >= bits && holds_number(signed, -number))
            .map_or("i32", |(signed, _)| signed);
        let change = slip.sheet.change(slip.line, column, column + letters(&written), signed);
        return say_with_line(slip, words::NO_MINUS, own(vec![change], "This type goes below zero."));
    }
    let bare = slip.bare();
    if let Some(('(', open)) = bracket_around(&bare, slip.column) {
        let called = cut(&bare, 1, open);
        let word = &called[called.trim_end_matches(is_of_a_word).len()..];
        let step = match word {
            _ if called.ends_with('!') => None,
            "turn_to" => Some("Count from 0: a servo goes from 0 to 180 degrees.".to_string()),
            _ if is_readable(word) => Some(format!(
                "`{word}` counts from 0 up: give it a number that is not below zero."
            )),
            _ => None,
        };
        if let Some(step) = step {
            let help = Help {
                try_this: kept_steps(vec![kept(step)]),
                ..words::NO_MINUS
            };
            // `wait_ms(-500)`: nobody waits backwards. Where a servo turns, the sign may mean a side.
            let marked = slip.marked();
            let number = marked
                .strip_prefix('-')
                .map(str::trim)
                .filter(|number| whole_of(number).is_some());
            let change = number.filter(|_| word != "turn_to").map(|number| slip.at_mark(number));
            return say(help, own_if(change, "The same number, without the minus."));
        }
    }
    let is_shown_or_new = before.contains("println!(") || made.is_some_and(|made| !made.contains(':'));
    let signed = if bits > 32 { "i64" } else { "i32" };
    let change = is_shown_or_new.then(|| slip.at_mark(format!("-({})", turned(value, signed))));
    say_with_line(
        slip,
        words::NO_MINUS,
        own_if(change, "Turned into a kind that goes below zero."),
    )
}

fn the_opposite(slip: &Slip, value: &str, kind: &str) -> Option<Found> {
    let instead = |help: Help, put: String, says: &str| {
        let change = is_one_piece(value).then(|| slip.at_mark(put));
        say_with_line(slip, help, own_if(change, says))
    };
    match sort_of(kind) {
        Sort::Maybe if matches!(short(inner(kind)), "Line" | "bool") => say(still_inside(value, kind), Mend::Drop),
        Sort::Maybe => instead(
            words::TRUTH_WANTED,
            format!("{value}.is_none()"),
            "True when there is no value.",
        ),
        Sort::Outcome => instead(
            words::TRUTH_WANTED,
            format!("{value}.is_err()"),
            "True when it went wrong.",
        ),
        Sort::Text => instead(
            words::TRUTH_WANTED,
            format!("{value}.is_empty()"),
            "True when it holds no letter.",
        ),
        Sort::Fraction => instead(
            words::NOT_TRUE_OR_FALSE,
            format!("{value} == 0.0"),
            "True for 0 alone, as C takes it.",
        ),
        Sort::Function => {
            let help = brackets_missing(value);
            let change = slip.rendered.contains("fn()").then(|| slip.behind_mark("()"));
            say_with_line(slip, help, own_if(change, "Asked with brackets, it answers."))
        }
        Sort::Nothing => {
            let change = question_in(value).map(|question| slip.at_mark(not(&question)));
            say_with_line(slip, words::ASKS_WITH_IS, own_if(change, "Asks, and changes nothing."))
        }
        _ => {
            let part = thing_of(slip, kind)?;
            match question_of(part) {
                Some(question) => instead(
                    words::TRUTH_WANTED,
                    format!("!{value}{question}"),
                    "Asked like this, it answers with yes or no.",
                ),
                None => say(reading_of(part, value), Mend::Drop),
            }
        }
    }
}

/// `COUNT += 1;` for a value an interrupt shares, `word += "!"`.
fn changed_in_place(slip: &Slip) -> Option<Found> {
    let kind = slip.name(1);
    let place = slip.mark_saying("cannot use")?;
    let left = text_of(place);
    let sign = slip.name(0);
    let marked = slip.marked();
    let right = marked
        .split_once(sign)
        .map_or("", |(_, right)| right.trim().trim_end_matches(';'));
    if short(kind).starts_with("Atomic") {
        let reckons = sign
            .strip_suffix('=')
            .filter(|sign| matches!(*sign, "+" | "-" | "*" | "/"));
        let mut changes = Vec::new();
        if let (Some(reckons), true, false) = (reckons, is_a_name(&left), right.is_empty()) {
            let right = if is_one_piece(right) {
                right.to_string()
            } else {
                format!("({right})")
            };
            changes.push(slip.at_mark(format!(
                "{left}.store({left}.load(Ordering::Relaxed) {reckons} {right}, Ordering::Relaxed)"
            )));
            if !slip.sheet.has("Ordering") {
                changes.push(slip.sheet.use_line("use core::sync::atomic::Ordering;"));
            }
        }
        return say(
            words::ATOMIC_CHANGED,
            own(changes, "Read, counted on and written back."),
        );
    }
    if put_of(slip) == Some("*") {
        return say_with_line(slip, words::POINTS_TO, Mend::Keep);
    }
    let help = match sort_of(kind) {
        Sort::Whole | Sort::Fraction if kind.starts_with('&') => {
            let mend = own(
                vec![slip.in_place_of(place, format!("*{left}"))],
                "The number behind the name.",
            );
            return say_with_line(slip, words::POINTS_TO, mend);
        }
        Sort::Maybe | Sort::Outcome => still_inside(&left, kind),
        Sort::Tenths => words::TENTHS,
        Sort::Text => elsewhere::SPRINTF,
        Sort::Truth => words::TRUTH_COUNTED,
        Sort::Function => brackets_missing(&left),
        _ => return thing_of(slip, kind).and_then(|part| say(reading_of(part, &left), Mend::Drop)),
    };
    say(help, Mend::Drop)
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_the_loop, lead_to, ByHand};

    fn a_fraction_added(sketch: &str) -> ByHand {
        error("E0277", "cannot add `{float}` to `u32`", sketch).labels(&["no implementation for `u32 + {float}`"])
    }

    #[test]
    fn a_sum_that_is_only_shown_keeps_its_fraction() {
        let added =
            |below: &str| a_fraction_added(&in_the_loop(&format!("let far: u32 = knob.kilo() «+» 0.5;\n{below}")));
        let with_a_fraction = "let far: f32 = knob.kilo() as f32 + 0.5;";
        lead_to(&[
            (added("println!(\"{}\", far);"), &[with_a_fraction]),
            (added("println!(\"{far}\");"), &[with_a_fraction]),
            (added(""), &[with_a_fraction]),
        ]);
        // `wait_ms` wants a whole number, so the kind has to stay.
        let handed_on = added("wait_ms(far);");
        assert!(!handed_on.after().contains("let far: f32"), "{}", handed_on.after());
    }
}
