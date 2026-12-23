//! One line of a sketch in pieces, each with the place it stands at.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Is {
    Word,
    /// Digits, with the letters that hang on them: `5`, `3.3`, `0x40`, `500ms`.
    Number,
    /// Letters between quotation marks, and the marks.
    Text,
    Sign,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Piece {
    is: Is,
    /// The first column, counted from one.
    from: usize,
    /// The column behind the last.
    to: usize,
    word: String,
}

/// Signs of more than one letter, the longest first. Some of them are none in Rust: they are what
/// people write by habit.
const SIGNS: [&str; 33] = [
    "<<=", ">>=", "..=", "...", "===", "!==", "==", "!=", "<=", ">=", "=<", "=>", "=!", "<>", "<-", "->", ":=", "&&",
    "||", "<<", ">>", "::", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "..", "**",
];

/// Rust's own words. None of them is a value.
pub(in crate::slips) const RUST: [&str; 32] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "fn", "for", "if",
    "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct", "trait",
    "unsafe", "use", "where", "while",
];

/// A place in the line and what is put there: the first column, the one behind the last, the
/// letters.
pub(super) type Put = (usize, usize, String);

pub(super) struct Written<'a> {
    pub slip: &'a Slip<'a>,
    pub sheet: &'a Sheet<'a>,
    /// Which line of the sketch it is, counted from one.
    pub line: usize,
    raw: Vec<char>,
    pieces: Vec<Piece>,
}

