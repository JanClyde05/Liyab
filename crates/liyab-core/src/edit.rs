//! What an editor does to the text of a sketch besides typing: lines made into comments
//! and back, lines moved in and out, a word found everywhere it stands, a name changed in
//! every place at once, the parts of a sketch listed, the whole of it tidied by `rustfmt`,
//! and a sketch packed into one file to hand in or to send.
//!
//! These are the lines of the Edit and Tools menus of the Arduino IDE, which students come
//! from, and of the menu of the right button in its editor. Each is a function of a text
//! here, with no window in it, so that each can be held to its word by a test. Places in a
//! text are counted in bytes, and a line from one.

use std::path::Path;

/// What a piece of a program is, for what may be changed in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Code,
    /// From `//` to the end of the line, or between `/*` and `*/`.
    Comment,
    /// Between the quotes of a string, the quotes with it.
    Text,
    /// One letter between two `'`.
    Letter,
}

fn wordy(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

/// Where an ordinary string ends that began before `at`: after its closing quote.
fn plain_string_end(bytes: &[u8], mut at: usize) -> usize {
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'"' => return at + 1,
            _ => at += 1,
        }
    }
    bytes.len()
}

/// Where the string ends that begins at `at`, when one begins there: `"..."`, `b"..."`,
/// `c"..."`, and the raw ones, `r"..."` and `r#"..."#` with any number of `#`.
fn string_end(bytes: &[u8], at: usize) -> Option<usize> {
    if bytes[at] == b'"' {
        return Some(plain_string_end(bytes, at + 1));
    }
    // A letter before the quote belongs to the string only where it begins a word.
    if at > 0 && wordy(bytes[at - 1]) {
        return None;
    }
    let mut from = at;
    if matches!(bytes[from], b'b' | b'c') {
        from += 1;
    }
    if from > at && bytes.get(from) == Some(&b'"') {
        return Some(plain_string_end(bytes, from + 1));
    }
    if bytes.get(from) != Some(&b'r') {
        return None;
    }
    let mut quote = from + 1;
    while bytes.get(quote) == Some(&b'#') {
        quote += 1;
    }
    let hashes = quote - from - 1;
    if bytes.get(quote) != Some(&b'"') {
        return None;
    }
    let mut end = quote + 1;
    while end < bytes.len() {
        if bytes[end] == b'"' {
            let after = &bytes[end + 1..];
            if after.len() >= hashes && after[..hashes].iter().all(|byte| *byte == b'#') {
                return Some(end + 1 + hashes);
            }
        }
        end += 1;
    }
    Some(bytes.len())
}

/// Where the letter ends that begins at `at`, when one does: `'a'`, `'\n'`, `b'x'`. A
/// `'` that begins the name of a lifetime, as in `&'static`, begins no letter.
fn letter_end(source: &str, at: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let quote = match bytes[at] {
        b'\'' => at,
        b'b' if bytes.get(at + 1) == Some(&b'\'') && !(at > 0 && wordy(bytes[at - 1])) => at + 1,
        _ => return None,
    };
    let rest = &source[quote + 1..];
    let mut letters = rest.char_indices();
    let (_, first) = letters.next()?;
    if first == '\\' {
        // To the next quote that is not the letter itself: `'\''`.
        let from = quote + 2 + rest[1..].chars().next().map_or(0, char::len_utf8);
        let more = source.get(from..)?.find('\'')?;
        return (more <= 10).then_some(from + more + 1);
    }
    if first == '\'' {
        return None;
    }
    let (next_at, next) = letters.next()?;
    (next == '\'').then_some(quote + 1 + next_at + 1)
}

/// The pieces of a program, end to end and in order: what is code, what is a comment,
/// what is a string. Every byte is in exactly one piece.
pub fn regions(source: &str) -> Vec<(usize, usize, Region)> {
    let bytes = source.as_bytes();
    let mut found = Vec::new();
    let mut code_from = 0;
    let mut at = 0;
    while at < bytes.len() {
        let (end, region) = if bytes[at..].starts_with(b"//") {
            (source[at..].find('\n').map_or(bytes.len(), |more| at + more), Region::Comment)
        } else if bytes[at..].starts_with(b"/*") {
            // A comment of this kind can hold another of its kind.
            let mut depth = 1;
            let mut end = at + 2;
            while end < bytes.len() && depth > 0 {
                if bytes[end..].starts_with(b"/*") {
                    depth += 1;
                    end += 2;
                } else if bytes[end..].starts_with(b"*/") {
                    depth -= 1;
                    end += 2;
                } else {
                    end += 1;
                }
            }
            (end.min(bytes.len()), Region::Comment)
        } else if let Some(end) = string_end(bytes, at) {
            (end.min(bytes.len()), Region::Text)
        } else if let Some(end) = letter_end(source, at) {
            (end, Region::Letter)
        } else {
            at += 1;
            continue;
        };
        if at > code_from {
            found.push((code_from, at, Region::Code));
        }
        found.push((at, end, region));
        at = end;
        code_from = end;
    }
    if bytes.len() > code_from {
        found.push((code_from, bytes.len(), Region::Code));
    }
    found
}

/// For each byte of a program, whether it is code.
fn code_mask(source: &str) -> Vec<bool> {
    let mut mask = vec![false; source.len()];
    for (from, to, region) in regions(source) {
        if region == Region::Code {
            mask[from..to].fill(true);
        }
    }
    mask
}

/// The words Rust keeps for itself: none of them can be the name of a thing.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final",
    "gen", "macro", "override", "priv", "try", "typeof", "unsized", "virtual", "yield",
];

/// The kinds of value Rust has by itself: a thing can be named so, and nobody should.
const PRIMITIVES: &[&str] = &[
    "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32",
    "i64", "i128", "isize", "f32", "f64",
];

pub fn is_keyword(word: &str) -> bool {
    KEYWORDS.contains(&word)
}

