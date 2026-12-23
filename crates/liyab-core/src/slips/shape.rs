//! Slips in how a line is written.
//!
//! For most of these the compiler has no number. It stops at the first letter it did not expect
//! and lists what could have stood there, which helps nobody who does not know the word for it.
//! What was meant is read from the line itself.

use super::*;

/// The rules in order. The first that knows the slip answers.
pub(super) fn found(slip: &Slip) -> Option<Found> {
    beginning::found(slip)
        .or_else(|| structs::found(slip))
        .or_else(|| frame(slip))
        .or_else(|| cases::written_otherwise(slip))
        .or_else(|| texts::between_the_marks(slip))
        .or_else(|| one_sign(slip))
        .or_else(|| written::found(slip))
        .or_else(|| beginning::words_alone(slip))
        .or_else(|| delimiters(slip))
        .or_else(|| another_language(slip))
        .or_else(|| macros(slip))
        .or_else(|| printing(slip))
        .or_else(|| naming(slip))
        .or_else(|| blocks(slip))
        .or_else(|| outside(slip))
        .or_else(|| ends(slip))
        .or_else(|| a_place_below_zero(slip))
        .or_else(|| any_other(slip))
}

/// `count =+ 1;`, `let count: u32 5;` and `list[0, 1]`: one sign that stands wrong or is missing.
fn one_sign(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    if slip.begins("leading `+` is not supported") && slip.before().ends_with('=') {
        let change = sheet.change(slip.line, slip.column - 1, slip.end_column, "+=");
        return say_with_line(
            slip,
            words::PLUS_THEN_EQUALS,
            own(vec![change], "It counts on from what is there."),
        );
    }
    let marked = slip.marked();
    let is_a_number = kinds::whole_of(&marked).is_some() || kinds::fraction_of(&marked).is_some();
    // `let count: 5;` names no kind at all, so there the colon itself is the slip.
    let has_a_kind = !slip.before().trim_end().ends_with(':');
    let is_a_value = is_a_number || marked.starts_with('"');
    if is_a_value && has_a_kind && slip.mark_saying("while parsing the type for").is_some() {
        let mend = own(vec![slip.before_mark("= ")], "The value it begins with.");
        return say_with_line(slip, words::EQUALS_BEFORE_THE_VALUE, mend);
    }
    let bare = slip.bare();
    let ('[', open) = sketch::bracket_around(&bare, slip.column).filter(|_| marked == ",")? else {
        return None;
    };
    if !cut(&bare, 1, open).ends_with(|letter: char| letter.is_alphanumeric() || matches!(letter, '_' | ']')) {
        return None;
    }
    let gap = slip.behind().chars().take_while(|letter| *letter == ' ').count();
    let change = sheet.change(slip.line, slip.column, slip.end_column + gap, "][");
    say_with_line(
        slip,
        words::PLACE_BY_PLACE,
        own(vec![change], "First the list, then the place in it."),
    )
}

// ------------------------------------------------------------- the lines every sketch has

fn frame(slip: &Slip) -> Option<Found> {
    let empty = slip.sheet.known.text().trim().is_empty();
    if slip.begins("cannot find attribute") || slip.begins("cannot find macro") {
        slip.without_the_kit(slip.name(0))
    } else if slip.has("`#[panic_handler]` function required") {
        what_a_stop_does(slip).or_else(|| slip.without_the_kit("entry"))
    } else if slip.has("inner attribute is not permitted") {
        first_lines(slip)
    } else if slip.has("must have signature") {
        say(
            words::MAIN_NEVER_ENDS,
            own_if(never_ends(slip), "It says that `main` never comes to an end."),
        )
    } else if slip.code == "E0463" && slip.has("`std`") || slip.begins("cannot resolve a prelude import") {
        if empty {
            return say(words::EMPTY, Mend::Drop);
        }
        first_lines(slip).or_else(|| for_a_pc(slip))
    } else if slip.code == "E0601" {
        let line = (1..=slip.sheet.count()).find(|line| slip.sheet.bare(*line).starts_with("#![no_std]"))?;
        let below = slip.sheet.before_line(line + 1, "#![no_main]");
        only(own(vec![below], "The second line of every sketch."))
    } else if slip.begins("linking with") {
        let looked_for = ["undefined symbol: main", "undefined reference to `main'"];
        let no_main = looked_for.iter().any(|part| slip.rendered.contains(part));
        no_main.then(|| Found {
            help: Some(words::NO_BEGINNING),
            mend: own_if(marks_the_beginning(slip), "It marks the place where the chip begins."),
        })
    } else {
        None
    }
}

