//! Colouring Rust as it is typed.
//!
//! The parts of a program are told apart by colour: a keyword, a type, a function, a
//! string, a comment. That is done here by reading the text a character at a time, with
//! no outside library: a sketch is short, and the reading takes less time than drawing it.
//!
//! In a lesson the lines Lia is talking about keep their colours and the others are
//! dimmed, so the eye goes where the words are about.

use crate::theme;
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId};
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Keyword,
    Type,
    /// A name in capitals: a constant.
    Constant,
    Function,
    Macro,
    String,
    Number,
    Comment,
    Attribute,
    Lifetime,
    Punctuation,
}

impl Kind {
    pub fn colour(self) -> Color32 {
        match self {
            Kind::Plain => theme::TEXT,
            Kind::Keyword => Color32::from_rgb(255, 138, 91),
            Kind::Type => Color32::from_rgb(125, 184, 247),
            Kind::Constant | Kind::Number => Color32::from_rgb(196, 161, 246),
            Kind::Function => Color32::from_rgb(234, 197, 111),
            Kind::Macro => Color32::from_rgb(92, 200, 215),
            Kind::String => Color32::from_rgb(134, 211, 154),
            Kind::Comment => Color32::from_rgb(144, 150, 173),
            Kind::Attribute => theme::TEXT_DIM,
            Kind::Lifetime => Color32::from_rgb(244, 154, 193),
            Kind::Punctuation => Color32::from_rgb(180, 180, 190),
        }
    }
}

/// A run of the text that is all of one kind. `start` and `end` count bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub start: usize,
    pub end: usize,
    pub kind: Kind,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

const PRIMITIVES: &[&str] = &[
    "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64",
    "i128", "isize", "f32", "f64",
];

fn starts_a_name(letter: char) -> bool {
    letter.is_alphabetic() || letter == '_'
}

