//! What the rules of [`super`] ask of the text of a sketch: where a name stands, where `main`
//! begins and ends, which brace is missing.
//!
//! It goes by lines and letters, not by a syntax tree. A sketch that does not build often has
//! no tree, and that is just when it is asked.

use crate::elsewhere::{kept, Known};
use crate::runner::Change;
use std::cell::OnceCell;

/// Stands for every letter of a text, so that nothing in it is taken for code.
const FILLER: char = '"';

/// A longer sketch is not searched for a brace: every place in it would have to be tried.
const LONGEST_FOR_BRACES: usize = 600;

/// The longest title of a card.
const TITLE: usize = 72;

/// How a line begins that lets Rust write a skill by itself.
const DERIVE: &str = "#[derive(";

/// A sketch, line by line.
pub(super) struct Sheet<'a> {
    pub known: &'a Known,
    lines: Vec<&'a str>,
    /// The lines with nothing but their code: the letters of a text are [`FILLER`], those of a
    /// remark are spaces. Each line is as long as it was.
    bare: OnceCell<Vec<String>>,
}

/// Where a name is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Made {
    pub line: usize,
    /// `let`, `const` or `static`, and `fn` for a value that a function takes.
    pub word: &'static str,
    /// The column behind the name.
    pub behind: usize,
    /// The type, when it is written, and the column it begins at.
    pub kind: Option<(String, usize)>,
    /// What stands behind the `=`.
    pub value: String,
}

impl<'a> Sheet<'a> {
    pub(super) fn of(known: &'a Known) -> Sheet<'a> {
        Sheet {
            known,
            lines: known.text().lines().collect(),
            bare: OnceCell::new(),
        }
    }

    fn every_bare(&self) -> &[String] {
        self.bare.get_or_init(|| bare_lines(self.known.text()))
    }

    pub(super) fn count(&self) -> usize {
        self.lines.len()
    }

    /// A line as it stands, counted from one. Empty where the sketch has none.
    pub(super) fn line(&self, number: usize) -> &'a str {
        number
            .checked_sub(1)
            .and_then(|at| self.lines.get(at))
            .copied()
            .unwrap_or("")
    }

    /// A line with nothing but its code.
    pub(super) fn bare(&self, number: usize) -> &str {
        number
            .checked_sub(1)
            .and_then(|at| self.every_bare().get(at))
            .map_or("", String::as_str)
    }

    /// Whether these letters stand in the code of any line.
    pub(super) fn has(&self, part: &str) -> bool {
        self.every_bare().iter().any(|line| line.contains(part))
    }

    /// Every place a name stands at: the line and the column.
    pub(super) fn places_of(&self, name: &str) -> Vec<(usize, usize)> {
        self.every_bare()
            .iter()
            .enumerate()
            .flat_map(|(at, line)| places_of(line, name).into_iter().map(move |column| (at + 1, column)))
            .collect()
    }

    /// A change of one place in one line.
    pub(super) fn change(&self, line: usize, from: usize, to: usize, put: impl Into<String>) -> Change {
        Change {
            line,
            column: from,
            end_line: line,
            end_column: to,
            put: put.into(),
            // The line behind the last one stands empty.
            stood: Some(self.line(line).to_string()),
        }
    }

    /// The whole line written anew. The spaces before it stay as `text` has them.
    pub(super) fn line_anew(&self, line: usize, text: &str) -> Change {
        self.change(line, 1, self.line(line).chars().count() + 1, text)
    }

    /// The line inside another that opens a block, `if let Some(far) = ...`, set in as it was.
    pub(super) fn in_a_block(&self, line: usize, opens: &str, inside: &str) -> Change {
        let set_in = set_in_of(self.line(line));
        self.line_anew(line, &format!("{set_in}{opens} {{\n{set_in}    {inside}\n{set_in}}}"))
    }

    /// The whole line taken out, with its end.
    pub(super) fn line_out(&self, line: usize) -> Change {
        Change {
            end_line: line + 1,
            end_column: 1,
            ..self.change(line, 1, 1, "")
        }
    }

    /// Lines of their own, put in before a line. The number behind the last line stands for the
    /// end of the sketch.
    pub(super) fn before_line(&self, line: usize, text: &str) -> Change {
        let ends_open = !self.known.text().is_empty() && !self.known.text().ends_with('\n');
        if line > self.count() && ends_open {
            let last = self.count();
            let behind = self.line(last).chars().count() + 1;
            return self.change(last, behind, behind, format!("\n{text}"));
        }
        self.change(line, 1, 1, format!("{text}\n"))
    }

    /// A `use` line put in where such lines stand.
    pub(super) fn use_line(&self, text: &str) -> Change {
        let first_use = (1..=self.count()).find(|line| self.bare(*line).starts_with("use "));
        if let Some(line) = first_use {
            return self.before_line(line, text);
        }
        self.below_the_last(&["#!["], text)
    }

    /// A constant, a function or another part of the program, put in below the lines that bring
    /// something in.
    pub(super) fn below_the_use_lines(&self, text: &str) -> Change {
        self.below_the_last(&["#![", "use "], text)
    }

    /// A line put in below the last one that begins like this, with an empty line on either side.
    fn below_the_last(&self, begins: &[&str], text: &str) -> Change {
        let is_one = |line: &usize| begins.iter().any(|begins| self.bare(*line).starts_with(begins));
        let Some(first) = (1..=self.count()).rev().find(is_one) else {
            return self.before_line(1, &format!("{text}\n"));
        };
        // `use esp_hal::{` is over a few lines further down.
        let is_over = |line: &usize| self.bare(*line).trim_end().ends_with([';', ']']);
        let last = (first..=self.count()).find(is_over).unwrap_or(first);
        if self.line(last + 1).trim().is_empty() && last < self.count() {
            self.before_line(last + 2, &format!("{text}\n"))
        } else {
            self.before_line(last + 1, &format!("\n{text}\n"))
        }
    }

    /// The name everywhere it stands, written anew: also where a text shows it, as in
    /// `println!("{old}")`.
    pub(super) fn renamed(&self, old: &str, new: &str) -> Vec<Change> {
        let long = old.chars().count();
        let mut changes = Vec::new();
        for number in 1..=self.count() {
            let bare: Vec<char> = self.bare(number).chars().collect();
            let line: Vec<char> = self.line(number).chars().collect();
            for column in places_of(self.bare(number), old) {
                // Behind a dot it is a part of something else. `0..count` has two.
                let dot = |back: usize| (column - 1).checked_sub(back).and_then(|at| bare.get(at)) == Some(&'.');
                if !dot(1) || dot(2) {
                    changes.push(self.change(number, column, column + long, new));
                }
            }
            let wanted: Vec<char> = old.chars().collect();
            for at in 1..line.len() {
                let shown = line[at - 1] == '{'
                    && bare[at] == FILLER
                    && line[at..].starts_with(&wanted)
                    && matches!(line.get(at + long), Some('}' | ':'));
                if shown {
                    changes.push(self.change(number, at + 1, at + 1 + long, new));
                }
            }
        }
        changes
    }

    /// The last line of the statement that begins on a line: all its brackets are closed there,
    /// and nothing of it goes on below. Nothing when it is the last value of its block.
    fn end_of_statement(&self, first: usize) -> Option<usize> {
        let mut open = 0usize;
        for line in first..=self.count() {
            for letter in self.bare(line).chars() {
                match letter {
                    '(' | '[' | '{' => open += 1,
                    ')' | ']' | '}' => open = open.checked_sub(1)?,
                    _ => {}
                }
            }
            let code = self.bare(line).trim();
            let goes_on = self.bare(line + 1).trim_start().starts_with("else");
            if open == 0 && !goes_on && (code.is_empty() || code.ends_with([';', '}'])) {
                return Some(line);
            }
        }
        None
    }

    /// Whether a name is used on one of these lines, in its code or shown in a text.
    fn is_used(&self, name: &str, lines: std::ops::RangeInclusive<usize>) -> bool {
        let shown = [format!("{{{name}}}"), format!("{{{name}:")];
        lines.into_iter().any(|line| {
            !places_of(self.bare(line), name).is_empty() || shown.iter().any(|shown| self.line(line).contains(shown))
        })
    }

    /// The names that a statement makes: `far` for `let far = 5;`, two for `let (x, y) = spot;`.
    fn made_by(&self, first: usize) -> Vec<String> {
        let Some(rest) = self.bare(first).trim_start().strip_prefix("let ") else {
            return Vec::new();
        };
        let before = rest.split('=').next().unwrap_or(rest);
        let mut names = names_in(before.split(':').next().unwrap_or(before));
        names.retain(|name| name != "mut" && name != "ref" && !name.starts_with(char::is_uppercase));
        names
    }

    /// The statement on a line inside a block that opens around it, `if let Some(far) = ...`, and
    /// with it whatever below still needs what it makes. `anew` is the line as it reads in there.
    ///
    /// Nothing when a loop that never ends would come into the block, or the last value of a
    /// function: then the program would have nowhere to go without them.
    pub(super) fn set_inside(&self, line: usize, opens: &str, anew: &str) -> Option<Vec<Change>> {
        const OTHERWISE: [&str; 9] = [
            "while", "for", "loop", "match", "return", "fn", "else", "break", "const",
        ];
        let above = (1..line)
            .rev()
            .map(|number| self.bare(number).trim())
            .find(|code| !code.is_empty());
        let begins_here = above.is_none_or(|code| code.ends_with([';', '{', '}']));
        let first = first_name(self.bare(line))?;
        if !begins_here || OTHERWISE.contains(&first.as_str()) {
            return None;
        }
        let mut last = self.end_of_statement(line)?;
        let mut inside = self.made_by(line);
        // What is made between two lines that belong inside goes in with them, and is used in turn.
        let mut passed = inside.clone();
        let mut next = last + 1;
        while !inside.is_empty() && next <= self.count() && !self.bare(next).trim_start().starts_with('}') {
            let Some(end) = self.end_of_statement(next) else {
                // The last value of the block: it may stay outside when it needs none of them.
                let block_ends = self.last_of_block(next);
                if inside.iter().any(|name| self.is_used(name, next..=block_ends)) {
                    return None;
                }
                break;
            };
            passed.extend(self.made_by(next));
            if inside.iter().any(|name| self.is_used(name, next..=end)) {
                last = end;
                inside.clone_from(&passed);
            }
            next = end + 1;
        }
        let never_ends = |number: usize| {
            let code = self.bare(number).trim_start();
            ["loop", "while"]
                .iter()
                .any(|word| code.strip_prefix(word).is_some_and(|rest| !rest.starts_with(joins)))
        };
        if (line..=last).any(never_ends) {
            return None;
        }
        let set_in = set_in_of(self.line(line));
        if last == line {
            return Some(vec![self.in_a_block(line, opens, anew)]);
        }
        let mut changes = vec![self.line_anew(line, &format!("{set_in}{opens} {{\n{set_in}    {anew}"))];
        for number in line + 1..=last {
            // A text that goes on over the end of a line would get the spaces too.
            if !self.line(number).trim().is_empty() && !self.bare(number).starts_with(FILLER) {
                changes.push(self.change(number, 1, 1, "    "));
            }
        }
        let behind = self.line(last).chars().count() + 1;
        changes.push(self.change(last, behind, behind, format!("\n{set_in}}}")));
        Some(changes)
    }

