//! How a line is written: `if x > 5 then {`, `for i in 0 to 5 {`, `let int count = 5;`.
//!
//! Someone new to Rust writes what looks right from another language or from plain English. The
//! compiler names the first place it cannot read, which is often not the word that is wrong, and
//! what it proposes there is a guess. Here each rule knows one such habit and writes the line
//! anew. Whether that was it is not left to the rule: a parser of Rust has to get further through
//! the sketch than before, or nothing is offered.

use super::*;
use proc_macro2::{Group, Span, TokenStream, TokenTree};
use syn::parse::{ParseStream, Parser};

mod asked;
mod blocks;
mod given;
mod handed;
mod listed;
mod pieces;
mod rules;
#[cfg(test)]
mod tests;
mod units;

pub(super) use pieces::RUST;
use pieces::{Is, Put, Written};

/// A line can hold more than one slip: this often a mended line is looked at again.
const ROUNDS: usize = 4;

/// A sketch with more letters than this is not read over and over.
const LONGEST: usize = 200_000;

// ------------------------------------------------------------------------- what a rule gives back

/// What a rule makes of a line.
struct Anew {
    help: Help,
    /// The lines as they shall stand, each with its number.
    lines: Vec<(usize, String)>,
    /// New lines, each with the number of the line it is put before.
    added: Vec<(usize, String)>,
    says: &'static str,
}

impl Anew {
    /// The words are sure, but there is no line that could be offered.
    fn is_only_words(&self) -> bool {
        self.lines.is_empty() && self.added.is_empty()
    }
}

type Rule = fn(&Written) -> Option<Anew>;

/// One line, written anew. Nothing when that changes nothing.
fn one(line: &Written, help: Help, anew: String, says: &'static str) -> Option<Anew> {
    let is_another = anew != line.whole().trim_end();
    is_another.then(|| Anew {
        help,
        lines: vec![(line.line, anew)],
        added: Vec::new(),
        says,
    })
}

/// One line with some of its places changed.
fn several(line: &Written, help: Help, puts: Vec<Put>, says: &'static str) -> Option<Anew> {
    if puts.is_empty() {
        return None;
    }
    one(line, help, line.with(puts), says)
}

fn only_words(help: Help) -> Option<Anew> {
    Some(Anew {
        help,
        lines: Vec::new(),
        added: Vec::new(),
        says: "",
    })
}

// -------------------------------------------------------------------------- what all rules ask for

/// The next line below that has code.
fn next_code(sheet: &Sheet, line: usize) -> Option<usize> {
    (line + 1..=sheet.count()).find(|number| !sheet.bare(*number).trim().is_empty())
}

/// The last line above that has code.
fn code_above(sheet: &Sheet, line: usize) -> Option<usize> {
    (1..line).rev().find(|number| !sheet.bare(*number).trim().is_empty())
}

/// The type a word stands for, in Rust or elsewhere: `u8`, `int`, `uint8_t`, `String`.
fn a_type(word: &str) -> Option<&'static str> {
    const OF_RUST: [&str; 14] = [
        "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "isize", "u8", "u16", "u32", "u64", "usize",
    ];
    if word == "str" {
        return Some("&str");
    }
    let of_rust = OF_RUST.iter().find(|kind| **kind == word).copied();
    of_rust.or_else(|| elsewhere::simple_type(word).filter(|kind| *kind != "()"))
}

/// Whether a word of the kit is asked for behind a dot: `on`, `led`, `distance_cm`.
fn stands_behind_a_dot(word: &str) -> bool {
    let is_so = |word: &&'static kit_guide::Word| matches!(word.kind, kit_guide::Kind::Does | kit_guide::Kind::Holds);
    kit_guide::named(word).iter().any(is_so)
}

// ----------------------------------------------------------------------- where the parser comes to

/// Where a parser of Rust can go no further.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stop {
    /// Whether the pieces could be told apart: brackets and quotation marks fit together.
    is_read: bool,
    line: usize,
    /// In letters, counted from zero.
    column: usize,
}

impl Stop {
    fn at(place: Span, is_read: bool) -> Stop {
        let begins = place.start();
        Stop {
            is_read,
            line: begins.line,
            column: begins.column,
        }
    }
}