/// Why a word cannot be the name of a thing, or nothing when it can.
pub fn not_a_name(word: &str) -> Option<String> {
    let mut letters = word.chars();
    let Some(first) = letters.next() else {
        return Some("A name has at least one letter.".to_string());
    };
    if first.is_ascii_digit() {
        return Some("A name cannot begin with a digit.".to_string());
    }
    if let Some(wrong) = word.chars().find(|letter| !(letter.is_alphanumeric() || *letter == '_')) {
        return Some(if wrong == ' ' {
            "A name has no spaces in it. Join the words with _ instead.".to_string()
        } else {
            format!("A name is made of letters, digits and _ only: it cannot hold `{wrong}`.")
        });
    }
    if word == "_" {
        return Some("_ alone names nothing: Rust throws away what is put in it.".to_string());
    }
    if is_keyword(word) {
        return Some(format!("`{word}` is a word Rust keeps for itself."));
    }
    if PRIMITIVES.contains(&word) {
        return Some(format!("`{word}` is a kind of value in Rust. Another name will be clearer."));
    }
    None
}

/// A place in a text as one the text can be cut at: its end for a place past the end, and
/// the start of the letter for a place inside a letter of more than one byte (`ñ` is two).
///
/// What an editor hands over is such a place already. A place that was kept while the
/// text changed under it may not be one any more, and a text that is cut inside a letter
/// ends the program: so whatever takes a place from outside settles it first.
pub fn settled(source: &str, byte: usize) -> usize {
    let mut at = byte.min(source.len());
    while !source.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// The line a byte of a text is on, counted from one.
pub fn line_of(source: &str, byte: usize) -> usize {
    source.as_bytes()[..byte.min(source.len())]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
        + 1
}

/// The byte at which a line begins, the line counted from one. Past the last line, the
/// end of the text.
pub fn line_start(source: &str, line: usize) -> usize {
    source
        .split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum()
}

/// The first and the last line a selection touches. A selection that ends at the very
/// beginning of a line does not touch that line: nothing of it is selected.
pub fn lines_touched(source: &str, from: usize, to: usize) -> (usize, usize) {
    let (from, to) = (from.min(to).min(source.len()), from.max(to).min(source.len()));
    let first = line_of(source, from);
    let mut last = line_of(source, to);
    if to > from && last > first && source.as_bytes()[to - 1] == b'\n' {
        last -= 1;
    }
    (first, last)
}

/// Where the lines of a text stand after it was edited. What the compiler said of a sketch names
/// the lines as they were when it was built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved {
    /// So many lines at the beginning are the same, and so many at the end.
    above: usize,
    below: usize,
    before: usize,
    after: usize,
}

impl Moved {
    pub fn between(before: &str, after: &str) -> Moved {
        let (old, new): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
        let above = old.iter().zip(&new).take_while(|(one, other)| one == other).count();
        let most = old.len().min(new.len()) - above;
        let from_below = old.iter().rev().zip(new.iter().rev()).take(most);
        Moved {
            above,
            below: from_below.take_while(|(one, other)| one == other).count(),
            before: old.len(),
            after: new.len(),
        }
    }

    /// The number a line has now, counted from one. Nothing for one that was changed or taken out.
    pub fn line(&self, line: usize) -> Option<usize> {
        if line <= self.above {
            Some(line)
        } else if line > self.before - self.below && line <= self.before {
            Some(line + self.after - self.before)
        } else {
            None
        }
    }
}

/// A text after something was done to it, and what is selected in it then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub text: String,
    pub from: usize,
    pub to: usize,
    /// How many lines, or places, were changed.
    pub count: usize,
    /// What was done, in a word or two, for the sentence that says so.
    pub what: &'static str,
}

/// The lines of a text that a selection touches, each with where it begins, and the text
/// before and after them.
fn the_lines(source: &str, from: usize, to: usize) -> (usize, usize, usize, usize) {
    let (first, last) = lines_touched(source, from, to);
    let begins = line_start(source, first);
    let after = line_start(source, last + 1);
    // The line end of the last line stays outside what is worked on.
    let ends = if after > begins && source.as_bytes()[after - 1] == b'\n' {
        let end = after - 1;
        if end > begins && source.as_bytes()[end - 1] == b'\r' { end - 1 } else { end }
    } else {
        after
    };
    (first, last, begins, ends)
}

/// Makes the lines a selection touches into comments, or, when every one of them is a
/// comment already, back into code. What a comment says to a reader, `///` and `//!`, is
/// not counted as code that was switched off: it is switched off like any other line, and
/// comes back as it was.
pub fn toggle_comment(source: &str, from: usize, to: usize) -> Change {
    let had_selection = from != to;
    let (first, last, begins, ends) = the_lines(source, from, to);
    let block = &source[begins..ends];
    let lines: Vec<&str> = block.split('\n').collect();
    let switched_off = |line: &str| {
        let line = line.trim_start();
        line.starts_with("//") && !line.starts_with("///") && !line.starts_with("//!")
    };
    let written: Vec<&&str> = lines.iter().filter(|line| !line.trim().is_empty()).collect();
    let all_off = !written.is_empty() && written.iter().all(|line| switched_off(line));
    let indent_of = |line: &str| line.len() - line.trim_start_matches(' ').len();
    let column = written.iter().map(|line| indent_of(line)).min().unwrap_or(0);
    let mut out = String::with_capacity(block.len() + 3 * lines.len());
    let mut count = 0;
    // How far the cursor moves when it was on the one line that changed.
    let mut moved: isize = 0;
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        let body = line.strip_suffix('\r').unwrap_or(line);
        let carriage = if body.len() < line.len() { "\r" } else { "" };
        if body.trim().is_empty() && !(lines.len() == 1 && !all_off) {
            out.push_str(line);
            continue;
        }
        if all_off {
            let at = body.len() - body.trim_start().len();
            let rest = &body[at + 2..];
            let rest = rest.strip_prefix(' ').unwrap_or(rest);
            out.push_str(&body[..at]);
            out.push_str(rest);
            moved = -((body.len() - at - rest.len()) as isize);
        } else {
            let at = column.min(body.len());
            out.push_str(&body[..at]);
            out.push_str("// ");
            out.push_str(&body[at..]);
            moved = 3;
        }
        out.push_str(carriage);
        count += 1;
    }
    let text = format!("{}{}{}", &source[..begins], out, &source[ends..]);
    let (new_from, new_to) = if had_selection || first != last {
        (begins, begins + out.len())
    } else {
        // A cursor alone stays on the letter it was on.
        let cursor = from.min(to);
        let edge = begins + if all_off { 0 } else { column };
        let at = if cursor >= edge { (cursor as isize + moved).max(edge as isize) as usize } else { cursor };
        let at = at.min(begins + out.len());
        (at, at)
    };
    Change {
        text,
        from: new_from,
        to: new_to,
        count,
        what: if all_off { "back into code" } else { "into a comment" },
    }
}