/// A sketch with the chip's own crate and nobody to say what a stop does.
fn what_a_stop_does(slip: &Slip) -> Option<Found> {
    let names = |krate| project::names(slip.sheet.known.text(), krate);
    let line = if names("esp_hal") && !names("esp_backtrace") {
        "use esp_backtrace as _;"
    } else if (names("embassy_rp") || names("embassy_stm32")) && !names("panic_halt") {
        "use panic_halt as _;"
    } else {
        return None;
    };
    let says = "It says what the chip does when the program has to stop.";
    only(own(vec![slip.sheet.use_line(line)], says))
}

/// `#![no_std]` and `#![no_main]` below the first line of the program.
fn first_lines(slip: &Slip) -> Option<Found> {
    const LINES: [&str; 2] = ["#![no_std]", "#![no_main]"];
    let sheet = &slip.sheet;
    let of_the_sketch = |line: &usize| sheet.bare(*line).starts_with("#![");
    let place = (1..=sheet.count()).find(|line| !sheet.bare(*line).trim().is_empty() && !of_the_sketch(line))?;
    let late: Vec<usize> = (place..=sheet.count())
        .filter(|line| LINES.contains(&sheet.bare(*line).trim_end()))
        .collect();
    if late.is_empty() {
        return None;
    }
    let above: Vec<&str> = LINES
        .into_iter()
        .filter(|text| late.iter().any(|line| sheet.bare(*line).trim_end() == *text))
        .collect();
    let mut changes = vec![sheet.before_line(place, &format!("{}\n", above.join("\n")))];
    changes.extend(late.iter().map(|line| sheet.line_out(*line)));
    say(
        words::FIRST_LINES,
        own(changes, "They go to the top, above everything else."),
    )
}

/// The mend with its line where it belongs. A `#define` at the very top becomes a `const`, and
/// nothing of the program can stand above `#![no_std]`.
pub(super) fn below_the_first_lines(mend: Mend, known: &Known) -> Mend {
    const PARTS: [&str; 6] = ["const ", "static ", "use ", "fn ", "struct ", "enum "];
    let Mend::Own(fix) = &mend else {
        return mend;
    };
    let sheet = Sheet::of(known);
    let shown = fix.shown(known.text());
    let ([change], [(_, line)]) = (fix.changes.as_slice(), shown.as_slice()) else {
        return mend;
    };
    let is_a_part = PARTS.iter().any(|part| line.starts_with(part));
    let stands_above = (change.line + 1..=sheet.count()).any(|below| sheet.bare(below).starts_with("#!["));
    if !is_a_part || !stands_above {
        return mend;
    }
    let changes = vec![sheet.line_out(change.line), sheet.below_the_use_lines(line)];
    own(changes, format!("{} It stands below the first lines.", fix.says))
}

/// A sketch without the two lines that say it is for a chip.
fn for_a_pc(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let missing: Vec<&str> = ["#![no_std]", "#![no_main]"]
        .into_iter()
        .filter(|line| !sheet.has(line))
        .collect();
    if !missing.contains(&"#![no_std]") {
        return None;
    }
    let follows_at_once = sheet.line(1).trim().is_empty() || sheet.bare(1).starts_with("#![");
    let gap = if follows_at_once { "" } else { "\n" };
    let top = sheet.before_line(1, &format!("{}{gap}", missing.join("\n")));
    say(
        words::FOR_A_PC,
        own(vec![top], "These lines begin every sketch for a chip."),
    )
}

/// ` -> !` behind the brackets of `main`.
fn never_ends(slip: &Slip) -> Option<Change> {
    let sheet = &slip.sheet;
    let line = (slip.line.max(1)..=sheet.count()).find(|line| sheet.bare(*line).contains("fn "))?;
    let bare = sheet.bare(line);
    let code: Vec<char> = bare.chars().collect();
    let open = code.iter().position(|letter| *letter == '(')?;
    if code.get(open + 1) != Some(&')') || bare.contains("async ") {
        return None;
    }
    let behind: String = code[open + 2..].iter().collect();
    let until = behind.find('{').unwrap_or(behind.len());
    let handed_back = behind[..until].trim_end();
    let kind = handed_back.trim_start().strip_prefix("->").map(str::trim);
    let takes = match kind {
        Some("!") => return None,
        Some(_) => handed_back.chars().count(),
        None if handed_back.is_empty() => 0,
        None => return None,
    };
    Some(sheet.change(line, open + 3, open + 3 + takes, " -> !"))
}

/// `#[entry]` above `main`.
fn marks_the_beginning(slip: &Slip) -> Option<Change> {
    let sheet = &slip.sheet;
    let marked = ["#[entry", "#[main", "::main]", "::main(", "::entry]"];
    if marked.iter().any(|part| sheet.has(part)) {
        return None;
    }
    let sketch = sheet.known.text();
    let word = if project::uses_kit(sketch) {
        "#[entry]"
    } else if project::names(sketch, "esp_hal") {
        "#[esp_hal::main]"
    } else {
        return None;
    };
    let line = (1..=sheet.count()).find(|line| sheet.bare(*line).trim_start().starts_with("fn main"))?;
    let set_in = sketch::set_in_of(sheet.line(line));
    Some(sheet.before_line(line, &format!("{set_in}{word}")))
}

