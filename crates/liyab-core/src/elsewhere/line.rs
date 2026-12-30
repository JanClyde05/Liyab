//! Reads a line the way Arduino, C or Python writes it, and writes it anew.
//!
//! It is no compiler and does not have to be one. It knows the few dozen things people bring
//! with them from those languages, and leaves everything else in the line as it stands. Where
//! a line cannot be written anew without knowing more, it gives the words about it and no
//! line: a wrong line that goes in with one press is worse than none.
//!
//! The way of a line: [`in_parts`] cuts off the remark, [`pieces_of`] cuts the code into
//! pieces, [`Reading::statements`] takes one statement after another, and
//! [`Reading::expression`] writes what stands inside them.

use super::*;

/// Longer lines than this are not read.
const LONGEST: usize = 400;

/// A line that would become longer than this is not offered: nobody could check it at a
/// glance on its card.
const SHOWN: usize = 120;

/// What was read in a line of another language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// What to say about it: of the thing that keeps the line from being written anew, or of
    /// the first strange thing in it.
    pub help: Help,
    /// The line as it is written here, set in as it was. An empty text means that the line is
    /// not needed. Nothing when it cannot be written without knowing more.
    pub line: Option<String>,
    /// Whether the line is strange by its shape, and not only by a name in it. A compiler that
    /// finds an unexpected sign in such a line has stumbled over the other language.
    pub shape: bool,
    /// The strange names in it, each as it stands and by its first part: `Serial.begin` and
    /// `Serial`.
    pub names: Vec<String>,
}

/// What is known of the sketch a line stands in.
#[derive(Clone, Debug, Default)]
pub struct Known {
    text: String,
    /// The names the sketch makes itself. In a sketch that has an `fn delay`, `delay` is no
    /// word of Arduino.
    own: HashSet<String>,
    /// For each line, whether it stands outside every function.
    outside: Vec<bool>,
    /// The files that lay beside the sketch when it was built, by their names in that folder.
    files: Vec<String>,
}

impl Known {
    pub fn of(sketch: &str) -> Known {
        let mut own = HashSet::new();
        let mut outside = Vec::new();
        let mut open = 0usize;
        for line in sketch.lines() {
            outside.push(open == 0);
            let Some(pieces) = in_parts(line).and_then(|parts| pieces_of(parts.code)) else {
                continue;
            };
            for (at, piece) in pieces.iter().enumerate() {
                if piece.is("{") {
                    open += 1;
                } else if piece.is("}") {
                    open = open.saturating_sub(1);
                }
                if is_made(&pieces[..=at], pieces.get(at + 1)) {
                    own.insert(piece.text.clone());
                }
            }
        }
        Known {
            text: sketch.to_string(),
            own,
            outside,
            files: Vec::new(),
        }
    }

    /// The same, with the files that lie beside the sketch.
    pub fn with_files(self, files: Vec<String>) -> Known {
        Known { files, ..self }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// The files beside the sketch. None are named where nobody said which there are.
    pub fn files(&self) -> &[String] {
        &self.files
    }

    /// Whether the sketch makes this name itself.
    pub fn makes(&self, name: &str) -> bool {
        self.own.contains(name)
    }

    /// A line, counted from one.
    pub fn line(&self, number: usize) -> Option<&str> {
        self.text.lines().nth(number.checked_sub(1)?)
    }

    /// Whether a line, counted from one, stands outside every function.
    pub fn outside(&self, number: usize) -> Option<bool> {
        self.outside.get(number.checked_sub(1)?).copied()
    }
}

/// Whether the last of these is a name that is being made: `let x`, `fn blink`, `int count`.
///
/// In `const int led` it is `led`. `&mut Light` and `&'static str` lend something that is there,
/// and `*const u8` only points at it. In `let Some(line)` the `Some` is there already: what stands
/// behind a name says so.
fn is_made(pieces: &[Piece], behind: Option<&Piece>) -> bool {
    /// What stands before a name that is being made.
    const MAKES: [&str; 26] = [
        "fn", "let", "mut", "const", "static", "struct", "enum", "mod", "type", "trait", "define", "int", "long",
        "short", "unsigned", "float", "double", "bool", "boolean", "char", "byte", "void", "String", "uint8_t",
        "uint16_t", "uint32_t",
    ];
    /// What stands before a `mut` that belongs to a new name: `let mut x`, `Some(mut x)`.
    const BEFORE_MUT: [&str; 8] = ["let", "static", "ref", "(", ",", "|", "[", "{"];
    let [before @ .., word, name] = pieces else {
        return false;
    };
    let is_maker = |piece: &Piece| piece.sort == Sort::Name && MAKES.contains(&piece.text.as_str());
    if name.sort != Sort::Name || !is_maker(word) || is_maker(name) {
        return false;
    }
    match (word.text.as_str(), before) {
        ("mut", [.., life, _]) if life.is("'") => false,
        ("mut", [.., before]) => BEFORE_MUT.contains(&before.text.as_str()),
        ("mut", []) => false,
        ("static", [.., before]) => !before.is("'"),
        ("const", [.., before]) => !before.is("*"),
        ("let", _) => !behind.is_some_and(|next| next.is("(") || next.is("{")),
        _ => true,
    }
}

/// Reads a line. `number` says which line of the sketch it is, counted from one, and is zero
/// for a line that stands in none.
///
/// Nothing when the line has nothing of another language in it.
pub fn read(line: &str, known: &Known, number: usize) -> Option<Said> {
    let line = line.trim_end();
    if line.len() > LONGEST {
        return None;
    }
    let parts = in_parts(line)?;
    if parts.code.starts_with("#[") || parts.code.starts_with("#!") {
        return None;
    }
    let mut reading = Reading {
        known,
        outside: known.outside(number).unwrap_or(parts.set_in.is_empty()),
        helps: Vec::new(),
        stuck: None,
        shape: false,
        names: Vec::new(),
        doubt: false,
        fields: false,
    };
    if parts.strange {
        reading.shaped(REMARK);
    }
    let code = if parts.code.starts_with('#') {
        reading.directive(parts.code)?
    } else {
        reading.statements(&pieces_of(parts.code)?)
    };
    let help = reading.stuck.or_else(|| reading.helps.first().copied())?;
    let anew = if !code.is_empty() {
        format!("{}{code}{}", parts.set_in, parts.remark)
    } else if parts.code.is_empty() {
        format!("{}{}", parts.set_in, parts.remark.trim_start())
    } else {
        // What the remark said went with the line it spoke of.
        String::new()
    };
    let offered =
        reading.stuck.is_none() && !reading.doubt && in_balance(&code) && anew.chars().count() <= SHOWN && anew != line;
    Some(Said {
        help,
        line: offered.then_some(anew),
        shape: reading.shape,
        names: reading.names,
    })
}

/// The name of the thing the board hands out for a pin that another language knows by a number
/// with a name: `led` for `ledPin` or `LED_PIN`, `button_2` for `buttonPin2`.
///
/// Nothing for a name that says nothing about what hangs on the pin, such as `pin` or `i`.
pub fn handle_of(name: &str) -> Option<String> {
    let mut words: Vec<String> = Vec::new();
    let mut last = ' ';
    for letter in name.chars() {
        let begins = letter.is_ascii_uppercase() && !last.is_ascii_uppercase()
            || letter.is_ascii_digit() != last.is_ascii_digit()
            || last == '_'
            || words.is_empty();
        if letter != '_' {
            if begins {
                words.push(String::new());
            }
            if let Some(word) = words.last_mut() {
                word.push(letter.to_ascii_lowercase());
            }
        }
        last = letter;
    }
    let of_the_pin = |word: &String| word == "pin" || word == "pins" || word == "gpio";
    let telling: Vec<String> = words.iter().filter(|word| !of_the_pin(word)).cloned().collect();
    let handle = telling.join("_");
    let short = telling.iter().all(|word| word.len() < 2);
    if short && words.iter().any(of_the_pin) && !telling.is_empty() {
        // `PIN_A`, `pin5`: the word is needed to say what the letter or the number is.
        return Some(format!("pin_{handle}"));
    }
    if short || handle.is_empty() {
        return None;
    }
    if handle == name || handle == "board" || is_a_word_of_rust(&handle) {
        return Some(format!("{handle}_pin"));
    }
    Some(handle)
}

// ------------------------------------------------------------------------ a line in parts

struct Parts<'a> {
    /// The spaces before the code.
    set_in: &'a str,
    code: &'a str,
    /// The remark behind the code, with the spaces before it, as Rust writes one.
    remark: String,
    /// Whether the remark was written with `#`.
    strange: bool,
}

/// Cuts a line into its parts. Nothing when a remark stands in the middle of the code.
fn in_parts(line: &str) -> Option<Parts<'_>> {
    let (set_in, rest) = line.split_at(line.len() - line.trim_start().len());
    let letters: Vec<(usize, char)> = rest.char_indices().collect();
    let only: Vec<char> = letters.iter().map(|(_, letter)| *letter).collect();
    let mut at = 0;
    while at < only.len() {
        if opens_a_text(&only, at) {
            match end_of_text(&only, at) {
                Some(end) => at = end,
                None => break,
            }
            continue;
        }
        let place = letters[at].0;
        let from_here = &rest[place..];
        let after_a_gap = at == 0 || only[at - 1].is_whitespace();
        let (remark, strange) = if from_here.starts_with("//") {
            (from_here.to_string(), false)
        } else if let Some(inside) = from_here.strip_prefix("/*") {
            let (_, behind) = inside.split_once("*/")?;
            if !behind.trim().is_empty() {
                return None;
            }
            (from_here.trim_end().to_string(), false)
        } else if after_a_gap && is_a_remark_of_python(from_here, at == 0) {
            let words = from_here.trim_start_matches('#').trim();
            (format!("// {words}").trim_end().to_string(), true)
        } else if from_here.starts_with("-- ") && is_behind_code(&rest[..place]) {
            // As in Lua and SQL.
            (format!("// {}", from_here[3..].trim()), true)
        } else {
            at += 1;
            continue;
        };
        let code = rest[..place].trim_end();
        return Some(Parts {
            set_in,
            code,
            remark: format!("{}{remark}", &rest[code.len()..place]),
            strange,
        });
    }
    Some(Parts {
        set_in,
        code: rest,
        remark: String::new(),
        strange: false,
    })
}

/// Whether a line, or a whole piece of code, ends here, so that what follows can only be a remark.
fn is_behind_code(before: &str) -> bool {
    let before = before.trim_end();
    before.is_empty() || before.ends_with([';', '{', '}'])
}

/// Whether a `#` begins a remark of Python here, and neither a mark of Rust such as
/// `#[entry]` nor a line for C's preprocessor.
fn is_a_remark_of_python(from_here: &str, first: bool) -> bool {
    let Some(behind) = from_here.strip_prefix('#') else {
        return false;
    };
    if behind.starts_with('[') || behind.starts_with('!') {
        return false;
    }
    let word: String = behind.chars().take_while(char::is_ascii_alphabetic).collect();
    if !first || !DIRECTIVES.contains(&word.as_str()) {
        return true;
    }
    // `#if the button is pressed` is a remark, `#if DEBUG` is not.
    let mut words = behind.split_whitespace().skip(1);
    let plain = |word: Option<&str>| word.is_some_and(|word| word.chars().all(|letter| letter.is_ascii_lowercase()));
    matches!(word.as_str(), "if" | "else") && plain(words.next()) && plain(words.next())
}

const DIRECTIVES: [&str; 11] = [
    "include", "define", "if", "ifdef", "ifndef", "else", "elif", "endif", "pragma", "undef", "error",
];

// ------------------------------------------------------------------------------- pieces

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    /// A name or a word. A macro has its `!` in it: `println!`.
    Name,
    Number,
    Text,
    Sign,
    /// Written anew, and one thing: a call, or something in brackets.
    Done,
    /// Written anew, and in need of brackets beside another sign: `count as i32`.
    Loose,
    /// The level of a pin, which is `true` or `false`: `button.is_high()`.
    Level,
    /// Two texts that are the same. C asks for it with `strcmp(a, b) == 0`.
    Alike,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Piece {
    sort: Sort,
    text: String,
    /// Whether a space stands before it.
    gap: bool,
}

impl Piece {
    fn new(sort: Sort, text: impl Into<String>, gap: bool) -> Piece {
        Piece {
            sort,
            text: text.into(),
            gap,
        }
    }

    fn is(&self, sign: &str) -> bool {
        self.sort == Sort::Sign && self.text == sign
    }

    fn is_one_of(&self, signs: &[&str]) -> bool {
        self.sort == Sort::Sign && signs.contains(&self.text.as_str())
    }

    fn named(&self, name: &str) -> bool {
        self.sort == Sort::Name && self.text == name
    }

    fn opens(&self) -> bool {
        self.is_one_of(&["(", "[", "{"])
    }

    fn closes(&self) -> bool {
        self.is_one_of(&[")", "]", "}"])
    }

    /// Something in brackets, already written anew.
    fn in_brackets(&self) -> bool {
        self.sort == Sort::Done && self.text.starts_with(['(', '[', '{'])
    }

    /// Whether a value can end here, so that a bracket right behind it belongs to it.
    fn ends_a_value(&self) -> bool {
        match self.sort {
            Sort::Sign => self.closes(),
            Sort::Name => !is_a_word_of_rust(&self.text),
            _ => true,
        }
    }
}

/// The signs of more than one letter, the longest first.
const SIGNS: [&str; 28] = [
    "<<=", ">>=", "..=", "...", "==", "!=", "<=", ">=", "&&", "||", "<<", ">>", "->", "=>", "::", "++", "--", "+=",
    "-=", "*=", "/=", "%=", "&=", "|=", "^=", "..", "**", ":=",
];

/// The words of Rust, and the ones it keeps for itself.
fn is_a_word_of_rust(name: &str) -> bool {
    const WORDS: [&str; 51] = [
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn",
        "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self",
        "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "abstract",
        "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
    ];
    WORDS.contains(&name)
}

/// Whether a text begins here. A `'` also begins a lifetime (`&'static str`) and a name for a
/// loop (`'outer:`), and those have no second one behind them.
fn opens_a_text(letters: &[char], at: usize) -> bool {
    match letters.get(at) {
        Some('"') => true,
        Some('\'') => {
            let before = at.checked_sub(1).map(|at| letters[at]);
            !matches!(before, Some('&' | '<')) && end_of_text(letters, at).is_some()
        }
        _ => false,
    }
}

/// Where the text that begins here is over.
fn end_of_text(letters: &[char], from: usize) -> Option<usize> {
    let mark = *letters.get(from)?;
    let mut at = from + 1;
    while at < letters.len() {
        if letters[at] == '\\' {
            at += 2;
            continue;
        }
        if letters[at] == mark {
            return Some(at + 1);
        }
        at += 1;
    }
    None
}

fn end_of_number(letters: &[char], from: usize) -> usize {
    let is = |at: usize, test: fn(&char) -> bool| letters.get(at).is_some_and(test);
    let hex = is(from, |letter| *letter == '0') && is(from + 1, |letter| matches!(letter, 'x' | 'X'));
    let mut point = false;
    let mut at = from;
    while let Some(letter) = letters.get(at) {
        if letter.is_ascii_alphanumeric() || *letter == '_' {
            at += 1;
            let power = !hex && matches!(letter, 'e' | 'E');
            if power && is(at, |sign| matches!(sign, '+' | '-')) && is(at + 1, char::is_ascii_digit) {
                at += 1;
            }
            continue;
        }
        // `3.3` and `3.`, but neither `0..10` nor `3.max(x)`.
        let goes_on = is(at + 1, |next| next.is_alphabetic() || matches!(next, '_' | '.'));
        if *letter == '.' && !point && !hex && !goes_on {
            point = true;
            at += 1;
            continue;
        }
        break;
    }
    at
}

/// The code in pieces. Nothing when a text in it is not closed.
fn pieces_of(code: &str) -> Option<Vec<Piece>> {
    let letters: Vec<char> = code.chars().collect();
    let mut pieces: Vec<Piece> = Vec::new();
    let mut gap = false;
    let mut at = 0;
    while at < letters.len() {
        let letter = letters[at];
        if letter.is_whitespace() {
            gap = true;
            at += 1;
            continue;
        }
        let from = at;
        let digit_next = letters.get(at + 1).is_some_and(char::is_ascii_digit);
        let behind_a_value = !gap && pieces.last().is_some_and(Piece::ends_a_value);
        let sort = if opens_a_text(&letters, at) {
            at = end_of_text(&letters, at)?;
            Sort::Text
        } else if letter == '"' {
            return None;
        } else if letter.is_alphabetic() || letter == '_' {
            while at < letters.len() && (letters[at].is_alphanumeric() || letters[at] == '_') {
                at += 1;
            }
            let prefix = at == from + 1 && matches!(letter, 'f' | 'F' | 'b' | 'r');
            if prefix && opens_a_text(&letters, at) {
                at = end_of_text(&letters, at)?;
                Sort::Text
            } else {
                let calls = matches!(letters.get(at + 1), Some('(' | '[' | '{'));
                if letters.get(at) == Some(&'!') && calls {
                    at += 1;
                }
                Sort::Name
            }
        } else if letter.is_ascii_digit() || letter == '.' && digit_next && !behind_a_value {
            at = end_of_number(&letters, at).max(at + 1);
            Sort::Number
        } else {
            let sign = SIGNS.iter().find(|sign| {
                sign.chars()
                    .enumerate()
                    .all(|(step, mark)| letters.get(at + step) == Some(&mark))
            });
            at += sign.map_or(1, |sign| sign.len());
            Sort::Sign
        };
        pieces.push(Piece::new(sort, letters[from..at].iter().collect::<String>(), gap));
        gap = false;
    }
    Some(pieces)
}