/// Moves the lines a selection touches four spaces in, or four spaces out. A line that is
/// empty stays empty, and a line with fewer than four spaces before it gives up what it has.
pub fn indent(source: &str, from: usize, to: usize, more: bool) -> Change {
    let had_selection = from != to;
    let (first, last, begins, ends) = the_lines(source, from, to);
    let block = &source[begins..ends];
    let mut out = String::with_capacity(block.len() + 4 * (last - first + 1));
    let mut count = 0;
    let mut moved: isize = 0;
    for (index, line) in block.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
        }
        if line.trim().is_empty() {
            out.push_str(line);
            continue;
        }
        if more {
            out.push_str("    ");
            out.push_str(line);
            moved = 4;
            count += 1;
        } else {
            let spaces = line.len() - line.trim_start_matches(' ').len();
            let taken = if line.starts_with('\t') { 1 } else { spaces.min(4) };
            out.push_str(&line[taken..]);
            moved = -(taken as isize);
            count += usize::from(taken > 0);
        }
    }
    let text = format!("{}{}{}", &source[..begins], out, &source[ends..]);
    let (new_from, new_to) = if had_selection || first != last {
        (begins, begins + out.len())
    } else {
        let cursor = from.min(to);
        let at = ((cursor as isize + moved).max(begins as isize) as usize).min(begins + out.len());
        (at, at)
    };
    Change { text, from: new_from, to: new_to, count, what: if more { "in" } else { "out" } }
}

/// Every place a text stands in a program, one after the other and none over another.
/// `whole_word` keeps the places where it stands as a word of its own: `led` is then not
/// found in `misled`. Without `match_case`, large and small letters of English are one.
pub fn find_all(source: &str, query: &str, match_case: bool, whole_word: bool) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    if query.is_empty() {
        return found;
    }
    let bytes = source.as_bytes();
    let wanted = query.as_bytes();
    let mut at = 0;
    while at + wanted.len() <= bytes.len() {
        let here = &bytes[at..at + wanted.len()];
        let same = if match_case { here == wanted } else { here.eq_ignore_ascii_case(wanted) };
        let alone = !whole_word
            || (!(at > 0 && wordy(bytes[at - 1]))
                && !bytes.get(at + wanted.len()).is_some_and(|byte| wordy(*byte)));
        if same && alone && source.is_char_boundary(at) {
            found.push((at, at + wanted.len()));
            at += wanted.len();
        } else {
            at += 1;
        }
    }
    found
}

/// A text with each of some places in it written anew. The places are in order, and none
/// is over another.
pub fn replace_all(source: &str, places: &[(usize, usize)], with: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut at = 0;
    for (from, to) in places {
        out.push_str(&source[at..*from]);
        out.push_str(with);
        at = *to;
    }
    out.push_str(&source[at..]);
    out
}

/// Every place a name stands within a part of a program.
///
/// With `everywhere`, every place it stands as a word of its own, also in what a comment
/// says and inside a string. Without it, the places where it is the name itself: in the
/// code, between the brackets of a string that writes it out, as `{count}` does, and
/// between two backticks of a comment, where a comment speaks of the code.
pub fn occurrences(source: &str, name: &str, within: (usize, usize), everywhere: bool) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    if name.is_empty() {
        return found;
    }
    let (begin, end) = (within.0.min(source.len()), within.1.min(source.len()));
    for (from, to, region) in regions(source) {
        if to <= begin || from >= end || region == Region::Letter {
            continue;
        }
        for (at, until) in find_all(&source[from..to], name, true, true) {
            let (at, until) = (from + at, from + until);
            if at < begin || until > end {
                continue;
            }
            let counts = everywhere
                || match region {
                    Region::Code => true,
                    Region::Text => {
                        // `{count}` and `{count:?}`, and not `{{count}}`, which writes the
                        // brackets themselves.
                        let before = &source[from..at];
                        let after = &source[until..to];
                        before.ends_with('{')
                            && !before.ends_with("{{")
                            && (after.starts_with('}') || after.starts_with(':'))
                    }
                    Region::Comment => {
                        let line = source[..at].rsplit('\n').next().unwrap_or("");
                        line.matches('`').count() % 2 == 1
                    }
                    Region::Letter => false,
                };
            if counts {
                found.push((at, until));
            }
        }
    }
    found
}