// -------------------------------------------------------------- brackets and quotation marks

fn delimiters(slip: &Slip) -> Option<Found> {
    let closing = slip.begins("mismatched closing delimiter") || slip.begins("unexpected closing delimiter");
    if closing || slip.has("unclosed delimiter") {
        return beginning::a_word_that_closes(slip).or_else(|| only(bracket(slip)));
    }
    if slip.code == "E0765" {
        return only(quotation_mark(slip));
    }
    // What the compiler puts in place of `'hello'` and of quotation marks from a web page.
    let theirs = slip.has("may only contain one codepoint") || slip.begins("unknown start of token");
    theirs.then(|| only(Mend::Keep)).flatten()
}

/// How many more of one letter a line has than of another.
fn more(bare: &str, of: char, than: char) -> isize {
    bare.chars().fold(0, |more, letter| {
        more + isize::from(letter == of) - isize::from(letter == than)
    })
}

fn bracket(slip: &Slip) -> Mend {
    let sheet = &slip.sheet;
    let opened = slip.mark_saying("unclosed delimiter");
    let letter_at = |mark: &Mark| sheet.bare(mark.line).chars().nth(mark.column.saturating_sub(1));
    let opened_with = opened.and_then(letter_at);
    let pair = |letter: &str| match letter {
        ")" => Some(('(', ')')),
        "]" => Some(('[', ']')),
        _ => None,
    };
    if let Some((open, close)) = pair(&slip.marked()) {
        let too_many = more(&slip.bare(), close, open) == 1 && !matches!(opened_with, Some('(' | '['));
        return if too_many {
            own(vec![slip.at_mark("")], "This bracket closes nothing.")
        } else {
            Mend::Drop
        };
    }
    if let (Some(mark), Some(open @ ('(' | '['))) = (opened, opened_with) {
        let close = if open == '(' { ')' } else { ']' };
        return own_if(
            its_partner(sheet, mark, open, close),
            "It closes the bracket that was opened on this line.",
        );
    }
    if slip.begins("unexpected closing delimiter") {
        return own_if(sheet.brace_too_many(), "This closing brace has no partner.");
    }
    match sheet.missing_brace() {
        Some((change, closes)) => own(vec![change], format!("A closing brace for the one in line {closes}.")),
        None => Mend::Drop,
    }
}

/// The closing bracket for one that is opened on a line and missing at the end of it.
fn its_partner(sheet: &Sheet, mark: &Mark, open: char, close: char) -> Option<Change> {
    let bare = sheet.bare(mark.line).trim_end();
    let inside: String = bare.chars().skip(mark.column).collect();
    let whole = bare.strip_suffix(';').or_else(|| bare.strip_suffix('{'))?.trim_end();
    // Behind `=` begins something else: `let list: [u8; 3 = ...`.
    let goes_on = inside.contains(" = ") || inside.contains("{ ");
    if more(bare, open, close) != 1 || goes_on {
        return None;
    }
    let behind = whole.chars().count() + 1;
    Some(sheet.change(mark.line, behind, behind, close.to_string()))
}

/// The one line of the sketch with a text that does not end, or does not begin.
fn quotation_mark(slip: &Slip) -> Mend {
    let sheet = &slip.sheet;
    let mut open = (1..=sheet.count()).filter_map(|line| Some((line, sketch::open_text(sheet.line(line))?)));
    let (Some((line, column)), None) = (open.next(), open.next()) else {
        return Mend::Drop;
    };
    let source = sheet.line(line);
    let ahead = cut(source, 1, column).trim_end().to_string();
    let last_word = ahead
        .rsplit(|letter: char| !letter.is_alphanumeric())
        .next()
        .unwrap_or("");
    let a_value_may_begin = ahead.is_empty()
        || ahead.ends_with(['(', ',', '=', '&', '+', '[', '{', '>', '|'])
        || matches!(last_word, "return" | "in" | "b" | "c" | "r");
    let (place, says) = if a_value_may_begin {
        (where_it_ends(source, column), "The text ends here.")
    } else {
        (where_it_begins(source, column), "The text begins here.")
    };
    own_if(place.map(|place| sheet.change(line, place, place, "\"")), says)
}

/// The column where a text begins that has only its closing mark, at `end`.
fn where_it_begins(source: &str, end: usize) -> Option<usize> {
    let before = cut(source, 1, end);
    let behind = |part: &str| {
        before
            .find(part)
            .map(|at| before[..at].chars().count() + part.chars().count() + 1)
    };
    let begins = behind("!(")
        .or_else(|| behind("("))
        .or_else(|| behind("= ").filter(|_| !before.contains("== ")))?;
    let inside = cut(source, begins, end);
    (!inside.trim().is_empty() && !inside.contains('"') && more(&inside, '(', ')') == 0).then_some(begins)
}