fn joined(pieces: &[Piece]) -> String {
    let mut text = String::new();
    for (index, piece) in pieces.iter().enumerate() {
        if piece.gap && index > 0 {
            text.push(' ');
        }
        text.push_str(&piece.text);
    }
    text
}

/// Where the bracket that opens here is closed.
fn partner(pieces: &[Piece], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (at, piece) in pieces.iter().enumerate().skip(open) {
        if piece.opens() {
            depth += 1;
        } else if piece.closes() {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(at);
            }
        }
    }
    None
}

/// Where a sign stands outside every bracket.
fn at_top(pieces: &[Piece], sign: &str) -> Option<usize> {
    let mut at = 0;
    while at < pieces.len() {
        if pieces[at].is(sign) {
            return Some(at);
        }
        at = match pieces[at].opens() {
            true => partner(pieces, at)? + 1,
            false => at + 1,
        };
    }
    None
}

/// The pieces between the signs of one kind that stand outside every bracket.
fn split_at<'a>(pieces: &'a [Piece], sign: &str) -> Vec<&'a [Piece]> {
    let mut parts = Vec::new();
    let mut rest = pieces;
    while let Some(at) = at_top(rest, sign) {
        parts.push(&rest[..at]);
        rest = &rest[at + 1..];
    }
    parts.push(rest);
    parts
}

/// What is handed over between the brackets of a call.
fn arguments(inside: &[Piece]) -> Vec<&[Piece]> {
    let mut given = split_at(inside, ",");
    if given.last().is_some_and(|last| last.is_empty()) {
        given.pop();
    }
    given
}

/// The name that begins here with everything that is joined to it, `Serial.begin`, and where
/// it is over.
fn path_at(pieces: &[Piece], at: usize) -> (String, usize) {
    let mut path = pieces[at].text.clone();
    let mut end = at + 1;
    while let (Some(dot), Some(name)) = (pieces.get(end), pieces.get(end + 1)) {
        if !dot.is_one_of(&[".", "::"]) || name.sort != Sort::Name {
            break;
        }
        path.push_str(&dot.text);
        path.push_str(&name.text);
        end += 2;
    }
    (path, end)
}

/// A call that is all there is: its path and what is handed over.
fn whole_call(pieces: &[Piece]) -> Option<(String, Vec<&[Piece]>)> {
    if pieces.first()?.sort != Sort::Name {
        return None;
    }
    let (path, open) = path_at(pieces, 0);
    let all = pieces.get(open)?.is("(") && partner(pieces, open)? + 1 == pieces.len();
    all.then(|| (path, arguments(&pieces[open + 1..pieces.len() - 1])))
}

/// Where the value that begins here is over, as somebody wrote it: `-x`, `list[3]`,
/// `(a + b).abs()`.
fn end_of_value(pieces: &[Piece], from: usize) -> Option<usize> {
    let mut at = from;
    while pieces.get(at)?.is_one_of(&["-", "!", "*", "&"]) {
        at += 1;
    }
    let first = pieces.get(at)?;
    at = if first.opens() {
        partner(pieces, at)? + 1
    } else if first.sort == Sort::Sign {
        return None;
    } else {
        at + 1
    };
    loop {
        let Some(next) = pieces.get(at) else {
            return Some(at);
        };
        if next.is_one_of(&["(", "["]) && !next.gap {
            at = partner(pieces, at)? + 1;
        } else if next.in_brackets() && !next.gap {
            at += 1;
        } else if next.is_one_of(&[".", "::"]) && at + 1 < pieces.len() {
            at += 2;
        } else {
            return Some(at);
        }
    }
}

/// Where the value that is over here begins, once what is in brackets is one piece.
fn begin_of_value(pieces: &[Piece], end: usize) -> usize {
    let mut at = end.saturating_sub(1);
    while at > 0 {
        let joins = pieces[at].in_brackets() && !pieces[at].gap && pieces[at - 1].ends_a_value();
        if joins {
            at -= 1;
        } else if pieces[at - 1].is_one_of(&[".", "::"]) && at >= 2 {
            at -= 2;
        } else {
            break;
        }
    }
    at
}

/// The pieces without the brackets around them, when those hold all of it.
fn without_brackets(pieces: &[Piece]) -> &[Piece] {
    let holds_all = pieces.first().is_some_and(|first| first.is("(")) && partner(pieces, 0) == Some(pieces.len() - 1);
    match holds_all {
        true => without_brackets(&pieces[1..pieces.len() - 1]),
        false => pieces,
    }
}

/// `true` or `false`, in any of the ways they are written.
fn truth(pieces: &[Piece]) -> Option<bool> {
    let [piece] = pieces else {
        return None;
    };
    match (piece.sort, piece.text.as_str()) {
        (Sort::Name, "HIGH" | "true" | "True" | "TRUE") | (Sort::Number, "1") => Some(true),
        (Sort::Name, "LOW" | "false" | "False" | "FALSE") | (Sort::Number, "0") => Some(false),
        _ => None,
    }
}

/// Whether the round and the square brackets of a line are closed again in it.
fn in_balance(code: &str) -> bool {
    let Some(pieces) = pieces_of(code) else {
        return false;
    };
    ["()", "[]"].iter().all(|pair| {
        let (open, close) = pair.split_at(1);
        let count = |sign: &str| pieces.iter().filter(|piece| piece.is(sign)).count();
        count(open) == count(close)
    })
}

/// A whole number as somebody wrote it, in any base.
fn whole(text: &str) -> Option<i64> {
    let plain = text.replace('_', "");
    let (sign, digits) = match plain.strip_prefix('-') {
        Some(digits) => (-1, digits.trim_start().to_string()),
        None => (1, plain),
    };
    let lower = digits.to_ascii_lowercase();
    let value = if let Some(hex) = lower.strip_prefix("0x") {
        i64::from_str_radix(hex, 16).ok()
    } else if let Some(bits) = lower.strip_prefix("0b") {
        i64::from_str_radix(bits, 2).ok()
    } else {
        lower.parse().ok()
    };
    value.map(|value| sign * value)
}

/// The type of C at the beginning of these pieces, as Rust calls it, and how many pieces it
/// takes. `*` stands for a pointer, which has no such name here.
fn c_type(pieces: &[Piece]) -> Option<(&'static str, usize)> {
    /// What may stand around a type and is no type itself.
    const AROUND: [&str; 9] = [
        "const",
        "static",
        "volatile",
        "extern",
        "inline",
        "constexpr",
        "register",
        "PROGMEM",
        "IRAM_ATTR",
    ];
    let mut words: Vec<&str> = Vec::new();
    let mut at = 0;
    while let Some(piece) = pieces.get(at).filter(|piece| piece.sort == Sort::Name) {
        let word = piece.text.as_str();
        if simple_type(word).is_some() || matches!(word, "unsigned" | "signed") {
            words.push(word);
        } else if !AROUND.contains(&word) {
            break;
        }
        at += 1;
    }
    let has = |word: &str| words.contains(&word);
    let mut kind = match words.iter().filter(|word| **word == "long").count() {
        _ if words.is_empty() => return None,
        2 if has("unsigned") => "u64",
        2 => "i64",
        _ if has("double") => "f64",
        _ if has("unsigned") && has("char") => "u8",
        _ if has("unsigned") && has("short") => "u16",
        _ if has("unsigned") => "u32",
        _ if has("short") => "i16",
        _ => words.iter().find_map(|word| simple_type(word)).unwrap_or("i32"),
    };
    while pieces.get(at).is_some_and(|piece| piece.is_one_of(&["*", "**"])) {
        kind = if kind == "char" { "&str" } else { "*" };
        at += 1;
    }
    Some((kind, at))
}

/// One word of C for a type, as Rust calls it.
pub(crate) fn simple_type(word: &str) -> Option<&'static str> {
    Some(match word {
        "bool" | "boolean" => "bool",
        "char" => "char",
        "byte" | "uint8_t" | "uint8" => "u8",
        "int8_t" | "int8" => "i8",
        "short" | "int16_t" | "int16" => "i16",
        "word" | "uint16_t" | "uint16" => "u16",
        "int" | "long" | "int32_t" | "int32" => "i32",
        "uint32_t" | "uint32" | "uint" => "u32",
        "size_t" => "usize",
        "int64_t" => "i64",
        "uint64_t" => "u64",
        "float" => "f32",
        "double" => "f64",
        "void" => "()",
        "String" | "string" => "&str",
        _ => return None,
    })
}

// ------------------------------------------------------------------------------ reading

/// How a statement is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Semicolon,
    /// `{`: what belongs to it follows.
    Brace,
    /// `}`: it was the last one between its braces, and has no semicolon.
    Close,
    /// The line is over.
    Line,
}

struct Reading<'a> {
    known: &'a Known,
    /// The line stands outside every function, where a value has to be a constant.
    outside: bool,
    helps: Vec<Help>,
    /// The first thing that keeps the line from being written anew.
    stuck: Option<Help>,
    shape: bool,
    names: Vec<String>,
    /// Something in the line was not understood, so it is not written anew.
    doubt: bool,
    /// Between the braces of a `struct`, where a type and a name are a field.
    fields: bool,
}

/// What a print shows: words, or a value with the mark that stands for it.
enum Shown {
    Words(String),
    Value(String, String),
}