    /// The last line of the block that a line stands in, before its closing brace.
    fn last_of_block(&self, line: usize) -> usize {
        let mut open = 0usize;
        for number in line..=self.count() {
            for letter in self.bare(number).chars() {
                match letter {
                    '{' => open += 1,
                    '}' if open == 0 => return number.saturating_sub(1).max(line),
                    '}' => open -= 1,
                    _ => {}
                }
            }
        }
        self.count()
    }

    /// The first and the last line of `main`.
    pub(super) fn main(&self) -> Option<(usize, usize)> {
        let first = (1..=self.count()).find(|line| self.bare(*line).contains("fn main"))?;
        Some((first, self.last_of(first)))
    }

    /// The last line of a function that begins on a line: that of its closing brace, or the end
    /// of the sketch when there is none.
    pub(super) fn last_of(&self, first: usize) -> usize {
        let mut open = 0usize;
        for line in first..=self.count() {
            for letter in self.bare(line).chars() {
                match letter {
                    '{' => open += 1,
                    '}' => {
                        open = open.saturating_sub(1);
                        if open == 0 {
                            return line;
                        }
                    }
                    _ => {}
                }
            }
        }
        self.count()
    }

    /// What the sketch calls its board: `board` for `let mut board = Board::start();`. And the
    /// line it does so on.
    pub(super) fn board(&self) -> Option<(String, usize)> {
        (1..=self.count()).find_map(|number| {
            let (before, _) = self.bare(number).split_once("Board::start(")?;
            let made = before.trim_end().strip_suffix('=')?;
            let name = made.trim().strip_prefix("let ")?.trim();
            let name = name.strip_prefix("mut ").unwrap_or(name).trim();
            is_a_name(name).then(|| (name.to_string(), number))
        })
    }

