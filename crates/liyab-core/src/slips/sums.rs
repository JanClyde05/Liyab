//! A sum of several numbers, read as a whole.
//!
//! The compiler stops at one sign: at the `*` of `echo * 0.034 / 2`. A mend of that place alone
//! only moves the slip on to the next sign. Worse is a sum that builds and is wrong: of
//! `(count / 1023) as f32 * 100.0` whole numbers are divided first, so it is always 0. So every
//! number of the sum is looked at here, and all of them get one kind.

use super::kinds::{fraction_of, size_of, turned, whole_of, without_fraction};
use super::signs::{is_of_a_word, left_of, letters, right_of};
use super::sketch::{arguments, bare, bracket_around, bracketed, is_a_name, value_behind};
use super::*;
use crate::kit_guide::Kind;

/// What the compiler has said about the kind of the value between two columns.
pub(super) type Told<'t> = &'t dyn Fn(usize, usize) -> Option<String>;

/// One number of a sum.
struct Part {
    from: usize,
    to: usize,
    kind: String,
    /// A smaller sum in brackets. Nothing when what comes out of it is turned into another kind.
    inside: Option<Sum>,
    /// Whether it ends in `as` and a type.
    is_turned: bool,
}

/// Numbers with `+`, `-`, `*` and `/` between them.
pub(super) struct Sum {
    pub(super) from: usize,
    pub(super) to: usize,
    parts: Vec<Part>,
    signs: String,
}

fn is_a_fraction(kind: &str) -> bool {
    matches!(kind, "{float}" | "f32" | "f64")
}

fn is_a_number(kind: &str) -> bool {
    kind == "{integer}" || is_a_fraction(kind) || size_of(kind).is_some()
}

/// Whether the last thing in it is a type, so that a `<` behind it would be read as a part of that.
pub(super) fn ends_in_a_type(put: &str) -> bool {
    put.rsplit_once(" as ").is_some_and(|(_, kind)| is_a_name(kind))
}

/// `as f32` behind a value: the type, and the column behind it.
fn cast_behind(line: &str, behind: usize, last: usize) -> Option<(String, usize)> {
    let rest = cut(line, behind, last);
    let typed = rest.trim_start().strip_prefix("as ")?.trim_start();
    let name: String = typed.chars().take_while(|letter| is_of_a_word(*letter)).collect();
    let to = behind + letters(&rest) - letters(typed) + letters(&name);
    (!name.is_empty()).then_some((name, to))
}

impl Part {
    fn at(slip: &Slip, line: &str, at: usize, last: usize, told: Told) -> Option<Part> {
        let (from, mut to) = value_behind(line, at).filter(|(_, behind)| *behind <= last)?;
        let value = cut(slip.source, from, to);
        let is_a_group = value.starts_with('(') && bracketed(&value).is_some_and(|(_, long)| long == letters(&value));
        let mut inside = if is_a_group {
            Sum::between(slip, from + 1, to - 1, told)
        } else {
            None
        };
        let mut turned_into = None;
        while let Some((kind, behind)) = cast_behind(line, to, last) {
            turned_into = Some(kind);
            to = behind;
            inside = None;
        }
        let is_turned = turned_into.is_some();
        let kind = turned_into
            .or_else(|| told(from, to))
            .or_else(|| inside.as_ref().map(Sum::kind))
            .or_else(|| kind_of(slip, &value, true))
            .filter(|kind| is_a_number(kind))?;
        Some(Part {
            from,
            to,
            kind,
            inside,
            is_turned,
        })
    }
}

impl Sum {
    /// The whole sum a sign stands in, as far as it goes without brackets.
    pub(super) fn around(slip: &Slip, told: Told) -> Option<Sum> {
        let line = slip.bare();
        let (from, _) = left_of(&line, slip.column, 8)?;
        let (_, to) = right_of(&line, slip.end_column, 7)?;
        Sum::between(slip, from, to, told)
    }

    /// Nothing when there is something in it that is no number or no plain sign.
    pub(super) fn between(slip: &Slip, from: usize, to: usize, told: Told) -> Option<Sum> {
        let line = slip.bare();
        let (mut at, mut parts, mut signs) = (from, Vec::new(), String::new());
        loop {
            let part = Part::at(slip, &line, at, to, told)?;
            let behind = part.to;
            parts.push(part);
            let rest = cut(&line, behind, to);
            let next = rest.trim_start();
            let Some(sign) = next.chars().next() else {
                return Some(Sum {
                    from,
                    to: behind,
                    parts,
                    signs,
                });
            };
            if !matches!(sign, '+' | '-' | '*' | '/') || next[1..].starts_with('=') {
                return None;
            }
            signs.push(sign);
            at = behind + letters(&rest) - letters(next) + 1;
        }
    }