impl Reading<'_> {
    fn say(&mut self, help: Help) {
        self.helps.push(help);
    }

    fn shaped(&mut self, help: Help) {
        self.say(help);
        self.shape = true;
    }

    fn stop(&mut self, help: Help) {
        self.say(help);
        self.stuck.get_or_insert(help);
    }

    fn stop_shaped(&mut self, help: Help) {
        self.stop(help);
        self.shape = true;
    }

    /// Keeps a strange name, as it stands and by its first part.
    fn name(&mut self, path: &str) {
        let first = path.split(['.', ':']).next().unwrap_or(path);
        for name in [path, first] {
            if !self.names.iter().any(|known| known == name) {
                self.names.push(name.to_string());
            }
        }
    }

    fn heard_of(&mut self, path: &str, help: Help) {
        self.name(path);
        self.say(help);
    }

    /// Whether the sketch makes the name at the beginning of this path itself.
    fn is_own(&self, path: &str) -> bool {
        self.known.makes(path.split(['.', ':']).next().unwrap_or(path))
    }

    // ---- lines for C's preprocessor

    fn directive(&mut self, code: &str) -> Option<String> {
        let behind = code.strip_prefix('#')?.trim_start();
        let word: String = behind.chars().take_while(char::is_ascii_alphabetic).collect();
        let rest = behind[word.len()..].trim();
        match word.as_str() {
            "include" => {
                self.shaped(INCLUDE);
                Some(String::new())
            }
            "define" => {
                self.shaped(DEFINE);
                let pieces = pieces_of(rest)?;
                let name = pieces.first().filter(|name| name.sort == Sort::Name)?;
                let value = without_brackets(&pieces[1..]);
                let with_brackets = pieces.get(1).is_some_and(|next| next.is("(") && !next.gap);
                if value.is_empty() || with_brackets {
                    self.stop(DEFINE);
                    return Some(String::new());
                }
                let kind = match value.last().map(|last| (last.sort, last.text.contains('.'))) {
                    Some((Sort::Text, _)) => "&str",
                    Some((Sort::Number, true)) => "f32",
                    _ if truth(value).is_some() && value[0].sort == Sort::Name => "bool",
                    _ => "i32",
                };
                let text = self.expression(value);
                let kind = type_of_constant(kind, &name.text, &text);
                Some(format!("const {}: {kind} = {text};", name.text))
            }
            "if" | "ifdef" | "ifndef" | "else" | "elif" | "endif" | "undef" => {
                self.stop_shaped(ONE_CHIP);
                Some(String::new())
            }
            _ => None,
        }
    }

    // ---- statements

    /// Writes one statement after another.
    fn statements(&mut self, pieces: &[Piece]) -> String {
        let mut text = String::new();
        let mut at = 0;
        while at < pieces.len() {
            let piece = &pieces[at];
            if piece.is_one_of(&[";", ",", ")"]) {
                text.push_str(&piece.text);
                at += 1;
                continue;
            }
            if piece.is_one_of(&["{", "}"]) {
                add(&mut text, &piece.text);
                at += 1;
                // `} while (count < 5);`
                let again = pieces.get(at).is_some_and(|next| next.named("while"));
                if piece.is("}") && again && end_of_statement(&pieces[at..]).1 != End::Brace {
                    self.stop_shaped(DO_WHILE);
                }
                continue;
            }
            if piece.named("case") || piece.named("default") && pieces.get(at + 1).is_some_and(|next| next.is(":")) {
                let arm = self.case(&pieces[at..]);
                add(&mut text, &arm);
                break;
            }
            let (length, end) = end_of_statement(&pieces[at..]);
            let written = self.statement(&pieces[at..at + length], end);
            at += length + usize::from(matches!(end, End::Semicolon | End::Brace));
            if let Some(mut written) = written {
                if end == End::Brace {
                    written.push_str(" {");
                }
                add(&mut text, &written);
            }
        }
        text
    }

    /// Writes one statement, with its semicolon when it has one. Nothing when it is not needed.
    fn statement(&mut self, head: &[Piece], end: End) -> Option<String> {
        let first = head.first()?;
        let rest = &head[1..];
        let next = rest.first();
        let word = match first.sort {
            Sort::Name => first.text.as_str(),
            _ => "",
        };
        let name_next = next.is_some_and(|next| next.sort == Sort::Name);
        let sign_next = next.is_some_and(|next| next.sort == Sort::Sign && !next.is_one_of(&["(", ":", "{"]));
        match word {
            "if" | "while" => return self.guarded(word, rest, end),
            "elif" | "elseif" | "elsif" if !sign_next => {
                // With its colon it cannot stand alone, and the words about `elif` say that too.
                match rest.last().is_some_and(|last| last.is(":")) {
                    true => self.stop_shaped(ELIF),
                    false => self.shaped(ELIF),
                }
                let asked = self.guarded("if", rest, end)?;
                return Some(format!("else {asked}"));
            }
            "else" => return self.otherwise(rest, end),
            "for" => return self.counted(rest, end),
            "do" if rest.is_empty() => {
                self.stop_shaped(DO_WHILE);
                return None;
            }
            "switch" if !sign_next => {
                self.shaped(SWITCH);
                let asked = self.expression(without_brackets(rest));
                return Some(format!("match {asked}"));
            }
            "try" | "except" | "finally" | "catch" | "throw" | "raise" if !sign_next => {
                self.stop_shaped(EXCEPTION);
                return None;
            }
            "class" | "typedef" | "union" if name_next => {
                self.stop_shaped(CLASS);
                return None;
            }
            "struct" if name_next => self.fields = true,
            "def" | "function" | "func" | "fun" if name_next => return self.announced(rest, end),
            "import" | "from" | "using" if name_next && end != End::Brace => {
                self.shaped(IMPORT);
                self.name(word);
                return None;
            }
            "var" | "auto" | "val" if name_next => {
                self.shaped(NEW_NAME);
                if at_top(rest, "=").is_none() {
                    self.stop(NEW_NAME);
                }
                let value = self.expression(rest);
                return Some(self.closed(format!("let {value}"), end));
            }
            "let" => {
                let begins = usize::from(next.is_some_and(|next| next.named("mut")));
                let behind = &rest[begins..];
                if let Some((kind, used)) = c_type(behind) {
                    if behind.get(used).is_some_and(|name| name.sort == Sort::Name) {
                        self.shaped(NEW_NAME);
                        let made = self.variables(kind, &behind[used..], false)?;
                        return Some(self.closed(made, end));
                    }
                }
            }
            "const" => {
                // `const PAUSE = 500;`, as JavaScript has it.
                if name_next && rest.get(1).is_some_and(|sign| sign.is("=")) {
                    self.shaped(CONSTANT);
                    let value = &rest[2..];
                    let is_worked_out_elsewhere = value.iter().zip(value.iter().skip(1)).any(|(name, open)| {
                        name.sort == Sort::Name && open.is_one_of(&["(", "!", "::"])
                    });
                    let kind = match rest.last().map(|last| (last.sort, last.text.contains('.'))) {
                        // A file of the data folder.
                        _ if value.first().is_some_and(|word| word.named("include_str")) => "&str",
                        _ if value.first().is_some_and(|word| word.named("include_bytes")) => "&[u8]",
                        // What a function or a macro gives cannot be read here. The compiler
                        // knows it.
                        _ if is_worked_out_elsewhere => {
                            self.stop(CONSTANT);
                            return None;
                        }
                        Some((Sort::Text, _)) => "&str",
                        Some((Sort::Number, true)) => "f32",
                        _ if truth(value).is_some() && rest[2].sort == Sort::Name => "bool",
                        _ => "i32",
                    };
                    let made = self.variables(kind, rest, true)?;
                    return Some(self.closed(made, end));
                }
            }
            "return" => {
                let given = self.expression(rest);
                let text = format!("return {given}").trim_end().to_string();
                return Some(self.closed(text, end));
            }
            "pass" if rest.is_empty() => {
                self.shaped(PASS);
                self.name(word);
                return None;
            }
            "print" if next.is_some_and(|next| next.sort == Sort::Text) => {
                self.shaped(PY_PRINT);
                self.name(word);
                let text = self.print_of_python(&arguments(rest));
                return Some(self.closed(text, end));
            }
            "delete" if name_next => {
                self.stop_shaped(MEMORY);
                return None;
            }
            _ => {}
        }
        if let Some(streamed) = self.streamed(head, end) {
            return streamed;
        }
        if let Some(declared) = self.declaration(head, end) {
            return declared;
        }
        if let Some(made) = self.object(head, end) {
            return made;
        }
        self.plain(head, end)
    }

    /// Puts the semicolon behind a statement: the one it had, or the one a line of Python
    /// never has.
    fn closed(&mut self, mut text: String, end: End) -> String {
        /// What such a line may begin with when its braces follow on the next one.
        const GOES_ON: [&str; 9] = [
            "fn ", "pub ", "struct ", "enum ", "impl ", "loop", "match ", "unsafe ", "mod ",
        ];
        let over = text.ends_with(|letter: char| letter.is_alphanumeric() || "_)]\"'".contains(letter));
        let line =
            end == End::Line && over && !text.contains("=>") && !GOES_ON.iter().any(|begins| text.starts_with(begins));
        if line && !self.helps.is_empty() {
            self.shape = true;
        }
        if line || end == End::Semicolon {
            text.push(';');
        }
        text
    }

    /// `if` and `while`: what is asked, and what stands behind it.
    fn guarded(&mut self, word: &str, rest: &[Piece], end: End) -> Option<String> {
        // Python: `if count > 3:`.
        let colon = at_top(rest, ":").filter(|_| end != End::Brace && at_top(rest, "?").is_none());
        let (asked, behind, python) = match colon {
            Some(colon) => (&rest[..colon], &rest[colon + 1..], true),
            None => {
                let end_of_brackets = rest
                    .first()
                    .filter(|first| first.is("("))
                    .and_then(|_| partner(rest, 0))
                    .filter(|close| !goes_on(rest.get(close + 1)));
                match end_of_brackets {
                    Some(close) => (&rest[..=close], &rest[close + 1..], false),
                    None => (rest, &rest[rest.len()..], false),
                }
            }
        };
        let endless = word == "while" && truth(without_brackets(asked)) == Some(true);
        if python {
            if asked.iter().any(|piece| piece.named("__name__")) {
                self.stop_shaped(ONE_BEGINNING);
            } else if behind.is_empty() {
                self.stop_shaped(if endless { ENDLESS } else { COLON });
            } else {
                self.shaped(COLON);
            }
        }
        // `while (!Serial);` waits for a monitor that Liyab opens by itself.
        let for_the_port =
            word == "while" && matches!(without_brackets(asked), [not, port] if not.is("!") && port.named("Serial"));
        if for_the_port {
            self.name("Serial");
            if end == End::Semicolon || python {
                self.shaped(SERIAL_BEGIN);
                return None;
            }
            self.stop(SERIAL_BEGIN);
        }
        let head = if endless {
            self.shaped(ENDLESS);
            "loop".to_string()
        } else {
            let asked = self.expression(without_brackets(asked));
            format!("{word} {asked}")
        };
        if !behind.is_empty() {
            if end == End::Brace {
                self.stop_shaped(BRACES);
                return Some(head);
            }
            self.shaped(BRACES);
            let inner = self.statement(behind, End::Semicolon).unwrap_or_default();
            return Some(block(&head, &inner));
        }
        if end == End::Semicolon {
            // `while (waiting());` does nothing over and over, `if (x);` is a slip.
            self.doubt |= word == "if";
            self.shape = true;
            return Some(format!("{head} {{}}"));
        }
        Some(head)
    }

    fn otherwise(&mut self, rest: &[Piece], end: End) -> Option<String> {
        let Some(next) = rest.first() else {
            return Some("else".to_string());
        };
        if next.named("if") {
            let asked = self.guarded("if", &rest[1..], end)?;
            return Some(format!("else {asked}"));
        }
        let behind = if next.is(":") { &rest[1..] } else { rest };
        if behind.is_empty() {
            self.stop_shaped(COLON);
            return None;
        }
        if end == End::Brace {
            self.stop_shaped(BRACES);
            return None;
        }
        self.shaped(BRACES);
        let inner = self.statement(behind, End::Semicolon).unwrap_or_default();
        Some(block("else", &inner))
    }

    /// `for`, in the ways of C and Python.
    fn counted(&mut self, rest: &[Piece], end: End) -> Option<String> {
        let close = rest
            .first()
            .filter(|first| first.is("("))
            .and_then(|_| partner(rest, 0));
        let Some(close) = close else {
            return self.counted_in_python(rest, end);
        };
        let inside = &rest[1..close];
        let behind = &rest[close + 1..];
        let head = if let [begin, until, step] = split_at(inside, ";")[..] {
            self.shaped(C_FOR);
            if begin.is_empty() && until.is_empty() && step.is_empty() {
                self.say(ENDLESS);
                Some("loop".to_string())
            } else {
                self.c_for(begin, until, step)
            }
        } else if let (Some(colon), Some((_, used))) = (at_top(inside, ":"), c_type(inside)) {
            // `for (int pin : pins)`
            self.shaped(C_FOR);
            let list = self.expression(&inside[colon + 1..]);
            let name = joined(&inside[used..colon]);
            Some(format!("for {} in {list}", name.trim_start_matches('&')))
        } else {
            let text = self.expression(rest);
            return Some(self.closed(format!("for {text}"), end));
        };
        let Some(head) = head else {
            self.stop_shaped(C_FOR);
            return None;
        };
        if behind.is_empty() {
            return Some(match end {
                End::Semicolon => format!("{head} {{}}"),
                _ => head,
            });
        }
        if end == End::Brace {
            self.stop_shaped(BRACES);
            return None;
        }
        let inner = self.statement(behind, End::Semicolon).unwrap_or_default();
        Some(block(&head, &inner))
    }

    fn counted_in_python(&mut self, rest: &[Piece], end: End) -> Option<String> {
        let colon = at_top(rest, ":").filter(|_| end != End::Brace);
        let Some(colon) = colon else {
            let text = self.expression(rest);
            return Some(format!("for {text}"));
        };
        let text = self.expression(&rest[..colon]);
        let ranged = rest.iter().any(|piece| piece.named("range"));
        let help = if ranged { RANGE } else { COLON };
        if rest.len() == colon + 1 {
            self.stop_shaped(help);
            return None;
        }
        self.shaped(help);
        let inner = self.statement(&rest[colon + 1..], End::Semicolon).unwrap_or_default();
        Some(block(&format!("for {text}"), &inner))
    }

    /// The range of a `for` of C, when it is one of the plain ones.
    fn c_for(&mut self, begin: &[Piece], until: &[Piece], step: &[Piece]) -> Option<String> {
        // `int i = 0`, `i = 0`, `let i = 0`
        let begin = match c_type(begin) {
            Some((_, used)) => &begin[used..],
            None => {
                &begin[usize::from(
                    begin
                        .first()
                        .is_some_and(|word| word.named("let") || word.named("auto")),
                )..]
            }
        };
        let name = begin.first().filter(|name| name.sort == Sort::Name)?.text.clone();
        if !begin.get(1)?.is("=") || at_top(begin, ",").is_some() {
            return None;
        }
        // `i < 10`
        if !until.first()?.named(&name) || until[1..].iter().any(|piece| piece.is_one_of(&["&&", "||"])) {
            return None;
        }
        let sign = until.get(1)?.text.clone();
        // `i++`, `i += 2`, `i = i + 2`
        let words: Vec<&str> = step.iter().map(|piece| piece.text.as_str()).collect();
        let name_of_step = name.as_str();
        let (up, by) = match words[..] {
            [same, "++"] | ["++", same] if same == name_of_step => (true, "1"),
            [same, "--"] | ["--", same] if same == name_of_step => (false, "1"),
            [same, "+=", by] if same == name_of_step => (true, by),
            [same, "-=", by] if same == name_of_step => (false, by),
            [same, "=", again, "+", by] if same == name_of_step && again == same => (true, by),
            [same, "=", again, "-", by] if same == name_of_step && again == same => (false, by),
            _ => return None,
        };
        let by = by.to_string();
        let from = self.expression(&begin[2..]);
        let to = self.expression(&until[2..]);
        let range = match (up, sign.as_str()) {
            (true, "<" | "!=") => format!("{from}..{to}"),
            (true, "<=") => format!("{from}..={to}"),
            (false, ">") => match whole(&to) {
                Some(to) => format!("({}..={from}).rev()", to + 1),
                None => format!("({to} + 1..={from}).rev()"),
            },
            (false, ">=") => match from.strip_suffix(" - 1") {
                Some(length) => format!("({to}..{length}).rev()"),
                None => format!("({to}..={from}).rev()"),
            },
            _ => return None,
        };
        let range = match (by.as_str(), up) {
            ("1", _) => range,
            (_, true) => format!("({range}).step_by({by})"),
            (_, false) => format!("{range}.step_by({by})"),
        };
        Some(format!("for {name} in {range}"))
    }

    /// `case 1: ... break;`
    fn case(&mut self, pieces: &[Piece]) -> String {
        self.shaped(SWITCH);
        let mut labels = Vec::new();
        let mut rest = pieces;
        while rest
            .first()
            .is_some_and(|word| word.named("case") || word.named("default"))
        {
            let Some(colon) = at_top(rest, ":") else {
                self.stop(SWITCH);
                return String::new();
            };
            labels.push(match rest[0].named("default") {
                true => "_".to_string(),
                false => self.expression(&rest[1..colon]),
            });
            rest = &rest[colon + 1..];
        }
        let leaves = rest.iter().position(|piece| piece.named("break"));
        let last = labels.iter().any(|label| label == "_");
        let body = match leaves {
            Some(at) if rest.len() <= at + 2 => &rest[..at],
            None if last && !rest.is_empty() => rest,
            _ => {
                // The lines of this case follow, or a brace that belongs to another one.
                self.stop(SWITCH);
                return String::new();
            }
        };
        let label = labels.join(" | ");
        let inner = self.statements(body);
        let one = inner.matches(';').count() == 1 && inner.ends_with(';') && !inner.contains(['{', '}']);
        if inner.is_empty() {
            format!("{label} => {{}}")
        } else if one && !inner.starts_with("let ") {
            format!("{label} => {},", inner.trim_end_matches(';'))
        } else {
            block(&format!("{label} =>"), &inner)
        }
    }

    /// `def blink():` and `function blink() {`.
    fn announced(&mut self, rest: &[Piece], end: End) -> Option<String> {
        self.shaped(FUNCTION);
        let name = &rest[0].text;
        let takes_nothing = matches!(&rest[1..], [open, close] if open.is("(") && close.is(")"));
        if !takes_nothing || is_a_word_of_rust(name) || end == End::Semicolon {
            self.stop(FUNCTION);
            return None;
        }
        Some(format!("fn {name}()"))
    }

    /// `cout << "count " << count << endl;`
    fn streamed(&mut self, head: &[Piece], end: End) -> Option<Option<String>> {
        let (path, used) = path_at(head, 0);
        let into = match path.as_str() {
            "cin" | "std::cin" => {
                self.name(&path);
                self.stop_shaped(SERIAL_READ);
                return Some(None);
            }
            "cout" | "std::cout" if head.get(used).is_some_and(|sign| sign.is("<<")) => &head[used + 1..],
            _ => return None,
        };
        self.heard_of(&path, PRINTF);
        let mut parts = Vec::new();
        let mut ends_line = false;
        for part in split_at(into, "<<") {
            if matches!(joined(part).as_str(), "endl" | "std::endl") {
                self.name("endl");
                ends_line = true;
                continue;
            }
            match self.shown(part) {
                Some(shown) => parts.extend(shown),
                None => self.stop(PRINTF),
            }
        }
        let text = written_out(parts, ends_line);
        Some(Some(self.closed(text, end)))
    }

    // ---- making names

    /// `int count = 5;`, `const int LED = 13;`, `void blink() {`.
    fn declaration(&mut self, head: &[Piece], end: End) -> Option<Option<String>> {
        let (kind, used) = c_type(head)?;
        let name = head.get(used).filter(|name| name.sort == Sort::Name)?;
        let says = |word: &str| head[..used].iter().any(|piece| piece.named(word));
        let constant = says("const") || says("constexpr") || says("PROGMEM");
        if self.fields {
            self.stop_shaped(CLASS);
            return Some(None);
        }
        if let Some(takes) = parameters_of(&head[used + 1..]) {
            return Some(self.function(kind, &name.text, takes, end));
        }
        if says("volatile") || says("static") && !constant {
            self.stop_shaped(GLOBAL);
            return Some(None);
        }
        let stays_inside = kind == "&str" && !self.outside;
        self.shaped(if constant && !stays_inside { CONSTANT } else { NEW_NAME });
        let made = self.variables(kind, &head[used..], constant && !stays_inside);
        Some(made.map(|made| self.closed(made, end)))
    }

    fn function(&mut self, kind: &str, name: &str, takes: &[Piece], end: End) -> Option<String> {
        if ["setup", "loop", "main"].contains(&name) {
            self.stop_shaped(ONE_BEGINNING);
            self.name(name);
            return None;
        }
        if end == End::Semicolon {
            self.shaped(PROTOTYPE);
            return None;
        }
        self.shaped(FUNCTION);
        self.doubt |= is_a_word_of_rust(name);
        let nothing = takes.is_empty() || matches!(takes, [one] if one.named("void"));
        let mut written = Vec::new();
        for one in arguments(takes).into_iter().filter(|_| !nothing) {
            match parameter(one) {
                Some(text) => written.push(text),
                None => self.stop(FUNCTION),
            }
        }
        let gives = match kind {
            "()" => String::new(),
            "&str" => " -> &'static str".to_string(),
            "*" => {
                self.stop(FUNCTION);
                String::new()
            }
            other => format!(" -> {other}"),
        };
        Some(format!("fn {name}({}){gives}", written.join(", ")))
    }

    /// One or several names of the same type, without the last semicolon.
    fn variables(&mut self, kind: &'static str, pieces: &[Piece], constant: bool) -> Option<String> {
        let mut made = Vec::new();
        for one in split_at(pieces, ",") {
            made.push(self.variable(kind, one, constant)?);
        }
        Some(made.join("; "))
    }

    fn variable(&mut self, kind: &'static str, pieces: &[Piece], constant: bool) -> Option<String> {
        let name = pieces.first().filter(|name| name.sort == Sort::Name)?.text.as_str();
        self.doubt |= is_a_word_of_rust(name);
        if kind == "*" || kind == "()" {
            self.stop(C_TYPE);
            return None;
        }
        let behind = &pieces[1..];
        let value = match behind.first() {
            None => None,
            Some(sign) if sign.is("[") => return self.list(kind, name, behind, constant),
            Some(sign) if sign.is("=") => Some(&behind[1..]),
            // `int count(5);`, `int count{5};`
            Some(sign) if sign.opens() && partner(behind, 0) == Some(behind.len() - 1) => {
                Some(&behind[1..behind.len() - 1])
            }
            Some(_) => {
                self.doubt = true;
                return None;
            }
        };
        let empty_text = kind == "&str" && value.is_none_or(|value| matches!(value, [text] if text.text == "\"\""));
        if empty_text {
            // A text that will grow.
            if let Some(help) = crate::explain::of_code("E0425", "cannot find type `String` in this scope") {
                self.stop(help);
            }
            return None;
        }
        let written_as_it_is = value.is_none_or(is_written_out);
        let text = match value {
            Some(value) => as_kind(kind, self.expression(value)),
            None => zero_of(kind).to_string(),
        };
        let changes = value.is_none() || matches!(text.as_str(), "0" | "0.0" | "false");
        if self.outside && !constant && (changes || !written_as_it_is) {
            self.stop(GLOBAL);
            return None;
        }
        if self.outside || constant && written_as_it_is {
            let kind = type_of_constant(kind, name, &text);
            return Some(format!("const {name}: {kind} = {text}"));
        }
        // Rust works the type out from the value. It is written where a plain number would
        // become another one: 3.3 an f64, 200 an i32.
        let typed = match kind {
            "f32" | "f64" | "u8" | "i8" | "u16" | "i16" | "u64" | "i64" if written_as_it_is => format!(": {kind}"),
            _ => String::new(),
        };
        let mutable = if changes { "mut " } else { "" };
        Some(format!("let {mutable}{name}{typed} = {text}"))
    }

    /// `int pins[] = {2, 3, 4};`
    fn list(&mut self, kind: &'static str, name: &str, behind: &[Piece], constant: bool) -> Option<String> {
        self.say(ARRAY);
        let close = partner(behind, 0)?;
        let size = joined(&behind[1..close]);
        let rest = &behind[close + 1..];
        let value = match rest.first() {
            None if kind == "char" => {
                self.stop(SPRINTF);
                return None;
            }
            None => &[][..],
            Some(sign) if sign.is("=") => &rest[1..],
            Some(_) => {
                self.stop(ARRAY);
                return None;
            }
        };
        if let ("char", [text]) = (kind, value) {
            // `char name[] = "Lia";`
            return Some(match self.outside {
                true => format!("const {name}: &str = {}", text.text),
                false => format!("let {name} = {}", text.text),
            });
        }
        let values = match value {
            [] => Vec::new(),
            [open, inside @ .., close] if open.is("{") && close.is("}") => arguments(inside),
            _ => {
                self.stop(ARRAY);
                return None;
            }
        };
        let texts: Vec<String> = values.iter().map(|one| as_kind(kind, self.expression(one))).collect();
        let only_zeros = texts.iter().all(|text| matches!(text.as_str(), "0" | "0.0" | "false"));
        if only_zeros && !size.is_empty() {
            // C fills up with zeros, and such a list is there to be written into.
            if self.outside {
                self.stop(GLOBAL);
            }
            return Some(format!("let mut {name} = [{}; {size}]", zero_of(kind)));
        }
        let counted = size.is_empty() || whole(&size) == Some(texts.len() as i64);
        if !counted || texts.is_empty() || values.iter().any(|one| one.first().is_some_and(|first| first.is("{"))) {
            self.stop(ARRAY);
            return None;
        }
        let of_each: Vec<&str> = texts.iter().map(|text| type_of_constant(kind, name, text)).collect();
        let widest = ["i32", "u32"]
            .into_iter()
            .find(|kind| of_each.contains(kind))
            .unwrap_or(of_each[0]);
        let all = texts.join(", ");
        if self.outside || constant {
            return Some(format!("const {name}: [{widest}; {}] = [{all}]", texts.len()));
        }
        let typed = match kind {
            "f32" | "u8" | "u16" | "i16" | "i8" => format!(": [{kind}; {}]", texts.len()),
            _ => String::new(),
        };
        Some(format!("let {name}{typed} = [{all}]"))
    }

    /// `Servo servo;`, `LiquidCrystal_I2C lcd(0x27, 16, 2);`
    fn object(&mut self, head: &[Piece], end: End) -> Option<Option<String>> {
        let [kind, name, rest @ ..] = head else {
            return None;
        };
        let two_names = kind.sort == Sort::Name && name.sort == Sort::Name;
        let ends_there = rest.first().is_none_or(|sign| sign.is_one_of(&["(", "=", "[", ","]));
        if !two_names || !ends_there || is_a_word_of_rust(&kind.text) || is_a_word_of_rust(&name.text) {
            return None;
        }
        if let Some(part) = part_of(&kind.text) {
            self.name(&kind.text);
            self.shaped(help_of_part(&kind.text, part));
            let made = maker_of(part.here).filter(|_| !self.outside);
            let Some(maker) = made else {
                self.stop(help_of_part(&kind.text, part));
                return Some(None);
            };
            let maker = maker.trim_end_matches(';');
            let (_, value) = maker.split_once(" = ")?;
            let mut value = value.to_string();
            // A part on one pin gets the pin it was given.
            let given = rest
                .get(1..rest.len().saturating_sub(1))
                .map(arguments)
                .unwrap_or_default();
            // `Adafruit_NeoPixel strip(8, 5);`: there the lights come first, and the pin after them.
            let mut pin_at = 0;
            if let ("Strip", [[lights], _, ..]) = (part.here, given.as_slice()) {
                pin_at = 1;
                value = value.replace(", 8)", &format!(", {})", lights.text));
            }
            if let Some([pin]) = given.get(pin_at) {
                let is_a_pin = matches!(pin.sort, Sort::Number | Sort::Name) && word_of(&pin.text).is_none();
                if is_a_pin && value.contains("PIN_A") && !value.contains("PIN_B") {
                    value = value.replace("PIN_A", &pin.text);
                }
            }
            if given.iter().any(|one| matches!(one, [kind] if kind.named("DHT11"))) {
                value = value.replace("dht22", "dht11");
            }
            let made = format!("let mut {} = {value}", name.text);
            return Some(Some(self.closed(made, end)));
        }
        let word = word_of(&kind.text).filter(|word| word.home == Arduino)?;
        self.name(&kind.text);
        self.stop_shaped(word.help);
        Some(None)
    }

    // ---- everything else

    fn plain(&mut self, head: &[Piece], end: End) -> Option<String> {
        for (sign, anew) in [("++", "+="), ("--", "-=")] {
            let what = match head {
                [what @ .., last] if last.is(sign) => what,
                [first, what @ ..] if first.is(sign) => what,
                _ => continue,
            };
            if !what.is_empty() && end_of_value(what, 0) == Some(what.len()) {
                self.shaped(PLUS_PLUS);
                let name = self.expression(what);
                return Some(self.closed(format!("{name} {anew} 1"), end));
            }
        }
        if let [name, sign, value @ ..] = head {
            if sign.is(":=") && name.sort == Sort::Name && !value.is_empty() {
                self.shaped(NEW_NAME);
                let value = self.expression(value);
                return Some(self.closed(format!("let {} = {value}", name.text), end));
            }
        }
        if let Some(done) = self.whole_statement(head) {
            return done.map(|done| self.closed(done, end));
        }
        if let Some(made) = self.pin_of_python(head) {
            return made.map(|made| self.closed(made, end));
        }
        let text = self.expression(head);
        Some(self.closed(text, end))
    }

    /// A call that is a statement of its own and becomes something else than a call.
    fn whole_statement(&mut self, head: &[Piece]) -> Option<Option<String>> {
        let (path, given) = whole_call(head)?;
        if self.is_own(&path) {
            return None;
        }
        Some(match (path.as_str(), given.as_slice()) {
            ("pinMode", [pin, mode]) => {
                self.heard_of(&path, PIN_MODE);
                let handle = self.handle(pin);
                let number = self.expression(pin);
                match (handle, joined(mode).as_str()) {
                    (Some(handle), "OUTPUT") if handle == LIGHT => return Some(None),
                    (Some(handle), _) if handle == LIGHT => {
                        self.stop(PIN_MODE);
                        None
                    }
                    (Some(handle), "OUTPUT") => Some(format!("let mut {handle} = board.output({number})")),
                    (Some(handle), "INPUT_PULLUP") => Some(format!("let {handle} = board.input_pullup({number})")),
                    (Some(handle), "INPUT") => Some(format!("let {handle} = board.input({number})")),
                    (Some(handle), "INPUT_PULLDOWN") => Some(format!(
                        "let mut {handle} = board.pin({number}); {handle}.as_input_pulldown()"
                    )),
                    _ => {
                        self.stop(PIN_MODE);
                        None
                    }
                }
            }
            ("Serial.begin" | "Serial.end" | "Serial.flush" | "Serial.setTimeout", _) => {
                self.heard_of(&path, SERIAL_BEGIN);
                None
            }
            ("randomSeed" | "srand" | "random.seed", _) => {
                self.heard_of(&path, RANDOM);
                None
            }
            ("noTone", _) => {
                self.heard_of(&path, TONE);
                None
            }
            ("analogReadResolution" | "analogSetAttenuation" | "analogReference", _) => {
                self.heard_of(&path, ANALOG_READ);
                None
            }
            ("Wire.begin", []) => {
                self.heard_of(&path, WIRE);
                Some("let bus = board.i2c(SDA, SCL)".to_string())
            }
            ("Wire.begin", [data, clock]) => {
                self.heard_of(&path, WIRE);
                let (data, clock) = (self.expression(data), self.expression(clock));
                Some(format!("let bus = board.i2c({data}, {clock})"))
            }
            ("bitSet" | "bitClear", [value, bit]) => {
                self.heard_of(&path, BITS);
                let (value, bit) = (self.expression(value), self.tight(bit));
                Some(match path.as_str() {
                    "bitSet" => format!("{value} |= 1 << {bit}"),
                    _ => format!("{value} &= !(1 << {bit})"),
                })
            }
            _ => return None,
        })
    }

    /// `led = Pin(2, Pin.OUT)`, as MicroPython has it.
    fn pin_of_python(&mut self, head: &[Piece]) -> Option<Option<String>> {
        let skipped = head
            .iter()
            .take_while(|word| word.named("let") || word.named("mut"))
            .count();
        let [name, sign, value @ ..] = &head[skipped..] else {
            return None;
        };
        if name.sort != Sort::Name || !sign.is("=") {
            return None;
        }
        let (path, given) = whole_call(value)?;
        let name = &name.text;
        let first = given.first()?;
        let asks = |word: &str| {
            given
                .iter()
                .skip(1)
                .flat_map(|one| one.iter())
                .any(|piece| piece.named(word))
        };
        let made = match path.strip_prefix("machine.").unwrap_or(&path) {
            "Pin" => {
                self.heard_of(&path, PY_PIN);
                self.name("Pin");
                if first.iter().any(|piece| piece.sort == Sort::Text) {
                    self.stop(BOARD_LIGHT);
                }
                let number = self.expression(first);
                if asks("OUT") {
                    format!("let mut {name} = board.output({number})")
                } else if asks("PULL_UP") {
                    format!("let {name} = board.input_pullup({number})")
                } else if asks("PULL_DOWN") {
                    format!("let mut {name} = board.pin({number}); {name}.as_input_pulldown()")
                } else if asks("IN") {
                    format!("let {name} = board.input({number})")
                } else {
                    format!("let mut {name} = board.pin({number})")
                }
            }
            "ADC" => {
                self.heard_of(&path, ANALOG_READ);
                self.name("ADC");
                let number = match whole_call(first) {
                    Some((pin, inner)) if pin.ends_with("Pin") && inner.len() == 1 => self.expression(inner[0]),
                    _ => self.expression(first),
                };
                format!("let mut {name} = board.analog({number})")
            }
            "PWM" => {
                self.heard_of(&path, ANALOG_WRITE);
                self.name("PWM");
                let number = match whole_call(first) {
                    Some((pin, inner)) if pin.ends_with("Pin") && !inner.is_empty() => self.expression(inner[0]),
                    _ => self.expression(first),
                };
                format!("let mut {name} = board.pwm({number})")
            }
            _ => return None,
        };
        Some(Some(made))
    }

    /// What the board hands out for a pin that is given here as a number or a name.
    fn handle(&self, pin: &[Piece]) -> Option<String> {
        let [pin] = pin else {
            return None;
        };
        let numbered = |digits: &str| match digits {
            "13" => Some(LIGHT.to_string()),
            _ if !digits.is_empty() && digits.chars().all(|digit| digit.is_ascii_digit()) => {
                Some(format!("pin_{digits}"))
            }
            _ => None,
        };
        let name = pin.text.as_str();
        match pin.sort {
            Sort::Number => numbered(name),
            Sort::Name if self.known.makes(name) => handle_of(name),
            Sort::Name if matches!(name, "LED_BUILTIN" | "BUILTIN_LED" | "LED") => Some(LIGHT.to_string()),
            Sort::Name => ["GPIO_NUM_", "GPIO", "D"]
                .iter()
                .find_map(|begins| numbered(name.strip_prefix(begins)?))
                .or_else(|| handle_of(name)),
            _ => None,
        }
    }

    // ---- expressions

    fn expression(&mut self, pieces: &[Piece]) -> String {
        let flat = self.flat(pieces);
        let mut anew: Vec<Piece> = Vec::new();
        let mut part: Vec<Piece> = Vec::new();
        for piece in flat {
            if piece.is(",") {
                anew.extend(self.signs(std::mem::take(&mut part)));
                anew.push(Piece::new(Sort::Sign, ",", false));
                continue;
            }
            // One space behind each comma.
            let gap = piece.gap || part.is_empty() && !anew.is_empty();
            part.push(Piece { gap, ..piece });
        }
        anew.extend(self.signs(part));
        joined(&anew)
    }

    /// The same, in brackets when it is more than one value.
    fn tight(&mut self, pieces: &[Piece]) -> String {
        let one = end_of_value(pieces, 0) == Some(pieces.len());
        let plain = pieces
            .first()
            .is_some_and(|first| !first.is_one_of(&["-", "!", "*", "&"]));
        let text = self.expression(pieces);
        // A cast is one value in C and none here: `x as i32`.
        let loose = pieces_of(&text).is_some_and(|anew| anew.iter().any(|piece| piece.named("as")));
        match one && plain && !loose {
            true => text,
            false => format!("({text})"),
        }
    }

    /// The pieces with everything strange in them written anew, and what is in brackets as one
    /// piece.
    fn flat(&mut self, pieces: &[Piece]) -> Vec<Piece> {
        let mut anew: Vec<Piece> = Vec::new();
        let mut at = 0;
        while at < pieces.len() {
            let piece = &pieces[at];
            let gap = piece.gap;
            match piece.sort {
                Sort::Name => {
                    let (written, end) = self.named(pieces, at, anew.last());
                    anew.push(Piece { gap, ..written });
                    at = end;
                }
                Sort::Text => {
                    anew.push(self.text(piece));
                    at += 1;
                }
                Sort::Number => {
                    let text = self.number(&piece.text);
                    anew.push(Piece::new(Sort::Number, text, gap));
                    at += 1;
                }
                _ if piece.opens() => {
                    let Some(close) = partner(pieces, at) else {
                        anew.push(piece.clone());
                        at += 1;
                        continue;
                    };
                    let inside = &pieces[at + 1..close];
                    let of_a_value = !gap && anew.last().is_some_and(Piece::ends_a_value);
                    let cast = c_type(inside).filter(|(_, used)| *used == inside.len() && piece.is("(") && !of_a_value);
                    if let (Some((kind, _)), Some(end)) = (cast, end_of_value(pieces, close + 1)) {
                        let value = self.tight(&pieces[close + 1..end]);
                        self.shaped(CAST);
                        if matches!(kind, "*" | "()" | "&str") {
                            self.stop(C_TYPE);
                        }
                        anew.push(Piece::new(Sort::Loose, format!("{value} as {kind}"), gap));
                        at = end;
                        continue;
                    }
                    // `{ "on" }` behind an `if` is a value, and no statement that lacks its end.
                    let is_a_value =
                        !inside.is_empty() && at_top(inside, ";").is_none() && !inside.iter().any(|one| one.is("{"));
                    let text = if piece.is("{") && is_a_value {
                        format!("{{ {} }}", self.expression(inside))
                    } else if piece.is("{") {
                        match self.statements(inside).as_str() {
                            "" => "{}".to_string(),
                            inner => format!("{{ {inner} }}"),
                        }
                    } else {
                        format!("{}{}{}", piece.text, self.expression(inside), pieces[close].text)
                    };
                    anew.push(Piece::new(Sort::Done, text, gap));
                    at = close + 1;
                }
                _ => {
                    anew.push(piece.clone());
                    at += 1;
                }
            }
        }
        anew
    }

    /// A name, written anew when it belongs to another language, and where it is over.
    fn named(&mut self, pieces: &[Piece], at: usize, before: Option<&Piece>) -> (Piece, usize) {
        let piece = &pieces[at];
        let as_it_is = (piece.clone(), at + 1);
        let made_here = before.is_some_and(|before| {
            before.is_one_of(&[".", "::"])
                || ["fn", "let", "mut", "struct", "enum", "mod", "const", "static"]
                    .iter()
                    .any(|word| before.named(word))
        });
        if made_here || self.known.makes(&piece.text) {
            return as_it_is;
        }
        let (path, end) = path_at(pieces, at);
        let close = pieces
            .get(end)
            .filter(|open| open.is("("))
            .and_then(|_| partner(pieces, end));
        if let Some(close) = close {
            if path == "sizeof" {
                return self.size_of(pieces, end, close);
            }
            if let Some(done) = self.call(&path, &pieces[end + 1..close]) {
                return (done, close + 1);
            }
        }
        if piece.text == "new" && pieces.get(at + 1).is_some_and(|next| next.sort == Sort::Name) {
            self.name("new");
            self.stop_shaped(MEMORY);
            return as_it_is;
        }
        if path == "math.pi" {
            self.name(&path);
            self.stop(PI);
            return (Piece::new(Sort::Name, "PI", piece.gap), end);
        }
        match self.lone(&piece.text, before) {
            Some(text) => (Piece::new(Sort::Name, text, piece.gap), at + 1),
            None => as_it_is,
        }
    }

    /// A name that is no call.
    fn lone(&mut self, name: &str, before: Option<&Piece>) -> Option<String> {
        let (help, anew) = match name {
            "HIGH" => (LEVELS, "true"),
            "LOW" => (LEVELS, "false"),
            "True" | "TRUE" => (TRUE_FALSE, "true"),
            "False" | "FALSE" => (TRUE_FALSE, "false"),
            "A0" => (ANALOG_READ, "ANALOG"),
            "A1" => (ANALOG_READ, "ANALOG_B"),
            "LED_BUILTIN" | "BUILTIN_LED" => (BOARD_LIGHT, "LED"),
            _ => {
                let of_a_type = before.is_some_and(|before| before.is_one_of(&[":", "->"]) || before.named("as"));
                if let Some(kind) = simple_type(name).filter(|kind| of_a_type && *kind != name) {
                    let kept = name == "String";
                    if !kept {
                        self.heard_of(name, C_TYPE);
                        return Some(kind.to_string());
                    }
                    return None;
                }
                if let Some(bits) = name.strip_prefix('B') {
                    if bits.len() > 2 && bits.chars().all(|bit| matches!(bit, '0' | '1')) {
                        self.heard_of(name, BINARY);
                        return Some(format!("0b{bits}"));
                    }
                }
                const NOT_ALONE: [&str; 27] = [
                    "NULL",
                    "nullptr",
                    "null",
                    "nil",
                    "PI",
                    "M_PI",
                    "OUTPUT",
                    "INPUT",
                    "INPUT_PULLUP",
                    "INPUT_PULLDOWN",
                    "Serial",
                    "Wire",
                    "SPI",
                    "WiFi",
                    "EEPROM",
                    "SPIFFS",
                    "LittleFS",
                    "ESP",
                    "cout",
                    "cin",
                    "endl",
                    "RISING",
                    "FALLING",
                    "CHANGE",
                    "MSBFIRST",
                    "LSBFIRST",
                    "WL_CONNECTED",
                ];
                let another_input = matches!(name, "A2" | "A3" | "A4" | "A5" | "A6" | "A7");
                if another_input {
                    self.name(name);
                    self.stop(ANALOG_READ);
                } else if NOT_ALONE.contains(&name) {
                    self.name(name);
                    self.stop(word_of(name)?.help);
                }
                return None;
            }
        };
        self.heard_of(name, help);
        Some(anew.to_string())
    }

    /// A call of a word from another language, written anew. Nothing when it is none.
    fn call(&mut self, path: &str, inside: &[Piece]) -> Option<Piece> {
        let given = arguments(inside);
        let done = |text: String| Some(Piece::new(Sort::Done, text, false));
        let loose = |text: String| Some(Piece::new(Sort::Loose, text, false));
        match (path, given.as_slice()) {
            ("digitalWrite", [pin, level]) => {
                self.heard_of(path, DIGITAL_WRITE);
                let text = self.set_level(pin, level);
                done(text)
            }
            ("digitalRead", [pin]) => {
                self.heard_of(path, DIGITAL_READ);
                let Some(handle) = self.handle(pin) else {
                    self.stop(DIGITAL_READ);
                    return done(String::new());
                };
                let asks = if handle == LIGHT { "is_on" } else { "is_high" };
                Some(Piece::new(Sort::Level, format!("{handle}.{asks}()"), false))
            }
            ("analogRead", [pin]) => {
                self.heard_of(path, ANALOG_READ);
                let handle = match joined(pin).as_str() {
                    "A0" | "ANALOG" => Some("knob".to_string()),
                    "A1" | "ANALOG_B" => Some("knob_b".to_string()),
                    _ if pin
                        .first()
                        .is_some_and(|pin| pin.sort == Sort::Name && !pin.text.starts_with('A')) =>
                    {
                        self.handle(pin)
                    }
                    _ => None,
                };
                match handle.filter(|handle| handle != LIGHT) {
                    Some(handle) => done(format!("{handle}.kilo()")),
                    None => {
                        self.stop(ANALOG_READ);
                        done(String::new())
                    }
                }
            }
            ("analogWrite", [pin, share]) => {
                self.heard_of(path, ANALOG_WRITE);
                let Some(handle) = self.handle(pin) else {
                    self.stop(ANALOG_WRITE);
                    return done(String::new());
                };
                // Arduino counts from 0 to 255. A number is written as its percent, and what is
                // worked out as the program runs is brought to the scale of a knob.
                let percent = match share {
                    [number] if number.sort == Sort::Number => number.text.parse::<u32>().ok(),
                    _ => None,
                }
                .map(|share| (share.min(255) * 100 + 127) / 255);
                let of_the_board = handle == LIGHT;
                done(match (percent, of_the_board) {
                    (Some(percent), true) => format!("{handle}.brightness({percent})"),
                    (Some(percent), false) => format!("{handle}.percent({percent})"),
                    (None, true) => format!("{handle}.brightness({} * 100 / 255)", self.tight(share)),
                    (None, false) => format!("{handle}.kilo({} * 1000 / 255)", self.tight(share)),
                })
            }
            ("delay" | "sleep_ms" | "time.sleep_ms" | "utime.sleep_ms" | "Thread.sleep", [time]) => {
                self.heard_of(path, if path == "delay" { DELAY } else { SLEEP });
                let time = self.expression(time);
                done(format!("wait_ms({time})"))
            }
            ("delayMicroseconds" | "usleep" | "sleep_us" | "time.sleep_us" | "utime.sleep_us", [time]) => {
                self.heard_of(path, DELAY_US);
                let time = self.expression(time);
                done(format!("wait_us({time})"))
            }
            ("sleep" | "time.sleep" | "utime.sleep", [time]) => {
                self.heard_of(path, SLEEP);
                let text = self.seconds(time);
                done(text)
            }
            ("map", [value, from, to, first, last]) => {
                self.heard_of(path, MAP);
                let plain = matches!(value, [number] if number.sort == Sort::Number);
                let value = if plain {
                    self.expression(value)
                } else {
                    format!("{} as i32", self.tight(value))
                };
                let mut ends = [from, to, first, last].map(|end| self.expression(end));
                // Arduino's own reading of a voltage goes to 1023, an ESP32's to 4095. Here
                // `kilo` goes to 1000.
                if ends[0] == "0" && matches!(ends[1].as_str(), "1023" | "1024" | "4095" | "4096") {
                    ends[1] = "1000".to_string();
                }
                let [from, to, first, last] = ends;
                done(format!("scale({value}, ({from}, {to}), ({first}, {last}))"))
            }
            ("constrain", [value, least, most]) => {
                self.heard_of(path, NUMBER_DOES_IT);
                self.stop_at_number(value);
                let (value, least, most) = (self.tight(value), self.expression(least), self.expression(most));
                done(format!("{value}.clamp({least}, {most})"))
            }
            ("min" | "max" | "fmin" | "fmax", [one, other]) => {
                self.heard_of(path, NUMBER_DOES_IT);
                let is_number = |pieces: &[Piece]| matches!(pieces, [number] if number.sort == Sort::Number);
                let (one, other) = if is_number(one) { (other, one) } else { (one, other) };
                self.stop_at_number(one);
                let (one, other) = (self.tight(one), self.expression(other));
                done(format!("{one}.{}({other})", path.trim_start_matches('f')))
            }
            ("abs" | "fabs", [value]) => {
                self.heard_of(path, NUMBER_DOES_IT);
                if let [number] | [_, number] = value {
                    let is_alone = value.len() == 1 || value[0].is("-");
                    if number.sort == Sort::Number && is_alone {
                        let kind = if number.text.contains('.') { "f32" } else { "i32" };
                        let value = joined(value);
                        return done(format!("({value}_{kind}).abs()"));
                    }
                }
                if let (true, [one, other]) = (path == "abs", split_at(value, "-").as_slice()) {
                    if !one.is_empty() && !other.is_empty() {
                        let (one, other) = (self.tight(one), self.expression(other));
                        return done(format!("{one}.abs_diff({other})"));
                    }
                }
                let value = self.tight(value);
                done(format!("{value}.abs()"))
            }
            ("sq", [value]) => {
                self.heard_of(path, NUMBER_DOES_IT);
                let value = self.tight(value);
                loose(format!("{value} * {value}"))
            }
            ("pow", [value, power]) => {
                if let Some(square) = self.squared(value, power) {
                    self.heard_of(path, SQUARE);
                    return loose(square);
                }
                self.heard_of(path, NUMBER_DOES_IT);
                let text = self.raised(value, power);
                done(text)
            }
            ("random", [first, after]) => {
                self.heard_of(path, RANDOM);
                let (first, after) = (self.expression(first), self.expression(after));
                loose(from_and_below(&first, &after, 0))
            }
            ("randint" | "random.randint", [first, last]) => {
                self.heard_of(path, RANDOM);
                let (first, last) = (self.expression(first), self.expression(last));
                loose(from_and_below(&first, &last, 1))
            }
            ("tone", [_, hertz, rest @ ..]) if rest.len() < 2 => {
                self.heard_of(path, TONE);
                let hertz = self.expression(hertz);
                let time = rest.first().map_or("200".to_string(), |time| self.expression(time));
                done(format!("buzzer.tone({hertz}, {time})"))
            }
            ("bitRead", [value, bit]) => {
                self.heard_of(path, BITS);
                let (value, bit) = (self.tight(value), self.tight(bit));
                loose(format!("({value} >> {bit}) & 1"))
            }
            ("bit", [bit]) => {
                self.heard_of(path, BITS);
                let bit = self.tight(bit);
                loose(format!("1 << {bit}"))
            }
            ("lowByte" | "highByte", [value]) => {
                self.heard_of(path, BITS);
                let value = self.tight(value);
                let taken = if path == "lowByte" { "& 0xFF" } else { ">> 8" };
                loose(format!("{value} {taken}"))
            }
            ("F" | "PSTR", [[text]]) if text.sort == Sort::Text => {
                self.name(path);
                Some(Piece::new(Sort::Text, text.text.clone(), false))
            }
            ("len" | "strlen", [list]) => {
                self.heard_of(path, LENGTH);
                let list = self.tight(list);
                done(format!("{list}.len()"))
            }
            ("isnan", [value]) => {
                self.heard_of(path, NOT_A_NUMBER);
                let value = self.tight(value);
                done(format!("{value}.is_nan()"))
            }
            ("strcmp", [one, other]) => {
                self.heard_of(path, SAME_TEXT);
                let (one, other) = (self.expression(one), self.expression(other));
                Some(Piece::new(Sort::Alike, format!("{one} == {other}"), false))
            }
            ("range", [end]) => {
                self.heard_of(path, RANGE);
                let end = self.expression(end);
                loose(format!("0..{end}"))
            }
            ("range", [begin, end]) => {
                self.heard_of(path, RANGE);
                let (begin, end) = (self.expression(begin), self.expression(end));
                loose(format!("{begin}..{end}"))
            }
            ("range", [begin, end, step]) => {
                self.heard_of(path, RANGE);
                let (begin, end, step) = (self.expression(begin), self.expression(end), self.expression(step));
                if step.starts_with('-') {
                    self.stop(RANGE);
                }
                done(format!("({begin}..{end}).step_by({step})"))
            }
            ("int" | "long" | "float" | "double" | "byte" | "word", [value]) => {
                if matches!(value, [text] if text.sort == Sort::Text) {
                    self.name(path);
                    self.stop(TEXT_TO_NUMBER);
                    return done(String::new());
                }
                self.heard_of(path, CAST);
                let value = self.tight(value);
                loose(format!("{value} as {}", simple_type(path)?))
            }
            ("println!" | "print!", [[text]]) if text.sort != Sort::Text => None,
            ("println!" | "print!", [sum, others @ ..])
                if at_top(sum, "+").is_some() && sum.iter().any(|one| one.sort == Sort::Text) =>
            {
                let shown = match self.with_its_marks(&given) {
                    Some(shown) => shown,
                    None if others.is_empty() => self.shown(sum)?,
                    None => return None,
                };
                self.shaped(IN_TEXT);
                done(written_out(shown, path == "println!"))
            }
            _ if PRINTS.contains(&path) => {
                let text = self.printed(path, &given);
                done(text)
            }
            _ => {
                // `name.equals("Lia")`
                if let (Some(name), [other]) = (path.strip_suffix(".equals"), given.as_slice()) {
                    self.heard_of(path, SAME_TEXT);
                    let other = self.expression(other);
                    return loose(format!("{name} == {other}"));
                }
                /// Names that are most often a student's own.
                const OFTEN_OWN: [&str; 13] = [
                    "map", "min", "max", "abs", "random", "bit", "word", "time", "setup", "exp", "log", "len", "range",
                ];
                if OFTEN_OWN.contains(&path) || is_a_word_of_rust(path) || simple_type(path).is_some() {
                    return None;
                }
                let first = path.split(['.', ':']).next()?;
                let an_object = matches!(
                    first,
                    "Serial" | "Wire" | "SPI" | "WiFi" | "EEPROM" | "SPIFFS" | "LittleFS" | "ESP" | "machine"
                );
                let word = word_of(path).or_else(|| word_of(first).filter(|_| an_object))?;
                self.name(path);
                self.stop(word.help);
                done(String::new())
            }
        }
    }

    /// A number written out does not know its own type before a dot: `5.max(x)`.
    fn stop_at_number(&mut self, pieces: &[Piece]) {
        let number = match pieces {
            [sign, number] if sign.is("-") => number,
            [number] => number,
            _ => return,
        };
        if number.sort == Sort::Number {
            self.stop(NUMBER_DOES_IT);
        }
    }

    fn set_level(&mut self, pin: &[Piece], level: &[Piece]) -> String {
        let Some(handle) = self.handle(pin) else {
            self.stop(DIGITAL_WRITE);
            return String::new();
        };
        let (on, off) = if handle == LIGHT {
            ("on", "off")
        } else {
            ("high", "low")
        };
        if let Some(level) = truth(level) {
            return format!("{handle}.{}()", if level { on } else { off });
        }
        let level = self.expression(level);
        let other_way = [format!("{handle}.is_low()"), format!("!{handle}.is_on()")];
        if other_way.contains(&level) {
            return format!("{handle}.toggle()");
        }
        format!("{handle}.set({level})")
    }

    /// `sleep(0.5)`, which counts in seconds.
    fn seconds(&mut self, time: &[Piece]) -> String {
        if let [number] = time {
            if let (Sort::Number, Ok(seconds)) = (number.sort, number.text.replace('_', "").parse::<f64>()) {
                let is_whole = |value: f64| (value - value.round()).abs() < 1e-6;
                for (each, word) in [(1e3, "wait_ms"), (1e6, "wait_us")] {
                    if is_whole(seconds * each) {
                        return format!("{word}({})", (seconds * each).round() as u64);
                    }
                }
            }
        }
        let time = self.tight(time);
        format!("wait_ms({time} * 1000)")
    }

    /// `count * count` for a name and a power of two. It needs no word, and it holds for numbers
    /// of every kind.
    fn squared(&mut self, value: &[Piece], power: &[Piece]) -> Option<String> {
        let ([name], [power]) = (value, power) else {
            return None;
        };
        if name.sort != Sort::Name || !["2", "2.0"].contains(&power.text.as_str()) {
            return None;
        }
        let name = self.tight(value);
        Some(format!("{name} * {name}"))
    }

    fn raised(&mut self, value: &[Piece], power: &[Piece]) -> String {
        let power = self.expression(power);
        match value {
            [number] if number.sort == Sort::Number && whole(&number.text).is_some() => {
                format!("{}_i32.pow({power})", number.text)
            }
            [number] if number.sort == Sort::Number => {
                self.stop(NUMBER_DOES_IT);
                String::new()
            }
            _ => format!("{}.pow({power})", self.tight(value)),
        }
    }

    /// `sizeof(pins) / sizeof(pins[0])`, which counts what is in a list.
    fn size_of(&mut self, pieces: &[Piece], open: usize, close: usize) -> (Piece, usize) {
        let gap = pieces[open - 1].gap;
        self.name("sizeof");
        let list = joined(&pieces[open + 1..close]);
        let divided = pieces.get(close + 1).is_some_and(|sign| sign.is("/"))
            && pieces.get(close + 2).is_some_and(|word| word.named("sizeof"));
        if divided {
            if let Some(end) = partner(pieces, close + 3) {
                self.say(SIZE_OF);
                return (Piece::new(Sort::Done, format!("{list}.len()"), gap), end + 1);
            }
        }
        self.stop(SIZE_OF);
        (Piece::new(Sort::Done, String::new(), gap), close + 1)
    }

    /// A text. Python also writes one between `'`, and has a kind with values inside it.
    fn text(&mut self, piece: &Piece) -> Piece {
        let text = piece.text.as_str();
        if text.starts_with(['f', 'F']) {
            self.stop(SPRINTF);
            return piece.clone();
        }
        let inside = text.strip_prefix('\'').and_then(|text| text.strip_suffix('\''));
        match inside {
            Some(inside) if inside.chars().count() > 1 && !inside.starts_with('\\') => {
                Piece::new(Sort::Text, format!("\"{}\"", inside.replace('"', "\\\"")), piece.gap)
            }
            _ => piece.clone(),
        }
    }

    /// A number without the letter C puts behind it.
    fn number(&mut self, text: &str) -> String {
        let lower = text.to_ascii_lowercase();
        let based = lower.starts_with("0x") || lower.starts_with("0b");
        let letters: &[char] = if based {
            &['u', 'U', 'l', 'L']
        } else {
            &['u', 'U', 'l', 'L', 'f', 'F']
        };
        let plain = text.trim_end_matches(letters);
        let complete = plain.ends_with(|last: char| last.is_ascii_hexdigit() || last == '.');
        if plain.len() == text.len() || !complete {
            return text.to_string();
        }
        self.shaped(SUFFIX);
        let fraction = !based && lower.ends_with('f');
        match fraction && !plain.contains(['.', 'e', 'E']) {
            true => format!("{plain}.0"),
            false => plain.to_string(),
        }
    }

    // ---- the signs between the values

    fn signs(&mut self, pieces: Vec<Piece>) -> Vec<Piece> {
        self.doubt |= pieces.windows(2).any(|pair| {
            let value = |piece: &Piece| match piece.sort {
                Sort::Sign => false,
                Sort::Name => !is_a_word_of_rust(&piece.text) && !matches!(piece.text.as_str(), "and" | "or" | "not"),
                _ => true,
            };
            value(&pair[0]) && value(&pair[1]) && !pair[1].in_brackets()
        });
        let mut pieces = match self.question(&pieces) {
            Some(anew) => anew,
            None => pieces,
        };
        self.words_for_signs(&mut pieces);
        fold_levels(&mut pieces);
        self.fold_alike(&mut pieces);
        while let Some(at) = pieces.iter().position(|piece| piece.is("**")) {
            let begin = begin_of_value(&pieces, at);
            let Some(end) = end_of_value(&pieces, at + 1).filter(|_| begin < at) else {
                self.shaped(NUMBER_DOES_IT);
                self.doubt = true;
                break;
            };
            let (value, power) = (pieces[begin..at].to_vec(), pieces[at + 1..end].to_vec());
            let gap = pieces[begin].gap;
            let anew = if let Some(square) = self.squared(&value, &power) {
                self.shaped(SQUARE);
                Piece::new(Sort::Loose, square, gap)
            } else {
                self.shaped(NUMBER_DOES_IT);
                Piece::new(Sort::Done, self.raised(&value, &power), gap)
            };
            pieces.splice(begin..end, [anew]);
        }
        if pieces.iter().any(|piece| piece.is_one_of(&["++", "--"])) {
            self.stop_shaped(PLUS_PLUS);
        }
        let joins_texts = pieces
            .windows(2)
            .any(|pair| pair[0].is("+") && pair[1].sort == Sort::Text || pair[0].sort == Sort::Text && pair[1].is("+"));
        if joins_texts {
            self.stop_shaped(SPRINTF);
        }
        put_brackets(&mut pieces);
        pieces
    }

    /// `fast ? 100 : 500`
    fn question(&mut self, pieces: &[Piece]) -> Option<Vec<Piece>> {
        let mark = pieces.iter().position(|piece| piece.is("?"))?;
        let mut inner = 0;
        let colon = pieces.iter().enumerate().skip(mark + 1).find_map(|(at, piece)| {
            if piece.is("?") {
                inner += 1;
            } else if piece.is(":") {
                if inner == 0 {
                    return Some(at);
                }
                inner -= 1;
            }
            None
        })?;
        let begin = pieces[..mark]
            .iter()
            .rposition(|piece| piece.is_one_of(&["=", "=>", "+=", "-=", "*=", "/="]) || piece.named("return"))
            .map_or(0, |at| at + 1);
        if begin == mark || colon == mark + 1 || colon + 1 == pieces.len() {
            return None;
        }
        self.shaped(TERNARY);
        let mut part = |range: std::ops::Range<usize>| joined(&self.signs(pieces[range].to_vec()));
        let asked = part(begin..mark);
        let (yes, no) = (part(mark + 1..colon), part(colon + 1..pieces.len()));
        let asked = match &pieces[begin..mark] {
            [all] if all.in_brackets() => asked[1..asked.len() - 1].to_string(),
            _ => asked,
        };
        let mut anew = pieces[..begin].to_vec();
        let text = format!("if {asked} {{ {yes} }} else {{ {no} }}");
        anew.push(Piece::new(Sort::Loose, text, pieces[begin].gap));
        Some(anew)
    }

    /// `and`, `or` and `not`.
    fn words_for_signs(&mut self, pieces: &mut Vec<Piece>) {
        for at in (0..pieces.len()).rev() {
            let between = at > 0 && at + 1 < pieces.len();
            let sign = match pieces[at].text.as_str() {
                "and" if between && pieces[at].sort == Sort::Name => "&&",
                "or" if between && pieces[at].sort == Sort::Name => "||",
                "not" if at + 1 < pieces.len() && pieces[at].sort == Sort::Name => "!",
                _ => continue,
            };
            let word = pieces[at].text.clone();
            self.shaped(SIGN_WORDS);
            self.name(&word);
            pieces[at] = Piece::new(Sort::Sign, sign, pieces[at].gap);
            if sign != "!" {
                continue;
            }
            // In Python `not a == b` asks whether they differ. In Rust `!` belongs to `a`.
            let until = pieces[at + 1..]
                .iter()
                .position(|piece| piece.is_one_of(&["&&", "||"]))
                .map_or(pieces.len(), |length| at + 1 + length);
            let compares = pieces[at + 1..until]
                .iter()
                .any(|piece| piece.is_one_of(&["==", "!=", "<", ">", "<=", ">="]));
            pieces[at + 1].gap = false;
            if compares {
                let text = format!("({})", joined(&pieces[at + 1..until]));
                pieces.splice(at + 1..until, [Piece::new(Sort::Done, text, false)]);
            }
        }
    }

    /// `strcmp(a, b) == 0`
    fn fold_alike(&mut self, pieces: &mut Vec<Piece>) {
        while let Some(at) = pieces.iter().position(|piece| piece.sort == Sort::Alike) {
            let compared = pieces
                .get(at + 1)
                .filter(|sign| sign.is_one_of(&["==", "!="]))
                .filter(|_| pieces.get(at + 2).is_some_and(|zero| zero.text == "0"))
                .map(|sign| sign.is("=="));
            let turned = at > 0 && pieces[at - 1].is("!");
            let same = match compared {
                Some(same) => {
                    pieces.drain(at + 1..at + 3);
                    same
                }
                None if turned => true,
                None => {
                    // Asked alone, C's answer is "yes" when the two differ.
                    self.stop(SAME_TEXT);
                    true
                }
            };
            let text = match same {
                true => pieces[at].text.clone(),
                false => pieces[at].text.replacen(" == ", " != ", 1),
            };
            let mut gap = pieces[at].gap;
            let mut place = at;
            if turned && compared.is_none() {
                place = at - 1;
                gap = pieces[place].gap;
                pieces.remove(place);
            }
            pieces[place] = Piece::new(Sort::Loose, text, gap);
        }
    }

    // ---- printing

    /// A print of any of the three languages.
    fn printed(&mut self, path: &str, given: &[&[Piece]]) -> String {
        let help = match path {
            "printf" | "puts" | "System.out.println" => PRINTF,
            "print" => PY_PRINT,
            _ => SERIAL_PRINT,
        };
        self.heard_of(path, help);
        let ends_line = matches!(path, "Serial.println" | "puts" | "System.out.println" | "console.log");
        if let Some(parts) = self.with_its_marks(given) {
            return written_out(parts, ends_line || path == "print");
        }
        let parts = match path {
            "print" => return self.print_of_python(given),
            "printf" | "Serial.printf" => self.printed_with_marks(given),
            "console.log" => {
                let mut parts = Vec::new();
                for (index, one) in given.iter().enumerate() {
                    if index > 0 {
                        parts.push(Shown::Words(" ".to_string()));
                    }
                    parts.extend(self.shown(one).unwrap_or_default());
                }
                Some(parts)
            }
            _ => match given {
                [] if ends_line => Some(Vec::new()),
                [one] => self.shown(one),
                [value, how] => {
                    // `Serial.println(value, HEX)`, `Serial.println(volts, 2)`
                    let mark = match joined(how).as_str() {
                        "DEC" => Some("{}".to_string()),
                        "HEX" => Some("{:X}".to_string()),
                        "OCT" => Some("{:o}".to_string()),
                        "BIN" => Some("{:b}".to_string()),
                        places => whole(places).map(|places| format!("{{:.{places}}}")),
                    };
                    let value = self.expression(value);
                    mark.map(|mark| vec![Shown::Value(mark, value)])
                }
                _ => None,
            },
        };
        match parts {
            Some(parts) => written_out(parts, ends_line),
            None => {
                self.stop(help);
                String::new()
            }
        }
    }

    /// `"{} of {}", count, all` and `"{} of {}" + count, all`: the text has a place for each value
    /// already, the way Rust wants it.
    fn with_its_marks(&mut self, given: &[&[Piece]]) -> Option<Vec<Shown>> {
        let (first, others) = given.split_first()?;
        let mut parts = Vec::new();
        let mut values: Vec<&[Piece]> = Vec::new();
        let mut places = 0;
        for part in split_at(without_brackets(first), "+") {
            match part {
                [one] if one.sort == Sort::Text => {
                    let (words, _) = words_of(one).filter(|(_, of_python)| !of_python)?;
                    // `"{" + a + "}"` is no place, and shows two braces.
                    places += places_in(&words);
                    parts.push(Shown::Words(words));
                }
                _ => values.push(part),
            }
        }
        values.extend(others);
        // `end=""` tells Python how to print, and is not shown.
        let is_named = |value: &&[Piece]| value.get(1).is_some_and(|sign| sign.is("="));
        if places == 0 || places != values.len() || values.iter().any(is_named) {
            return None;
        }
        for value in values {
            let value = match whole_call(value) {
                Some((path, inner)) if matches!(path.as_str(), "String" | "str") && inner.len() == 1 => inner[0],
                _ => value,
            };
            parts.push(Shown::Value(String::new(), self.expression(value)));
        }
        Some(parts)
    }

    /// `printf("count %d\n", count)`
    fn printed_with_marks(&mut self, given: &[&[Piece]]) -> Option<Vec<Shown>> {
        let ([text], values) = given.split_first()? else {
            return None;
        };
        let (words, _) = words_of(text)?;
        let values = values.iter().map(|value| self.expression(value)).collect();
        filled(&words, values)
    }

    /// `print("count", count, end="")`
    fn print_of_python(&mut self, given: &[&[Piece]]) -> String {
        let mut parts: Vec<Shown> = Vec::new();
        let mut ends_line = true;
        for one in given {
            if let [word, sign, value @ ..] = one {
                if sign.is("=") && word.named("end") {
                    match value {
                        [text] if text.text.len() == 2 => ends_line = false,
                        [text] => {
                            ends_line = false;
                            parts.extend(self.shown(std::slice::from_ref(text)).unwrap_or_default());
                        }
                        _ => self.stop(PY_PRINT),
                    }
                    continue;
                }
                if sign.is("=") && word.named("sep") {
                    self.stop(PY_PRINT);
                    continue;
                }
            }
            if !parts.is_empty() {
                parts.push(Shown::Words(" ".to_string()));
            }
            match self.shown(one) {
                Some(shown) => parts.extend(shown),
                None => self.stop(PY_PRINT),
            }
        }
        written_out(parts, ends_line)
    }

    /// What one value of a print shows. Nothing when it cannot be told.
    fn shown(&mut self, one: &[Piece]) -> Option<Vec<Shown>> {
        let one = without_brackets(one);
        if let [text] = one {
            if text.sort == Sort::Text {
                let (words, of_python) = words_of(text)?;
                return match of_python {
                    true => self.filled_inside(&words),
                    false => Some(vec![Shown::Words(braces_doubled(&words))]),
                };
            }
        }
        if let [text, sign, rest @ ..] = one {
            // `"{} and {}".format(a, b)`
            let formats =
                text.sort == Sort::Text && sign.is(".") && rest.first().is_some_and(|word| word.named("format"));
            if formats && rest.get(1).is_some_and(|open| open.is("(")) && partner(rest, 1) == Some(rest.len() - 1) {
                let (words, _) = words_of(text)?;
                let values = arguments(&rest[2..rest.len() - 1]);
                let mut values = values
                    .iter()
                    .map(|value| self.expression(value))
                    .collect::<Vec<_>>()
                    .into_iter();
                let shown = marks_of_python(&words, |inside| inside.is_empty().then(|| values.next()).flatten())?;
                return values.next().is_none().then_some(shown);
            }
            // `"count %d" % count`
            if text.sort == Sort::Text && sign.is("%") {
                let (words, _) = words_of(text)?;
                let all = rest.first().is_some_and(|open| open.is("(")) && partner(rest, 0) == Some(rest.len() - 1);
                let values = match all {
                    true => arguments(&rest[1..rest.len() - 1]),
                    false => vec![rest],
                };
                let values = values.iter().map(|value| self.expression(value)).collect();
                return filled(&words, values);
            }
        }
        let texts = |part: &[Piece]| {
            let first = part.first();
            let made = whole_call(part).is_some_and(|(path, _)| matches!(path.as_str(), "String" | "str" | "F"));
            first.is_some_and(|first| first.sort == Sort::Text) || made
        };
        let parts = split_at(one, "+");
        if parts.len() > 1 && parts.iter().any(|part| texts(part)) {
            let mut all = Vec::new();
            for part in parts {
                all.extend(self.shown(part)?);
            }
            return Some(all);
        }
        if let Some((path, given)) = whole_call(one) {
            match (path.as_str(), given.as_slice()) {
                ("String" | "str" | "F", [inner]) => return self.shown(inner),
                ("String", [value, places]) => {
                    let places = whole(&joined(places))?;
                    let value = self.expression(value);
                    return Some(vec![Shown::Value(format!("{{:.{places}}}"), value)]);
                }
                _ => {}
            }
        }
        let value = self.expression(one);
        (!value.is_empty()).then(|| vec![Shown::Value("{}".to_string(), value)])
    }

    /// `f"it is {degrees:.1f} C"`
    fn filled_inside(&mut self, words: &str) -> Option<Vec<Shown>> {
        marks_of_python(words, |inside| {
            let pieces = pieces_of(&inside.replace("\\\"", "\"").replace("\\'", "'"))?;
            let value = self.expression(&pieces);
            (!value.is_empty()).then_some(value)
        })
    }
}