/// Where a parser of Rust stops in a sketch. Nothing when it reads all of it.
fn stops_at(sketch: &str) -> Option<Stop> {
    let pieces = match sketch.parse::<TokenStream>() {
        Ok(pieces) => pieces,
        Err(error) => return Some(Stop::at(error.span(), false)),
    };
    let in_the_code = syn::parse2::<syn::File>(pieces.clone()).err().map(|error| {
        let place = error.span();
        // A place without a length is none: something is missing at the end of the sketch.
        match place.start() == place.end() {
            true => Stop {
                is_read: true,
                line: sketch.lines().count() + 1,
                column: 0,
            },
            false => Stop::at(place, true),
        }
    });
    let stops = [in_the_code, in_what_is_printed(pieces)];
    stops.into_iter().flatten().min_by_key(|stop| (stop.line, stop.column))
}

/// The first place in a `println!` or one like it that cannot be read. To the parser of the whole
/// sketch, what stands in there is a heap of pieces.
fn in_what_is_printed(code: TokenStream) -> Option<Stop> {
    let pieces: Vec<TokenTree> = code.into_iter().collect();
    pieces.iter().enumerate().find_map(|(at, piece)| {
        let TokenTree::Group(group) = piece else {
            return None;
        };
        let called = match at.checked_sub(2).map(|name| (&pieces[name], &pieces[at - 1])) {
            Some((TokenTree::Ident(name), TokenTree::Punct(mark))) if mark.as_char() == '!' => name.to_string(),
            _ => String::new(),
        };
        let read = match called.as_str() {
            "println" | "print" | "panic" | "format" => printed.parse2(group.stream()),
            "write" | "writeln" => written_into.parse2(group.stream()),
            _ => Ok(()),
        };
        match read {
            Ok(()) => in_what_is_printed(group.stream()),
            Err(error) => Some(in_brackets(&error, group)),
        }
    })
}

/// Where something in brackets stops. What is missing at their end is missing at the closing one.
fn in_brackets(error: &syn::Error, group: &Group) -> Stop {
    let place = error.span();
    let is_at_the_end = place.start() == place.end();
    Stop::at(if is_at_the_end { group.span_close() } else { place }, true)
}

fn printed(inside: ParseStream) -> syn::Result<()> {
    if inside.is_empty() {
        return Ok(());
    }
    inside.parse::<syn::LitStr>()?;
    while !inside.is_empty() {
        inside.parse::<syn::Token![,]>()?;
        if !inside.is_empty() {
            inside.parse::<syn::Expr>()?;
        }
    }
    Ok(())
}

fn written_into(inside: ParseStream) -> syn::Result<()> {
    inside.parse::<syn::Expr>()?;
    inside.parse::<syn::Token![,]>()?;
    printed(inside)
}

/// Whether the parser comes further through a sketch than before.
fn comes_further(before: (&Stop, &str), after: (Option<&Stop>, &str), added_above: usize) -> bool {
    let (Some(stop), sketch) = after else {
        return true;
    };
    let (stopped, sketch_before) = before;
    if stopped.is_read != stop.is_read {
        return stop.is_read;
    }
    let line_before = stopped.line + added_above;
    if stop.line != line_before {
        return stop.line > line_before;
    }
    let letters = |sketch: &str, line: usize| -> Vec<char> {
        let line = sketch.lines().nth(line - 1).unwrap_or_default();
        line.trim_end().chars().collect()
    };
    let old = letters(sketch_before, stopped.line);
    let new = letters(sketch, stop.line);
    let is_the_same_place = stopped.column == stop.column && old.get(..stop.column) == new.get(..stop.column);
    !is_the_same_place && new.len().saturating_sub(stop.column) < old.len().saturating_sub(stopped.column)
}

// ------------------------------------------------------------------------------ a sketch in work

#[derive(Clone)]
struct Row {
    /// Its number in the sketch as it was. A new line has the number of the line it stands before.
    number: usize,
    is_new: bool,
    is_changed: bool,
    words: String,
}

/// A sketch while it is being mended.
#[derive(Clone)]
struct Draft {
    rows: Vec<Row>,
}