fn in_a_name(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// Reads a program into its coloured runs. Every byte of the text is in exactly one run.
pub fn tokens(source: &str) -> Vec<Token> {
    let letters: Vec<(usize, char)> = source.char_indices().collect();
    let byte_at = |index: usize| {
        letters
            .get(index)
            .map(|(byte, _)| *byte)
            .unwrap_or(source.len())
    };
    let letter_at = |index: usize| letters.get(index).map(|(_, letter)| *letter);
    let mut found: Vec<Token> = Vec::new();
    let mut at = 0;
    while at < letters.len() {
        let here = letters[at].1;
        let next = letter_at(at + 1);
        let start = at;
        let kind;
        if here.is_whitespace() {
            while letter_at(at).is_some_and(char::is_whitespace) {
                at += 1;
            }
            kind = Kind::Plain;
        } else if here == '/' && next == Some('/') {
            while letter_at(at).is_some_and(|letter| letter != '\n') {
                at += 1;
            }
            kind = Kind::Comment;
        } else if here == '/' && next == Some('*') {
            // A comment in a comment is allowed in Rust, so they are counted.
            let mut depth = 0;
            while at < letters.len() {
                if letter_at(at) == Some('/') && letter_at(at + 1) == Some('*') {
                    depth += 1;
                    at += 2;
                } else if letter_at(at) == Some('*') && letter_at(at + 1) == Some('/') {
                    depth -= 1;
                    at += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    at += 1;
                }
            }
            kind = Kind::Comment;
        } else if here == '#'
            && (next == Some('[') || (next == Some('!') && letter_at(at + 2) == Some('[')))
        {
            let mut depth = 0;
            while at < letters.len() {
                match letter_at(at) {
                    Some('[') => depth += 1,
                    Some(']') => {
                        depth -= 1;
                        if depth == 0 {
                            at += 1;
                            break;
                        }
                    }
                    Some('\n') => break,
                    _ => {}
                }
                at += 1;
            }
            kind = Kind::Attribute;
        } else if let Some(end) = string_from(&letters, at) {
            at = end;
            kind = Kind::String;
        } else if here == '\'' {
            let escaped = next == Some('\\');
            let one_letter = letter_at(at + 2) == Some('\'');
            if escaped || one_letter {
                // A character: 'a', '\n', '\u{1F600}'.
                at += 1;
                while at < letters.len() {
                    match letter_at(at) {
                        Some('\\') => at += 2,
                        Some('\'') => {
                            at += 1;
                            break;
                        }
                        Some('\n') | None => break,
                        _ => at += 1,
                    }
                }
                kind = Kind::String;
            } else if next.is_some_and(starts_a_name) {
                at += 1;
                while letter_at(at).is_some_and(in_a_name) {
                    at += 1;
                }
                kind = Kind::Lifetime;
            } else {
                at += 1;
                kind = Kind::Punctuation;
            }
        } else if here.is_ascii_digit() {
            while at < letters.len() {
                let letter = letters[at].1;
                let point_in_number =
                    letter == '.' && letter_at(at + 1).is_some_and(|after| after.is_ascii_digit());
                if !(in_a_name(letter) || point_in_number) {
                    break;
                }
                at += 1;
            }
            kind = Kind::Number;
        } else if starts_a_name(here) {
            while letter_at(at).is_some_and(in_a_name) {
                at += 1;
            }
            let word = &source[byte_at(start)..byte_at(at)];
            let mut after = at;
            while letter_at(after).is_some_and(|letter| letter == ' ') {
                after += 1;
            }
            let is_macro = letter_at(at) == Some('!') && letter_at(at + 1) != Some('=');
            kind = if is_macro {
                at += 1;
                Kind::Macro
            } else if KEYWORDS.contains(&word) {
                Kind::Keyword
            } else if PRIMITIVES.contains(&word) {
                Kind::Type
            } else if word.len() > 1
                && word
                    .chars()
                    .all(|letter| letter.is_uppercase() || letter.is_ascii_digit() || letter == '_')
            {
                Kind::Constant
            } else if word.chars().next().is_some_and(char::is_uppercase) {
                Kind::Type
            } else if letter_at(after) == Some('(') {
                Kind::Function
            } else {
                Kind::Plain
            };
        } else {
            at += 1;
            kind = Kind::Punctuation;
        }
        let token = Token {
            start: byte_at(start),
            end: byte_at(at),
            kind,
        };
        // Runs of the same kind that touch are one run: fewer pieces to draw.
        match found.last_mut() {
            Some(last) if last.kind == kind && last.end == token.start => last.end = token.end,
            _ => found.push(token),
        }
    }
    found
}

/// Where a string that starts here ends, if one starts here: "..", b"..", r".." and
/// r#".."# with any number of hashes.
fn string_from(letters: &[(usize, char)], at: usize) -> Option<usize> {
    let letter_at = |index: usize| letters.get(index).map(|(_, letter)| *letter);
    let mut index = at;
    if matches!(letter_at(index), Some('b') | Some('c')) {
        index += 1;
    }
    let raw = letter_at(index) == Some('r');
    if raw {
        index += 1;
    }
    let mut hashes = 0;
    while raw && letter_at(index) == Some('#') {
        hashes += 1;
        index += 1;
    }
    if letter_at(index) != Some('"') {
        return None;
    }
    index += 1;
    while index < letters.len() {
        match letter_at(index) {
            Some('\\') if !raw => index += 2,
            Some('"') => {
                let closing = (1..=hashes).all(|step| letter_at(index + step) == Some('#'));
                if closing {
                    return Some(index + 1 + hashes);
                }
                index += 1;
            }
            _ => index += 1,
        }
    }
    Some(letters.len())
}

/// How far the lines a lesson is not about are taken towards the ground they stand on.
/// They can still be read, and nobody reads them first. It was a little over half until
/// the owner found, on 14 December 2026, that what a step is about did not stand out
/// enough.
const OUT_OF_THE_LIGHT: f32 = 0.6;

/// The program as coloured text for the editor. With `lit`, the first and last line a
/// lesson is about (counted from one), every other line is dimmed. `marks` are the words
/// of the lit lines that the step is about, each from a byte to a byte: they stand on a
/// ground of ember with a line under them, so that the eye goes to the very word.
pub fn job(source: &str, font: FontId, lit: Option<(usize, usize)>, marks: &[(usize, usize)]) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    let mut line = 1;
    let mut add = |text: &str, colour: Color32, marked: bool| {
        let mut format = TextFormat {
            font_id: font.clone(),
            color: colour,
            ..Default::default()
        };
        if marked {
            // Brighter than it was, so that it is the brightest thing on its line.
            format.color = theme::mix(colour, Color32::WHITE, 0.35);
            format.background = theme::with_alpha(theme::EMBER, 0.30);
            format.underline = egui::Stroke::new(1.5, theme::EMBER);
        }
        job.append(text, 0.0, format);
    };
    for token in tokens(source) {
        let colour = token.kind.colour();
        // A run that goes over several lines is cut at each line end, so that a line can
        // be dimmed without its neighbours.
        let mut at = token.start;
        for piece in source[token.start..token.end].split_inclusive('\n') {
            let in_the_light = lit.is_none_or(|(first, last)| line >= first && line <= last);
            let colour = if in_the_light {
                colour
            } else {
                theme::mix(colour, theme::CANVAS, OUT_OF_THE_LIGHT)
            };
            // And a piece is cut where a mark begins or ends within it.
            let end = at + piece.len();
            let mut from = at;
            while from < end {
                let mark = marks.iter().find(|(start, stop)| *start < end && *stop > from);
                let (to, marked) = match mark {
                    Some((start, _)) if *start > from => (*start, false),
                    Some((_, stop)) => ((*stop).min(end), true),
                    None => (end, false),
                };
                // A mark never cuts a letter in two.
                let to = (to..=end).find(|byte| source.is_char_boundary(*byte)).unwrap_or(end);
                add(&source[from..to], colour, marked);
                from = to;
            }
            at = end;
            if piece.ends_with('\n') {
                line += 1;
            }
        }
    }
    job
}