/// The column where a text ends that has only its opening mark, at `begin`.
fn where_it_ends(source: &str, begin: usize) -> Option<usize> {
    let ahead = sketch::bare(&cut(source, 1, begin));
    let inside = cut(source, begin + 1, usize::MAX);
    // A remark behind the line is no part of the text.
    let code = inside
        .find("; //")
        .map_or(inside.as_str(), |at| &inside[..=at])
        .trim_end();
    let mut text = code.strip_suffix([';', ',']).unwrap_or(code).trim_end();
    let mut open: Vec<char> = Vec::new();
    for letter in ahead.chars() {
        match letter {
            '(' => open.push(')'),
            '[' => open.push(']'),
            '{' => open.push('}'),
            ')' | ']' | '}' => {
                open.pop();
            }
            _ => {}
        }
    }
    while let Some(closes) = open.pop() {
        if closes == '}' {
            break;
        }
        text = text.strip_suffix(closes)?.trim_end();
    }
    let places = text.matches("{}").count() + text.matches("{:").count();
    let commas: Vec<usize> = text.match_indices(',').map(|(at, _)| at).collect();
    let end = if places == 0 || commas.is_empty() {
        text.len()
    } else {
        // Behind the text stands one value for each place.
        let first = commas.len().checked_sub(places)?;
        if text[commas[first]..].contains('{') {
            return None;
        }
        commas[first]
    };
    let text = &text[..end];
    let whole = more(text, '(', ')') == 0 && more(text, '{', '}') == 0;
    (whole && !text.trim().is_empty()).then(|| begin + 1 + text.chars().count())
}

// ------------------------------------------------------------------------ another language

/// A line of Arduino, C or Python. Only when its form says so, or when it calls something by a
/// name of theirs: for everything else the rules below know more.
fn another_language(slip: &Slip) -> Option<Found> {
    let said = slip.read()?;
    let sure = said.shape || said.line.is_some() && !said.names.is_empty();
    if sure {
        slip.in_rust(said)
    } else {
        None
    }
}

// ----------------------------------------------------------------------- what ends with a `!`

fn macros(slip: &Slip) -> Option<Found> {
    let attribute = slip.begins("cannot find attribute");
    if !attribute && !slip.begins("cannot find macro") {
        return None;
    }
    let name = slip.name(0);
    match name {
        "vec" => {
            return say(
                words::VEC_MACRO,
                own_if(a_list_of_its_own(slip), "A list as long as it is written."),
            )
        }
        "format" => return say(elsewhere::SPRINTF, Mend::Drop),
        "eprintln" | "eprint" => {
            let put = slip.at_mark(name.trim_start_matches('e'));
            return say(
                words::PRINTLN_ONLY,
                own(vec![put], "The same, by the one way out there is."),
            );
        }
        "dbg" => return say(words::PRINTLN_ONLY, Mend::Drop),
        "main" if attribute && project::uses_kit(slip.sheet.known.text()) => {
            let put = slip.at_mark("entry");
            return say(
                words::NO_BEGINNING,
                own(vec![put], "It marks the place where the chip begins."),
            );
        }
        _ => {}
    }
    if slip.advises("similar name") {
        return say(words::SPELLED, Mend::Keep);
    }
    slip.to_be_brought_in()
}

/// `[1, 2, 3]` for `vec![1, 2, 3]`, when nothing is added to the list later.
fn a_list_of_its_own(slip: &Slip) -> Option<Change> {
    let behind = slip.behind();
    let list = behind.strip_prefix('!')?;
    let empty = list.trim_start().starts_with("[]");
    let grows = slip.sheet.has(".push(");
    (list.starts_with('[') && !empty && !grows)
        .then(|| slip.sheet.change(slip.line, slip.column, slip.end_column + 1, ""))
}

// ---------------------------------------------------------------------------------- printing