impl Draft {
    fn of(sheet: &Sheet) -> Draft {
        let row = |number: usize| Row {
            number,
            is_new: false,
            is_changed: false,
            words: sheet.line(number).to_string(),
        };
        Draft {
            rows: (1..=sheet.count()).map(row).collect(),
        }
    }

    fn whole(&self) -> String {
        self.rows.iter().flat_map(|row| [row.words.as_str(), "\n"]).collect()
    }

    fn with(&self, anew: &Anew) -> Draft {
        let mut draft = self.clone();
        for (line, words) in &anew.lines {
            if let Some(row) = draft.rows.get_mut(line - 1) {
                row.words = words.clone();
                row.is_changed = true;
            }
        }
        let last = self.rows.last().map_or(0, |row| row.number);
        let mut added = anew.added.clone();
        added.sort_by_key(|(line, _)| *line);
        for (line, words) in added.into_iter().rev() {
            let at = (line - 1).min(draft.rows.len());
            let number = draft.rows.get(at).map_or(last + 1, |row| row.number);
            let row = Row {
                number,
                is_new: true,
                is_changed: true,
                words,
            };
            draft.rows.insert(at, row);
        }
        draft
    }

    fn is_touched(&self, line: usize) -> bool {
        line.checked_sub(1)
            .and_then(|at| self.rows.get(at))
            .is_some_and(|row| row.is_changed)
    }

    /// Whether what was written here can be read. A stop on another line is another slip.
    fn is_clean(&self, stop: Option<&Stop>) -> bool {
        stop.is_none_or(|stop| stop.line <= self.rows.len() && !self.is_touched(stop.line))
    }

    /// What has to change in the sketch to make this of it.
    fn changes(&self, sheet: &Sheet) -> Vec<Change> {
        let mut changes = Vec::new();
        let mut added: Vec<&str> = Vec::new();
        for row in &self.rows {
            if row.is_new {
                added.push(&row.words);
                continue;
            }
            if row.is_changed && row.words != sheet.line(row.number) {
                added.push(&row.words);
                changes.push(sheet.line_anew(row.number, &added.join("\n")));
            } else if !added.is_empty() {
                changes.push(sheet.before_line(row.number, &added.join("\n")));
            }
            added.clear();
        }
        if !added.is_empty() {
            changes.push(sheet.before_line(sheet.count() + 1, &added.join("\n")));
        }
        changes
    }
}

// ----------------------------------------------------------------------------------- the search

impl<'a> Slip<'a> {
    /// The same slip, seen from a line of another state of the sketch.
    fn in_this_sketch<'b>(&self, known: &'b Known, line: usize) -> Slip<'b>
    where
        'a: 'b,
    {
        Slip {
            names: self.names.clone(),
            line,
            end_line: line,
            source: known.line(line).unwrap_or_default(),
            sheet: Sheet::of(known),
            ..*self
        }
    }
}

/// What a badly written line should be. For errors that have no number.
pub(super) fn found(slip: &Slip) -> Option<Found> {
    if slip.sheet.known.text().len() > LONGEST {
        return None;
    }
    let draft = Draft::of(&slip.sheet);
    let sketch = draft.whole();
    let Some(stop) = stops_at(&sketch) else {
        return by_its_message(slip);
    };
    let mut in_words = None;
    let mut half_way = None;
    for line in suspects(slip, &stop) {
        let here = slip.in_this_sketch(slip.sheet.known, line);
        let Some(written) = Written::of(&here, &here.sheet, line) else {
            continue;
        };
        for rule in rules::RULES {
            let Some(anew) = rule(&written) else {
                continue;
            };
            if anew.is_only_words() {
                in_words.get_or_insert(anew.help);
                continue;
            }
            let Some((next, after)) = tried(&draft, &sketch, &stop, &anew) else {
                continue;
            };
            let (end, last_stop) = carried_on(slip, next, after);
            if end.is_clean(last_stop.as_ref()) {
                return say_with_line(slip, anew.help, own(end.changes(&slip.sheet), anew.says));
            }
            half_way.get_or_insert(anew.help);
        }
    }
    say(half_way.or(in_words)?, Mend::Drop)
}

