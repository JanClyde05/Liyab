//! Coloring the other files of a sketch: a web page, a style, a script, JSON.
//!
//! The same colors as in a sketch, and read the same way: a letter at a time, with no outside
//! library. It is no check. A page that is colored oddly may be right, and Liyab says nothing
//! about it: the browser is the one that reads it.

use crate::highlight::{Kind, Token};
use egui::text::{LayoutJob, TextFormat};
use egui::FontId;
use liyab_core::data;

/// The words of JavaScript that say what is done.
const OF_A_SCRIPT: &[&str] = &[
    "async", "await", "break", "case", "catch", "class", "const", "continue", "default", "delete", "do", "else",
    "false", "finally", "for", "function", "if", "in", "instanceof", "let", "new", "null", "of", "return", "switch",
    "this", "throw", "true", "try", "typeof", "undefined", "var", "void", "while",
];

/// What a file, or a part of a page, is read as.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Inside {
    Style,
    Script,
    Json,
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    found: Vec<Token>,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    /// One run up to a byte, of one kind. Runs of one kind that touch are one.
    fn take(&mut self, to: usize, kind: Kind) {
        let to = (to.min(self.text.len())..=self.text.len())
            .find(|byte| self.text.is_char_boundary(*byte))
            .unwrap_or(self.text.len());
        if to <= self.at {
            return;
        }
        match self.found.last_mut() {
            Some(last) if last.kind == kind && last.end == self.at => last.end = to,
            _ => self.found.push(Token { start: self.at, end: to, kind }),
        }
        self.at = to;
    }

    /// Up to the end of a part that ends in these letters, or to the end of the text.
    fn take_past(&mut self, end: &str, kind: Kind) {
        let long = self.rest().find(end).map_or(self.rest().len(), |at| at + end.len());
        self.take(self.at + long, kind);
    }

    /// A text between two marks of one kind. It ends with its line where no mark ends it, but
    /// for the slanted ones of a script.
    fn take_text(&mut self, mark: char) {
        let mut escaped = false;
        let mut long = self.rest().len();
        for (at, letter) in self.rest().char_indices().skip(1) {
            if escaped {
                escaped = false;
            } else if letter == '\\' {
                escaped = true;
            } else if letter == mark {
                long = at + 1;
                break;
            } else if letter == '\n' && mark != '`' {
                long = at;
                break;
            }
        }
        self.take(self.at + long, Kind::String);
    }

    fn take_while(&mut self, kind: Kind, belongs: impl Fn(char) -> bool) {
        let long = self
            .rest()
            .char_indices()
            .find(|(_, letter)| !belongs(*letter))
            .map_or(self.rest().len(), |(at, _)| at);
        self.take(self.at + long, kind);
    }

    /// One tag of a page, from its `<` to its `>`. Gives its name in small letters.
    fn tag(&mut self) -> String {
        self.take_while(Kind::Punctuation, |letter| matches!(letter, '<' | '/' | '!'));
        let begins = self.at;
        self.take_while(Kind::Keyword, |letter| letter.is_alphanumeric() || letter == '-');
        let name = self.text[begins..self.at].to_ascii_lowercase();
        while let Some(letter) = self.rest().chars().next() {
            match letter {
                '>' => {
                    self.take(self.at + 1, Kind::Punctuation);
                    break;
                }
                '"' | '\'' => self.take_text(letter),
                // A tag that was never closed: the next one begins.
                '<' => break,
                _ if letter.is_alphabetic() => self.take_while(Kind::Function, |letter| {
                    letter.is_alphanumeric() || matches!(letter, '-' | '_' | ':')
                }),
                _ => self.take(self.at + letter.len_utf8(), Kind::Punctuation),
            }
        }
        name
    }

    fn page(&mut self) {
        while let Some(letter) = self.rest().chars().next() {
            if self.rest().starts_with("<!--") {
                self.take_past("-->", Kind::Comment);
            } else if letter == '<' {
                let closes = self.rest().starts_with("</");
                let name = self.tag();
                let inside = match name.as_str() {
                    "style" => Inside::Style,
                    "script" => Inside::Script,
                    _ => continue,
                };
                if !closes {
                    let end = format!("</{name}");
                    let long = self.rest().to_ascii_lowercase().find(&end).unwrap_or(self.rest().len());
                    self.code(self.at + long, inside);
                }
            } else if letter == '&' {
                self.take_while(Kind::Constant, |letter| letter.is_alphanumeric() || matches!(letter, '&' | '#'));
                if self.rest().starts_with(';') {
                    self.take(self.at + 1, Kind::Constant);
                }
            } else {
                self.take_while(Kind::Plain, |letter| !matches!(letter, '<' | '&'));
            }
        }
    }

    /// A style, a script or JSON, up to a byte.
    fn code(&mut self, end: usize, inside: Inside) {
        while self.at < end {
            let Some(letter) = self.rest().chars().next() else { break };
            if inside != Inside::Json && self.rest().starts_with("/*") {
                self.take_past("*/", Kind::Comment);
            } else if inside == Inside::Script && self.rest().starts_with("//") {
                self.take_while(Kind::Comment, |letter| letter != '\n');
            } else if matches!(letter, '"' | '\'' | '`') {
                let begins = self.at;
                self.take_text(letter);
                // The name of a value.
                if inside == Inside::Json && self.rest().trim_start().starts_with(':') {
                    self.name_from(begins, Kind::Type);
                }
            } else if letter.is_ascii_digit() {
                self.take_while(Kind::Number, |letter| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '%'));
            } else if letter == '#' && inside == Inside::Style {
                // `#c2410c` and `#main`.
                self.take_while(Kind::Constant, |letter| letter.is_alphanumeric() || matches!(letter, '#' | '-' | '_'));
            } else if letter.is_alphabetic() || matches!(letter, '_' | '$') {
                self.word(inside);
            } else {
                self.take(self.at + letter.len_utf8(), if letter.is_whitespace() { Kind::Plain } else { Kind::Punctuation });
            }
        }
    }

    fn word(&mut self, inside: Inside) {
        let in_a_word = |letter: char| {
            letter.is_alphanumeric() || matches!(letter, '_' | '$') || inside == Inside::Style && letter == '-'
        };
        let long = self
            .rest()
            .char_indices()
            .find(|(_, letter)| !in_a_word(*letter))
            .map_or(self.rest().len(), |(at, _)| at);
        let word = &self.rest()[..long];
        let behind = self.rest()[long..].trim_start_matches(' ');
        let kind = match inside {
            Inside::Style if behind.starts_with(':') && !behind.starts_with("::") => Kind::Type,
            Inside::Style => Kind::Plain,
            Inside::Json => Kind::Keyword,
            _ if OF_A_SCRIPT.contains(&word) => Kind::Keyword,
            _ if behind.starts_with('(') => Kind::Function,
            _ => Kind::Plain,
        };
        self.take(self.at + long, kind);
    }

    /// Calls the run that was taken last, from a byte on, by another kind.
    fn name_from(&mut self, begins: usize, kind: Kind) {
        let Some(last) = self.found.last_mut() else { return };
        let end = last.end;
        if last.start < begins {
            last.end = begins;
        } else {
            self.found.pop();
        }
        self.found.push(Token { start: begins, end, kind });
    }
}