/// The function a place of a program is in: from its `fn` to the bracket that closes it,
/// and its name. The innermost, where one function is written inside another.
pub fn enclosing_fn(source: &str, byte: usize) -> Option<(usize, usize, String)> {
    let bytes = source.as_bytes();
    let code = code_mask(source);
    let mut best: Option<(usize, usize, String)> = None;
    let mut at = 0;
    while at + 2 <= bytes.len() {
        let is_fn = code[at]
            && bytes[at..].starts_with(b"fn")
            && !(at > 0 && wordy(bytes[at - 1]))
            && bytes.get(at + 2).is_some_and(|byte| byte.is_ascii_whitespace());
        if !is_fn {
            at += 1;
            continue;
        }
        let name: String = source[at + 2..]
            .trim_start()
            .chars()
            .take_while(|letter| letter.is_alphanumeric() || *letter == '_')
            .collect();
        // To the bracket that opens its body, past what is handed to it.
        let mut round = 0i32;
        let mut open = None;
        let mut scan = at + 2;
        while scan < bytes.len() {
            if code[scan] {
                match bytes[scan] {
                    b'(' | b'[' => round += 1,
                    b')' | b']' => round -= 1,
                    b'{' if round == 0 => {
                        open = Some(scan);
                        break;
                    }
                    b';' if round == 0 => break,
                    _ => {}
                }
            }
            scan += 1;
        }
        let Some(open) = open else {
            at += 2;
            continue;
        };
        let mut depth = 0i32;
        let mut close = bytes.len();
        for scan in open..bytes.len() {
            if !code[scan] {
                continue;
            }
            match bytes[scan] {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = scan + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        if at <= byte && byte <= close && best.as_ref().is_none_or(|(from, to, _)| close - at < to - from) {
            best = Some((at, close, name));
        }
        at += 2;
    }
    best
}

/// A part of a sketch that has a name: a function, a fixed value, a kind of thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// What it is, in the word Rust writes it with: `fn`, `const`, `struct`.
    pub kind: &'static str,
    pub name: String,
    /// The line it is on, counted from one.
    pub line: usize,
    /// How far in it stands, in steps of four spaces: a function of a part is one in.
    pub depth: usize,
    /// Its line as it is written, without what it opens.
    pub head: String,
}

/// The parts of a sketch that have a name, in the order they are written.
pub fn symbols(source: &str) -> Vec<Symbol> {
    let code = code_mask(source);
    let mut found = Vec::new();
    let mut begins = 0;
    for (index, whole) in source.split_inclusive('\n').enumerate() {
        let start = begins;
        begins += whole.len();
        let line = whole.trim_end();
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        if trimmed.is_empty() || !code.get(start + indent).copied().unwrap_or(false) {
            continue;
        }
        // What may stand before the word that says what it is.
        let mut rest = trimmed;
        loop {
            let before = rest;
            if let Some(after) = rest.strip_prefix("pub") {
                let after = after.trim_start();
                rest = match after.strip_prefix('(') {
                    Some(inside) => inside.split_once(')').map_or(after, |(_, more)| more.trim_start()),
                    None if after.len() < rest.len() - 3 || rest.len() == 3 => after,
                    None => rest,
                };
            }
            for word in ["async ", "unsafe ", "default ", "extern \"C\" "] {
                rest = rest.strip_prefix(word).map_or(rest, str::trim_start);
            }
            if let Some(after) = rest.strip_prefix("const ") {
                if after.trim_start().starts_with("fn ") {
                    rest = after.trim_start();
                }
            }
            if rest == before {
                break;
            }
        }
        const KINDS: [&str; 11] = [
            "fn", "struct", "enum", "union", "trait", "type", "const", "static", "mod", "impl",
            "macro_rules!",
        ];
        let Some(kind) = KINDS.into_iter().find(|kind| {
            rest.strip_prefix(kind)
                .is_some_and(|after| after.starts_with([' ', '<']) || after.is_empty())
        }) else {
            continue;
        };
        let after = rest[kind.len()..].trim_start();
        let name = if kind == "impl" {
            // Whose it is: `impl Blinker`, `impl Show for Blinker`.
            let after = after.split_once('{').map_or(after, |(before, _)| before).trim();
            let after = if after.starts_with('<') {
                after.split_once('>').map_or(after, |(_, more)| more.trim())
            } else {
                after
            };
            after.to_string()
        } else {
            let after = after.strip_prefix("mut ").unwrap_or(after);
            after
                .chars()
                .take_while(|letter| letter.is_alphanumeric() || *letter == '_')
                .collect()
        };
        if name.is_empty() || (kind == "const" && name == "_") {
            continue;
        }
        let head = trimmed.trim_end_matches(['{', ' ']).to_string();
        found.push(Symbol { kind, name, line: index + 1, depth: indent / 4, head });
    }
    found
}

/// A program as a forum that reads Markdown wants it: between two fences that say it is
/// Rust, so that its lines and its spaces are kept as they are.
pub fn as_markdown(code: &str) -> String {
    format!("```rust\n{}\n```\n", code.trim_end_matches(['\n', '\r']))
}

/// What `rustfmt` makes of a program: the same program, written the way most Rust is
/// written. `program` is the `rustfmt` that was found, and `channel` the Rust whose
/// `rustfmt` is asked for, when that is known.
pub fn tidy(program: &Path, source: &str, channel: Option<&str>) -> Result<String, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut command = Command::new(program);
    command
        .args(["--edition", "2024", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(channel) = channel {
        command.env("RUSTUP_TOOLCHAIN", channel);
    }
    crate::runner::quiet(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| format!("rustfmt could not be started: {error}"))?;
    // It reads the whole program before it writes any of it back.
    let handed = child
        .stdin
        .take()
        .map(|mut pipe| pipe.write_all(source.as_bytes()))
        .unwrap_or(Ok(()));
    let output = child
        .wait_with_output()
        .map_err(|error| format!("rustfmt did not finish: {error}"))?;
    if let Err(error) = handed {
        return Err(format!("rustfmt did not take the sketch: {error}"));
    }
    if !output.status.success() {
        return Err(why_not_tidied(&String::from_utf8_lossy(&output.stderr)));
    }
    String::from_utf8(output.stdout).map_err(|_| "rustfmt gave back something that is not text.".to_string())
}

/// What `rustfmt` said when it gave up, in a sentence with the line in it.
pub fn why_not_tidied(said: &str) -> String {
    if said.contains("is not installed") || said.contains("component 'rustfmt'") {
        return "rustfmt is not installed with this Rust. `rustup component add rustfmt` gets it.".to_string();
    }
    let message = said
        .lines()
        .find(|line| line.starts_with("error"))
        .and_then(|line| line.split_once(": "))
        .map(|(_, message)| message.trim().to_string());
    let line = said
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("--> <stdin>:"))
        .and_then(|place| place.split(':').next())
        .and_then(|line| line.parse::<usize>().ok());
    match (message, line) {
        (Some(message), Some(line)) => format!(
            "rustfmt cannot read the sketch as it stands. Line {line}: {message}. Mend that, then format again."
        ),
        (Some(message), None) => format!("rustfmt did not format the sketch: {message}."),
        _ => "rustfmt did not format the sketch, and did not say why.".to_string(),
    }
}

/// The lines two texts have in common, as pairs of line numbers counted from zero: the
/// longest run of them there is.
fn common_lines(old: &[&str], new: &[&str]) -> Vec<(usize, usize)> {
    let (n, m) = (old.len(), new.len());
    let mut longest = vec![0u32; (n + 1) * (m + 1)];
    let at = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            longest[at(i, j)] = if old[i] == new[j] {
                longest[at(i + 1, j + 1)] + 1
            } else {
                longest[at(i + 1, j)].max(longest[at(i, j + 1)])
            };
        }
    }
    let mut pairs = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if old[i] == new[j] {
            pairs.push((i, j));
            i += 1;
            j += 1;
        } else if longest[at(i + 1, j)] >= longest[at(i, j + 1)] {
            i += 1;
        } else {
            j += 1;
        }
    }
    pairs
}