/// Whether the parser comes further through a sketch with this change in it. It can only be asked
/// about a change to the place where it stops now, or to one above it.
pub(super) fn reads_further(fix: &Fix, known: &Known) -> bool {
    let sketch = known.text();
    if sketch.len() > LONGEST {
        return true;
    }
    let Some(stop) = stops_at(sketch) else {
        return true;
    };
    let is_below = fix.changes.iter().all(|change| change.line > stop.line);
    if is_below && stop.is_read {
        return true;
    }
    let Some((anew, _)) = fix.applied(sketch) else {
        return false;
    };
    let is_above = |change: &&Change| change.line <= stop.line;
    let added: usize = fix
        .changes
        .iter()
        .filter(is_above)
        .map(|change| change.put.matches('\n').count())
        .sum();
    comes_further((&stop, sketch), (stops_at(&anew).as_ref(), &anew), added)
}

/// The sketch with a rule's lines in it, when the parser comes further through it.
fn tried(draft: &Draft, sketch: &str, stop: &Stop, anew: &Anew) -> Option<(Draft, Option<Stop>)> {
    let next = draft.with(anew);
    let anew_sketch = next.whole();
    let after = stops_at(&anew_sketch);
    let added_above = anew.added.iter().filter(|(line, _)| *line <= stop.line).count();
    comes_further((stop, sketch), (after.as_ref(), &anew_sketch), added_above).then_some((next, after))
}

/// Mends what is left on the lines that were touched, a slip at a time.
fn carried_on(slip: &Slip, mut draft: Draft, mut stop: Option<Stop>) -> (Draft, Option<Stop>) {
    for _ in 1..ROUNDS {
        if draft.is_clean(stop.as_ref()) {
            break;
        }
        let Some((next, after)) = stop.and_then(|stop| one_more(slip, &draft, &stop)) else {
            break;
        };
        draft = next;
        stop = after;
    }
    (draft, stop)
}

fn one_more(slip: &Slip, draft: &Draft, stop: &Stop) -> Option<(Draft, Option<Stop>)> {
    let sketch = draft.whole();
    let known = Known::of(&sketch);
    let touched = (1..=draft.rows.len()).filter(|line| *line != stop.line && draft.is_touched(*line));
    std::iter::once(stop.line).chain(touched).find_map(|line| {
        let here = slip.in_this_sketch(&known, line);
        let written = Written::of(&here, &here.sheet, line)?;
        let rules = rules::RULES
            .into_iter()
            .chain([from_elsewhere as Rule, semicolon_left_out as Rule]);
        rules
            .filter_map(|rule| rule(&written))
            .find_map(|anew| match anew.is_only_words() {
                true => None,
                false => tried(draft, &sketch, stop, &anew),
            })
    })
}

/// A line that is in part still another language.
fn from_elsewhere(line: &Written) -> Option<Anew> {
    let said = elsewhere::read(&line.whole(), line.sheet.known, line.line)?;
    if !said.shape && said.names.is_empty() {
        return None;
    }
    let anew = said
        .line
        .filter(|anew| !anew.trim().is_empty() && line.slip.brings_only_what_is_there(anew))?;
    let anew = names::with_its_mut(line.sheet, line.line, anew);
    one(line, said.help, anew, "")
}

/// Whether a line stands in a block of code, and not among the parts of a `struct`, an `enum`, a
/// `match` or a list.
fn is_in_code(line: &Written) -> bool {
    const NO_CODE: [&str; 6] = ["struct", "enum", "match", "impl", "trait", "use"];
    let Some((number, column)) = line.stands_in() else {
        return false;
    };
    let around = Written::of(line.slip, line.sheet, number);
    let Some((around, open)) = around.and_then(|around| around.at_column(column).map(|open| (around, open))) else {
        return false;
    };
    let mut header: Vec<String> = (0..open).map(|at| around.word(at).to_string()).collect();
    if header.is_empty() {
        let above = code_above(line.sheet, number);
        header = above.map_or_else(Vec::new, |above| sketch::names_in(line.sheet.bare(above)));
    }
    let begins = header
        .iter()
        .rposition(|word| matches!(word.as_str(), "{" | "}" | ";"))
        .map_or(0, |at| at + 1);
    let holds_no_code = header[begins..].iter().any(|word| NO_CODE.contains(&word.as_str()));
    around.word(open) == "{" && !around.is_of_a_struct(open) && !holds_no_code
}