/// Keeps the coloured text of the last program that was asked for, so that a frame in
/// which nothing was typed does not read the program again.
#[derive(Default)]
pub struct Highlighter {
    key: u64,
    job: Option<LayoutJob>,
}

impl Highlighter {
    pub fn job_for(
        &mut self,
        source: &str,
        font: FontId,
        lit: Option<(usize, usize)>,
        marks: &[(usize, usize)],
    ) -> LayoutJob {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        source.hash(&mut hasher);
        font.size.to_bits().hash(&mut hasher);
        lit.hash(&mut hasher);
        marks.hash(&mut hasher);
        let key = hasher.finish();
        match &self.job {
            Some(job) if self.key == key => job.clone(),
            _ => {
                let made = job(source, font, lit, marks);
                self.key = key;
                self.job = Some(made.clone());
                made
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The runs of a program with the space around them taken off, and the empty ones
    /// left out.
    fn kinds(source: &str) -> Vec<(&str, Kind)> {
        tokens(source)
            .into_iter()
            .map(|token| (source[token.start..token.end].trim(), token.kind))
            .filter(|(text, _)| !text.is_empty())
            .collect()
    }

    #[test]
    fn every_byte_of_a_program_is_in_exactly_one_run() {
        let source = "#![no_std]\nuse esp_hal::{delay::Delay, main};\n/* a /* nested */ note */\nfn main() -> ! { let x = 'a'; let s = r#\"he said \"hi\"\"#; loop {} }\n";
        let found = tokens(source);
        assert_eq!(found.first().unwrap().start, 0);
        assert_eq!(found.last().unwrap().end, source.len());
        for pair in found.windows(2) {
            assert_eq!(pair[0].end, pair[1].start);
        }
    }

    #[test]
    fn the_parts_of_a_line_are_told_apart() {
        let found = kinds("let mut led = Output::new(peripherals.GPIO8, Level::High, 500u32);");
        assert!(found.contains(&("let", Kind::Keyword)));
        assert!(found.contains(&("mut", Kind::Keyword)));
        assert!(found.contains(&("led", Kind::Plain)));
        assert!(found.contains(&("Output", Kind::Type)));
        assert!(found.contains(&("new", Kind::Function)));
        assert!(found.contains(&("GPIO8", Kind::Constant)));
        assert!(found.contains(&("500u32", Kind::Number)));
    }

    #[test]
    fn a_macro_takes_its_mark_and_not_equal_does_not_make_one() {
        assert!(kinds("println!(\"hi {}\", x);").contains(&("println!", Kind::Macro)));
        let found = kinds("if count != 3 {}");
        assert!(found.contains(&("count", Kind::Plain)));
    }

    #[test]
    fn a_comment_runs_to_the_end_of_its_line_and_no_further() {
        let found = kinds("// let x = \"no\";\nlet y = 2;");
        assert_eq!(found[0], ("// let x = \"no\";", Kind::Comment));
        assert!(found.contains(&("let", Kind::Keyword)));
    }

    #[test]
    fn a_lifetime_is_not_a_character() {
        let found = kinds("fn f<'a>(x: &'a str) -> char { 'x' }");
        assert!(found.contains(&("'a", Kind::Lifetime)));
        assert!(found.contains(&("'x'", Kind::String)));
        assert!(found.contains(&("str", Kind::Type)));
    }

    #[test]
    fn a_string_ends_at_its_own_quote() {
        let found = kinds("let a = \"one \\\" two\"; let b = 3;");
        assert!(found.contains(&("\"one \\\" two\"", Kind::String)));
        assert!(found.contains(&("3", Kind::Number)));
    }

    #[test]
    fn an_attribute_is_one_run() {
        let found = kinds("#[esp_rtos::main]\nasync fn main() {}");
        assert_eq!(found[0], ("#[esp_rtos::main]", Kind::Attribute));
        assert!(found.contains(&("async", Kind::Keyword)));
    }

    #[test]
    fn lines_out_of_the_light_are_dimmed_and_the_text_is_unchanged() {
        let source = "let a = 1;\nlet b = 2;\nlet c = 3;\n";
        let plain = job(source, theme::mono(13.0), None, &[]);
        let lit = job(source, theme::mono(13.0), Some((2, 2)), &[]);
        assert_eq!(plain.text, source);
        assert_eq!(lit.text, source);
        let keyword = Kind::Keyword.colour();
        let colour_of_let = |job: &LayoutJob, which: usize| {
            let starts: Vec<usize> = source
                .match_indices("let")
                .map(|(index, _)| index)
                .collect();
            job.sections
                .iter()
                .find(|section| section.byte_range.start == starts[which])
                .unwrap()
                .format
                .color
        };
        assert_eq!(colour_of_let(&plain, 0), keyword);
        assert_ne!(
            colour_of_let(&lit, 0),
            keyword,
            "line 1 is out of the light"
        );
        assert_eq!(colour_of_let(&lit, 1), keyword, "line 2 is lit");
        assert_ne!(colour_of_let(&lit, 2), keyword);
    }

    #[test]
    fn the_words_a_step_is_about_stand_on_a_ground_of_their_own() {
        let source = "let pause = 500;\nwait_ms(pause);\n";
        let from = source.find("wait_ms").unwrap();
        let marks = [(from, from + "wait_ms".len())];
        let marked = job(source, theme::mono(13.0), Some((2, 2)), &marks);
        // The text is what it was: a mark changes how a word looks and not what it says.
        assert_eq!(marked.text, source);
        let on_a_ground: Vec<&str> = marked
            .sections
            .iter()
            .filter(|section| section.format.background != Color32::TRANSPARENT)
            .map(|section| &source[section.byte_range.clone()])
            .collect();
        assert_eq!(on_a_ground, ["wait_ms"]);
        let section = marked
            .sections
            .iter()
            .find(|section| section.byte_range.start == from)
            .unwrap();
        assert!(section.format.underline.width > 0.0);
        assert_ne!(section.format.color, Kind::Function.colour(), "a marked word is brighter");
        // A mark that begins in the middle of a run cuts the run there, and one that
        // covers several runs marks each of them: `Board::start()` is five runs.
        let source = "let mut board = Board::start();\n";
        let from = source.find("Board").unwrap();
        let marks = [(from, from + "Board::start()".len())];
        let marked = job(source, theme::mono(13.0), Some((1, 1)), &marks);
        let on_a_ground: String = marked
            .sections
            .iter()
            .filter(|section| section.format.background != Color32::TRANSPARENT)
            .map(|section| &source[section.byte_range.clone()])
            .collect();
        assert_eq!(on_a_ground, "Board::start()");
        assert_eq!(marked.text, source);
        // The colouring kept for the next frame is made again when the marks change.
        let mut highlighter = Highlighter::default();
        highlighter.job_for(source, theme::mono(13.0), Some((1, 1)), &[]);
        let key = highlighter.key;
        highlighter.job_for(source, theme::mono(13.0), Some((1, 1)), &marks);
        assert_ne!(key, highlighter.key);
    }

    #[test]
    fn the_same_program_is_not_read_twice() {
        let mut highlighter = Highlighter::default();
        let first = highlighter.job_for("fn main() {}", theme::mono(13.0), None, &[]);
        let key = highlighter.key;
        let second = highlighter.job_for("fn main() {}", theme::mono(13.0), None, &[]);
        assert_eq!(key, highlighter.key);
        assert_eq!(first.text, second.text);
        highlighter.job_for("fn main() { }", theme::mono(13.0), None, &[]);
        assert_ne!(key, highlighter.key);
    }
}
