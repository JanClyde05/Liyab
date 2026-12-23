//! Errors made by hand, so that a rule can be tried without the compiler.
//!
//! In the sketch the place the compiler marks stands between `«` and `»`. What it marks beside it,
//! such as the kind a value has to have, stands between `‹` and `›`.

use super::*;

/// A sketch with these lines in its loop, set in by two steps.
pub(super) fn in_the_loop(code: &str) -> String {
    let code: String = code.lines().map(|line| format!("        {line}\n")).collect();
    in_main(&format!("    loop {{\n{code}    }}\n"))
}

/// A sketch with these lines in `main`, below the board.
pub(super) fn in_main(code: &str) -> String {
    let head = "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {\n";
    format!("{head}    let mut board = Board::start();\n{code}}}\n")
}

/// A sketch with these lines above `main`, and with these in its loop.
pub(super) fn above_main(above: &str, code: &str) -> String {
    in_the_loop(code).replacen("#[entry]", &format!("{above}\n\n#[entry]"), 1)
}

pub(super) struct ByHand {
    sketch: String,
    diagnostic: Diagnostic,
    marks: Vec<Mark>,
}

/// An error with its number, its message and the sketch it is about.
pub(super) fn error(code: &str, message: &str, marked: &str) -> ByHand {
    let mut sketch = String::new();
    let (mut line, mut column) = (1, 1);
    let (mut open, mut marks) = (Vec::new(), Vec::new());
    for letter in marked.chars() {
        match letter {
            '«' | '‹' => open.push((letter == '«', line, column)),
            '»' | '›' => {
                let (primary, first, from) = open.pop().expect("a mark ends that was not begun");
                marks.push(Mark {
                    line: first,
                    column: from,
                    end_line: line,
                    end_column: column,
                    label: String::new(),
                    primary,
                    source: String::new(),
                });
            }
            '\n' => {
                sketch.push(letter);
                (line, column) = (line + 1, 1);
            }
            _ => {
                sketch.push(letter);
                column += 1;
            }
        }
    }
    marks.sort_by_key(|mark| !mark.primary);
    for mark in &mut marks {
        mark.source = sketch.lines().nth(mark.line - 1).unwrap_or("").to_string();
    }
    let place = marks.first().cloned().unwrap_or_default();
    let diagnostic = Diagnostic {
        level: Level::Error,
        code: Some(code.to_string()).filter(|code| !code.is_empty()),
        message: message.to_string(),
        line: place.line,
        column: place.column,
        end_line: place.end_line,
        end_column: place.end_column,
        label: String::new(),
        help: Vec::new(),
        rendered: message.to_string(),
        in_sketch: true,
        one_primary: true,
        fix: None,
        said: None,
    };
    ByHand {
        sketch,
        diagnostic,
        marks,
    }
}

impl ByHand {
    /// What the compiler writes under the place, and then under what it marks beside it.
    pub(super) fn labels(mut self, labels: &[&str]) -> ByHand {
        for (mark, label) in self.marks.iter_mut().zip(labels) {
            mark.label = label.to_string();
        }
        self.diagnostic.label = labels.first().copied().unwrap_or("").to_string();
        self
    }

    pub(super) fn advice(mut self, advice: &[&str]) -> ByHand {
        self.diagnostic.help = advice.iter().map(|line| line.to_string()).collect();
        self
    }

    /// The compiler proposes to put these letters in at this line and column.
    pub(super) fn proposes(self, line: usize, column: usize, put: &str) -> ByHand {
        self.with_a_change((line, column), (line, column), put)
    }

    /// The compiler proposes to write this in place of what it marks.
    pub(super) fn proposes_instead(self, put: &str) -> ByHand {
        let place = self.marks.first().cloned().unwrap_or_default();
        self.with_a_change((place.line, place.column), (place.end_line, place.end_column), put)
    }

    fn with_a_change(mut self, from: (usize, usize), to: (usize, usize), put: &str) -> ByHand {
        let change = Change {
            line: from.0,
            column: from.1,
            end_line: to.0,
            end_column: to.1,
            put: put.to_string(),
            stood: self.sketch.lines().nth(from.0 - 1).map(str::to_string),
        };
        let fix = self.diagnostic.fix.get_or_insert(Fix {
            changes: Vec::new(),
            says: "consider this".to_string(),
            by: By::Compiler,
        });
        fix.changes.push(change);
        self
    }

    pub(super) fn found(&self) -> Option<Found> {
        found(&self.diagnostic, &self.marks, &Known::of(&self.sketch))
    }

    pub(super) fn title(&self) -> &'static str {
        let help = self.found().and_then(|found| found.help);
        help.map_or("the words for its number", |help| help.title)
    }

    /// The sketch after the press.
    pub(super) fn after(&self) -> String {
        let fix = match self.found().map(|found| found.mend) {
            Some(Mend::Own(fix)) => Some(fix),
            Some(Mend::Drop) => None,
            Some(Mend::Keep) | None => self.diagnostic.fix.clone(),
        };
        let after = fix.and_then(|fix| fix.applied(&self.sketch));
        after.map_or_else(|| self.sketch.clone(), |(after, _)| after)
    }

    /// The lines that stand there otherwise after the press, without their margin. Empty when
    /// nothing is offered.
    pub(super) fn lines(&self) -> Vec<String> {
        let after = self.after();
        let old: Vec<&str> = self.sketch.lines().collect();
        let is_new = |line: &&str| !old.contains(line);
        after
            .lines()
            .filter(is_new)
            .map(|line| line.trim().to_string())
            .collect()
    }
}

/// Every error with the lines it has to lead to. All that differ are named at once.
pub(super) fn lead_to(cases: &[(ByHand, &[&str])]) {
    let differs = |(slip, wanted): &(ByHand, &[&str])| {
        let lines = slip.lines();
        (lines != *wanted).then(|| {
            let message = &slip.diagnostic.message;
            let place = slip.marks.first().map_or("", |mark| mark.source.trim());
            format!(
                "{message}\n  at     {place}\n  wanted {wanted:?}\n  became {lines:?}\n  title  {}",
                slip.title()
            )
        })
    };
    let wrong: Vec<String> = cases.iter().filter_map(differs).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