/// A line that was mended and still lacks its semicolon.
fn semicolon_left_out(line: &Written) -> Option<Anew> {
    let lacks_it = is_in_code(line) && blocks::lacks_a_semicolon(line);
    let put = lacks_it.then(|| line.behind(line.count() - 1, ";"))?;
    several(
        line,
        words::ENDS_WITH_SEMICOLON,
        vec![put],
        "The line ends with a semicolon.",
    )
}

/// The lines the slip may be on, the likeliest first.
fn suspects(slip: &Slip, stop: &Stop) -> Vec<usize> {
    let sheet = &slip.sheet;
    let marked = std::iter::once(slip.line).chain(slip.marks.iter().map(|mark| mark.line));
    let mut lines: Vec<usize> = marked.filter(|line| *line > 0).collect();
    let is_about_it = !stop.is_read || lines.iter().min().is_none_or(|first| stop.line >= *first);
    if is_about_it {
        let at = stop.line.min(sheet.count());
        let around = Written::of(slip, sheet, at).and_then(|line| line.stands_in());
        lines.push(at);
        lines.extend(code_above(sheet, at));
        lines.extend(around.map(|(line, _)| line));
    }
    if !stop.is_read {
        let has_no_brace = |line: &usize| blocks::begins_without_a_brace(slip, *line);
        lines.extend((1..=sheet.count()).filter(has_no_brace));
    }
    let mut each_once: Vec<usize> = Vec::new();
    for line in lines {
        if line <= sheet.count() && !each_once.contains(&line) {
            each_once.push(line);
        }
    }
    each_once
}

// ---------------------------------------------------- sketches the parser reads and rustc does not

/// Some slips are none to the parser: a letter it takes for a space, a function without a body, a
/// number with a unit.
fn by_its_message(slip: &Slip) -> Option<Found> {
    let rules: &[Rule] = if slip.has("unknown start of token") {
        &[rules::invisible_letters, rules::signs_of_paper]
    } else if slip.has("function without a body") {
        &[handed::called_with_a_word]
    } else if slip.has("invalid suffix") {
        &[units::unit_behind]
    } else {
        return None;
    };
    as_readable(slip, slip.line, rules)
}

/// What a badly written line should be, when the parser reads it as something else and the error
/// has a number.
pub(super) fn with_a_number(slip: &Slip) -> Option<Found> {
    if slip.sheet.known.text().len() > LONGEST {
        return None;
    }
    if slip.has("cannot find type `void`") {
        return as_readable(slip, slip.line, &[blocks::function_line]);
    }
    match slip.code {
        "E0308" => as_readable(
            slip,
            slip.line,
            &[asked::not_equal_turned_round, asked::each_with_its_own_side],
        ),
        "E0070" | "E0608" => as_readable(slip, slip.line, &[handed::call_brackets]),
        "E0425" => as_readable(
            slip,
            slip.line,
            &[handed::two_dots_for_one, rules::small_letters, rules::name_with_dashes],
        ),
        "E0277" => as_readable(slip, slip.line, &[blocks::counted_with_a_minus]),
        "E0599" => {
            let above = code_above(&slip.sheet, slip.line)?;
            let ends_in_a_dot = slip.sheet.bare(above).trim_end().ends_with('.');
            let rule: &[Rule] = &[handed::ends_with_semicolon];
            as_readable(slip, above, rule).filter(|_| ends_in_a_dot)
        }
        _ => None,
    }
}

/// The first of some rules whose line can be read at least as well as the one that is there.
fn as_readable(slip: &Slip, line: usize, rules: &[Rule]) -> Option<Found> {
    let here = slip.in_this_sketch(slip.sheet.known, line);
    let written = Written::of(&here, &here.sheet, line)?;
    let draft = Draft::of(&slip.sheet);
    let before = stops_at(&draft.whole());
    rules.iter().filter_map(|rule| rule(&written)).find_map(|anew| {
        if anew.is_only_words() {
            return say(anew.help, Mend::Drop);
        }
        let next = draft.with(&anew);
        let after = stops_at(&next.whole());
        let is_fine = after.is_none() || after == before && next.is_clean(after.as_ref());
        is_fine.then(|| say_with_line(slip, anew.help, own(next.changes(&slip.sheet), anew.says)))?
    })
}