impl<'a> Written<'a> {
    /// Nothing for a line that has no code.
    pub(super) fn of(slip: &'a Slip<'a>, sheet: &'a Sheet<'a>, line: usize) -> Option<Written<'a>> {
        Written::read(slip, sheet, line, sheet.line(line), sheet.bare(line))
    }

    /// Other code, looked at as if it stood on this line.
    pub(super) fn alone(&self, code: &str) -> Option<Written<'a>> {
        Written::read(self.slip, self.sheet, self.line, code, &sketch::bare(code))
    }

    fn read(slip: &'a Slip<'a>, sheet: &'a Sheet<'a>, line: usize, raw: &str, bare: &str) -> Option<Written<'a>> {
        let raw: Vec<char> = raw.chars().collect();
        let bare: Vec<char> = bare.chars().collect();
        let mut pieces = pieces_of(&bare);
        if pieces.is_empty() || bare.len() != raw.len() {
            return None;
        }
        for piece in pieces.iter_mut().filter(|piece| piece.is == Is::Text) {
            piece.word = raw[piece.from - 1..piece.to - 1].iter().collect();
        }
        Some(Written {
            slip,
            sheet,
            line,
            raw,
            pieces,
        })
    }

    pub(super) fn count(&self) -> usize {
        self.pieces.len()
    }

    /// What a piece says. Empty behind the last one.
    pub(super) fn word(&self, at: usize) -> &str {
        self.pieces.get(at).map_or("", |piece| &piece.word)
    }

    pub(super) fn is(&self, at: usize, is: Is) -> bool {
        self.pieces.get(at).is_some_and(|piece| piece.is == is)
    }

    /// The first piece that is not the closing brace of the lines above.
    pub(super) fn head(&self) -> usize {
        self.pieces.iter().take_while(|piece| piece.word == "}").count()
    }

    /// Whether there is room between a piece and the one before it.
    pub(super) fn stands_apart(&self, at: usize) -> bool {
        let before = at.checked_sub(1).and_then(|before| self.pieces.get(before));
        before
            .zip(self.pieces.get(at))
            .is_some_and(|(before, piece)| before.to < piece.from)
    }

    pub(super) fn set_in(&self) -> String {
        self.raw.iter().take_while(|letter| letter.is_whitespace()).collect()
    }

    pub(super) fn whole(&self) -> String {
        self.raw.iter().collect()
    }

    /// The letters from one column up to another.
    pub(super) fn letters(&self, from: usize, to: usize) -> String {
        let to = to.min(self.raw.len() + 1);
        self.raw
            .get(from - 1..to.max(from) - 1)
            .unwrap_or_default()
            .iter()
            .collect()
    }

    /// Some pieces as they stand, with what is between them.
    pub(super) fn raw(&self, from: usize, behind: usize) -> String {
        if from >= behind || behind > self.count() {
            return String::new();
        }
        self.letters(self.pieces[from].from, self.pieces[behind - 1].to)
    }

    /// What stands behind the last piece: spaces and a remark.
    pub(super) fn remark(&self) -> String {
        self.letters(self.pieces[self.count() - 1].to, self.raw.len() + 1)
    }

    /// The column a piece begins in, or the one behind the last piece.
    pub(super) fn column(&self, at: usize) -> usize {
        self.pieces
            .get(at)
            .map_or(self.pieces[self.count() - 1].to, |piece| piece.from)
    }

    // ------------------------------------------------------------------- brackets and values

    /// The bracket that closes this one, when it stands on the same line.
    pub(super) fn partner(&self, open: usize) -> Option<usize> {
        let closes = match self.word(open) {
            "(" => ")",
            "[" => "]",
            "{" => "}",
            _ => return None,
        };
        let mut depth = 0usize;
        for at in open..self.count() {
            match self.word(at) {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return (self.word(at) == closes).then_some(at);
            }
        }
        None
    }

    /// Whether round brackets stand around all of these pieces.
    pub(super) fn is_in_brackets(&self, from: usize, behind: usize) -> bool {
        from + 1 < behind && self.word(from) == "(" && self.partner(from) == Some(behind - 1)
    }

    /// Whether a round or a square bracket stands open before this piece.
    pub(super) fn is_between_brackets(&self, at: usize) -> bool {
        let depth = self
            .pieces
            .iter()
            .take(at)
            .fold(0usize, |depth, piece| match piece.word.as_str() {
                "(" | "[" => depth + 1,
                ")" | "]" => depth.saturating_sub(1),
                _ => depth,
            });
        depth > 0
    }

    /// The first of some pieces that is one of these and stands in no bracket.
    pub(super) fn find(&self, from: usize, behind: usize, is_it: impl Fn(&str) -> bool) -> Option<usize> {
        let mut depth = 0usize;
        for at in from..behind.min(self.count()) {
            let word = self.word(at);
            if depth == 0 && !self.is(at, Is::Text) && is_it(word) {
                return Some(at);
            }
            match word {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        None
    }

    /// The brace that opens the block of this line. The number of pieces when there is none.
    pub(super) fn opens(&self) -> usize {
        self.find(self.head(), self.count(), |word| word == "{")
            .unwrap_or(self.count())
    }

    /// Some pieces cut apart at signs that stand in no bracket: the first of each part and the
    /// one behind it.
    pub(super) fn split(&self, from: usize, behind: usize, signs: &[&str]) -> Vec<(usize, usize)> {
        let mut parts = Vec::new();
        let mut begins = from;
        while begins < behind {
            let ends = self
                .find(begins, behind, |word| signs.contains(&word))
                .unwrap_or(behind);
            parts.push((begins, ends));
            begins = ends + 1;
        }
        parts
    }

    pub(super) fn is_a_word_of_rust(&self, at: usize) -> bool {
        self.is(at, Is::Word) && RUST.contains(&self.word(at))
    }

    pub(super) fn ends_a_value(&self, at: usize) -> bool {
        match self.pieces.get(at) {
            Some(piece) if piece.is == Is::Sign => matches!(piece.word.as_str(), ")" | "]" | "}"),
            Some(_) => !self.is_a_word_of_rust(at),
            None => false,
        }
    }

    pub(super) fn begins_a_value(&self, at: usize) -> bool {
        match self.pieces.get(at) {
            Some(piece) if piece.is == Is::Sign => matches!(piece.word.as_str(), "(" | "[" | "&" | "-" | "!" | "*"),
            Some(_) => !self.is_a_word_of_rust(at),
            None => false,
        }
    }

    /// Whether a brace holds the parts of a `struct` with their values: `Spot { x: 1 }`.
    pub(super) fn is_of_a_struct(&self, open: usize) -> bool {
        const NOT_THERE: [&str; 9] = ["struct", "enum", "impl", "trait", "mod", "if", "while", "for", "match"];
        let Some(name) = open.checked_sub(1).filter(|name| self.is(*name, Is::Word)) else {
            return false;
        };
        let has_a_capital = self.word(name).starts_with(|letter: char| letter.is_uppercase());
        self.word(open) == "{" && has_a_capital && !(0..name).any(|at| NOT_THERE.contains(&self.word(at)))
    }

    /// The line and the column of the bracket this whole line stands in.
    pub(super) fn stands_in(&self) -> Option<(usize, usize)> {
        let mut depth = 0usize;
        for number in (1..self.line).rev() {
            let bare: Vec<char> = self.sheet.bare(number).chars().collect();
            for (at, letter) in bare.iter().enumerate().rev() {
                match letter {
                    ')' | ']' | '}' => depth += 1,
                    '(' | '[' | '{' if depth == 0 => return Some((number, at + 1)),
                    '(' | '[' | '{' => depth -= 1,
                    _ => {}
                }
            }
        }
        None
    }

    /// The piece that begins in a column.
    pub(super) fn at_column(&self, column: usize) -> Option<usize> {
        self.pieces.iter().position(|piece| piece.from == column)
    }

    // --------------------------------------------------------------------- what is known of it

    /// Whether a piece is one of these words, in small letters or in large ones.
    pub(super) fn is_one_of(&self, at: usize, words: &[&str]) -> bool {
        self.is(at, Is::Word) && words.iter().any(|word| self.word(at).eq_ignore_ascii_case(word))
    }

    /// Whether a name of the sketch can be used on this line.
    pub(super) fn has_name(&self, name: &str) -> bool {
        let sheet = self.sheet;
        let function = sheet.function_of(self.line);
        let is_made = sheet.made(name, self.line).is_some_and(|made| match made.word {
            "const" | "static" => true,
            "fn" => function == Some(made.line),
            _ => made.line < self.line && sheet.reaches(made.line, self.line),
        });
        // `for i in 0..5 {` and `if let Some(line) = heard() {` make a name as well.
        let is_given = |number: usize| {
            let names = sketch::names_in(sheet.bare(number));
            names
                .windows(2)
                .any(|pair| matches!(pair[0].as_str(), "for" | "Some" | "Ok") && pair[1] == name)
        };
        is_made || (function.unwrap_or(1)..self.line).any(is_given)
    }

    /// Whether the next line that has code begins with a brace.
    pub(super) fn a_brace_follows(&self) -> bool {
        let next = next_code(self.sheet, self.line);
        next.is_some_and(|next| self.sheet.bare(next).trim_start().starts_with('{'))
    }

    /// Some pieces as a line of their own, with the semicolon. Nothing when a block is among them.
    pub(super) fn statement(&self, from: usize, behind: usize) -> Option<String> {
        let whole = self.raw(from, behind);
        if whole.is_empty() || (from..behind).any(|at| self.word(at) == "{") {
            return None;
        }
        Some(if whole.ends_with(';') {
            whole
        } else {
            format!("{whole};")
        })
    }

    // ------------------------------------------------------------------ the line, written anew

    /// The line with some of its places changed.
    pub(super) fn with(&self, mut puts: Vec<Put>) -> String {
        puts.sort_by_key(|(from, to, _)| (*from, *to));
        let mut anew = String::new();
        let mut at = 1;
        for (from, to, put) in puts {
            anew.push_str(&self.letters(at, from.max(at)));
            anew.push_str(&put);
            at = to.max(at);
        }
        anew.push_str(&self.letters(at, self.raw.len() + 1));
        anew.trim_end().to_string()
    }

    /// Something in the place of some pieces.
    pub(super) fn put(&self, from: usize, behind: usize, put: impl Into<String>) -> Put {
        (self.pieces[from].from, self.pieces[behind - 1].to, put.into())
    }

    /// The same, with one space on each side of it.
    pub(super) fn put_apart(&self, from: usize, behind: usize, put: &str) -> Put {
        let begins = from.checked_sub(1).map_or(1, |before| self.pieces[before].to);
        (begins, self.column(behind), format!(" {put} "))
    }

    /// Some pieces taken out, with the space before them. At the beginning of the line it is the
    /// space behind them.
    pub(super) fn out(&self, from: usize, behind: usize) -> Put {
        match from.checked_sub(1) {
            Some(before) => (self.pieces[before].to, self.pieces[behind - 1].to, String::new()),
            None => (self.pieces[from].from, self.column(behind), String::new()),
        }
    }

    /// Something in the place of what is between two pieces.
    pub(super) fn gap(&self, at: usize, next: usize, put: impl Into<String>) -> Put {
        (self.pieces[at].to, self.column(next), put.into())
    }

    pub(super) fn before(&self, at: usize, put: impl Into<String>) -> Put {
        (self.column(at), self.column(at), put.into())
    }

    pub(super) fn behind(&self, at: usize, put: impl Into<String>) -> Put {
        (self.pieces[at].to, self.pieces[at].to, put.into())
    }
}

fn pieces_of(bare: &[char]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut at = 0;
    while at < bare.len() {
        if bare[at].is_whitespace() {
            at += 1;
            continue;
        }
        let (is, long) = piece_at(&bare[at..]);
        pieces.push(Piece {
            is,
            from: at + 1,
            to: at + long + 1,
            word: bare[at..at + long].iter().collect(),
        });
        at += long;
    }
    pieces
}

/// What begins here, and how many letters long it is.
fn piece_at(letters: &[char]) -> (Is, usize) {
    let in_a_name = |letter: &&char| letter.is_alphanumeric() || **letter == '_';
    match letters[0] {
        '"' => (Is::Text, letters.iter().take_while(|letter| **letter == '"').count()),
        // `'static`: the letters between two such marks are no longer there.
        '\'' => (Is::Sign, 1 + letters[1..].iter().take_while(in_a_name).count()),
        letter if letter.is_ascii_digit() => {
            let whole = letters.iter().take_while(in_a_name).count();
            let behind = &letters[whole..];
            let is_a_fraction = behind.first() == Some(&'.') && behind.get(1).is_some_and(char::is_ascii_digit);
            let rest = if is_a_fraction {
                1 + behind[1..].iter().take_while(in_a_name).count()
            } else {
                0
            };
            (Is::Number, whole + rest)
        }
        letter if letter.is_alphabetic() || letter == '_' => (Is::Word, letters.iter().take_while(in_a_name).count()),
        _ => {
            let is_here = |sign: &&&str| {
                let long = sign.len();
                letters.len() >= long && sign.chars().eq(letters[..long].iter().copied())
            };
            (Is::Sign, SIGNS.iter().find(is_here).map_or(1, |sign| sign.len()))
        }
    }
}