fn printing(slip: &Slip) -> Option<Found> {
    let unused = "argument never used";
    if slip.has("format argument must be a string literal") {
        let bare = slip.bare();
        let called = sketch::bracket_around(&bare, slip.column).map(|(_, open)| cut(&bare, 1, open));
        let called = called
            .as_deref()
            .and_then(|called| called.strip_suffix('!'))
            .unwrap_or("");
        let name = called
            .rsplit(|letter: char| !letter.is_alphanumeric())
            .next()
            .unwrap_or("");
        let general = words::TEXT_FIRST;
        let title = match name {
            "print" | "panic" => sketch::titled(format!("`{name}!` wants a text first"), general.title),
            _ => general.title,
        };
        return say_with_line(slip, Help { title, ..general }, Mend::Keep);
    }
    if slip.begins(unused) || slip.has("unused formatting arguments") {
        let text = slip.mark_saying("formatting specifier missing");
        let shown = text.map(|mark| cut(&mark.source, mark.column + 1, mark.end_column.saturating_sub(1)));
        if slip.source.contains('%') && shown.is_none_or(|shown| shown.contains('%')) {
            return match slip.read() {
                Some(said) if said.line.is_some() => slip.in_rust(said),
                _ => say(elsewhere::PRINTF, Mend::Keep),
            };
        }
        let more = slip.marks.iter().filter(|mark| mark.label.contains(unused)).count();
        let places = text.zip(more.checked_sub(1)).map(|(mark, others)| {
            let gap = if shown_ends_apart(mark) { "" } else { " " };
            let put = format!("{gap}{{}}{}", " {}".repeat(others));
            slip.sheet
                .change(mark.end_line, mark.end_column - 1, mark.end_column - 1, put)
        });
        return say(
            words::MORE_VALUES,
            own_if(places, "Every value has its place in the text."),
        );
    }
    if slip.has("positional argument") && slip.has("in format string") {
        return say(words::MORE_PLACES, Mend::Drop);
    }
    if slip.begins("invalid format string") {
        return say(words::BRACE_IN_TEXT, Mend::Keep);
    }
    if slip.begins("unknown format trait") {
        return say(words::FORMAT_MARK, Mend::Drop);
    }
    if slip.has("found `+`") && ["println!(", "print!("].iter().any(|print| slip.source.contains(print)) {
        return say(words::JOINED_WITH_PLUS, each_in_its_place(slip));
    }
    None
}

/// The line of a `println!` that joins its values with `+`, with a place in the text for each.
pub(super) fn each_in_its_place(slip: &Slip) -> Mend {
    // Adding to a text is how Arduino prints, so the translator knows the line.
    let mut as_there = slip.source.to_string();
    for (print, there) in [("println!(", "Serial.println("), ("print!(", "Serial.print(")] {
        as_there = as_there
            .replacen(&format!("{print}\"{{}}\", "), there, 1)
            .replacen(print, there, 1);
    }
    let anew = elsewhere::read(&as_there, slip.sheet.known, slip.line).and_then(|said| said.line);
    let change = anew
        .filter(|line| !line.is_empty() && !line.contains("Serial"))
        .map(|line| slip.sheet.line_anew(slip.line, &line));
    own_if(change, "Each value has its place in the text.")
}

/// Whether a place put in at the end of a text needs no space before it.
fn shown_ends_apart(mark: &Mark) -> bool {
    let text = cut(&mark.source, mark.column + 1, mark.end_column.saturating_sub(1));
    text.is_empty() || text.ends_with(' ') || mark.end_line != mark.line || mark.end_column < 2
}

// ------------------------------------------------------------------------------------- names

fn naming(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let before = slip.before();
    let marked = slip.marked();
    let free = |name: &str| sketch::is_a_name(name) && sheet.places_of(name).is_empty();
    if slip.begins("expected identifier, found keyword") || slip.begins("expected identifier, found reserved") {
        let ends = [
            "let", "mut", "fn", "struct", "enum", "const", "static", "mod", "for", "(", ",", ".",
        ];
        let a_name_goes_here = ends.iter().any(|end| before.trim_end().ends_with(end));
        return a_name_goes_here.then(|| say(words::RESERVED, Mend::Drop)).flatten();
    }
    if slip.begins("expected identifier, found `") && marked.starts_with(|letter: char| letter.is_ascii_digit()) {
        let new = letters_first(&marked).filter(|name| free(name));
        let changes = new.as_deref().map_or_else(Vec::new, |new| sheet.renamed(&marked, new));
        return say(words::DIGIT_FIRST, own(changes, "The number stands behind the word."));
    }
    if slip.has("expected a pattern, found an expression") && marked.contains('-') {
        let numbers: Vec<&str> = marked.split('-').map(str::trim).collect();
        if let [from, to] = numbers[..] {
            if from.parse::<i64>().is_ok() && to.parse::<i64>().is_ok() {
                let put = slip.at_mark(format!("{from}..={to}"));
                return say(
                    words::RANGE_OF_A_CASE,
                    own(vec![put], "Every number from the first to the last."),
                );
            }
        }
        let new = marked.replace('-', "_");
        let changes = if free(&new) {
            sheet.renamed(&marked, &new)
        } else {
            Vec::new()
        };
        return say(
            words::DASH_IN_NAME,
            own(changes, "One word, with the line at the bottom."),
        );
    }
    two_words(slip)
}

/// `light_2` for `2nd_light`.
fn letters_first(name: &str) -> Option<String> {
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    let rest = &name[digits.len()..];
    let rest = ["st", "nd", "rd", "th"]
        .into_iter()
        .find_map(|end| rest.strip_prefix(end).filter(|rest| rest.starts_with('_')))
        .unwrap_or(rest)
        .trim_matches('_');
    (!rest.is_empty()).then(|| format!("{rest}_{digits}"))
}