    /// The word that a line repeats things with: `loop`, `while` or `for`, behind a label or not.
    pub(super) fn repeats(&self, line: usize) -> Option<&'static str> {
        let code = self.line(line).trim_start();
        let labelled = code.strip_prefix('\'').and_then(|code| code.split_once(':'));
        let code = match labelled {
            Some((label, code)) if is_a_name(label.trim_end()) => code.trim_start(),
            _ => self.bare(line).trim_start(),
        };
        let begins = |word: &&str| code.strip_prefix(*word).is_some_and(|rest| !rest.starts_with(joins));
        ["loop", "while", "for"].into_iter().find(begins)
    }

    /// Every `loop`, `while` and `for` of `main` that a line stands in, the outermost first.
    pub(super) fn loops_around(&self, line: usize) -> Vec<usize> {
        let Some((first, _)) = self.main() else {
            return Vec::new();
        };
        let is_around = |number: &usize| self.repeats(*number).is_some() && line <= self.last_of(*number);
        (first + 1..line).filter(is_around).collect()
    }

    /// The outermost of them.
    pub(super) fn loop_around(&self, line: usize) -> Option<usize> {
        self.loops_around(line).first().copied()
    }

    /// Where `above_the_loop` puts its lines, in words.
    pub(super) fn above_what(&self, line: usize) -> &'static str {
        let is_in_main = self.main().is_some_and(|(first, last)| first < line && line <= last);
        match self.loop_around(line).and_then(|around| self.repeats(around)) {
            Some("while") => "above the `while`",
            Some("for") => "above the `for`",
            None if is_in_main => "above this line",
            _ => "above the `loop`",
        }
    }

    /// Whether a name gets its value anew inside a block that repeats: with a `let` between the
    /// two lines, or from a `for` around the lower one.
    pub(super) fn is_made_inside(&self, name: &str, around: usize, line: usize) -> bool {
        let by_a_let = self
            .made(name, line.saturating_sub(1))
            .is_some_and(|made| made.word == "let" && made.line >= around);
        let by_a_for = |number: usize| {
            let code = self.bare(number);
            let pattern = code.split_once("for ").and_then(|(_, code)| code.split_once(" in "));
            number >= around
                && self.repeats(number) == Some("for")
                && pattern.is_some_and(|(pattern, _)| names_in(pattern).iter().any(|made| made == name))
        };
        by_a_let || self.loops_around(line).into_iter().any(by_a_for)
    }

    /// The first line of the statement of `main` that a line is part of: that of the `loop` for
    /// all that stands in it.
    fn statement_around(&self, main: usize, line: usize) -> usize {
        let mut open = 0usize;
        let mut begins = main + 1;
        let mut is_over = false;
        for number in main..=line {
            let code = self.bare(number).trim();
            if code.is_empty() {
                continue;
            }
            // `else` and `.unwrap()` go on with what stands above them.
            let goes_on = code.starts_with('.') || code.starts_with("else");
            if open == 1 && is_over && !goes_on {
                begins = number;
                is_over = false;
            }
            for letter in code.chars() {
                match letter {
                    '{' | '(' | '[' => open += 1,
                    '}' | ')' | ']' => open = open.saturating_sub(1),
                    _ => {}
                }
            }
            // The brace is that of `main` itself.
            is_over |= open == 1 && code.ends_with([';', '}', '{']);
        }
        begins
    }

    /// The first line of the statement that a line is part of, in whichever block it stands.
    pub(super) fn statement_of(&self, line: usize) -> usize {
        let goes_on = |above: &usize| {
            let code = self.bare(*above).trim();
            !code.is_empty() && !code.ends_with([';', '{', '}'])
        };
        let above = (1..line).rev().take_while(goes_on).count();
        line - above
    }

    /// Where lines go in above a statement: above the remark that belongs to it, and above the
    /// empty line before that, so that they stand with what is made there already.
    pub(super) fn room_above(&self, statement: usize) -> usize {
        let is_a_remark = |line: usize| self.bare(line).trim().is_empty() && !self.line(line).trim().is_empty();
        let mut place = statement;
        while place > 1 && is_a_remark(place - 1) {
            place -= 1;
            // `*/` ends a remark over a few lines, and an empty line may be one of them.
            let is_its_end = |line: usize| self.line(line).contains("*/") && !self.line(line).contains("/*");
            if is_its_end(place) {
                place = (1..place)
                    .rev()
                    .find(|line| self.line(*line).contains("/*"))
                    .unwrap_or(place);
            }
        }
        while place > 1 && self.line(place - 1).trim().is_empty() {
            place -= 1;
        }
        place
    }

    /// Where a line goes in that makes something once: above the `loop` of `main`, or above the
    /// line itself when that stands before the `loop`. With the place, the spaces such a line
    /// begins with. Nothing when the line is not in `main`.
    fn place_above_the_loop(&self, line: usize) -> Option<(usize, &'a str)> {
        let (first, last) = self.main()?;
        if line <= first || line > last {
            return None;
        }
        let statement = self.statement_around(first, line);
        Some((self.room_above(statement), set_in_of(self.line(statement))))
    }

    /// Lines put in there as they are. Whether the board they ask is started above them is for
    /// the caller to know.
    pub(super) fn right_above_the_loop(&self, line: usize, made: &[String]) -> Option<Change> {
        let (place, set_in) = self.place_above_the_loop(line)?;
        let lines: Vec<String> = made.iter().map(|text| format!("{set_in}{text}")).collect();
        Some(self.before_line(place, &lines.join("\n")))
    }

    /// The same for lines that may ask the board for something. Whoever writes them may call it
    /// `board` or by the name it has in the sketch. Nothing when it is not started above them.
    pub(super) fn above_the_loop(&self, line: usize, made: &[String]) -> Option<Change> {
        let board = self.board();
        let its_name = board.as_ref().map_or("board", |(name, _)| name.as_str());
        let is_asked = |text: &String| ["board", its_name].iter().any(|name| is_asked_of(text, name));
        if !made.iter().any(is_asked) {
            return self.right_above_the_loop(line, made);
        }
        let (name, started) = board?;
        let (first, _) = self.main()?;
        let (place, _) = self.place_above_the_loop(line)?;
        if !(first..place).contains(&started) {
            return None;
        }
        let lines: Vec<String> = made
            .iter()
            .map(|text| with_another_name(text, "board", &name))
            .collect();
        self.right_above_the_loop(line, &lines)
    }

    /// Where a name is made: the nearest place above a line, and for a constant any place.
    pub(super) fn made(&self, name: &str, line: usize) -> Option<Made> {
        let above = (1..=line.min(self.count())).rev();
        let below = line + 1..=self.count();
        above
            .filter_map(|number| self.made_on(name, number))
            .chain(below.filter_map(|number| {
                self.made_on(name, number)
                    .filter(|made| matches!(made.word, "const" | "static"))
            }))
            .next()
    }

    /// The names that a line binds with a pattern: `weather` in `Some(weather) => {`, in
    /// `if let Some(weather) = ... {`, in `for weather in ... {` and in `|weather|`.
    fn bound_on(&self, line: usize) -> Vec<String> {
        let bare = self.bare(line);
        let mut patterns: Vec<&str> = Vec::new();
        patterns.extend(bare.split_once("=>").map(|(pattern, _)| pattern));
        let behind_let = bare.split_once("let ").and_then(|(_, code)| code.split_once(" = "));
        patterns.extend(behind_let.map(|(pattern, _)| pattern));
        let behind_for = bare.split_once("for ").and_then(|(_, code)| code.split_once(" in "));
        patterns.extend(behind_for.map(|(pattern, _)| pattern));
        if let [_, pattern, _] = bare.split('|').collect::<Vec<&str>>()[..] {
            patterns.push(pattern);
        }
        let begins_small = |name: &String| name.starts_with(|letter: char| letter.is_lowercase());
        let names = patterns.into_iter().flat_map(names_in);
        names
            .filter(|name| begins_small(name) && name != "mut" && name != "ref")
            .collect()
    }

    /// Whether a name stands for a thing on a line: made further up, or taken out of something by a
    /// pattern.
    pub(super) fn holds(&self, name: &str, line: usize) -> bool {
        let is_made = self
            .made(name, line)
            .is_some_and(|made| made.line < line && self.reaches(made.line, line));
        // In `if let Some(far) = near {}` the name is gone at the end of the line.
        let goes_on = |number: usize| {
            let bare = self.bare(number).trim();
            bare.starts_with("let ") || bare.ends_with(['{', '(', '['])
        };
        let is_seen = |number: &usize| *number == line || goes_on(*number) && self.reaches(*number, line);
        let mut lines = (1..=line).filter(is_seen);
        is_made || lines.any(|number| self.bound_on(number).iter().any(|bound| bound == name))
    }

    /// Every place in the sketch where a name is made.
    pub(super) fn every_made(&self, name: &str) -> Vec<Made> {
        (1..=self.count()).filter_map(|line| self.made_on(name, line)).collect()
    }

    /// The line with the `fn` that a line belongs to. The line itself when it begins a function.
    pub(super) fn function_of(&self, line: usize) -> Option<usize> {
        if begins_a_function(self.bare(line)) {
            return Some(line);
        }
        // For every open brace the function it belongs to, if it is one's.
        let mut open: Vec<Option<usize>> = Vec::new();
        let mut coming = None;
        let mut brackets = 0usize;
        for number in 1..line {
            if begins_a_function(self.bare(number)) {
                coming = Some(number);
                brackets = 0;
            }
            for letter in self.bare(number).chars() {
                match letter {
                    '(' | '[' => brackets += 1,
                    ')' | ']' => brackets = brackets.saturating_sub(1),
                    '{' => open.push(coming.take()),
                    '}' => {
                        open.pop();
                    }
                    // A function that is only announced: `fn read(&mut self) -> u32;`
                    ';' if brackets == 0 => coming = None,
                    _ => {}
                }
            }
        }
        coming.or_else(|| open.into_iter().rev().flatten().next())
    }

    /// Whether a name made on one line still lives on a later one: no block it was made in was
    /// closed in between.
    pub(super) fn reaches(&self, made: usize, line: usize) -> bool {
        if made >= line {
            return false;
        }
        // `let Some(x) = y else {` opens a block of its own, and the name lives behind it.
        let mut depth = isize::from(self.bare(made).trim_end().ends_with("else {"));
        for number in made + 1..line {
            for letter in self.bare(number).chars() {
                depth += isize::from(letter == '{') - isize::from(letter == '}');
                if depth < 0 {
                    return false;
                }
            }
        }
        !(depth == 0 && self.bare(line).trim_start().starts_with('}'))
    }

    /// The things a line can use that were made of a type of the Liyab libraries, and the line
    /// each was made on: `servo` for `let mut servo = Servo::new(...)`, and `led` for the
    /// `led: &mut Light` a function takes.
    pub(super) fn things_of(&self, kind: &str, line: usize) -> Vec<(String, usize)> {
        let made_by_the_board: &[&str] = match kind {
            "Pin" => &[".output(", ".input(", ".input_pullup(", ".pin("],
            "Analog" => &[".analog("],
            "Pwm" => &[".pwm("],
            "Serial" => &[".serial("],
            "I2c" => &[".i2c("],
            _ => &[],
        };
        let is_made_of = |value: &str| {
            let maker = value.split('(').next().unwrap_or(value).trim();
            let mut path = maker.rsplit("::").skip(1);
            path.next().is_some_and(|before| before.trim() == kind)
                || !maker.contains("::") && made_by_the_board.iter().any(|part| value.contains(part))
                // A struct of the sketch: `Lamp { on: false }`.
                || value
                    .trim_start()
                    .strip_prefix(kind)
                    .is_some_and(|rest| rest.trim_start().starts_with('{'))
        };
        // Each with the depth of the block it lives in: it ends when that block does.
        let mut things: Vec<(String, usize, isize)> = Vec::new();
        let mut depth = 0isize;
        for number in 1..line.min(self.count() + 1) {
            let bare = self.bare(number);
            for letter in bare.chars() {
                depth += isize::from(letter == '{') - isize::from(letter == '}');
                if letter == '}' {
                    things.retain(|(_, _, block)| *block <= depth);
                }
            }
            if begins_a_function(bare) {
                let taken = bare.find('(').and_then(|at| bracketed_bare(&bare[at..]));
                for one in taken.map_or_else(Vec::new, |(inside, _)| arguments_bare(&inside)) {
                    let Some((name, of)) = one.split_once(':') else {
                        continue;
                    };
                    if plain_type(of.trim()) == kind {
                        let name = name.trim().trim_start_matches("mut ");
                        things.push((name.to_string(), number, depth));
                    }
                }
            } else if let Some((before, value)) = bare.split_once(" = ") {
                let Some((_, made)) = before.split_once("let ") else {
                    continue;
                };
                let made = made.trim();
                let made = made.strip_prefix("Some(").or(made.strip_prefix("Ok(")).unwrap_or(made);
                let made = made.trim_end_matches(')').trim_start_matches("mut ");
                let name = made.split(':').next().unwrap_or(made).trim();
                if is_a_name(name) && is_made_of(value) {
                    // `let Some(x) = y else {` opens a block of its own, and the name lives behind it.
                    let block = depth - isize::from(bare.trim_end().ends_with("else {"));
                    things.retain(|(before, _, _)| before != name);
                    things.push((name.to_string(), number, block));
                }
            }
        }
        if self.bare(line).trim_start().starts_with('}') {
            things.retain(|(_, _, block)| *block < depth);
        }
        things.into_iter().map(|(name, number, _)| (name, number)).collect()
    }

    /// The names of plain numbers that a line can use: `LED_PIN` for `const LED_PIN: u8 = 5;`.
    pub(super) fn numbers(&self, line: usize) -> Vec<String> {
        let is_a_number =
            |value: &str| value.starts_with(|letter: char| letter.is_ascii_digit()) && value.chars().all(joins);
        let mut names: Vec<String> = Vec::new();
        for number in 1..=self.count() {
            let every = self.bare(number).split(|letter: char| !joins(letter));
            for name in every.filter(|part| is_a_name(part)) {
                let Some(made) = self.made_on(name, number).filter(|made| is_a_number(&made.value)) else {
                    continue;
                };
                let of_this_function = || self.function_of(number) == self.function_of(line);
                let seen = made.word != "let" || self.reaches(number, line) && of_this_function();
                if seen && !names.iter().any(|known| known == name) {
                    names.push(name.to_string());
                }
            }
        }
        names
    }

    fn made_on(&self, name: &str, line: usize) -> Option<Made> {
        let bare = self.bare(line);
        let letters: Vec<char> = bare.chars().collect();
        let source: Vec<char> = self.line(line).chars().collect();
        let long = name.chars().count();
        places_of(bare, name).into_iter().find_map(|column| {
            let before: String = letters[..column - 1].iter().collect();
            let before = before.trim_end();
            let before = before.strip_suffix(" mut").unwrap_or(before);
            let word = ["let", "const", "static"]
                .into_iter()
                .find(|word| before.strip_suffix(word).is_some_and(|rest| !rest.ends_with(joins)));
            let mut at = column - 1 + long;
            let skip = |mut at: usize| {
                while letters.get(at) == Some(&' ') {
                    at += 1;
                }
                at
            };
            let typed = letters.get(skip(at)) == Some(&':') && letters.get(skip(at) + 1) != Some(&':');
            let word = match word {
                Some(word) => word,
                None if typed && before.contains("fn ") && before.contains('(') => "fn",
                None => return None,
            };
            let behind = at + 1;
            let mut kind = None;
            if typed {
                let from = skip(skip(at) + 1);
                let ends: &[char] = if word == "fn" { &[',', ')'] } else { &['=', ';'] };
                let mut open = 0usize;
                at = from;
                while let Some(letter) = letters.get(at) {
                    if open == 0 && ends.contains(letter) {
                        break;
                    }
                    match letter {
                        '(' | '[' | '<' => open += 1,
                        ')' | ']' | '>' => open = open.saturating_sub(1),
                        _ => {}
                    }
                    at += 1;
                }
                let text: String = source[from..at].iter().collect();
                kind = Some((text.trim_end().to_string(), from + 1));
            }
            let from = skip(at);
            let mut value = String::new();
            if word != "fn" && letters.get(from) == Some(&'=') {
                let until = letters
                    .iter()
                    .rposition(|letter| *letter == ';')
                    .unwrap_or(letters.len());
                value = source[from + 1..until.max(from + 1)]
                    .iter()
                    .collect::<String>()
                    .trim()
                    .to_string();
            }
            Some(Made {
                line,
                word,
                behind,
                kind,
                value,
            })
        })
    }

    /// The names between the braces of a type of the sketch: the cases of an `enum`, the parts
    /// of a `struct`.
    pub(super) fn inside_of(&self, word: &str, name: &str) -> Option<Vec<String>> {
        let line = self.type_line(word, name)?;
        let from = *places_of(self.bare(line), name).first()? - 1;
        let mut code: String = self.bare(line).chars().skip(from).collect();
        for number in line + 1..=self.count() {
            code.push('\n');
            code.push_str(self.bare(number));
        }
        // `struct Meters(u32);` and `struct Lamp;` have no braces: the next ones are another's.
        let open = code.find('{').filter(|open| !code[..*open].contains(';'))?;
        let mut depth = 0usize;
        let mut names = Vec::new();
        let mut one = String::new();
        for letter in code[open..].chars() {
            match letter {
                '{' | '(' | '[' | '<' => {
                    depth += 1;
                    if depth == 1 {
                        continue;
                    }
                }
                '}' | ')' | ']' | '>' => depth = depth.saturating_sub(1),
                _ => {}
            }
            if depth == 0 || depth == 1 && letter == ',' {
                names.extend(first_name(&one));
                one.clear();
                if depth == 0 {
                    break;
                }
            } else {
                one.push(letter);
            }
        }
        (!names.is_empty()).then_some(names)
    }

    /// The line that begins a type of the sketch: `struct Spot {`.
    pub(super) fn type_line(&self, word: &str, name: &str) -> Option<usize> {
        let begins = format!("{word} {name}");
        (1..=self.count()).find(|line| {
            let bare = self.bare(*line);
            bare.find(&begins)
                .is_some_and(|at| !bare[at + begins.len()..].starts_with(joins) && !bare[..at].ends_with(joins))
        })
    }

    /// The line that begins a function of the sketch, by its name.
    pub(super) fn function_line(&self, name: &str) -> Option<usize> {
        let begins = format!("fn {name}");
        (1..=self.count()).find(|line| {
            let bare = self.bare(*line);
            bare.find(&begins)
                .is_some_and(|at| bare[at + begins.len()..].starts_with(['(', '<']))
        })
    }

    /// The names of the types of one kind that the sketch has: `State` for `enum State {`.
    pub(super) fn types(&self, word: &str) -> Vec<String> {
        (1..=self.count())
            .filter_map(|line| {
                let bare = self.bare(line).trim_start();
                let bare = bare.strip_prefix("pub ").unwrap_or(bare);
                first_name(bare.strip_prefix(word)?.strip_prefix(' ')?)
            })
            .collect()
    }

    /// The lines right above a type that belong to it: its marks and its remarks, the nearest
    /// first.
    fn lines_above(&self, line: usize) -> impl Iterator<Item = usize> + '_ {
        (1..line).rev().take_while(|above| {
            let bare = self.bare(*above).trim();
            bare.starts_with("#[") || bare.is_empty() && !self.line(*above).trim().is_empty()
        })
    }

    /// The names in the `#[derive(...)]` lines above a type of the sketch.
    pub(super) fn derives(&self, name: &str) -> Vec<String> {
        let Some(line) = self.type_line("struct", name).or_else(|| self.type_line("enum", name)) else {
            return Vec::new();
        };
        self.lines_above(line)
            .filter_map(|above| self.bare(above).split_once(DERIVE))
            .flat_map(|(_, inside)| names_in(inside.split(')').next().unwrap_or("")))
            .collect()
    }

    /// Skills that Rust writes by itself, put above a type of the sketch: `Clone, Copy`. Nothing
    /// when it has them all already, or when a part of it cannot have one of them.
    pub(super) fn derive_above(&self, name: &str, skills: &str) -> Option<Change> {
        let line = self
            .type_line("struct", name)
            .or_else(|| self.type_line("enum", name))?;
        let there = self.derives(name);
        let missing: Vec<&str> = skills
            .split(", ")
            .filter(|skill| !there.iter().any(|there| there == skill))
            .collect();
        if missing.is_empty() || !missing.iter().all(|skill| self.can_have(name, skill)) {
            return None;
        }
        let put = missing.join(", ");
        let begun = self
            .lines_above(line)
            .find_map(|above| Some((above, self.bare(above).find(DERIVE)?)));
        Some(match begun {
            Some((above, at)) => {
                let column = self.bare(above)[..at].chars().count() + DERIVE.len() + 1;
                self.change(above, column, column, format!("{put}, "))
            }
            None => self.before_line(line, &format!("{}{DERIVE}{put})]", set_in_of(self.line(line)))),
        })
    }

    /// Whether every part of a type of the sketch has this skill, so that Rust can write it for
    /// the whole.
    fn can_have(&self, name: &str, skill: &str) -> bool {
        const PLAIN: [&str; 16] = [
            "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "bool", "char",
            "str", "Option",
        ];
        const OF_THE_KIT: [&str; 10] = [
            "Tenths", "Climate", "IrCode", "Time", "Date", "Motion", "Weather", "I2cError", "Place", "Degrees",
        ];
        // Which case an `enum` begins with, only the person knows.
        if skill == "Default" && self.type_line("struct", name).is_none() {
            return false;
        }
        let Some(parts) = self.types_inside(name) else {
            return false;
        };
        parts.iter().all(|part| {
            let part = part.as_str();
            if self.known.makes(part) {
                self.derives(part).iter().any(|there| there == skill)
            } else if ["f32", "f64"].contains(&part) {
                !["Eq", "Ord", "Hash"].contains(&skill)
            } else if part == "Result" {
                skill != "Default"
            } else if OF_THE_KIT.contains(&part) {
                ["Clone", "Copy", "Debug", "PartialEq", "Eq"].contains(&skill)
            } else {
                PLAIN.contains(&part)
            }
        })
    }

    /// The plain names of all types that a type of the sketch is put together from. Nothing when
    /// the sketch cannot be read as a whole.
    pub(super) fn types_inside(&self, name: &str) -> Option<Vec<String>> {
        let file = syn::parse_file(self.known.text()).ok()?;
        let fields: Vec<syn::Field> = file.items.into_iter().find_map(|item| match item {
            syn::Item::Struct(made) if made.ident == name => Some(made.fields.into_iter().collect()),
            syn::Item::Enum(made) if made.ident == name => {
                Some(made.variants.into_iter().flat_map(|case| case.fields).collect())
            }
            _ => None,
        })?;
        let mut names = Vec::new();
        for field in &fields {
            names_of_type(&field.ty, &mut names);
        }
        Some(names)
    }

    // ------------------------------------------------------------------------- the braces

    fn rows(&self) -> Option<Vec<Row>> {
        (self.count() <= LONGEST_FOR_BRACES).then(|| self.every_bare().iter().map(|line| Row::of(line)).collect())
    }

    /// The one place where a `}` is missing, by how the lines are set in. The line it goes
    /// before, the `}` with its spaces, and the line it closes.
    ///
    /// Nothing when there is no such place, or more than one: then only the person knows.
    pub(super) fn missing_brace(&self) -> Option<(Change, usize)> {
        let rows = self.rows()?;
        let mut found = None;
        let mut order = Order::default();
        for (at, row) in rows.iter().enumerate() {
            if !order.take(at, row) {
                break;
            }
            if row.blank {
                continue;
            }
            let Some(closes) = order.open.last().map(|open| (open.row, open.set_in)) else {
                continue;
            };
            let mut tried = order.clone();
            let whole = tried.take(at + 1, &Row::closing(closes.1))
                && rows[at + 1..]
                    .iter()
                    .enumerate()
                    .all(|(step, row)| tried.take(at + 1 + step, row))
                && tried.open.is_empty();
            if whole {
                if found.is_some() {
                    return None;
                }
                found = Some((at + 2, closes.0));
            }
        }
        let (before, opened) = found?;
        let set_in = set_in_of(self.line(opened + 1));
        Some((self.before_line(before, &format!("{set_in}}}")), opened + 1))
    }

    /// The one line with nothing but a `}` that is too many.
    pub(super) fn brace_too_many(&self) -> Option<Change> {
        let rows = self.rows()?;
        let mut found: Option<usize> = None;
        for at in 0..rows.len() {
            if self.every_bare()[at].trim() != "}" {
                continue;
            }
            let mut order = Order::default();
            let whole = rows
                .iter()
                .enumerate()
                .filter(|(number, _)| *number != at)
                .all(|(number, row)| order.take(number, row))
                && order.open.is_empty();
            if !whole {
                continue;
            }
            match found {
                // Of two alike, one under the other, it does not matter which goes.
                Some(before) if before + 1 == at && self.lines[before] == self.lines[at] => found = Some(at),
                Some(_) => return None,
                None => found = Some(at),
            }
        }
        found.map(|at| self.line_out(at + 1))
    }
}