/// A program with only some of its lines tidied: of what `rustfmt` changed in the whole
/// program, the changes that lie within the lines `first` to `last` are kept, and the
/// rest of the program stays as it was written. Gives the text, and how many of its
/// lines were written anew. `rustfmt` itself can tidy only a whole program: this is how
/// a part of one is tidied without telling a lie about it.
pub fn tidied_within(old: &str, tidied: &str, first: usize, last: usize) -> (String, usize) {
    let old_lines: Vec<&str> = old.split('\n').collect();
    let new_lines: Vec<&str> = tidied.split('\n').collect();
    // What both begin and end with is common without being looked for.
    let head = old_lines
        .iter()
        .zip(&new_lines)
        .take_while(|(one, other)| one == other)
        .count();
    let tail = old_lines[head..]
        .iter()
        .rev()
        .zip(new_lines[head..].iter().rev())
        .take_while(|(one, other)| one == other)
        .count();
    let (old_mid, new_mid) = (&old_lines[head..old_lines.len() - tail], &new_lines[head..new_lines.len() - tail]);
    if old_mid.len().saturating_mul(new_mid.len()) > 4_000_000 {
        // Too much was changed to say which change belongs to which line.
        return (old.to_string(), 0);
    }
    let mut pairs: Vec<(usize, usize)> = (0..head).map(|line| (line, line)).collect();
    pairs.extend(common_lines(old_mid, new_mid).into_iter().map(|(i, j)| (head + i, head + j)));
    pairs.extend((0..tail).map(|line| (old_lines.len() - tail + line, new_lines.len() - tail + line)));
    pairs.push((old_lines.len(), new_lines.len()));
    let mut out: Vec<&str> = Vec::with_capacity(new_lines.len());
    let mut changed = 0;
    let (mut i, mut j) = (0, 0);
    for (same_old, same_new) in pairs {
        if same_old - i == same_new - j {
            // Between two lines that both have, as many lines became as many: each old
            // line has its new one, and is taken or left by itself. Counted from one,
            // the old lines are `i + 1` on.
            for step in 0..same_old - i {
                if (first..=last).contains(&(i + step + 1)) {
                    out.push(new_lines[j + step]);
                    changed += 1;
                } else {
                    out.push(old_lines[i + step]);
                }
            }
        } else {
            // Where rustfmt made more lines of fewer, or fewer of more, they cannot be
            // told apart: all of them are taken when any of them was asked for.
            let asked = if same_old > i {
                i < last && same_old >= first
            } else {
                i + 1 >= first && i <= last
            };
            if asked {
                out.extend(&new_lines[j..same_new]);
                changed += (same_old - i).max(same_new - j);
            } else {
                out.extend(&old_lines[i..same_old]);
            }
        }
        if same_old < old_lines.len() {
            out.push(old_lines[same_old]);
        }
        i = same_old + 1;
        j = same_new + 1;
    }
    (out.join("\n"), changed)
}

/// The day and the time on this computer, as its owner reads them: year, month, day,
/// hour, minute, second.
pub fn local_now() -> [u16; 6] {
    let (now, _) = local_moment();
    now
}

/// The time of day as a clock with thousandths of a second shows it: `14:03:27.512`.
pub fn local_clock() -> String {
    let ([_, _, _, hour, minute, second], thousandths) = local_moment();
    format!("{hour:02}:{minute:02}:{second:02}.{thousandths:03}")
}

/// `local_now`, and the thousandths of the second.
#[cfg(windows)]
fn local_moment() -> ([u16; 6], u16) {
    /// `SYSTEMTIME`, field for field.
    #[repr(C)]
    #[derive(Default)]
    struct Moment {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(moment: *mut Moment);
    }
    let mut moment = Moment::default();
    // Windows writes the eight numbers into what it is handed, and nothing else.
    unsafe { GetLocalTime(&mut moment) };
    let _ = moment.day_of_week;
    ([moment.year, moment.month, moment.day, moment.hour, moment.minute, moment.second], moment.milliseconds)
}

#[cfg(not(windows))]
fn local_moment() -> ([u16; 6], u16) {
    // Counted from the time the whole world shares, where the computer's own is not asked.
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let seconds = since.as_secs();
    let days = (seconds / 86_400) as i64;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let of_day = seconds % 86_400;
    let day = [year as u16, month as u16, day as u16, (of_day / 3600) as u16, (of_day % 3600 / 60) as u16, (of_day % 60) as u16];
    (day, since.subsec_millis() as u16)
}

/// The sum that tells whether a file came through whole, as a ZIP file keeps it.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut sum = 0xFFFF_FFFFu32;
    for byte in bytes {
        sum ^= u32::from(*byte);
        for _ in 0..8 {
            sum = if sum & 1 == 1 { (sum >> 1) ^ 0xEDB8_8320 } else { sum >> 1 };
        }
    }
    !sum
}