/// `let my count = 5;`
fn two_words(slip: &Slip) -> Option<Found> {
    const NO_NAMES: [&str; 6] = ["mutable", "var", "const", "constant", "new", "mut"];
    if !slip.begins("expected one of ") {
        return None;
    }
    let code: Vec<char> = slip.bare().chars().collect();
    let before: String = code.iter().take(slip.column.saturating_sub(1)).collect();
    let mut words_before = before.split_whitespace().rev();
    let first = words_before.next()?;
    let begins_with = words_before.next()?;
    let makes = ["let", "mut", "fn", "const", "static", "struct", "enum"];
    let one_space = before.ends_with(' ') && !before.ends_with("  ");
    if !makes.contains(&begins_with) || !sketch::is_a_name(first) || !one_space {
        return None;
    }
    if NO_NAMES.contains(&first) || elsewhere::simple_type(first).is_some() {
        return None;
    }
    let behind: String = code[slip.column.saturating_sub(1)..].iter().collect();
    let name_ends = behind.find(['=', ':', '(', ';', '{']).unwrap_or(behind.len());
    let mut parts = vec![first];
    parts.extend(behind[..name_ends].split_whitespace());
    if parts.len() < 2 || !parts.iter().all(|part| sketch::is_a_name(part)) {
        return None;
    }
    let old = parts.join(" ");
    let new = if matches!(begins_with, "struct" | "enum") {
        parts.concat()
    } else {
        parts.join("_")
    };
    let free = slip.sheet.places_of(&new).is_empty();
    let changes = if free {
        slip.sheet.renamed(&old, &new)
    } else {
        Vec::new()
    };
    say(words::SPACE_IN_NAME, own(changes, "One word, everywhere it stands."))
}

// -------------------------------------------------------------- blocks, functions, cases

fn blocks(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    if slip.begins("expected `{`") {
        let begins = ["if ", "while ", "for ", "else", "loop", "} else"];
        let of_a_block = |mark: &Mark| begins.iter().any(|begin| mark.source.trim_start().starts_with(begin));
        return slip
            .marks
            .iter()
            .any(of_a_block)
            .then(|| say(elsewhere::BRACES, Mend::Keep))
            .flatten();
    }
    if slip.has("missing parameters for function definition") {
        return say(words::NEEDS_BRACKETS, Mend::Keep);
    }
    if slip.has("missing `in` in `for` loop") {
        return say(words::FOR_IN, Mend::Keep);
    }
    if slip.has("comparison operators cannot be chained") && slip.advises("split the comparison") {
        return say(words::TWO_COMPARISONS, Mend::Keep);
    }
    if slip.has("expected expression, found keyword `else`") {
        return say(words::ELSE_ALONE, Mend::Drop);
    }
    let bare = slip.bare();
    if slip.has("expected one of `:`") && bare.contains("fn ") {
        let types = types_of_what_it_takes(slip).unwrap_or_default();
        return say(words::NEEDS_TYPE, own(types, "Each value with its type."));
    }
    if let Some(changes) = comparisons(slip) {
        return say_with_line(slip, words::COMPARED_IN_A_CASE, own(changes, "The same as a range."));
    }
    let sign = slip.marked();
    let begins = bare.trim_start();
    let a_case = (slip.has("`..=`") || slip.has("`=>`"))
        && matches!(sign.as_str(), ":" | "=" | "->")
        && !begins.starts_with("let ")
        && !begins.starts_with("for ")
        && sheet.has("match ");
    if a_case {
        return say(
            words::MATCH_ARROW,
            own(cases(slip, &sign), "The arrow points at what is done."),
        );
    }
    None
}

/// The other lines of the `match` this line is a case of: all that are set in as far, up to the
/// first that is not.
fn of_this_match(slip: &Slip) -> Vec<usize> {
    let sheet = &slip.sheet;
    let set_in = sketch::set_in_of(sheet.line(slip.line));
    let belongs = |line: &usize| sheet.line(*line).starts_with(set_in) && !sheet.bare(*line).trim().is_empty();
    let above = (1..slip.line).rev().take_while(belongs);
    let below = (slip.line + 1..=sheet.count()).take_while(belongs);
    above.chain(below).collect()
}