/// The runs of a text, each of one kind: every byte of it is in exactly one.
pub fn tokens(kind: data::Kind, text: &str) -> Vec<Token> {
    let mut reader = Reader { text, at: 0, found: Vec::new() };
    let end = text.len();
    match kind {
        data::Kind::Page => reader.page(),
        data::Kind::Style => reader.code(end, Inside::Style),
        data::Kind::Script => reader.code(end, Inside::Script),
        data::Kind::Json => reader.code(end, Inside::Json),
        _ => reader.take(end, Kind::Plain),
    }
    reader.found
}

/// The text as colored text for the editor.
pub fn job(kind: data::Kind, text: &str, font: FontId) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    for token in tokens(kind, text) {
        let format = TextFormat { font_id: font.clone(), color: token.kind.colour(), ..Default::default() };
        job.append(&text[token.start..token.end], 0.0, format);
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The runs as (text, kind), without the plain spaces between them.
    fn read(kind: data::Kind, text: &str) -> Vec<(&str, Kind)> {
        tokens(kind, text)
            .into_iter()
            .map(|token| (&text[token.start..token.end], token.kind))
            .filter(|(run, _)| !run.trim().is_empty())
            .collect()
    }

    #[test]
    fn the_parts_of_a_page_are_told_apart() {
        let page = "<!-- top -->\n<p class=\"big\">5 &lt; 6</p>";
        assert_eq!(
            read(data::Kind::Page, page),
            [
                ("<!-- top -->", Kind::Comment),
                ("<", Kind::Punctuation),
                ("p", Kind::Keyword),
                ("class", Kind::Function),
                ("=", Kind::Punctuation),
                ("\"big\"", Kind::String),
                (">", Kind::Punctuation),
                ("5 ", Kind::Plain),
                ("&lt;", Kind::Constant),
                (" 6", Kind::Plain),
                ("</", Kind::Punctuation),
                ("p", Kind::Keyword),
                (">", Kind::Punctuation),
            ]
        );
    }

    #[test]
    fn a_style_and_a_script_in_a_page_are_read_as_what_they_are() {
        let page = "<style>p { color: #c2410c; }</style><script>let far = ask(\"/far\"); // now\n</script>";
        let runs = read(data::Kind::Page, page);
        for wanted in [
            ("color", Kind::Type),
            ("#c2410c", Kind::Constant),
            ("let", Kind::Keyword),
            ("ask", Kind::Function),
            ("\"/far\"", Kind::String),
            ("// now", Kind::Comment),
        ] {
            assert!(runs.contains(&wanted), "{wanted:?} is not in {runs:?}");
        }
        assert_eq!(runs.iter().filter(|run| **run == ("script", Kind::Keyword)).count(), 2);
    }

    #[test]
    fn a_name_in_json_is_told_from_a_value() {
        let runs = read(data::Kind::Json, "{ \"name\": \"far\", \"on\": true, \"every_ms\": 500 }");
        assert!(runs.contains(&("\"name\"", Kind::Type)), "{runs:?}");
        assert!(runs.contains(&("\"far\"", Kind::String)));
        assert!(runs.contains(&("true", Kind::Keyword)) && runs.contains(&("500", Kind::Number)));
    }

    #[test]
    fn every_byte_is_in_exactly_one_run_whatever_is_typed() {
        let odd = [
            "", "<", "<p", "<p class=\"", "</", "<!--", "<style>p{", "<script>\"a\n</script>", "&", "&#8364;", "a < b",
            "`${a}\n`", "\"ü\\", "/* ", "// ü", "{\"a\"", "π: 3", "<ü>", "<p =\"x\"y>",
        ];
        for kind in data::Kind::TO_BEGIN {
            for text in odd.iter().copied().chain([kind.begins_as()]) {
                let mut at = 0;
                for token in tokens(kind, text) {
                    assert_eq!(token.start, at, "{kind:?} {text:?}");
                    assert!(token.end > token.start);
                    at = token.end;
                }
                assert_eq!(at, text.len(), "{kind:?} {text:?}");
            }
        }
    }
}