/// What the order of the braces needs to know of a line.
struct Row {
    /// How far it is set in.
    set_in: usize,
    blank: bool,
    /// Whether it begins with a closing bracket.
    closes_first: bool,
    /// Its brackets, in order.
    brackets: Vec<char>,
    /// Whether what it says goes on in the next line, which may then be set in further.
    goes_on: bool,
}

impl Row {
    fn of(bare: &str) -> Row {
        let code = bare.trim();
        let set_in = bare
            .chars()
            .take_while(|letter| letter.is_whitespace())
            .fold(
                0,
                |wide, letter| if letter == '\t' { (wide / 4 + 1) * 4 } else { wide + 1 },
            );
        Row {
            set_in,
            blank: code.is_empty(),
            closes_first: code.starts_with(['}', ')', ']']),
            brackets: code.chars().filter(|letter| "(){}[]".contains(*letter)).collect(),
            goes_on: !code.ends_with([';', '{', '}', ',']),
        }
    }

    fn closing(set_in: usize) -> Row {
        Row {
            set_in,
            blank: false,
            closes_first: true,
            brackets: vec!['}'],
            goes_on: false,
        }
    }
}

/// Walks through the lines for as long as each is set in as its braces say.
#[derive(Clone, Default)]
struct Order {
    open: Vec<Open>,
    goes_on: bool,
}

#[derive(Clone)]
struct Open {
    bracket: char,
    row: usize,
    set_in: usize,
    /// How far the lines inside are set in: the first one says it.
    inside: Option<usize>,
}

impl Order {
    /// Takes the next line. False when it does not stand where it should.
    fn take(&mut self, number: usize, row: &Row) -> bool {
        if row.blank {
            return true;
        }
        let fits = match self.open.last_mut() {
            Some(open) if row.closes_first => row.set_in == open.set_in,
            Some(open) => match open.inside {
                Some(inside) => row.set_in == inside || row.set_in > inside && self.goes_on,
                None => {
                    open.inside = Some(row.set_in);
                    row.set_in > open.set_in
                }
            },
            None => !row.closes_first && (row.set_in == 0 || self.goes_on),
        };
        if !fits {
            return false;
        }
        for bracket in &row.brackets {
            let partner = match bracket {
                ')' => '(',
                ']' => '[',
                '}' => '{',
                _ => {
                    self.open.push(Open {
                        bracket: *bracket,
                        row: number,
                        set_in: row.set_in,
                        inside: None,
                    });
                    continue;
                }
            };
            if self.open.pop().is_none_or(|open| open.bracket != partner) {
                return false;
            }
        }
        self.goes_on = row.goes_on;
        true
    }
}

// --------------------------------------------------------------------------- lines and names