/// Several files as one ZIP file, which every computer opens. The files are put in as
/// they are, not pressed smaller: a sketch is a few thousand letters. Each has a name
/// with `/` between its folders, and `now` is the day and time they are marked with.
pub fn zip(files: &[(String, Vec<u8>)], now: [u16; 6]) -> Vec<u8> {
    let [year, month, day, hour, minute, second] = now;
    let time = (hour << 11) | (minute << 5) | (second / 2);
    let date = (year.saturating_sub(1980) << 9) | (month << 5) | day;
    let mut out: Vec<u8> = Vec::new();
    let mut list: Vec<u8> = Vec::new();
    for (name, bytes) in files {
        let sum = crc32(bytes);
        let size = bytes.len() as u32;
        let at = out.len() as u32;
        // What every entry says of itself, once before its bytes and once in the list
        // at the end: made for version 2.0, its name in UTF-8, stored as it is.
        let mut about: Vec<u8> = Vec::new();
        for field in [20u16, 0x0800, 0, time, date] {
            about.extend(field.to_le_bytes());
        }
        for field in [sum, size, size] {
            about.extend(field.to_le_bytes());
        }
        about.extend((name.len() as u16).to_le_bytes());
        about.extend(0u16.to_le_bytes());
        out.extend(0x0403_4B50u32.to_le_bytes());
        out.extend(&about);
        out.extend(name.as_bytes());
        out.extend(bytes);
        list.extend(0x0201_4B50u32.to_le_bytes());
        list.extend(20u16.to_le_bytes());
        list.extend(&about);
        // No comment, on the first disk, a file like any other.
        list.extend([0u8; 2 + 2 + 2 + 4]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let list_at = out.len() as u32;
    let count = files.len() as u16;
    out.extend(&list);
    out.extend(0x0605_4B50u32.to_le_bytes());
    out.extend([0u8; 4]);
    out.extend(count.to_le_bytes());
    out.extend(count.to_le_bytes());
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(list_at.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKETCH: &str = "//! Counts the presses of `count`.\n#![no_std]\nconst PAUSE: u32 = 500;\n\n/// Waits.\nfn wait(count: u32) -> u32 {\n    // the count is doubled\n    let twice = count * 2;\n    twice\n}\n\nfn main() {\n    let mut count = 0;\n    loop {\n        count += 1;\n        println!(\"count is {count}, not {{count}}: {count:?}\");\n        let letter = 'c';\n        wait(count);\n    }\n}\n";

    #[test]
    fn every_byte_of_a_program_is_in_one_piece_and_the_pieces_are_told_apart() {
        let source = "let a = \"one // two\"; // three \"four\"\nlet b = r#\"five \"six\"\"#; /* seven /* eight */ nine */ let c = 'x'; let d: &'static str = b\"ten\"; let e = '\\n';";
        let found = regions(source);
        assert_eq!(found.first().unwrap().0, 0);
        assert_eq!(found.last().unwrap().1, source.len());
        for pair in found.windows(2) {
            assert_eq!(pair[0].1, pair[1].0);
        }
        let of = |region: Region| -> Vec<&str> {
            found.iter().filter(|piece| piece.2 == region).map(|piece| &source[piece.0..piece.1]).collect()
        };
        assert_eq!(of(Region::Text), ["\"one // two\"", "r#\"five \"six\"\"#", "b\"ten\""]);
        assert_eq!(of(Region::Comment), ["// three \"four\"", "/* seven /* eight */ nine */"]);
        assert_eq!(of(Region::Letter), ["'x'", "'\\n'"]);
        assert!(of(Region::Code).iter().any(|code| code.contains("&'static str")));
    }

    #[test]
    fn a_line_is_found_again_after_the_text_around_it_was_edited() {
        let before = "one\ntwo\nthree\nfour\n";
        for (after, places) in [
            (before, [Some(1), Some(2), Some(3), Some(4)]),
            // Two lines put in, one taken out, one changed.
            ("one\nnew\nnew\ntwo\nthree\nfour\n", [Some(1), Some(4), Some(5), Some(6)]),
            ("one\nthree\nfour\n", [Some(1), None, Some(2), Some(3)]),
            ("one\ntwo\nTHREE\nfour\n", [Some(1), Some(2), None, Some(4)]),
            ("", [None, None, None, None]),
        ] {
            let moved = Moved::between(before, after);
            assert_eq!([1, 2, 3, 4].map(|line| moved.line(line)), places, "{after:?}");
        }
        // Of two alike it does not matter which was put in.
        let moved = Moved::between("a\na\n", "a\na\na\n");
        assert_eq!((moved.line(1), moved.line(2), moved.line(3)), (Some(1), Some(2), None));
    }

    #[test]
    fn lines_are_made_into_comments_and_back() {
        let source = "fn main() {\n    let a = 1;\n\n    let b = 2;\n}\n";
        let from = source.find("let a").unwrap();
        let to = source.find("let b").unwrap() + 3;
        let off = toggle_comment(source, from, to);
        assert_eq!(off.text, "fn main() {\n    // let a = 1;\n\n    // let b = 2;\n}\n");
        assert_eq!((off.count, off.what), (2, "into a comment"));
        // What is selected afterwards is the lines themselves, so that doing it again
        // takes them back.
        let back = toggle_comment(&off.text, off.from, off.to);
        assert_eq!(back.text, source);
        assert_eq!((back.count, back.what), (2, "back into code"));
        // Lines that stand at different depths get their marks in one column.
        let deep = "    if a {\n        b();\n    }\n";
        assert_eq!(toggle_comment(deep, 0, deep.len()).text, "    // if a {\n    //     b();\n    // }\n");
        // One line that is a comment among lines that are not: all are switched off.
        let mixed = "a();\n// b();\n";
        assert_eq!(toggle_comment(mixed, 0, mixed.len()).text, "// a();\n// // b();\n");
    }

    #[test]
    fn a_cursor_alone_switches_its_own_line_and_stays_on_its_letter() {
        let source = "    led.toggle();\n    wait();\n";
        let at = source.find("toggle").unwrap();
        let off = toggle_comment(source, at, at);
        assert_eq!(off.text, "    // led.toggle();\n    wait();\n");
        assert_eq!((off.from, off.to), (at + 3, at + 3));
        assert_eq!(&off.text[off.from..off.from + 6], "toggle");
        let back = toggle_comment(&off.text, off.from, off.to);
        assert_eq!(back.text, source);
        assert_eq!(&back.text[back.from..back.from + 6], "toggle");
        // What a comment says to a reader is not code that was switched off.
        let said = "/// Waits.\nfn wait() {}\n";
        let off = toggle_comment(said, 0, 0);
        assert_eq!(off.text, "// /// Waits.\nfn wait() {}\n");
        assert_eq!(toggle_comment(&off.text, 0, 0).text, said);
        // A selection that ends where a line begins does not touch that line.
        let two = "a();\nb();\n";
        assert_eq!(toggle_comment(two, 0, 5).text, "// a();\nb();\n");
        // An empty line alone gets the mark, to be written after.
        assert_eq!(toggle_comment("a();\n\nb();\n", 5, 5).text, "a();\n// \nb();\n");
    }

    #[test]
    fn lines_with_a_carriage_return_keep_it() {
        let source = "a();\r\nb();\r\n";
        let off = toggle_comment(source, 0, source.len());
        assert_eq!(off.text, "// a();\r\n// b();\r\n");
        assert_eq!(toggle_comment(&off.text, off.from, off.to).text, source);
    }

    #[test]
    fn lines_move_in_and_out_by_four_spaces() {
        let source = "fn main() {\nlet a = 1;\n\n  let b = 2;\n}\n";
        let from = source.find("let a").unwrap();
        let to = source.find("let b").unwrap();
        let moved = indent(source, from, to, true);
        assert_eq!(moved.text, "fn main() {\n    let a = 1;\n\n      let b = 2;\n}\n");
        assert_eq!(moved.count, 2);
        let back = indent(&moved.text, moved.from, moved.to, false);
        assert_eq!(back.text, source);
        // A line with two spaces gives up its two, and one with none stays.
        let out = indent(source, from, to + 2, false);
        assert_eq!(out.text, "fn main() {\nlet a = 1;\n\nlet b = 2;\n}\n");
        assert_eq!(out.count, 1);
    }

    #[test]
    fn a_text_is_found_everywhere_it_stands() {
        let source = "let led = Led::new();\nmisled(led);\n// LED\n";
        assert_eq!(find_all(source, "led", true, false).len(), 3);
        assert_eq!(find_all(source, "led", false, false).len(), 5);
        assert_eq!(find_all(source, "led", true, true).len(), 2);
        assert_eq!(find_all(source, "led", false, true).len(), 4);
        assert!(find_all(source, "", true, false).is_empty());
        assert!(find_all(source, "servo", true, false).is_empty());
        // One after the other, none over another.
        assert_eq!(find_all("aaaa", "aa", true, false), [(0, 2), (2, 4)]);
        let places = find_all(source, "led", true, true);
        assert_eq!(replace_all(source, &places, "light"), "let light = Led::new();\nmisled(light);\n// LED\n");
    }

    #[test]
    fn a_name_is_found_where_it_is_the_name_and_not_where_it_is_only_said() {
        let whole = (0, SKETCH.len());
        let code = occurrences(SKETCH, "count", whole, false);
        let said: Vec<&str> = code
            .iter()
            .map(|(from, _)| SKETCH[..*from].rsplit('\n').next().unwrap().trim())
            .collect();
        // In the comment at the top it stands between backticks, and counts. In "the
        // count is doubled" it is only spoken of, and in `{{count}}` the string writes
        // the brackets themselves.
        assert_eq!(code.len(), 8, "{said:?}");
        assert_eq!(occurrences(SKETCH, "count", whole, true).len(), 11);
        let renamed = replace_all(SKETCH, &code, "presses");
        assert!(renamed.contains("//! Counts the presses of `presses`."));
        assert!(renamed.contains("// the count is doubled"));
        assert!(renamed.contains("\"count is {presses}, not {{count}}: {presses:?}\""));
        assert!(renamed.contains("fn wait(presses: u32)"));
        // The letter 'c' is no place for a name, and `twice` is not `twice_as`.
        assert_eq!(occurrences(SKETCH, "c", whole, true).len(), 0);
    }

    #[test]
    fn a_name_can_be_changed_within_the_function_it_was_made_in() {
        let inside = SKETCH.find("let twice").unwrap();
        let (from, to, name) = enclosing_fn(SKETCH, inside).unwrap();
        assert_eq!(name, "wait");
        assert!(SKETCH[from..to].starts_with("fn wait(count: u32)") && SKETCH[from..to].ends_with("twice\n}"));
        // What it is handed is within it: the brackets come after its `fn`.
        assert_eq!(occurrences(SKETCH, "count", (from, to), false).len(), 2);
        let in_main = SKETCH.find("count += 1").unwrap();
        let (from, to, name) = enclosing_fn(SKETCH, in_main).unwrap();
        assert_eq!(name, "main");
        assert_eq!(occurrences(SKETCH, "count", (from, to), false).len(), 5);
        // Outside every function there is none.
        assert!(enclosing_fn(SKETCH, SKETCH.find("const PAUSE").unwrap()).is_none());
        // A function inside a part is found, and not the part.
        let part = "struct Blinker;\nimpl Blinker {\n    fn on(&mut self) {\n        let x = 1;\n    }\n    fn off(&mut self) {}\n}\n";
        assert_eq!(enclosing_fn(part, part.find("let x").unwrap()).unwrap().2, "on");
        // A function that is only named, and has no body, is none to be in.
        let named = "trait Show {\n    fn show(&self);\n}\nfn main() {\n    let y = 2;\n}\n";
        assert_eq!(enclosing_fn(named, named.find("let y").unwrap()).unwrap().2, "main");
    }

    #[test]
    fn what_cannot_be_a_name_says_why() {
        for good in ["count", "_count", "count_2", "Blinker", "PAUSE"] {
            assert_eq!(not_a_name(good), None, "{good}");
        }
        assert!(not_a_name("").unwrap().contains("at least one letter"));
        assert!(not_a_name("2count").unwrap().contains("digit"));
        assert!(not_a_name("my count").unwrap().contains("no spaces"));
        assert!(not_a_name("count-2").unwrap().contains("`-`"));
        assert!(not_a_name("loop").unwrap().contains("keeps for itself"));
        assert!(not_a_name("u32").unwrap().contains("kind of value"));
        assert!(not_a_name("_").is_some());
        assert!(is_keyword("fn") && !is_keyword("main"));
    }

    #[test]
    fn the_parts_of_a_sketch_are_listed_in_order() {
        let source = "//! fn not_this() in a comment\n#![no_std]\nuse liyab::prelude::*;\n\nconst PAUSE: u32 = 500;\nstatic mut COUNT: u32 = 0;\n\npub struct Blinker {\n    fast: bool,\n}\n\nimpl Blinker {\n    pub fn new() -> Blinker {\n        Blinker { fast: false }\n    }\n    pub(crate) async fn run(&mut self) {}\n}\n\nenum Mode { Slow, Fast }\ntype Count = u32;\nconst fn twice(x: u32) -> u32 { x * 2 }\nlet s = \"\nfn inside_a_string() {}\n\";\n#[main]\nfn main() -> ! {\n    loop {}\n}\n";
        let found = symbols(source);
        let listed: Vec<String> = found.iter().map(|symbol| format!("{} {}", symbol.kind, symbol.name)).collect();
        assert_eq!(
            listed,
            [
                "const PAUSE", "static COUNT", "struct Blinker", "impl Blinker", "fn new", "fn run",
                "enum Mode", "type Count", "fn twice", "fn main"
            ]
        );
        let new = found.iter().find(|symbol| symbol.name == "new").unwrap();
        assert_eq!((new.line, new.depth), (13, 1));
        assert_eq!(new.head, "pub fn new() -> Blinker");
        assert_eq!(found.last().unwrap().line, 26);
    }

    #[test]
    fn a_program_goes_between_two_fences_for_a_forum() {
        assert_eq!(as_markdown("fn main() {}\n\n"), "```rust\nfn main() {}\n```\n");
        assert_eq!(as_markdown("let a = 1;"), "```rust\nlet a = 1;\n```\n");
    }

    #[test]
    fn what_rustfmt_says_when_it_gives_up_is_put_in_a_sentence() {
        let said = "error: this file contains an unclosed delimiter\n --> <stdin>:3:3\n  |\n1 | fn main( {\n";
        assert_eq!(
            why_not_tidied(said),
            "rustfmt cannot read the sketch as it stands. Line 3: this file contains an unclosed delimiter. Mend that, then format again."
        );
        assert!(why_not_tidied("error: 'rustfmt.exe' is not installed for the toolchain 'esp'").contains("rustup component add rustfmt"));
        assert!(why_not_tidied("").contains("did not say why"));
    }

    #[test]
    fn only_the_lines_that_were_asked_for_are_tidied() {
        let old = "fn main(){\nlet a=1;\n    let b = 2;\nlet c=3;\n}\n";
        let tidied = "fn main() {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n}\n";
        // All of it.
        assert_eq!(tidied_within(old, tidied, 1, 5), (tidied.to_string(), 3));
        // Line 2 alone: the head of the function and line 4 stay as they were written.
        let (text, changed) = tidied_within(old, tidied, 2, 2);
        assert_eq!(text, "fn main(){\n    let a = 1;\n    let b = 2;\nlet c=3;\n}\n");
        assert_eq!(changed, 1);
        // Lines that are tidy already: nothing is changed.
        assert_eq!(tidied_within(old, tidied, 3, 3), (old.to_string(), 0));
        // Where rustfmt makes several lines of one, they come with the line they were.
        let long = "fn main() {\n    if a { b(); }\n    c();\n}\n";
        let wide = "fn main() {\n    if a {\n        b();\n    }\n    c();\n}\n";
        assert_eq!(tidied_within(long, wide, 2, 2), (wide.to_string(), 3));
        assert_eq!(tidied_within(long, wide, 3, 3).1, 0);
    }

    #[test]
    fn the_sum_of_a_file_is_the_one_every_zip_program_counts() {
        // The value every description of the sum gives for these nine digits.
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn several_files_become_one_zip_file() {
        let files = vec![
            ("blink/blink.rs".to_string(), b"fn main() {}\n".to_vec()),
            ("blink/project/Cargo.toml".to_string(), b"[package]\n".to_vec()),
        ];
        let packed = zip(&files, [2026, 12, 15, 3, 4, 58]);
        // It begins with a file and ends with the list of them.
        assert_eq!(&packed[..4], [0x50, 0x4B, 0x03, 0x04]);
        let end = packed.len() - 22;
        assert_eq!(&packed[end..end + 4], [0x50, 0x4B, 0x05, 0x06]);
        assert_eq!(u16::from_le_bytes([packed[end + 10], packed[end + 11]]), 2);
        let list_at = u32::from_le_bytes(packed[end + 16..end + 20].try_into().unwrap()) as usize;
        assert_eq!(&packed[list_at..list_at + 4], [0x50, 0x4B, 0x01, 0x02]);
        // The first file: its sum, its size twice, its name, and then its bytes as they are.
        assert_eq!(u32::from_le_bytes(packed[14..18].try_into().unwrap()), crc32(b"fn main() {}\n"));
        assert_eq!(u32::from_le_bytes(packed[18..22].try_into().unwrap()), 13);
        assert_eq!(&packed[30..44], b"blink/blink.rs");
        assert_eq!(&packed[44..57], b"fn main() {}\n");
        // 15 December 2026, 03:04:58, as a ZIP file writes a day and a time.
        assert_eq!(u16::from_le_bytes([packed[12], packed[13]]), (46 << 9) | (12 << 5) | 15);
        assert_eq!(u16::from_le_bytes([packed[10], packed[11]]), (3 << 11) | (4 << 5) | 29);
    }

    #[test]
    fn the_clock_of_this_computer_gives_a_day_that_can_be() {
        let [year, month, day, hour, minute, second] = local_now();
        assert!(year >= 2024 && (1..=12).contains(&month) && (1..=31).contains(&day));
        assert!(hour < 24 && minute < 60 && second < 61);
    }

    #[test]
    fn a_place_that_is_none_is_settled_to_the_one_before_it() {
        // `ñ` is two bytes and the flame is four.
        let text = "a\u{f1}b\u{1f525}c";
        assert_eq!(text.len(), 9);
        let settled_all: Vec<usize> = (0..=12).map(|byte| settled(text, byte)).collect();
        assert_eq!(settled_all, [0, 1, 1, 3, 4, 4, 4, 4, 8, 9, 9, 9, 9]);
        for byte in 0..=12 {
            let at = settled(text, byte);
            // What it gives can be cut at, both ways.
            let _ = (&text[..at], &text[at..]);
        }
        assert_eq!(settled("", 0), 0);
        assert_eq!(settled("", 7), 0);
    }
}