/// `< 500 => ...` and `level < 500 => ...`: a comparison where a case stands, here and in the
/// cases beside it. A range says the same.
fn comparisons(slip: &Slip) -> Option<Vec<Change>> {
    let as_a_range = |line: usize| {
        let bare = slip.sheet.bare(line);
        let case = bare.split_once("=>")?.0.trim();
        let (name, asked) = case.split_at(case.find(['<', '>'])?);
        let name = name.trim();
        if !name.is_empty() && !slip.sheet.has(&format!("match {name} {{")) {
            return None;
        }
        let sign = ["<=", ">=", "<", ">"]
            .into_iter()
            .find(|sign| asked.starts_with(sign))?;
        let number = asked[sign.len()..].trim();
        let value = kinds::whole_of(number)?;
        let put = match sign {
            "<" => format!("..{number}"),
            "<=" => format!("..={number}"),
            ">=" => format!("{number}.."),
            _ => format!("{}..", value.checked_add(1)?),
        };
        let from = bare.chars().take_while(|letter| letter.is_whitespace()).count() + 1;
        Some(slip.sheet.change(line, from, from + case.chars().count(), put))
    };
    let mut changes = vec![as_a_range(slip.line)?];
    changes.extend(of_this_match(slip).into_iter().filter_map(as_a_range));
    Some(changes)
}

/// The arrow for this case, and for the others beside it that are written the same way.
fn cases(slip: &Slip, sign: &str) -> Vec<Change> {
    let sheet = &slip.sheet;
    let set_in = sketch::set_in_of(sheet.line(slip.line));
    let arrow = |line: usize, column: usize| {
        let source = sheet.line(line);
        let before = cut(source, 1, column).trim_end().chars().count() + 1;
        let behind = cut(source, column + sign.chars().count(), usize::MAX);
        let gap = behind.chars().take_while(|letter| *letter == ' ').count();
        sheet.change(line, before, column + sign.chars().count() + gap, " => ")
    };
    let mut changes = vec![arrow(slip.line, slip.column)];
    for line in of_this_match(slip) {
        let bare = sheet.bare(line);
        let at_once = !bare[set_in.len()..].starts_with(' ');
        let Some(at) = bare.find(sign).filter(|_| at_once && !bare.contains("=>")) else {
            continue;
        };
        let case = bare[..at].trim();
        let one_value = !case.is_empty()
            && case
                .chars()
                .all(|letter| letter.is_alphanumeric() || "_\"".contains(letter));
        if one_value && !bare[at + sign.len()..].starts_with([':', '=']) {
            changes.push(arrow(line, bare[..at].chars().count() + 1));
        }
    }
    changes
}

/// `a: u32, b: u32` for `a, b` in a function that hands back a `u32`.
fn types_of_what_it_takes(slip: &Slip) -> Option<Vec<Change>> {
    let bare = slip.bare();
    let (_, handed_back) = bare.split_once("->")?;
    let kind = handed_back.trim().trim_end_matches('{').trim();
    let numbers = [
        "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "f32", "f64", "usize", "bool",
    ];
    if !numbers.contains(&kind) {
        return None;
    }
    let open = bare.find('(')?;
    let (inside, _) = sketch::bracketed(&bare[open..])?;
    let mut column = bare[..open].chars().count() + 2;
    let mut changes = Vec::new();
    for part in inside.split(',') {
        let name = part.trim();
        if !name.contains(':') {
            if !sketch::is_a_name(name.strip_prefix("mut ").unwrap_or(name)) {
                return None;
            }
            let behind = column + part.trim_end().chars().count();
            changes.push(slip.sheet.change(slip.line, behind, behind, format!(": {kind}")));
        }
        column += part.chars().count() + 1;
    }
    Some(changes)
}

// ------------------------------------------------------------------- outside every function

fn outside(slip: &Slip) -> Option<Found> {
    let not_here = slip.begins("expected item") || slip.begins("expected one of `!` or `::`");
    if !not_here || slip.sheet.known.outside(slip.line) != Some(true) {
        return None;
    }
    if slip.marked() == ";" {
        // Behind the closing brace of a function. The compiler takes it out.
        return only(Mend::Keep);
    }
    say(words::OUTSIDE, Mend::Drop)
}

// ----------------------------------------------------------------------- places in a list

/// `list[-1]`, which is the last value in Python.
fn a_place_below_zero(slip: &Slip) -> Option<Found> {
    if !slip.begins("negative integers cannot be used to index") {
        return None;
    }
    let marked = slip.marked();
    let back = marked
        .strip_prefix('-')
        .map(str::trim)
        .filter(|back| back.parse::<usize>().is_ok());
    let length = slip
        .fix
        .and_then(|fix| fix.changes.first())
        .map(|change| change.put.trim());
    let counted = back.zip(length.filter(|length| length.ends_with(".len()")));
    let change = counted.map(|(back, length)| slip.at_mark(format!("{length} - {back}")));
    say_with_line(
        slip,
        words::NO_PLACE_BELOW_ZERO,
        own_if(change, "Counted back from the length."),
    )
}

// --------------------------------------------------------------- how a line and a number end