    fn first_kind(&self, is_it: impl Fn(&str) -> bool) -> Option<&str> {
        self.parts
            .iter()
            .map(|part| part.kind.as_str())
            .find(|kind| is_it(kind))
    }

    /// The kind of number that comes out as it stands.
    fn kind(&self) -> String {
        self.first_kind(|kind| matches!(kind, "f32" | "f64"))
            .or_else(|| self.first_kind(is_a_fraction))
            .or_else(|| self.first_kind(|kind| size_of(kind).is_some()))
            .unwrap_or("{integer}")
            .to_string()
    }

    /// How many numbers there are in it, with those in its brackets.
    pub(super) fn how_many(&self) -> usize {
        self.parts
            .iter()
            .map(|part| part.inside.as_ref().map_or(1, Sum::how_many))
            .sum()
    }

    fn is_whole(&self) -> bool {
        !self.parts.iter().any(|part| is_a_fraction(&part.kind))
    }

    /// Whether something of it is gone before what comes out can get a fraction: what is behind
    /// the point of a division, what is too large for a small kind, what is below zero.
    pub(super) fn loses_something(&self) -> bool {
        let is_small = |part: &Part| size_of(&part.kind).is_some_and(|(bits, _)| bits < 32);
        let is_unsigned = |part: &Part| size_of(&part.kind).is_some_and(|(_, goes_below)| !goes_below);
        let here = self.signs.contains('/')
            || self.parts.iter().any(is_small)
            || self.signs.contains('-') && self.parts.iter().any(is_unsigned);
        let inside = self
            .parts
            .iter()
            .filter_map(|part| part.inside.as_ref())
            .any(Sum::loses_something);
        self.parts.len() > 1 && here || inside
    }

    fn has(&self, kind: &str) -> bool {
        let is_in = |part: &Part| part.kind == kind || part.inside.as_ref().is_some_and(|inside| inside.has(kind));
        self.parts.iter().any(is_in)
    }

    /// The kind with a fraction that all of it can have. Nothing when there are both in it.
    pub(super) fn fraction(&self, wanted: Option<&str>) -> Option<&'static str> {
        let has = |kind: &str| wanted == Some(kind) || self.has(kind);
        match (has("f32"), has("f64")) {
            (true, true) => None,
            (_, true) => Some("f64"),
            _ => Some("f32"),
        }
    }

    /// The sum written again, with each of its numbers as it is given.
    fn anew(&self, slip: &Slip, each: impl Fn(&Part, &str) -> Option<String>) -> Option<String> {
        let (mut put, mut at) = (String::new(), self.from);
        for part in &self.parts {
            put += &cut(slip.source, at, part.from);
            put += &each(part, &cut(slip.source, part.from, part.to))?;
            at = part.to;
        }
        Some(put)
    }

    /// Every number with a fraction, so that the sum keeps what is behind the point.
    pub(super) fn with_fractions(&self, slip: &Slip, kind: &str) -> Option<String> {
        self.anew(slip, |part, value| match &part.inside {
            Some(inside) if inside.is_whole() && !inside.loses_something() => Some(turned(value, kind)),
            Some(inside) => Some(format!("({})", inside.with_fractions(slip, kind)?)),
            None if part.kind == "{float}" || part.kind == kind => Some(value.to_string()),
            None if is_a_fraction(&part.kind) => None,
            None if whole_of(value).is_some() => Some(format!("{value}.0")),
            None if part.is_turned => Some(format!("{value} as {kind}")),
            None => Some(turned(value, kind)),
        })
    }

    /// Every number as a whole one. Nothing when one of them really has a fraction.
    pub(super) fn without_fractions(&self, slip: &Slip) -> Option<String> {
        self.anew(slip, |part, value| match &part.inside {
            Some(inside) => Some(format!("({})", inside.without_fractions(slip)?)),
            None if part.kind == "{float}" => without_fraction(value),
            None if is_a_fraction(&part.kind) => None,
            None => Some(value.to_string()),
        })
    }

    /// Every number in a kind with more room, so that nothing is cut off on the way.
    pub(super) fn in_a_bigger_kind(&self, slip: &Slip, kind: &str) -> Option<String> {
        self.anew(slip, |part, value| match &part.inside {
            Some(inside) => Some(format!("({})", inside.in_a_bigger_kind(slip, kind)?)),
            None if whole_of(value).is_some() => Some(value.to_string()),
            None if part.is_turned => Some(format!("{value} as {kind}")),
            None => Some(turned(value, kind)),
        })
    }
}