/// The light on the board, as the board hands it out.
const LIGHT: &str = "board.led";

/// The ways to print of the three languages.
const PRINTS: [&str; 9] = [
    "Serial.println",
    "Serial.print",
    "Serial.printf",
    "Serial.write",
    "printf",
    "puts",
    "print",
    "console.log",
    "System.out.println",
];

/// Joins a statement to the ones before it.
fn add(text: &mut String, next: &str) {
    if !text.is_empty() && !next.is_empty() {
        text.push(' ');
    }
    text.push_str(next);
}

fn block(head: &str, inner: &str) -> String {
    match inner {
        "" => format!("{head} {{}}"),
        inner => format!("{head} {{ {inner} }}"),
    }
}

/// How many pieces the statement at the beginning has, and how it is over.
fn end_of_statement(pieces: &[Piece]) -> (usize, End) {
    /// Behind these a brace begins what belongs to them, also after a `=`.
    const DECIDE: [&str; 8] = ["if", "while", "else", "match", "for", "elif", "loop", "switch"];
    let decides = pieces
        .first()
        .is_some_and(|first| DECIDE.iter().any(|word| first.named(word)));
    let mut of_a_value = false;
    let mut at = 0;
    while at < pieces.len() {
        let piece = &pieces[at];
        if piece.is(";") {
            return (at, End::Semicolon);
        }
        if piece.is("}") {
            return (at, End::Close);
        }
        of_a_value |= piece.is("=");
        let belongs = piece.is_one_of(&["(", "["]) || piece.is("{") && of_a_value && !decides;
        if belongs {
            match partner(pieces, at) {
                Some(close) => {
                    at = close + 1;
                    continue;
                }
                None if !piece.is("{") => return (pieces.len(), End::Line),
                None => {}
            }
        }
        if piece.is("{") {
            return (at, End::Brace);
        }
        at += 1;
    }
    (pieces.len(), End::Line)
}