fn ends(slip: &Slip) -> Option<Found> {
    if slip.has("statements are terminated with a semicolon") {
        return say(words::SEMICOLON_NOT_COLON, Mend::Keep);
    }
    if slip.marked() == "," {
        if let Some(found) = comma_in_a_number(slip) {
            return Some(found);
        }
    }
    if slip.begins("expected expression, found") {
        let before = slip.before();
        let waits = before
            .trim_end()
            .ends_with(['=', '+', '-', '*', '/', ',', '(', '<', '>', '&', '|']);
        let nothing = [";", ")", "}", ","].contains(&slip.marked().as_str());
        return (waits && nothing)
            .then(|| say(words::VALUE_MISSING, Mend::Drop))
            .flatten();
    }
    if slip.has("missing type for `const` item") || slip.has("missing type for `static` item") {
        let line = slip.read().and_then(|said| said.line).filter(|line| !line.is_empty());
        let mend = line.map_or(Mend::Keep, |line| {
            own(
                vec![slip.sheet.line_anew(slip.line, &line)],
                "A constant says its type.",
            )
        });
        return say(elsewhere::CONSTANT, mend);
    }
    if slip.begins("invalid suffix") {
        let line = slip.read().and_then(|said| said.line).filter(|line| !line.is_empty());
        let change = line.map(|line| slip.sheet.line_anew(slip.line, &line));
        return say(elsewhere::SUFFIX, own_if(change, "The number alone."));
    }
    line_before(slip)
}

/// `3,3` and `1,000`.
fn comma_in_a_number(slip: &Slip) -> Option<Found> {
    if !slip.before().ends_with(|letter: char| letter.is_ascii_digit()) {
        return None;
    }
    let behind: String = slip.behind().chars().take_while(char::is_ascii_digit).collect();
    match behind.len() {
        0 => None,
        3 => {
            let change = behind.ends_with("00").then(|| slip.at_mark(""));
            say(words::NO_COMMA, own_if(change, "The number in one piece."))
        }
        _ => say(
            words::DECIMAL_POINT,
            own(vec![slip.at_mark(".")], "A point, not a comma."),
        ),
    }
}

/// The semicolon that is missing at the end of the line before, when the compiler stops at the
/// first word of the next one.
fn line_before(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let at_the_start = slip.line > 1 && slip.before().trim().is_empty();
    if !at_the_start || !slip.begins("expected one of") || !slip.has("`;`") {
        return None;
    }
    let line = (1..slip.line).rev().find(|line| !sheet.bare(*line).trim().is_empty())?;
    let code = sheet.bare(line).trim_end();
    let open = [
        ';', '{', '}', ',', '(', '[', '=', '+', '-', '*', '/', '&', '|', '<', '>', '.', ':',
    ];
    if code.ends_with(open) {
        return None;
    }
    let behind = code.chars().count() + 1;
    let change = sheet.change(line, behind, behind, ";");
    say(words::SEMICOLON, own(vec![change], "It ends the line before."))
}

// ---------------------------------------------------------------------------- everything else

/// The words for the message are as good as any, but of the changes the compiler proposes at
/// such a place only two kinds are to be trusted: a sign, and a word of Rust one slip of a key
/// away.
fn any_other(slip: &Slip) -> Option<Found> {
    let fix = slip.fix?;
    if fix
        .changes
        .iter()
        .all(|change| !change.put.contains(char::is_alphanumeric))
    {
        return only(Mend::Keep);
    }
    let [change] = fix.changes.as_slice() else {
        return only(Mend::Drop);
    };
    let typed = cut(slip.sheet.line(change.line), change.column, change.end_column);
    let put = change.put.trim();
    let same_letters = |one: &str, other: &str| {
        let sorted = |word: &str| {
            let mut letters: Vec<char> = word.chars().collect();
            letters.sort_unstable();
            letters
        };
        sorted(one) == sorted(other)
    };
    let a_slip = typed.chars().count() >= 3
        && put.chars().all(|letter| letter.is_ascii_lowercase())
        && (crate::suggest::slips(&typed, put) <= 1 || same_letters(&typed, put))
        && elsewhere::simple_type(&typed).is_none()
        && elsewhere::word_of(&typed).is_none();
    if a_slip {
        say(words::SPELLED, Mend::Keep)
    } else {
        only(Mend::Drop)
    }
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_the_loop};

    #[test]
    fn whatever_prints_wants_a_text_first() {
        for (name, title) in [
            ("println", "`println!` wants a text first"),
            ("print", "`print!` wants a text first"),
            ("panic", "`panic!` wants a text first"),
        ] {
            let slip = error(
                "",
                "format argument must be a string literal",
                &in_the_loop(&format!("{name}!(«count»);")),
            );
            let slip = slip.proposes(10, 9 + name.len() + 2, "\"{}\", ");
            assert_eq!(slip.lines(), [format!("{name}!(\"{{}}\", count);")]);
            assert_eq!(slip.title(), title);
        }
    }
}