/// Whether a letter carries a name on.
fn joins(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// Whether a line begins a function. `fn(u32)` is only the type of one.
fn begins_a_function(bare: &str) -> bool {
    places_of(bare, "fn").into_iter().any(|column| {
        let behind: String = bare.chars().skip(column + 1).collect();
        behind.starts_with(char::is_whitespace) && behind.trim_start().starts_with(joins)
    })
}

pub(super) fn is_a_name(text: &str) -> bool {
    text.starts_with(|letter: char| letter.is_alphabetic() || letter == '_') && text.chars().all(joins)
}

fn first_name(text: &str) -> Option<String> {
    let mut rest = text.trim_start();
    while let Some(attribute) = rest.strip_prefix("#[") {
        rest = attribute.split_once(']')?.1.trim_start();
    }
    let rest = rest.strip_prefix("pub ").unwrap_or(rest).trim_start();
    let name: String = rest.chars().take_while(|letter| joins(*letter)).collect();
    (!name.is_empty()).then_some(name)
}

/// The names in a line, one after the other. Those in a text are not among them.
pub(super) fn names_in(line: &str) -> Vec<String> {
    bare(line)
        .split(|letter: char| !joins(letter))
        .filter(|part| is_a_name(part))
        .map(str::to_string)
        .collect()
}

/// The spaces a line begins with.
pub(super) fn set_in_of(line: &str) -> &str {
    &line[..line.len() - line.trim_start().len()]
}

/// The columns, counted from one, at which a name stands by itself in a line.
pub(super) fn places_of(bare: &str, name: &str) -> Vec<usize> {
    let letters: Vec<char> = bare.chars().collect();
    let wanted: Vec<char> = name.chars().collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let apart = |at: Option<usize>| at.and_then(|at| letters.get(at)).is_none_or(|letter| !joins(*letter));
    (0..letters.len())
        .filter(|at| letters[*at..].starts_with(&wanted) && apart(at.checked_sub(1)) && apart(Some(at + wanted.len())))
        .map(|at| at + 1)
        .collect()
}

/// Whether something is asked of a name in a line: `board.pin(5)`.
pub(super) fn is_asked_of(line: &str, name: &str) -> bool {
    let bare = bare(line);
    let long = name.chars().count();
    places_of(&bare, name)
        .into_iter()
        .any(|column| bare.chars().nth(column - 1 + long) == Some('.'))
}

/// A line with a name in its code written anew wherever it stands.
fn with_another_name(line: &str, old: &str, new: &str) -> String {
    let long = old.chars().count();
    let mut letters: Vec<char> = line.chars().collect();
    for column in places_of(&bare(line), old).into_iter().rev() {
        letters.splice(column - 1..column - 1 + long, new.chars());
    }
    letters.into_iter().collect()
}

/// What state the end of a line leaves the next one in.
enum Inside {
    Code,
    /// A text. For a raw one, how many `#` stand behind its closing mark.
    Text(Option<usize>),
    /// A remark between `/*` and `*/`, and how many of them stand inside each other.
    Remark(usize),
}

/// The lines with nothing but their code, each as long as it was.
fn bare_lines(text: &str) -> Vec<String> {
    let mut inside = Inside::Code;
    text.lines().map(|line| bare_line(line, &mut inside)).collect()
}

/// One line with nothing but its code.
pub(super) fn bare(line: &str) -> String {
    bare_line(line, &mut Inside::Code)
}

fn bare_line(line: &str, inside: &mut Inside) -> String {
    let letters: Vec<char> = line.chars().collect();
    let next_is = |at: usize, letter: char| letters.get(at) == Some(&letter);
    let mut code = String::with_capacity(line.len());
    let mut at = 0;
    while at < letters.len() {
        let letter = letters[at];
        let (taken, shown) = match inside {
            Inside::Remark(depth) => {
                if letter == '*' && next_is(at + 1, '/') {
                    *depth -= 1;
                    if *depth == 0 {
                        *inside = Inside::Code;
                    }
                    (2, ' ')
                } else if letter == '/' && next_is(at + 1, '*') {
                    *depth += 1;
                    (2, ' ')
                } else {
                    (1, ' ')
                }
            }
            Inside::Text(None) => {
                if letter == '"' {
                    *inside = Inside::Code;
                }
                (if letter == '\\' { 2 } else { 1 }, FILLER)
            }
            Inside::Text(Some(marks)) => {
                let marks = *marks;
                if letter == '"' && (1..=marks).all(|step| next_is(at + step, '#')) {
                    *inside = Inside::Code;
                    (1 + marks, FILLER)
                } else {
                    (1, FILLER)
                }
            }
            Inside::Code => {
                let behind_a_name = at > 0 && joins(letters[at - 1]) && !next_is(at - 1, 'b');
                let marks = letters[at + 1..].iter().take_while(|letter| **letter == '#').count();
                if letter == '/' && next_is(at + 1, '/') {
                    (letters.len() - at, ' ')
                } else if letter == '/' && next_is(at + 1, '*') {
                    *inside = Inside::Remark(1);
                    (2, ' ')
                } else if letter == '"' {
                    *inside = Inside::Text(None);
                    (1, FILLER)
                } else if letter == 'r' && !behind_a_name && next_is(at + 1 + marks, '"') {
                    *inside = Inside::Text(Some(marks));
                    (2 + marks, FILLER)
                } else if letter == '\'' && next_is(at + 1, '\\') {
                    // `'\''` and `'\n'`: the closing mark is behind the letter after the stroke.
                    let close = (at + 3..letters.len()).find(|at| letters[*at] == '\'');
                    (close.map_or(1, |close| close + 1 - at), FILLER)
                } else if letter == '\'' && next_is(at + 2, '\'') {
                    (3, FILLER)
                } else {
                    (1, letter)
                }
            }
        };
        let taken = taken.min(letters.len() - at);
        code.extend(std::iter::repeat_n(shown, taken));
        at += taken;
    }
    code
}

/// The column of the quotation mark that begins a text the line does not end.
pub(super) fn open_text(line: &str) -> Option<usize> {
    let mut inside = Inside::Code;
    let code: Vec<char> = bare_line(line, &mut inside).chars().collect();
    let before = code.iter().rposition(|letter| *letter != FILLER).map_or(0, |at| at + 1);
    matches!(inside, Inside::Text(None)).then_some(before + 1)
}

/// What stands in the brackets a text begins with, and how many letters they take with it.
pub(super) fn bracketed(text: &str) -> Option<(String, usize)> {
    bracketed_by(text, &bare(text))
}

/// The same for letters that are bare already. A text is a row of marks in them, and an odd one would
/// be read as the beginning of another if they were bared once more.
pub(super) fn bracketed_bare(code: &str) -> Option<(String, usize)> {
    bracketed_by(code, code)
}

fn bracketed_by(text: &str, code: &str) -> Option<(String, usize)> {
    let code: Vec<char> = code.chars().collect();
    if !matches!(code.first(), Some('(' | '[' | '{')) {
        return None;
    }
    let mut open = 0usize;
    for (at, letter) in code.iter().enumerate() {
        match letter {
            '(' | '[' | '{' => open += 1,
            ')' | ']' | '}' => {
                open -= 1;
                if open == 0 {
                    return Some((text.chars().skip(1).take(at - 1).collect(), at + 1));
                }
            }
            _ => {}
        }
    }
    None
}

/// What stands between the commas of a call.
pub(super) fn arguments(inside: &str) -> Vec<String> {
    arguments_by(inside, &bare(inside))
}

/// The same for letters that are bare already.
pub(super) fn arguments_bare(code: &str) -> Vec<String> {
    arguments_by(code, code)
}

fn arguments_by(inside: &str, code: &str) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut open = 0usize;
    for (letter, code) in inside.chars().zip(code.chars()) {
        match code {
            '(' | '[' | '{' => open += 1,
            ')' | ']' | '}' => open = open.saturating_sub(1),
            ',' if open == 0 => {
                all.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(last) = all.last_mut() {
            last.push(letter);
        }
    }
    let mut all: Vec<String> = all.iter().map(|one| one.trim().to_string()).collect();
    if all.last().is_some_and(String::is_empty) {
        all.pop();
    }
    all
}

/// Words that a value never begins with, though they look like a name.
const NO_VALUE: [&str; 11] = [
    "as", "else", "for", "if", "in", "let", "loop", "match", "mut", "return", "while",
];

/// The bracket that belongs to the one at a place: the closing one behind an opening one, and the
/// other way round. `<` and `>` count only for each other.
fn partner(letters: &[char], at: usize) -> Option<usize> {
    let first = *letters.get(at)?;
    let (opens, closes) = if matches!(first, '<' | '>') {
        ("<", ">")
    } else {
        ("([{", ")]}")
    };
    let forwards = opens.contains(first);
    if !forwards && !closes.contains(first) {
        return None;
    }
    let (inwards, outwards) = if forwards { (opens, closes) } else { (closes, opens) };
    let mut open = 0usize;
    let mut place = at;
    loop {
        let letter = *letters.get(place)?;
        if inwards.contains(letter) {
            open += 1;
        } else if outwards.contains(letter) {
            open -= 1;
            if open == 0 {
                return Some(place);
            }
        }
        place = if forwards { place + 1 } else { place.checked_sub(1)? };
    }
}

/// The value that begins at a column of a line, or behind the spaces there: `-5`, `knob.kilo()`,
/// `(far + 2)`, `list[0].x`. Its first column, and the column behind it.
///
/// One piece of a sum, not the whole: of `a * b` it is only the `a`.
pub(super) fn value_behind(bare: &str, column: usize) -> Option<(usize, usize)> {
    let letters: Vec<char> = bare.chars().collect();
    let letter = |at: usize| letters.get(at).copied();
    let run = |from: usize, belongs: fn(char) -> bool| {
        letters.iter().skip(from).take_while(|letter| belongs(**letter)).count()
    };
    let mut at = column.checked_sub(1)?;
    at += run(at, |letter| letter == ' ');
    let from = at;
    while matches!(letter(at), Some('-' | '!' | '*' | '&')) {
        at += 1;
        let lends_to_change = letters[at..].starts_with(&['m', 'u', 't', ' ']);
        at += if lends_to_change { 4 } else { 0 };
    }
    at = match letter(at)? {
        '(' | '[' => partner(&letters, at)? + 1,
        FILLER => at + run(at, |letter| letter == FILLER),
        first if joins(first) => {
            let end = at + run(at, joins);
            let name: String = letters[at..end].iter().collect();
            if NO_VALUE.contains(&name.as_str()) {
                return None;
            }
            // The `b` of `b"on"` counts as a letter, its text does not.
            end + run(end, |letter| letter == FILLER)
        }
        _ => return None,
    };
    loop {
        at = match (letter(at), letter(at + 1)) {
            (Some('?'), _) => at + 1,
            (Some('(' | '['), _) => partner(&letters, at)? + 1,
            (Some('!'), Some('(' | '[')) => at + 1,
            (Some('.'), Some(next)) if joins(next) => at + 1 + run(at + 1, joins),
            (Some(':'), Some(':')) => match letter(at + 2)? {
                '<' => partner(&letters, at + 2)? + 1,
                next if joins(next) => at + 2 + run(at + 2, joins),
                _ => break,
            },
            _ => break,
        };
    }
    Some((from + 1, at + 1))
}

/// The bracket a column stands in, and the column it opens at: `[` for the `5` in `[5, 4]`.
/// Nothing when it stands in none, or in a block.
pub(super) fn bracket_around(bare: &str, column: usize) -> Option<(char, usize)> {
    let before: Vec<char> = bare.chars().take(column.checked_sub(1)?).collect();
    let mut closed = 0usize;
    for (at, letter) in before.iter().enumerate().rev() {
        match letter {
            ')' | ']' | '}' => closed += 1,
            '(' | '[' | '{' if closed > 0 => closed -= 1,
            '(' | '[' => return Some((*letter, at + 1)),
            '{' => return None,
            _ => {}
        }
    }
    None
}

/// The values between the brackets that open at a column: the first column of each, and the one
/// behind it. It ends at one that is no single piece.
pub(super) fn values_in(bare: &str, open: usize) -> Vec<(usize, usize)> {
    let letters: Vec<char> = bare.chars().collect();
    let mut places = Vec::new();
    let mut at = open + 1;
    while let Some((from, to)) = value_behind(bare, at) {
        places.push((from, to));
        let between = letters
            .iter()
            .skip(to - 1)
            .take_while(|letter| matches!(**letter, ' ' | ','))
            .count();
        if between == 0 {
            break;
        }
        at = to + between;
    }
    places
}

/// The first column of the value that ends before a column. Spaces may stand between them.
///
/// A sign before it does not belong to it: of `-far` it is only `far`.
pub(super) fn value_before(bare: &str, column: usize) -> Option<usize> {
    let letters: Vec<char> = bare.chars().collect();
    let before = |at: usize| at.checked_sub(1).and_then(|at| letters.get(at)).copied();
    let run = |to: usize, belongs: fn(char) -> bool| {
        letters[..to]
            .iter()
            .rev()
            .take_while(|letter| belongs(**letter))
            .count()
    };
    let mut at = column.checked_sub(1)?.min(letters.len());
    at -= run(at, |letter| letter == ' ');
    loop {
        // What hangs behind a name: `?`, `(...)` and `[...]`.
        let end = at;
        while let Some(letter) = before(at) {
            at = match letter {
                '?' => at - 1,
                ')' | ']' => partner(&letters, at - 1)?,
                _ => break,
            };
        }
        let brackets = (at < end).then_some(at + 1);
        if brackets.is_some() && before(at) == Some('>') {
            // `parse::<u32>()`, and not `far >(near)`.
            let opens = partner(&letters, at - 1);
            match opens.filter(|open| before(*open) == Some(':') && before(open - 1) == Some(':')) {
                Some(open) => at = open - 2,
                None => return brackets,
            }
        }
        if brackets.is_some() && before(at) == Some('!') && at.checked_sub(1).and_then(before).is_some_and(joins) {
            at -= 1;
        }
        let in_quotes = run(at, |letter| letter == FILLER);
        let from = at - if in_quotes > 0 { in_quotes } else { run(at, joins) };
        let name: String = letters[from..at].iter().collect();
        if from == at || NO_VALUE.contains(&name.as_str()) {
            return brackets;
        }
        at = from;
        at = match (before(at), at.checked_sub(1).and_then(before)) {
            // `0..far` has two dots: there the value begins behind them.
            (Some('.'), other) if other != Some('.') => at - 1,
            (Some(':'), Some(':')) => at - 2,
            _ => return Some(at + 1),
        };
    }
}

/// Whether a value is one piece, so that a word can be hung on it: `knob.kilo()` is, `a * b` and
/// `-far` are not.
pub(super) fn is_one_piece(value: &str) -> bool {
    let long = value.chars().count();
    !value.starts_with(['-', '!', '*', '&', ' ']) && value_behind(&bare(value), 1) == Some((1, long + 1))
}

/// The bare name of a type: `Light` for `&mut liyab::Light<'a>`.
pub(super) fn plain_type(kind: &str) -> &str {
    let kind = kind.trim_start_matches('&').trim_start();
    let kind = kind.strip_prefix("mut ").unwrap_or(kind);
    let kind = kind.split('<').next().unwrap_or(kind);
    kind.rsplit("::").next().unwrap_or(kind).trim()
}

/// The plain names of the types a type is put together from: `&mut` for one that is lent to be
/// changed, and `?` for what has no name.
fn names_of_type(kind: &syn::Type, names: &mut Vec<String>) {
    match kind {
        syn::Type::Path(path) => {
            let Some(last) = path.path.segments.last() else {
                return;
            };
            names.push(last.ident.to_string());
            if let syn::PathArguments::AngleBracketed(inside) = &last.arguments {
                for one in &inside.args {
                    if let syn::GenericArgument::Type(kind) = one {
                        names_of_type(kind, names);
                    }
                }
            }
        }
        syn::Type::Array(list) => names_of_type(&list.elem, names),
        syn::Type::Slice(list) => names_of_type(&list.elem, names),
        syn::Type::Paren(one) => names_of_type(&one.elem, names),
        syn::Type::Group(one) => names_of_type(&one.elem, names),
        syn::Type::Reference(lent) => {
            if lent.mutability.is_some() {
                names.push("&mut".into());
            }
            names_of_type(&lent.elem, names);
        }
        syn::Type::Tuple(several) => {
            for kind in &several.elems {
                names_of_type(kind, names);
            }
        }
        _ => names.push("?".into()),
    }
}

/// A title with a name of the sketch in it, or the short one when that would be too long.
pub(super) fn titled(long: String, short: &'static str) -> &'static str {
    if long.chars().count() <= TITLE {
        kept(long)
    } else {
        short
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{By, Fix};

    const SKETCH: &str = "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\nconst PAUSE: u32 = 500; // half a second\n\n#[entry]\nfn main() -> ! {\n    let mut board = Board::start();\n    let mut count = 0;\n    loop {\n        println!(\"{count} fn main {}\", count);\n        count += 1;\n        wait_ms(PAUSE);\n    }\n}\n";

    fn put_in(sketch: &str, changes: Vec<Change>) -> String {
        let fix = Fix {
            changes,
            says: String::new(),
            by: By::Lia,
        };
        fix.applied(sketch).expect("it goes in").0
    }

    #[test]
    fn a_line_keeps_its_length_without_its_texts_and_remarks() {
        for (line, code) in [
            ("let a = 5; // five", "let a = 5;        "),
            ("println!(\"a \\\" {}\", 'b');", "println!(\"\"\"\"\"\"\"\"\", \"\"\");"),
            ("fn f<'a>(x: &'a str) {}", "fn f<'a>(x: &'a str) {}"),
            (
                "let q = '\\''; let r = r#\"a\"b\"#;",
                "let q = \"\"\"\"; let r = \"\"\"\"\"\"\"\";",
            ),
            ("a /* b */ c", "a         c"),
        ] {
            assert_eq!(bare(line), code);
            assert_eq!(bare(line).chars().count(), line.chars().count());
        }
        assert_eq!(open_text("println!(\"hello);"), Some(10));
        assert_eq!(open_text("println!(\"a\", 'b'); // \"c"), None);
        let two = bare_lines("a /* b\nc */ d\nlet t = \"e\nf\"; g");
        assert_eq!(two, ["a     ", "     d", "let t = \"\"", "\"\"; g"]);
    }

    #[test]
    fn a_name_is_found_where_it_stands_by_itself() {
        assert_eq!(places_of("count + counter + my_count - count", "count"), [1, 30]);
        assert_eq!(places_of("my-count = my-count2", "my-count"), [1]);
        let known = Known::of(SKETCH);
        let sheet = Sheet::of(&known);
        assert_eq!(sheet.places_of("count"), [(11, 13), (13, 40), (14, 9)]);
        assert_eq!(sheet.main(), Some((9, 17)));
        assert_eq!(sheet.board(), Some(("board".to_string(), 10)));
    }

    #[test]
    fn a_new_name_is_written_everywhere_the_old_one_stood() {
        let known = Known::of(SKETCH);
        let sheet = Sheet::of(&known);
        let anew = put_in(SKETCH, sheet.renamed("count", "rounds"));
        assert!(!anew.contains("count"), "{anew}");
        assert!(anew.contains("println!(\"{rounds} fn main {}\", rounds);"));
        let spot = "let x = spot.x + x;\nfor i in 0..x {}\n";
        let known = Known::of(spot);
        let anew = put_in(spot, Sheet::of(&known).renamed("x", "side"));
        assert_eq!(anew, "let side = spot.x + side;\nfor i in 0..side {}\n");
    }

    #[test]
    fn where_a_name_is_made_is_found_with_its_type_and_its_value() {
        let known = Known::of(SKETCH);
        let sheet = Sheet::of(&known);
        let pause = sheet.made("PAUSE", 15).expect("it is made");
        assert_eq!((pause.line, pause.word, pause.behind), (6, "const", 12));
        assert_eq!(pause.kind, Some(("u32".to_string(), 14)));
        assert_eq!(pause.value, "500");
        let count = sheet.made("count", 14).expect("it is made");
        assert_eq!(
            (count.line, count.word, count.kind.clone(), count.value.as_str()),
            (11, "let", None, "0")
        );
        assert_eq!(sheet.made("rounds", 14), None);
        let taken = "fn blink(times: u32, lamp: &mut Light) {\n    times;\n}\n";
        let known = Known::of(taken);
        let times = Sheet::of(&known).made("times", 2).expect("it is taken");
        assert_eq!((times.word, times.kind), ("fn", Some(("u32".to_string(), 17))));
    }

    #[test]
    fn the_function_a_line_belongs_to_is_found() {
        let sketch = "\
use liyab::prelude::*;

trait Shown {
    fn show(&self, places: [u8; 3]);
}

fn blink(
    led: &mut Light,
) {
    if led.is_on() {
        led.off();
    }
}

type Work = fn(u32);
#[entry]
fn main() -> ! {
    let mut board = Board::start();
    loop {
        blink(&mut board.led);
    }
}
";
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        let functions: Vec<Option<usize>> = (1..=22).map(|line| sheet.function_of(line)).collect();
        assert_eq!(functions[0], None);
        assert_eq!(functions[3], Some(4));
        assert_eq!(functions[4], None);
        assert_eq!(functions[7], Some(7), "a line between the brackets");
        assert_eq!(functions[10], Some(7), "a line in a block of the function");
        assert_eq!(functions[14], None, "the type of a function is none");
        assert_eq!(functions[19], Some(17));
    }

    #[test]
    fn the_things_a_line_can_use_are_found() {
        let sketch = "\
fn turn(servo: &mut Servo, far: u32) {
    servo.turn_to(far, 500);
}

fn main() -> ! {
    let mut board = Board::start();
    let mut door_servo = Servo::new(board.pin(PIN_A));
    let mut relay: Pin = board.output(PIN_B);
    let bus = board.i2c(SDA, SCL);
    if let Some(mut screen) = Oled::new(&bus) {
        screen.clear();
    }
    let Some(mut weather) = liyab::parts::Bme280::new(&bus) else {
        loop {}
    };
    loop {
        relay.toggle();
    }
}
";
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        let names = |kind: &str, line: usize| -> Vec<String> {
            sheet.things_of(kind, line).into_iter().map(|(name, _)| name).collect()
        };
        assert_eq!(names("Servo", 2), ["servo"]);
        assert_eq!(names("Servo", 17), ["door_servo"]);
        assert_eq!(names("Pin", 17), ["relay"]);
        assert_eq!(names("Pin", 8), [""; 0], "not on the line that makes it");
        assert_eq!(names("I2c", 17), ["bus"]);
        assert_eq!(names("Oled", 11), ["screen"]);
        assert_eq!(names("Oled", 17), [""; 0], "its block has ended");
        assert_eq!(names("Bme280", 17), ["weather"]);
        assert_eq!(sheet.every_made("servo").len(), 1);
        assert_eq!(sheet.every_made("board")[0].line, 6);
    }

    #[test]
    fn a_line_goes_above_the_loop_once_the_board_is_there() {
        let known = Known::of(SKETCH);
        let sheet = Sheet::of(&known);
        let made = ["let mut led = board.output(5);".to_string()];
        let anew = put_in(SKETCH, vec![sheet.above_the_loop(14, &made).expect("there is a place")]);
        assert!(
            anew.contains("    let mut count = 0;\n    let mut led = board.output(5);\n    loop {\n"),
            "{anew}"
        );
        assert_eq!(sheet.above_the_loop(6, &made), None);
        let other = SKETCH.replace("let mut board =", "let mut b =");
        let known = Known::of(&other);
        let anew = put_in(
            &other,
            vec![Sheet::of(&known).above_the_loop(14, &made).expect("a place")],
        );
        assert!(anew.contains("    let mut led = b.output(5);\n"));
        let none = SKETCH.replace("    let mut board = Board::start();\n", "");
        let known = Known::of(&none);
        assert_eq!(Sheet::of(&known).above_the_loop(13, &made), None);
        let free = ["let mut count = 0;".to_string()];
        assert!(Sheet::of(&known).above_the_loop(13, &free).is_some());
    }

    /// The sketch with `new;` put in for the line on which `here` stands.
    fn with_a_new_line(sketch: &str) -> String {
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        let (line, _) = sheet.places_of("here").pop().expect("a place");
        let change = sheet.right_above_the_loop(line, &["new;".to_string()]);
        put_in(sketch, vec![change.expect("a place above it")])
    }

    #[test]
    fn a_line_goes_above_whatever_repeats_and_above_its_remark() {
        for (body, wanted) in [
            ("    a;\n    while true {\n        here;\n    }\n", "    a;\n    new;\n    while true {\n"),
            (
                "    a;\n    'outer: loop {\n        here;\n    }\n",
                "    a;\n    new;\n    'outer: loop {\n",
            ),
            // The `for` stands before the `loop`, and it is the one the place is in.
            (
                "    for x in 0..3 {\n        here;\n    }\n    loop {}\n",
                "    new;\n    for x in 0..3 {\n",
            ),
            (
                "    a;\n\n    // Again and again.\n    loop {\n        here;\n    }\n",
                "    a;\n    new;\n\n    // Again and again.\n    loop {\n",
            ),
            (
                "    a;\n    /* Again\n       and again. */\n    loop {\n        here;\n    }\n",
                "    a;\n    new;\n    /* Again\n",
            ),
            // The frame of a new sketch.
            (
                "    // Put your setup code here.\n\n    loop {\n        // Put your main code here.\n        here;\n    }\n",
                "    // Put your setup code here.\n    new;\n\n    loop {\n",
            ),
            // Before the `loop` it is the statement itself, from its first line.
            (
                "    a;\n    let b = c(\n        here,\n    );\n    loop {}\n",
                "    a;\n    new;\n    let b = c(\n",
            ),
        ] {
            let after = with_a_new_line(&format!("fn main() -> ! {{\n{body}}}\n"));
            assert!(after.contains(wanted), "{after}");
        }
    }

    #[test]
    fn the_first_line_of_a_statement_is_found_in_any_block() {
        let sketch = "fn f() {\n    a;\n    let b = c(\n        d,\n    );\n    if e {\n        // Why.\n        g\n            .h();\n    }\n}\n";
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        for (line, first) in [(2, 2), (3, 3), (4, 3), (6, 6), (8, 8), (9, 8)] {
            assert_eq!(sheet.statement_of(line), first, "line {line}");
        }
    }

    #[test]
    fn a_use_line_goes_where_such_lines_stand() {
        for (sketch, anew) in [
            (
                "#![no_std]\n#![no_main]\n\nuse a::b;\n",
                "#![no_std]\n#![no_main]\n\nuse x;\nuse a::b;\n",
            ),
            (
                "#![no_std]\n#![no_main]\n\n#[entry]\n",
                "#![no_std]\n#![no_main]\n\nuse x;\n\n#[entry]\n",
            ),
            (
                "#![no_std]\n#![no_main]\n#[entry]\n",
                "#![no_std]\n#![no_main]\n\nuse x;\n\n#[entry]\n",
            ),
            ("fn main() {}\n", "use x;\n\nfn main() {}\n"),
        ] {
            let known = Known::of(sketch);
            assert_eq!(put_in(sketch, vec![Sheet::of(&known).use_line("use x;")]), anew);
        }
    }

    #[test]
    fn what_stands_in_a_type_is_read_and_a_derive_goes_above_it() {
        let sketch = "#[derive(Clone)]\nenum State {\n    /// Bright.\n    On,\n    Off(u32, u32),\n}\n\nstruct Spot { x: u32, pub y: [u8; 2] }\n";
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        assert_eq!(
            sheet.inside_of("enum", "State"),
            Some(vec!["On".to_string(), "Off".to_string()])
        );
        assert_eq!(
            sheet.inside_of("struct", "Spot"),
            Some(vec!["x".to_string(), "y".to_string()])
        );
        assert_eq!(sheet.inside_of("struct", "State"), None);
        let anew = put_in(sketch, vec![sheet.derive_above("State", "Debug").expect("it is there")]);
        assert!(anew.starts_with("#[derive(Debug, Clone)]\nenum State {\n"));
        let anew = put_in(sketch, vec![sheet.derive_above("Spot", "Debug").expect("it is there")]);
        assert!(anew.contains("}\n\n#[derive(Debug)]\nstruct Spot {"));
    }

    #[test]
    fn a_derive_adds_only_what_is_missing_and_what_every_part_can_have() {
        let sketch = "use liyab::prelude::*;\n\n#[derive(Clone, Debug)]\n/// Where it stands.\nstruct Spot {\n    far: f32,\n    name: &'static str,\n    last: Option<[Tenths; 2]>,\n}\n\nstruct Lamp {\n    light: Light,\n}\n\nenum State {\n    Off,\n    At(Spot),\n}\n\nstruct Lent<'a> {\n    count: &'a mut u32,\n}\n";
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        assert_eq!(sheet.derives("Spot"), ["Clone", "Debug"]);
        assert!(sheet.derives("State").is_empty());
        assert_eq!(
            sheet.types_inside("Spot"),
            Some(["f32", "str", "Option", "Tenths"].map(String::from).to_vec())
        );
        assert_eq!(sheet.types_inside("State"), Some(vec!["Spot".to_string()]));
        assert_eq!(sheet.types_inside("Nobody"), None);

        // One of the two is there already.
        let anew = put_in(
            sketch,
            vec![sheet.derive_above("Spot", "Clone, Copy").expect("it can be copied")],
        );
        assert!(anew.contains("#[derive(Copy, Clone, Debug)]\n/// Where it stands.\nstruct Spot {"));
        assert!(sheet.derive_above("Spot", "Debug").is_none());
        assert!(sheet.derive_above("Spot", "PartialEq").is_some());
        // A fraction is not equal to itself in every case.
        assert!(sheet.derive_above("Spot", "PartialEq, Eq").is_none());
        // `Tenths` has no value it begins with.
        assert!(sheet.derive_above("Spot", "Default").is_none());
        // A light is there once.
        assert!(sheet.derive_above("Lamp", "Clone").is_none());
        // The type inside has to have the skill first.
        let anew = put_in(
            sketch,
            vec![sheet.derive_above("State", "Clone").expect("a spot can be copied")],
        );
        assert!(anew.contains("}\n\n#[derive(Clone)]\nenum State {"));
        assert!(sheet.derive_above("State", "PartialEq").is_none());
        assert!(sheet.derive_above("State", "Default").is_none());
        assert!(sheet.derive_above("Lent", "Clone").is_none());
    }

    #[test]
    fn a_missing_brace_goes_where_the_lines_say() {
        let whole = "fn main() -> ! {\n    let mut board = Board::start();\n    loop {\n        if board.button.is_pressed() {\n            board.led.on();\n        } else {\n            board.led.off();\n        }\n        wait_ms(10);\n    }\n}\n";
        for (out, closes) in [("        }\n        wait", 6), ("    }\n}", 3), ("}\n", 1)] {
            let at = if out == "}\n" {
                whole.len() - 2
            } else {
                whole.find(out).expect("it is there")
            };
            let gone = whole[at..].find("}\n").expect("a brace") + at;
            let line_start = whole[..gone].rfind('\n').map_or(0, |end| end + 1);
            let sketch = format!("{}{}", &whole[..line_start], &whole[gone + 2..]);
            let known = Known::of(&sketch);
            let (change, opened) = Sheet::of(&known).missing_brace().expect("one place");
            assert_eq!(put_in(&sketch, vec![change]), whole);
            assert_eq!(opened, closes);
        }
        // Set in by chance: nobody can tell.
        let known = Known::of("fn main() {\nloop {\nlet a = 5;\n}\n");
        assert!(Sheet::of(&known).missing_brace().is_none());
        let known = Known::of(whole);
        assert!(Sheet::of(&known).missing_brace().is_none());
    }

    #[test]
    fn a_brace_too_many_goes() {
        let whole = "fn main() -> ! {\n    loop {\n        wait_ms(10);\n    }\n}\n";
        for more in [
            "fn main() -> ! {\n    loop {\n        wait_ms(10);\n        }\n    }\n}\n",
            "fn main() -> ! {\n    loop {\n        wait_ms(10);\n    }\n}\n}\n",
            "fn main() -> ! {\n    loop {\n        wait_ms(10);\n    }\n    }\n}\n",
        ] {
            let known = Known::of(more);
            let change = Sheet::of(&known).brace_too_many().expect("one line");
            assert_eq!(put_in(more, vec![change]), whole);
        }
        let known = Known::of(whole);
        assert!(Sheet::of(&known).brace_too_many().is_none());
    }

    #[test]
    fn brackets_and_what_stands_between_them() {
        assert_eq!(bracketed("(1, (2)) + 3"), Some(("1, (2)".to_string(), 8)));
        assert_eq!(bracketed("(\")\")"), Some(("\")\"".to_string(), 5)));
        assert_eq!(bracketed("(1"), None);
        assert_eq!(bracketed("1"), None);
        assert_eq!(arguments("1, f(2, 3), \"a, b\""), ["1", "f(2, 3)", "\"a, b\""]);
        assert_eq!(arguments("  "), Vec::<String>::new());
        // In bare letters a text is a row of marks. One with an odd number of them hides nothing.
        for text in ["\"on\"", "\"far\"", "\"near by, and so on\"", "\"\""] {
            let call = format!("({text}, PIN_A, f({text})) + 3");
            let code = bare(&call);
            let (inside, taken) = bracketed_bare(&code).expect("the brackets close");
            assert_eq!(taken, call.chars().count() - " + 3".len());
            assert_eq!(arguments_bare(&inside).len(), 3, "{text}");
            assert_eq!(arguments_bare(&inside)[1], "PIN_A", "{text}");
        }
        assert_eq!(plain_type("&mut liyab::Light"), "Light");
        assert_eq!(plain_type("Option<Weather>"), "Option");
    }

    #[test]
    fn one_value_is_told_from_the_sum_it_stands_in() {
        for (line, column, value) in [
            ("wait_ms(knob.kilo() * 2);", 9, "knob.kilo()"),
            ("let a = -5 + 3;", 8, "-5"),
            ("let a = 3.5 * b;", 9, "3.5"),
            ("for i in 0..count {", 10, "0"),
            ("let a = (1 + 2) * 3;", 9, "(1 + 2)"),
            (
                "let a = word.parse::<u32>().unwrap() + 1;",
                9,
                "word.parse::<u32>().unwrap()",
            ),
            ("if list[i + 1].far > 3 {", 4, "list[i + 1].far"),
            ("let a = \"a b\".len();", 9, "\"a b\".len()"),
            ("let a = b\"ab\"[0];", 9, "b\"ab\"[0]"),
            ("lend(&mut board.led);", 6, "&mut board.led"),
            ("let a = vec![1, 2];", 9, "vec![1, 2]"),
            ("let a = liyab::milsec();", 9, "liyab::milsec()"),
        ] {
            let (from, to) = value_behind(&bare(line), column).expect(line);
            let found: String = line.chars().skip(from - 1).take(to - from).collect();
            assert_eq!(found, value, "{line}");
        }
        for (line, column) in [
            ("let a = ;", 9),
            ("let a = if b { 1 } else { 2 };", 9),
            ("let a = (1;", 9),
            ("", 1),
            ("a", 5),
        ] {
            assert_eq!(value_behind(&bare(line), column), None, "{line}");
        }
    }

    #[test]
    fn the_value_before_a_place_is_found() {
        for (line, sign, value) in [
            ("let a = knob.kilo() * 2;", " *", "knob.kilo()"),
            ("let a = 2 + -far;", ";", "far"),
            ("let a = 3.5 * b;", " *", "3.5"),
            ("for i in 0..count {", " {", "count"),
            ("let a = (1 + 2) * 3;", " *", "(1 + 2)"),
            (
                "let a = word.parse::<u32>().unwrap() + 1;",
                " +",
                "word.parse::<u32>().unwrap()",
            ),
            ("if (far + 1) > 3 {", " >", "(far + 1)"),
            ("if list[i + 1].far > 3 {", " >", "list[i + 1].far"),
            ("let a = \"a b\".len();", ".len", "\"a b\""),
            ("let a = read()? + 1;", " +", "read()?"),
            ("let a = vec![1, 2].len();", ".len", "vec![1, 2]"),
            ("let a = liyab::milsec() - b;", " -", "liyab::milsec()"),
        ] {
            let at = line.find(sign).expect(line);
            let from = value_before(&bare(line), at + 1).expect(line);
            assert_eq!(&line[from - 1..at], value, "{line}");
        }
        for (line, column) in [("    .on();", 5), ("", 1), ("a + b", 1), ("a)", 3), ("= b", 2)] {
            assert_eq!(value_before(&bare(line), column), None, "{line}");
        }
    }

    #[test]
    fn a_word_hangs_only_on_one_piece() {
        for value in [
            "5",
            "3.5",
            "knob.kilo()",
            "(a + b)",
            "list[0].x",
            "\"on\"",
            "liyab::milsec()",
            "a.b(c + d)",
        ] {
            assert!(is_one_piece(value), "{value}");
        }
        for value in [
            "",
            "-5",
            "a + b",
            "a * b",
            "!lit",
            "&far",
            "a as u32",
            "0..5",
            "if a { 1 } else { 2 }",
            " a",
            "a ",
        ] {
            assert!(!is_one_piece(value), "{value}");
        }
    }

    #[test]
    fn the_numbers_and_the_types_of_a_sketch_are_found() {
        let sketch = "\
const LED_PIN: u8 = 5;
struct Lamp {
    lit: bool,
}
struct Meters(u32);
pub enum State {
    On,
}

fn far() -> u32 {
    let near = 3;
    near
}

fn main() -> ! {
    let limit = 20;
    let lamp = Lamp { lit: false };
    loop {
        let late = 5;
    }
}
";
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        assert_eq!(sheet.numbers(18), ["LED_PIN", "limit"]);
        assert_eq!(sheet.numbers(12), ["LED_PIN", "near"]);
        assert_eq!(sheet.types("struct"), ["Lamp", "Meters"]);
        assert_eq!(sheet.types("enum"), ["State"]);
        assert_eq!(sheet.last_of(10), 13);
        assert_eq!(sheet.last_of(15), 21);
        assert_eq!(sheet.inside_of("struct", "Lamp"), Some(vec!["lit".to_string()]));
        assert_eq!(sheet.inside_of("struct", "Meters"), None, "it has no braces");
        let lamps: Vec<String> = sheet.things_of("Lamp", 19).into_iter().map(|(name, _)| name).collect();
        assert_eq!(lamps, ["lamp"], "a struct of the sketch");
    }

    #[test]
    fn what_goes_above_the_loop_calls_the_board_by_its_own_name() {
        let sketch = "fn main() -> ! {\n    let mut my_board = Board::start();\n    let rest = 1;\n    loop {\n        let pin = 5;\n    }\n}\n";
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        let wanted = "    let rest = 1;\n    let mut pin = my_board.output(5);\n    loop {\n";
        for made in ["let mut pin = board.output(5);", "let mut pin = my_board.output(5);"] {
            let anew = put_in(
                sketch,
                vec![sheet.above_the_loop(5, &[made.to_string()]).expect("a place")],
            );
            assert!(anew.contains(wanted), "{anew}");
        }
        let anew = put_in(
            sketch,
            vec![sheet.above_the_loop(3, &["let far = 2;".to_string()]).expect("a place")],
        );
        assert!(
            anew.contains("Board::start();\n    let far = 2;\n    let rest = 1;\n"),
            "{anew}"
        );
        assert_eq!(
            sheet.above_the_loop(2, &["board.led.on();".to_string()]),
            None,
            "the board is not there yet"
        );
        let anew = put_in(sketch, vec![sheet.in_a_block(3, "if rest > 0", "wait_ms(5);")]);
        assert!(
            anew.contains("    if rest > 0 {\n        wait_ms(5);\n    }\n    loop {\n"),
            "{anew}"
        );
    }

    #[test]
    fn the_bracket_around_a_place_and_the_values_in_it_are_found() {
        let line = "Servo::new(board.pin(5), [1, 2])";
        for (column, around) in [
            (5, None),
            (11, None),
            (22, Some(('(', 21))),
            (24, Some(('(', 11))),
            (30, Some(('[', 26))),
        ] {
            assert_eq!(bracket_around(line, column), around, "at {column}");
        }
        assert_eq!(bracket_around("if a { b }", 8), None, "a block is no bracket");
        assert_eq!(values_in(line, 11), [(12, 24), (26, 32)]);
        assert_eq!(values_in("f()", 2), []);
        let known = Known::of("fn blink_twice() {}\nfn blink(times: u32) {}\n");
        assert_eq!(Sheet::of(&known).function_line("blink"), Some(2));
        assert_eq!(Sheet::of(&known).function_line("blin"), None);
    }
}