/// Whether a question goes on behind its first brackets: `(a) && (b)`, `(a + b).abs() > 3`.
fn goes_on(next: Option<&Piece>) -> bool {
    next.is_some_and(|next| {
        next.is_one_of(&[
            "==", "!=", "<", ">", "<=", ">=", "&&", "||", "+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>", ".", "?",
            "**",
        ]) || ["and", "or", "as", "is", "in"].iter().any(|word| next.named(word))
    })
}

/// What a function takes, when what stands behind the name is a list of it: empty, `void`, or
/// each with its type. `int count(5);` is no function.
fn parameters_of(behind: &[Piece]) -> Option<&[Piece]> {
    if !behind.first()?.is("(") {
        return None;
    }
    let inside = &behind[1..partner(behind, 0)?];
    let typed = c_type(inside).is_some_and(|(_, used)| used == inside.len() || !inside[used].is("("));
    (inside.is_empty() || typed).then_some(inside)
}

/// `int count`, `const char* name`, `int list[]`, as Rust writes what a function takes.
fn parameter(pieces: &[Piece]) -> Option<String> {
    let (kind, used) = c_type(pieces)?;
    let lent = pieces.get(used).is_some_and(|sign| sign.is("&"));
    let at = used + usize::from(lent);
    let name = pieces.get(at).filter(|name| name.sort == Sort::Name)?;
    if is_a_word_of_rust(&name.text) || matches!(kind, "*" | "()") {
        return None;
    }
    let kind = match &pieces[at + 1..] {
        [] if lent => format!("&mut {kind}"),
        [] => kind.to_string(),
        [open, .., close] if open.is("[") && close.is("]") => format!("&[{kind}]"),
        _ => return None,
    };
    Some(format!("{}: {kind}", name.text))
}