/// The kind of number a value is, read from the sketch. With `deeper` a name is followed to the
/// value it was made with.
pub(super) fn kind_of(slip: &Slip, value: &str, deeper: bool) -> Option<String> {
    let value = value.trim();
    let value = value.strip_prefix('-').unwrap_or(value).trim_start();
    if whole_of(value).is_some() {
        return Some("{integer}".to_string());
    }
    if fraction_of(value).is_some() {
        return Some("{float}".to_string());
    }
    if let Some((_, kind)) = value.rsplit_once(" as ").filter(|(_, kind)| is_a_name(kind)) {
        return Some(kind.to_string());
    }
    if is_a_name(value) {
        return kind_of_a_name(slip, value, deeper);
    }
    let line = bare(value);
    let closes = line.chars().next_back().filter(|last| matches!(last, ')' | ']'))?;
    let (opens, open) = bracket_around(&line, letters(&line))?;
    let before = cut(&line, 1, open);
    let word = &before[before.trim_end_matches(is_of_a_word).len()..];
    let stands_free = !before[..before.len() - word.len()].ends_with(['.', ':']);
    match (opens, closes) {
        ('(', ')') if !word.is_empty() => kind_handed_back(slip, word, stands_free),
        ('[', ']') => kind_in_a_list(slip, before.trim()),
        _ => None,
    }
}

fn kind_of_a_name(slip: &Slip, name: &str, deeper: bool) -> Option<String> {
    let sheet = &slip.sheet;
    let mut made = sheet.made(name, slip.line)?;
    // `let far = far * 0.034;`: on the right stands the one from above.
    if made.line == slip.line && made.word == "let" {
        made = sheet.made(name, slip.line - 1)?;
    }
    let is_for_all = made.word == "const" || made.word == "static";
    if !is_for_all && made.line != slip.line && !sheet.reaches(made.line, slip.line) {
        return None;
    }
    match made.kind {
        Some((kind, _)) => Some(kind),
        None if deeper => kind_of(slip, &made.value, false),
        None => None,
    }
}

/// What a function hands back: one of the sketch, or a word of the libraries.
fn kind_handed_back(slip: &Slip, word: &str, stands_free: bool) -> Option<String> {
    let behind_the_arrow = |written: &str| {
        let (_, kind) = written.rsplit_once("->")?;
        Some(kind.trim().trim_end_matches('{').trim().to_string())
    };
    if let Some(line) = slip.sheet.function_line(word) {
        return behind_the_arrow(slip.sheet.bare(line));
    }
    if word == "len" && !stands_free {
        return Some("usize".to_string());
    }
    let meant = if stands_free { Kind::Alone } else { Kind::Does };
    let named = kit_guide::named(word);
    let mut kinds = named
        .iter()
        .filter(|known| known.kind == meant)
        .map(|known| behind_the_arrow(&known.written));
    let first = kinds.next()??;
    kinds
        .all(|kind| kind.as_deref() == Some(first.as_str()))
        .then_some(first)
}

/// What stands at a place of a list.
fn kind_in_a_list(slip: &Slip, list: &str) -> Option<String> {
    let made = slip.sheet.made(list, slip.line).filter(|_| is_a_name(list))?;
    if let Some((kind, _)) = &made.kind {
        let inside = kind.trim_start_matches('&').strip_prefix('[')?;
        return Some(inside.split([';', ']']).next()?.trim().to_string());
    }
    let (inside, _) = bracketed(&made.value).filter(|_| made.value.starts_with('['))?;
    kind_of(slip, arguments(&inside).first()?.split(';').next()?, false)
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_the_loop, lead_to, ByHand};

    fn cannot(sign: &str, one: &str, other: &str, code: &str) -> ByHand {
        let message = format!("cannot {sign} `{one}` by `{other}`");
        let label = format!(
            "no implementation for `{one} {} {other}`",
            if sign == "divide" { "/" } else { "*" }
        );
        error("E0277", &message, &in_the_loop(code)).labels(&[&label])
    }

    #[test]
    fn every_number_of_a_sum_gets_one_kind() {
        lead_to(&[
            (
                cannot(
                    "multiply",
                    "u32",
                    "{float}",
                    "let echo: u32 = 580;\nlet cm = echo «*» 0.034 / 2;",
                ),
                &["let cm = echo as f32 * 0.034 / 2.0;"],
            ),
            // Whole numbers divided first would always give 0.
            (
                cannot(
                    "multiply",
                    "{integer}",
                    "{float}",
                    "let count = 512;\nlet part = count / 1023 «*» 100.0;",
                ),
                &["let part = count as f32 / 1023.0 * 100.0;"],
            ),
            (
                cannot(
                    "divide",
                    "u32",
                    "{float}",
                    "let raw: u32 = 580;\nlet volts = raw «/» 1000.0;",
                ),
                &["let volts = raw as f32 / 1000.0;"],
            ),
        ]);
    }
}