/// Whether a value is written out in the sketch, and not worked out from others.
fn is_written_out(value: &[Piece]) -> bool {
    match value {
        [one] => matches!(one.sort, Sort::Number | Sort::Text) || truth(value).is_some(),
        [sign, one] => sign.is("-") && one.sort == Sort::Number,
        _ => false,
    }
}

fn zero_of(kind: &str) -> &'static str {
    match kind {
        "f32" | "f64" => "0.0",
        "bool" => "false",
        "char" => "' '",
        _ => "0",
    }
}

/// A whole number that has to be a fraction gets its point.
fn as_kind(kind: &str, text: String) -> String {
    let digits = text.trim_start_matches('-');
    let is_whole = !digits.is_empty() && digits.chars().all(|digit| digit.is_ascii_digit() || digit == '_');
    match kind {
        "f32" | "f64" if is_whole => format!("{text}.0"),
        _ => text,
    }
}

/// The type a constant should have here. C has `int` for everything. The number of a pin is a
/// `u8` here, and what counts or waits takes a `u32`.
fn type_of_constant(kind: &'static str, name: &str, value: &str) -> &'static str {
    if !matches!(kind, "i32" | "u32") {
        return kind;
    }
    const SMALL: [&str; 12] = [
        "pin", "led", "button", "btn", "relay", "buzzer", "trig", "echo", "sda", "scl", "addr", "servo",
    ];
    let name = name.to_ascii_lowercase();
    match whole(value) {
        Some(number) if (0..=255).contains(&number) && SMALL.iter().any(|word| name.contains(word)) => "u8",
        Some(number) if number < 0 => "i32",
        _ => "u32",
    }
}

/// `random(first, after)`, where the last one may be reached (`more` is 1) or not.
pub(crate) fn from_and_below(first: &str, last: &str, more: i64) -> String {
    let count = match (whole(first), whole(last)) {
        (Some(first), Some(last)) => (last - first + more).to_string(),
        _ if first == "0" && more == 0 => last.to_string(),
        _ if first == "0" => format!("{last} + {more}"),
        _ if more == 0 => format!("{last} - {first}"),
        _ => format!("{last} - {first} + {more}"),
    };
    match first {
        "0" => format!("random({count})"),
        first => format!("{first} + random({count})"),
    }
}

/// `button.is_high() == false` is `button.is_low()`.
fn fold_levels(pieces: &mut Vec<Piece>) {
    let turned = |level: &str| -> String {
        if let Some(name) = level.strip_suffix(".is_high()") {
            format!("{name}.is_low()")
        } else if let Some(name) = level.strip_suffix(".is_low()") {
            format!("{name}.is_high()")
        } else if let Some(level) = level.strip_prefix('!') {
            level.to_string()
        } else {
            format!("!{level}")
        }
    };
    let ends_there = |piece: Option<&Piece>| {
        piece.is_none_or(|piece| {
            piece.is_one_of(&["&&", "||", "=", "=>"]) || is_a_word_of_rust(&piece.text)
        })
    };
    let mut at = 0;
    while at < pieces.len() {
        if pieces[at].sort != Sort::Level {
            at += 1;
            continue;
        }
        let compares = |piece: Option<&Piece>| {
            piece
                .filter(|piece| piece.is_one_of(&["==", "!="]))
                .map(|piece| piece.is("=="))
        };
        let behind = compares(pieces.get(at + 1))
            .zip(pieces.get(at + 2).and_then(|value| truth(std::slice::from_ref(value))))
            .filter(|_| ends_there(pieces.get(at + 3)));
        if let Some((equal, value)) = behind {
            if equal != value {
                pieces[at].text = turned(&pieces[at].text);
            }
            pieces.drain(at + 1..at + 3);
        }
        let before = (at >= 2)
            .then(|| compares(pieces.get(at - 1)).zip(truth(std::slice::from_ref(&pieces[at - 2]))))
            .flatten()
            .filter(|_| ends_there(at.checked_sub(3).map(|at| &pieces[at])));
        if let Some((equal, value)) = before {
            if equal != value {
                pieces[at].text = turned(&pieces[at].text);
            }
            pieces[at].gap = pieces[at - 2].gap;
            pieces.drain(at - 2..at);
            at -= 2;
        }
        while at > 0 && pieces[at - 1].is("!") {
            pieces[at].text = turned(&pieces[at].text);
            pieces[at].gap = pieces[at - 1].gap;
            pieces.remove(at - 1);
            at -= 1;
        }
        at += 1;
    }
}

/// Puts brackets around what would be read another way beside its neighbors: `x as i32 < 5`.
fn put_brackets(pieces: &mut [Piece]) {
    const APART: [&str; 13] = ["=", ",", "=>", ":", "+=", "-=", "*=", "/=", "%=", "|=", "&=", ";", ".."];
    for at in 0..pieces.len() {
        if pieces[at].sort != Sort::Loose {
            continue;
        }
        let beside =
            |piece: Option<&Piece>| piece.is_some_and(|piece| piece.sort == Sort::Sign && !piece.is_one_of(&APART));
        let before = at.checked_sub(1).map(|at| &pieces[at]);
        if beside(before) || beside(pieces.get(at + 1)) {
            let text = format!("({})", pieces[at].text);
            pieces[at] = Piece::new(Sort::Done, text, pieces[at].gap);
        }
    }
}

// ---------------------------------------------------------------------- texts with values

/// What stands between the quotation marks, as a text of Rust has it, and whether it is a text
/// of Python with values inside. Nothing when it has something in it that Rust writes another
/// way.
fn words_of(text: &Piece) -> Option<(String, bool)> {
    let raw = text.text.as_str();
    let of_python = raw.starts_with(['f', 'F']);
    let quoted = raw.trim_start_matches(['f', 'F']);
    let mark = quoted.chars().next().filter(|mark| matches!(mark, '"' | '\''))?;
    let inside = quoted.strip_prefix(mark)?.strip_suffix(mark)?;
    let mut words = String::new();
    let mut letters = inside.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\\' => {
                let next = letters.next()?;
                words.push('\\');
                words.push(next);
                match next {
                    'n' | 'r' | 't' | '\\' | '0' | '"' | '\'' => {}
                    'x' => {
                        let (high, low) = (letters.next()?, letters.next()?);
                        if !matches!(high, '0'..='7') || !low.is_ascii_hexdigit() {
                            return None;
                        }
                        words.push(high);
                        words.push(low);
                    }
                    _ => return None,
                }
            }
            '"' => words.push_str("\\\""),
            letter => words.push(letter),
        }
    }
    Some((words, of_python))
}

fn braces_doubled(words: &str) -> String {
    words.replace('{', "{{").replace('}', "}}")
}

/// How many values a text of Rust has places for.
pub(crate) fn places_in(said: &str) -> usize {
    let mut in_order = 0;
    let mut by_number = 0;
    let mut rest = said;
    while let Some(open) = rest.find('{') {
        rest = &rest[open + 1..];
        if let Some(behind) = rest.strip_prefix('{') {
            rest = behind;
            continue;
        }
        let Some(close) = rest.find('}') else {
            break;
        };
        let name = rest[..close].split(':').next().unwrap_or_default().trim();
        if name.is_empty() {
            in_order += 1;
        } else if let Ok(number) = name.parse::<usize>() {
            by_number = by_number.max(number + 1);
        }
        rest = &rest[close + 1..];
    }
    in_order.max(by_number)
}

/// A `println!` with these parts, or a `print!` when the line goes on.
fn written_out(parts: Vec<Shown>, mut ends_line: bool) -> String {
    let mut text = String::new();
    let mut values = String::new();
    for part in parts {
        match part {
            Shown::Words(words) => text.push_str(&words),
            Shown::Value(mark, value) => {
                text.push_str(&mark);
                values.push_str(", ");
                values.push_str(&value);
            }
        }
    }
    if !ends_line && text.ends_with("\\n") && !text.ends_with("\\\\n") {
        text.truncate(text.len() - 2);
        ends_line = true;
    }
    let word = if ends_line { "println!" } else { "print!" };
    match text.is_empty() && ends_line {
        true => format!("{word}()"),
        false => format!("{word}(\"{text}\"{values})"),
    }
}

/// A text with the marks of C, `%d` and the like, with those of Rust. Nothing when it has not this
/// many.
pub(crate) fn with_marks_of_rust(words: &str, many: usize) -> Option<String> {
    let parts = filled(words, vec![String::new(); many])?;
    let written = parts.into_iter().map(|part| match part {
        Shown::Words(words) => words,
        Shown::Value(mark, _) => mark,
    });
    Some(written.collect())
}

/// A text of C with its marks, `%d` and the like, and the values for them.
fn filled(words: &str, values: Vec<String>) -> Option<Vec<Shown>> {
    let mut shown = Vec::new();
    let mut plain = String::new();
    let mut values = values.into_iter();
    let mut letters = words.chars().peekable();
    while let Some(letter) = letters.next() {
        if letter != '%' {
            plain.push(letter);
            continue;
        }
        if letters.peek() == Some(&'%') {
            letters.next();
            plain.push('%');
            continue;
        }
        let mut how = String::new();
        let kind = loop {
            let next = letters.next()?;
            if next.is_ascii_alphabetic() && !matches!(next, 'l' | 'h' | 'z') {
                break next;
            }
            if !matches!(next, 'l' | 'h' | 'z') {
                how.push(next);
            }
        };
        let left = how.contains('-');
        let how = how.replace(['-', ' '], "");
        if !how
            .chars()
            .all(|sign| sign.is_ascii_digit() || matches!(sign, '.' | '+' | '#'))
        {
            return None;
        }
        let aligned = match (how.is_empty() || how.starts_with('.'), left, kind) {
            (false, true, _) => "<",
            (false, false, 's' | 'c') => ">",
            _ => "",
        };
        let shape = match kind {
            'd' | 'i' | 'u' | 's' | 'c' | 'f' | 'F' | 'g' => "",
            'x' => "x",
            'X' => "X",
            'o' => "o",
            'e' => "e",
            _ => return None,
        };
        let inside = format!("{aligned}{how}{shape}");
        let mark = if inside.is_empty() {
            "{}".to_string()
        } else {
            format!("{{:{inside}}}")
        };
        shown.push(Shown::Words(braces_doubled(&std::mem::take(&mut plain))));
        shown.push(Shown::Value(mark, values.next()?));
    }
    shown.push(Shown::Words(braces_doubled(&plain)));
    values.next().is_none().then_some(shown)
}

/// A text of Python with its marks, `{}` or `{name:.1f}`. `value` gives the value for what
/// stands inside a mark.
fn marks_of_python(words: &str, mut value: impl FnMut(&str) -> Option<String>) -> Option<Vec<Shown>> {
    let mut shown = Vec::new();
    let mut rest = words;
    while let Some(at) = rest.find(['{', '}']) {
        let (plain, from_here) = rest.split_at(at);
        shown.push(Shown::Words(plain.to_string()));
        if from_here.starts_with("{{") || from_here.starts_with("}}") {
            shown.push(Shown::Words(from_here[..2].to_string()));
            rest = &from_here[2..];
            continue;
        }
        let (inside, behind) = from_here.strip_prefix('{')?.split_once('}')?;
        let (inside, how) = match inside.rsplit_once(':') {
            Some((inside, how)) if !inside.ends_with(':') => (inside, how),
            _ => (inside, ""),
        };
        let (inside, debug) = match inside.strip_suffix("!r") {
            Some(inside) => (inside, "?"),
            None => (inside, ""),
        };
        let how = how.trim_end_matches(['f', 'd', 's']);
        let known = how.chars().all(|sign| {
            sign.is_ascii_digit() || matches!(sign, '.' | '<' | '>' | '^' | '+' | '#' | 'x' | 'X' | 'o' | 'b')
        });
        if !known || inside.ends_with('=') {
            return None;
        }
        let mark = match format!("{how}{debug}").as_str() {
            "" => "{}".to_string(),
            how => format!("{{:{how}}}"),
        };
        shown.push(Shown::Value(mark, value(inside.trim())?));
        rest = behind;
    }
    shown.push(Shown::Words(rest.to_string()));
    Some(shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line as it is written here, when it stands inside `main`.
    fn anew(line: &str) -> Option<String> {
        let line = format!("        {line}");
        read(&line, &Known::default(), 0)?
            .line
            .map(|line| line.trim_start().to_string())
    }

    /// The same for a line outside every function.
    fn outside(line: &str) -> Option<String> {
        read(line, &Known::default(), 0)?.line
    }

    fn check(pairs: &[(&str, &str)], write: fn(&str) -> Option<String>) {
        let wrong: Vec<String> = pairs
            .iter()
            .filter_map(|(there, here)| {
                let written = write(there);
                (written.as_deref() != Some(*here)).then(|| format!("{there}\n  wanted {here:?}\n  got    {written:?}"))
            })
            .collect();
        assert!(
            wrong.is_empty(),
            "{} of {}:\n{}",
            wrong.len(),
            pairs.len(),
            wrong.join("\n")
        );
    }

    #[test]
    fn lines_of_arduino_are_written_anew() {
        check(
            &[
                ("digitalWrite(13, HIGH);", "board.led.on();"),
                ("digitalWrite(LED_BUILTIN, LOW);", "board.led.off();"),
                ("digitalWrite(5, HIGH);", "pin_5.high();"),
                ("digitalWrite(ledPin, HIGH);", "led.high();"),
                ("digitalWrite(LED_PIN, LOW);", "led.low();"),
                ("digitalWrite(led, HIGH);", "led_pin.high();"),
                ("digitalWrite(13, !digitalRead(13));", "board.led.toggle();"),
                ("digitalWrite(ledPin, !digitalRead(ledPin));", "led.toggle();"),
                ("digitalWrite(ledPin, ledState);", "led.set(ledState);"),
                (
                    "digitalWrite(ledPin, digitalRead(buttonPin));",
                    "led.set(button.is_high());",
                ),
                ("digitalWrite(D5, HIGH);", "pin_5.high();"),
                ("delay(500);", "wait_ms(500);"),
                ("delay(PAUSE);", "wait_ms(PAUSE);"),
                ("delay(1000UL);", "wait_ms(1000);"),
                ("delay(500);  // half a second", "wait_ms(500);  // half a second"),
                ("delayMicroseconds(10);", "wait_us(10);"),
                ("pinMode(13, OUTPUT);", ""),
                ("pinMode(5, OUTPUT);", "let mut pin_5 = board.output(5);"),
                ("pinMode(ledPin, OUTPUT);", "let mut led = board.output(ledPin);"),
                (
                    "pinMode(buttonPin, INPUT_PULLUP);",
                    "let button = board.input_pullup(buttonPin);",
                ),
                ("pinMode(BUTTON_PIN, INPUT);", "let button = board.input(BUTTON_PIN);"),
                ("Serial.begin(9600);", ""),
                ("Serial.println(\"hello\");", "println!(\"hello\");"),
                // The text is written for Rust already, but for the word before it.
                (
                    "Serial.println(\"{} of {}\", count, all);",
                    "println!(\"{} of {}\", count, all);",
                ),
                (
                    "Serial.println(\"{:.1} C\" + String(degrees));",
                    "println!(\"{:.1} C\", degrees);",
                ),
                ("Serial.print(\"count \");", "print!(\"count \");"),
                ("Serial.println(count);", "println!(\"{}\", count);"),
                (
                    "Serial.println(\"count: \" + String(count));",
                    "println!(\"count: {}\", count);",
                ),
                (
                    "Serial.println(\"t \" + String(t, 1) + \" C\");",
                    "println!(\"t {:.1} C\", t);",
                ),
                ("Serial.println(value, HEX);", "println!(\"{:X}\", value);"),
                ("Serial.println(volts, 2);", "println!(\"{:.2}\", volts);"),
                ("Serial.println();", "println!();"),
                ("Serial.print(F(\"hello\"));", "print!(\"hello\");"),
                ("Serial.println('a');", "println!(\"a\");"),
                (
                    "Serial.printf(\"t=%d h=%.1f\\n\", t, h);",
                    "println!(\"t={} h={:.1}\", t, h);",
                ),
                ("Serial.println(digitalRead(5));", "println!(\"{}\", pin_5.is_high());"),
                ("Serial.println(\"{\" + String(a) + \"}\");", "println!(\"{{{}}}\", a);"),
                ("if (digitalRead(2) == LOW) {", "if pin_2.is_low() {"),
                ("if (digitalRead(buttonPin) == HIGH) {", "if button.is_high() {"),
                ("if (LOW == digitalRead(buttonPin)) {", "if button.is_low() {"),
                ("if (!digitalRead(buttonPin)) {", "if button.is_low() {"),
                (
                    "if (digitalRead(2) != LOW && count > 3) {",
                    "if pin_2.is_high() && count > 3 {",
                ),
                ("if (buttonState == HIGH) {", "if buttonState == true {"),
                ("int reading = digitalRead(7);", "let reading = pin_7.is_high();"),
                ("analogWrite(9, 128);", "pin_9.percent(50);"),
                ("analogWrite(ledPin, 255);", "led.percent(100);"),
                ("analogWrite(ledPin, brightness);", "led.kilo(brightness * 1000 / 255);"),
                ("analogWrite(LED_BUILTIN, 20);", "board.led.brightness(8);"),
                ("int value = analogRead(A0);", "let value = knob.kilo();"),
                ("int value = analogRead(potPin);", "let value = pot.kilo();"),
                (
                    "int angle = map(value, 0, 1023, 0, 180);",
                    "let angle = scale(value as i32, (0, 1000), (0, 180));",
                ),
                (
                    "value = map(value, 0, 100, 0, 255);",
                    "value = scale(value as i32, (0, 100), (0, 255));",
                ),
                ("x = constrain(x, 0, 255);", "x = x.clamp(0, 255);"),
                ("int biggest = max(a, b);", "let biggest = a.max(b);"),
                ("int least = min(10, b);", "let least = b.min(10);"),
                ("int apart = abs(a - b);", "let apart = a.abs_diff(b);"),
                ("int plus = abs(-5);", "let plus = (-5_i32).abs();"),
                ("float plus = abs(-5.5);", "let plus = (-5.5_f32).abs();"),
                ("int roll = random(1, 7);", "let roll = 1 + random(6);"),
                ("randomSeed(analogRead(0));", ""),
                ("tone(8, 440);", "buzzer.tone(440, 200);"),
                ("tone(buzzerPin, 440, 100);", "buzzer.tone(440, 100);"),
                ("noTone(8);", ""),
                ("Wire.begin();", "let bus = board.i2c(SDA, SCL);"),
                ("Wire.begin(8, 9);", "let bus = board.i2c(8, 9);"),
                ("Servo servo;", "let mut servo = Servo::new(board.pin(PIN_A));"),
                ("DHT dht(4, DHT11);", "let mut dht = Dht::dht11(board.pin(4));"),
                (
                    "Adafruit_NeoPixel pixels(16, 5, NEO_GRB + NEO_KHZ800);",
                    "let mut pixels = Strip::new(board.pin(5), 16);",
                ),
                (
                    "Adafruit_NeoPixel strip(NUMPIXELS, PIXEL_PIN);",
                    "let mut strip = Strip::new(board.pin(PIXEL_PIN), NUMPIXELS);",
                ),
                ("while (!Serial);", ""),
                ("bitSet(flags, 3);", "flags |= 1 << 3;"),
                ("if (bitRead(flags, 3) == 1) {", "if ((flags >> 3) & 1) == 1 {"),
                (
                    "ledState = !ledState; digitalWrite(ledPin, ledState);",
                    "ledState = !ledState; led.set(ledState);",
                ),
            ],
            anew,
        );
    }

    #[test]
    fn lines_of_c_are_written_anew() {
        check(
            &[
                ("int count = 0;", "let mut count = 0;"),
                ("int count = 5;", "let count = 5;"),
                ("int x;", "let mut x = 0;"),
                ("int a = 5, b = 0;", "let a = 5; let mut b = 0;"),
                ("float volts = 3.3f;", "let volts: f32 = 3.3;"),
                ("float volts = 3;", "let volts: f32 = 3.0;"),
                ("float t;", "let mut t: f32 = 0.0;"),
                ("float half = sum / 2.0;", "let half = sum / 2.0;"),
                ("byte level = 128;", "let level: u8 = 128;"),
                ("bool pressed = false;", "let mut pressed = false;"),
                ("int state = LOW;", "let mut state = false;"),
                ("unsigned long before = 0;", "let mut before = 0;"),
                ("unsigned long now = millis();", "let now = millis();"),
                ("String name = \"Lia\";", "let name = \"Lia\";"),
                ("const char* name = \"Lia\";", "let name = \"Lia\";"),
                ("char letter = 'a';", "let letter = 'a';"),
                ("int pins[] = {2, 3, 4};", "let pins = [2, 3, 4];"),
                ("int list[5];", "let mut list = [0; 5];"),
                ("int list[5] = {0};", "let mut list = [0; 5];"),
                ("byte levels[3] = {1, 2, 3};", "let levels: [u8; 3] = [1, 2, 3];"),
                ("let int x = 5;", "let x = 5;"),
                ("let x: int = 5;", "let x: i32 = 5;"),
                ("var x = 5;", "let x = 5;"),
                ("auto x = 5;", "let x = 5;"),
                ("x := 5", "let x = 5;"),
                ("count++;", "count += 1;"),
                ("--count;", "count -= 1;"),
                ("counts[i]++;", "counts[i] += 1;"),
                (
                    "int pause = fast ? 100 : 500;",
                    "let pause = if fast { 100 } else { 500 };",
                ),
                ("x = (a > b) ? a : b;", "x = if a > b { a } else { b };"),
                ("return x > 5 ? 1 : 0;", "return if x > 5 { 1 } else { 0 };"),
                ("let x = (int)volts;", "let x = volts as i32;"),
                ("float share = (float)a / b;", "let share = (a as f32) / b;"),
                ("x = (int)(a + b);", "x = (a + b) as i32;"),
                ("for (int i = 0; i < 10; i++) {", "for i in 0..10 {"),
                ("for (int i = 1; i <= 10; i += 2) {", "for i in (1..=10).step_by(2) {"),
                ("for (int i = 10; i > 0; i--) {", "for i in (1..=10).rev() {"),
                ("for (int i = n - 1; i >= 0; i--) {", "for i in (0..n).rev() {"),
                ("for (int pin : pins) {", "for pin in pins {"),
                ("for (;;) {", "loop {"),
                ("for (int i = 0; i < 3; i++) blink();", "for i in 0..3 { blink(); }"),
                (
                    "for (int i = 0; i < sizeof(pins) / sizeof(pins[0]); i++) {",
                    "for i in 0..pins.len() {",
                ),
                ("while (1) {", "loop {"),
                ("while (true) {", "loop {"),
                ("while (1);", "loop {}"),
                ("if (x > 3) digitalWrite(13, HIGH);", "if x > 3 { board.led.on(); }"),
                ("else digitalWrite(13, LOW);", "else { board.led.off(); }"),
                (
                    "if (a > b) big = a; else big = b;",
                    "if a > b { big = a; } else { big = b; }",
                ),
                ("if (x == 1 and y == 2) {", "if x == 1 && y == 2 {"),
                ("} else if (not ready) {", "} else if !ready {"),
                ("if (strcmp(name, \"Lia\") == 0) {", "if name == \"Lia\" {"),
                ("if (!strcmp(name, \"Lia\")) {", "if name == \"Lia\" {"),
                ("if (name.equals(\"Lia\")) {", "if name == \"Lia\" {"),
                ("switch (count) {", "match count {"),
                ("case 1: digitalWrite(13, HIGH); break;", "1 => board.led.on(),"),
                ("case 1: case 2: delay(5); break;", "1 | 2 => wait_ms(5),"),
                ("default: break;", "_ => {}"),
                ("int flags = B1010;", "let flags = 0b1010;"),
                ("x = pow(x, 2);", "x = x * x;"),
                ("x = 10 / pow(x, 2) + 1;", "x = 10 / (x * x) + 1;"),
                ("x = pow(x, 3);", "x = x.pow(3);"),
                ("x = pow(x + 1, 2);", "x = (x + 1).pow(2);"),
                ("printf(\"hello\\n\");", "println!(\"hello\");"),
                ("printf(\"%d of %d%%\\n\", a, b);", "println!(\"{} of {}%\", a, b);"),
                ("printf(\"%02X\", value);", "print!(\"{:02X}\", value);"),
                ("cout << \"count \" << count << endl;", "println!(\"count {}\", count);"),
                ("puts(\"hello\");", "println!(\"hello\");"),
                ("println!(\"count: \" + count);", "println!(\"count: {}\", count);"),
            ],
            anew,
        );
    }

    #[test]
    fn lines_of_python_are_written_anew() {
        check(
            &[
                ("led = Pin(2, Pin.OUT)", "let mut led = board.output(2);"),
                (
                    "led = machine.Pin(2, machine.Pin.OUT)",
                    "let mut led = board.output(2);",
                ),
                (
                    "button = Pin(9, Pin.IN, Pin.PULL_UP)",
                    "let button = board.input_pullup(9);",
                ),
                ("knob = ADC(Pin(4))", "let mut knob = board.analog(4);"),
                ("lamp = PWM(Pin(2))", "let mut lamp = board.pwm(2);"),
                ("lamp = PWM(Pin(2), freq=1000)", "let mut lamp = board.pwm(2);"),
                ("time.sleep(0.5)", "wait_ms(500);"),
                ("time.sleep_ms(250)", "wait_ms(250);"),
                ("sleep(1)", "wait_ms(1000);"),
                ("sleep(0.0005)", "wait_us(500);"),
                ("time.sleep(pause)", "wait_ms(pause * 1000);"),
                ("print(\"hello\")", "println!(\"hello\");"),
                ("print('hello')", "println!(\"hello\");"),
                ("print(\"count\", count)", "println!(\"count {}\", count);"),
                ("print(\"count: \" + str(count))", "println!(\"count: {}\", count);"),
                (
                    "print(f\"it is {degrees:.1f} C\")",
                    "println!(\"it is {:.1} C\", degrees);",
                ),
                ("print(\"a %d b %s\" % (a, b))", "println!(\"a {} b {}\", a, b);"),
                ("print(\"{} and {}\".format(a, b))", "println!(\"{} and {}\", a, b);"),
                ("print(\"no end\", end=\"\")", "print!(\"no end\");"),
                ("print \"hello\"", "println!(\"hello\");"),
                ("import time", ""),
                ("from machine import Pin", ""),
                ("ready = True", "ready = true;"),
                ("x = a ** 2", "x = a * a;"),
                ("x = 2 * a ** 2", "x = 2 * (a * a);"),
                ("x = a ** 3", "x = a.pow(3);"),
                ("# turn the light on", "// turn the light on"),
                ("wait_ms(500);  # half a second", "wait_ms(500);  // half a second"),
                ("pass", ""),
                ("for i in range(10) {", "for i in 0..10 {"),
                ("let count = len(list);", "let count = list.len();"),
            ],
            anew,
        );
    }

    #[test]
    fn a_line_outside_every_function_becomes_a_constant() {
        check(
            &[
                ("int ledPin = 13;", "const ledPin: u8 = 13;"),
                ("const int ledPin = 13;", "const ledPin: u8 = 13;"),
                ("#define LED 13", "const LED: u8 = 13;"),
                (
                    "#define PAUSE 500  // milliseconds",
                    "const PAUSE: u32 = 500;  // milliseconds",
                ),
                ("#define NAME \"Lia\"", "const NAME: &str = \"Lia\";"),
                ("#define LIMIT 3.5", "const LIMIT: f32 = 3.5;"),
                ("const long interval = 1000;", "const interval: u32 = 1000;"),
                ("const PAUSE = 500;", "const PAUSE: u32 = 500;"),
                ("int least = -5;", "const least: i32 = -5;"),
                ("const char* name = \"Lia\";", "const name: &str = \"Lia\";"),
                ("float limit = 30;", "const limit: f32 = 30.0;"),
                ("int pins[] = {2, 3, 4};", "const pins: [u8; 3] = [2, 3, 4];"),
                ("#include <Wire.h>", ""),
                ("#include \"DHT.h\"", ""),
                ("void blink() {", "fn blink() {"),
                ("void blink()", "fn blink()"),
                ("void blink(int times) {", "fn blink(times: i32) {"),
                ("int add(int a, int b) {", "fn add(a: i32, b: i32) -> i32 {"),
                (
                    "float mean(float list[], int count) {",
                    "fn mean(list: &[f32], count: i32) -> f32 {",
                ),
                ("void blink();", ""),
                ("fn add(a: int, b: int) -> int {", "fn add(a: i32, b: i32) -> i32 {"),
                ("function blink() {", "fn blink() {"),
            ],
            outside,
        );
    }

    /// Lines that are said something about, and what, but that are not written anew.
    #[test]
    fn a_line_that_wants_more_than_itself_gets_words_and_no_line() {
        let inside = [
            ("void setup() {", ONE_BEGINNING),
            ("void loop() {", ONE_BEGINNING),
            ("int main() {", ONE_BEGINNING),
            ("if __name__ == \"__main__\":", ONE_BEGINNING),
            ("analogWrite(pins[i], 128);", ANALOG_WRITE),
            ("static int count = 0;", GLOBAL),
            ("volatile bool pressed = false;", GLOBAL),
            ("while True:", ENDLESS),
            ("if count > 3:", COLON),
            ("else:", COLON),
            ("elif count > 3:", ELIF),
            ("for i in range(10):", RANGE),
            ("def blink():", FUNCTION),
            ("def add(a, b):", FUNCTION),
            ("try:", EXCEPTION),
            ("do {", DO_WHILE),
            ("} while (count < 5);", DO_WHILE),
            ("case 1:", SWITCH),
            ("int distance = pulseIn(echo, HIGH);", PULSE_IN),
            ("attachInterrupt(digitalPinToInterrupt(2), press, FALLING);", INTERRUPT),
            ("if (Serial.available() > 0) {", SERIAL_READ),
            ("EEPROM.write(0, value);", EEPROM),
            ("WiFi.begin(name, password);", WIFI),
            ("ESP.restart();", ESP_SYSTEM),
            ("shiftOut(data, clock, MSBFIRST, value);", SHIFT_OUT),
            ("char buffer[20];", SPRINTF),
            ("sprintf(buffer, \"%d\", count);", SPRINTF),
            ("char* text = NULL;", NOTHING),
            ("int* place = &count;", C_TYPE),
            ("class Lamp {", CLASS),
            ("#ifdef ESP32", ONE_CHIP),
            ("x = int(\"5\")", TEXT_TO_NUMBER),
            ("float root = sqrt(2.0);", ROOTS),
            ("digitalWrite(pins[i], HIGH);", DIGITAL_WRITE),
            ("digitalWrite(i, HIGH);", DIGITAL_WRITE),
            ("Lamp* lamp = new Lamp();", MEMORY),
        ];
        let mut wrong = Vec::new();
        for (line, help) in inside {
            match read(&format!("    {line}"), &Known::default(), 0) {
                Some(said) if said.help == help && said.line.is_none() => {}
                said => wrong.push(format!(
                    "{line}\n  wanted {:?}\n  got    {:?}",
                    help.title,
                    said.map(|said| (said.help.title, said.line))
                )),
            }
        }
        assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
        assert_eq!(read("int count = 0;", &Known::default(), 0).unwrap().help, GLOBAL);
    }

    /// Rust itself is left alone, also where it looks like something else.
    #[test]
    fn a_line_of_rust_is_not_touched() {
        for line in [
            "let mut board = Board::start();",
            "    board.led.toggle();",
            "    if board.button.was_pressed() {",
            "    if (count > 3) && ready {",
            "    println!(\"count {}\", count);",
            "    println!(\"HIGH and LOW, delay(500)\");",
            "    let map = [1, 2, 3];",
            "    let turned = list.iter().map(|x| x + 1);",
            "    let level = value.min(5).max(1);",
            "    wait_ms(500); // delay(500)",
            "#[entry]",
            "#![no_std]",
            "fn main() -> ! {",
            "fn delay(ms: u32) {",
            "    'outer: loop {",
            "    break 'outer;",
            "fn name() -> &'static str {",
            "    let x: u8 = b'a';",
            "    match count { 1 => board.led.on(), _ => {} }",
            "    1 => board.led.on(),",
            "    let spot = Spot { x: 1, y: 2 };",
            "struct Spot { x: u8, y: u8 }",
            "const PAUSE: u32 = 500;",
            "static COUNT: AtomicU32 = AtomicU32::new(0);",
            "    for i in 0..10 {",
            "    while board.button.is_pressed() {}",
            "    let value = foo()?;",
            "    }",
            "",
        ] {
            assert_eq!(read(line, &Known::default(), 0), None, "{line}");
        }
    }

    /// What the sketch makes itself is no word of another language.
    #[test]
    fn a_name_the_sketch_makes_itself_is_its_own() {
        let known =
            Known::of("fn delay(ms: u32) {\n    wait_ms(ms);\n}\nconst LED: u8 = 5;\n\nfn main() -> ! {\n    x\n}\n");
        assert_eq!(read("    delay(500);", &known, 7), None);
        let said = read("    digitalWrite(LED, HIGH);", &known, 7).unwrap();
        assert_eq!(said.line.as_deref(), Some("    led.high();"));
        assert_eq!(known.outside(4), Some(true));
        assert_eq!(known.outside(7), Some(false));
        // Not set in, and still inside `main`.
        let said = read("int count = 0;", &known, 7).unwrap();
        assert_eq!(said.line.as_deref(), Some("let mut count = 0;"));

        let known = Known::of(concat!(
            "fn blink(board: &mut Board, lamp: &'static mut Light, word: &'static str) {\n}\n",
            "const int led = 13;\n",
            "let mut count = 0;\n",
            "static mut ROOM: *const Pin = 0;\n",
            "if let Some(mut air) = dht.read() {\n}\n",
        ));
        for name in ["blink", "led", "count", "ROOM", "air"] {
            assert!(known.makes(name), "{name}");
        }
        for name in ["Board", "Light", "str", "int", "mut", "Pin", "Some", "dht"] {
            assert!(!known.makes(name), "{name}");
        }
    }

    #[test]
    fn a_pin_gets_the_name_of_what_hangs_on_it() {
        for (name, handle) in [
            ("ledPin", Some("led")),
            ("LED_PIN", Some("led")),
            ("PIN_LED", Some("led")),
            ("buttonPin2", Some("button_2")),
            ("led", Some("led_pin")),
            ("PIN_A", Some("pin_a")),
            ("pin5", Some("pin_5")),
            ("loopPin", Some("loop_pin")),
            ("boardPin", Some("board_pin")),
            ("pin", None),
            ("i", None),
        ] {
            assert_eq!(handle_of(name).as_deref(), handle, "{name}");
        }
    }
}
