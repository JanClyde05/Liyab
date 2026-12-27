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
        .or_else(|| beginning::a_sentence(slip))
        .or_else(|| written::found(slip))
        .or_else(|| beginning::words_alone(slip))
        .or_else(|| delimiters(slip))
        .or_else(|| marks_of_c(slip))
        .or_else(|| another_language(slip))
        .or_else(|| macros(slip))
        .or_else(|| a_mark_behind_a_dot(slip))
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

/// `(0, 1,000)`: in Rust the comma ends the number, whatever the compiler says of what follows.
pub(super) fn zeros_behind_a_comma(slip: &Slip) -> Option<Found> {
    if !matches!(slip.code, "E0308" | "E0605" | "E0061" | "E0277") {
        return None;
    }
    let bare: Vec<char> = slip.bare().chars().collect();
    let is_one = |at: &usize| {
        let digits_before = *at > 0 && bare[at - 1].is_ascii_digit();
        let zeros = bare[at + 1..].starts_with(&['0', '0', '0']);
        let ends = bare.get(at + 4).is_none_or(|letter| !letter.is_alphanumeric());
        bare[*at] == ',' && digits_before && zeros && ends
    };
    let commas: Vec<Change> = (0..bare.len())
        .filter(is_one)
        .map(|at| slip.sheet.change(slip.line, at + 1, at + 2, ""))
        .collect();
    (!commas.is_empty())
        .then(|| say_with_line(slip, words::NO_COMMA, own(commas, "The number in one piece.")))
        .flatten()
}

/// A line with one quotation mark too few throws the reading off, and the compiler stumbles wherever
/// it happens to be. When the sketch cannot be told apart into its pieces, and one line alone has an
/// odd number of marks, that is the one.
pub(super) fn a_mark_left_out(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let is_about_letters = matches!(slip.code, "E0762" | "E0763" | "E0765" | "E0766" | "E0768")
        || ["prefix `", "unknown start of token", "invalid suffix"]
            .iter()
            .any(|says| slip.begins(says));
    if !is_about_letters {
        return None;
    }
    let mut open = (1..=sheet.count()).filter(|line| sketch::open_text(sheet.line(*line)).is_some());
    let (line, None) = (open.next()?, open.next()) else {
        return None;
    };
    let by_its_form = quotation_mark(slip);
    let mend = match by_its_form {
        Mend::Own(fix) if written::reads_further(&fix, sheet.known) => Mend::Own(fix),
        _ => own_if(
            a_mark_that_fits(sheet, line),
            "The text ends and begins with its marks.",
        ),
    };
    if slip.code == "E0765" {
        return only(mend);
    }
    say_with_line(slip, words::MARK_MISSING, mend)
}

/// The place on a line where a quotation mark makes the sketch readable. Where a text is printed, it
/// has to have a place for each value behind it. Of several such places it is the first.
fn a_mark_that_fits(sheet: &Sheet, line: usize) -> Option<Change> {
    let source = sheet.line(line);
    let letters: Vec<char> = source.chars().collect();
    let stands_well = |at: &usize| {
        let before = at.checked_sub(1).map_or(' ', |at| letters[at]);
        let next = letters.get(*at).copied().unwrap_or('\n');
        let ends = matches!(next, ',' | ')' | ';' | ' ' | '\n' | '}') && !matches!(before, ' ' | '(' | '{' | '[' | ',');
        let begins = matches!(before, ' ' | '(' | '{' | '[') && !matches!(next, ' ' | '\n');
        ends || begins
    };
    let reads = |at: usize| -> Option<Change> {
        let change = sheet.change(line, at + 1, at + 1, "\"");
        let fix = Fix {
            changes: vec![change.clone()],
            says: String::new(),
            by: By::Lia,
        };
        let (anew, _) = fix.applied(sheet.known.text())?;
        let written = anew.lines().nth(line - 1)?.to_string();
        let is_fine = !runs_into_a_word(&written) && has_a_place_for_each(&written);
        (is_fine && syn::parse_file(&anew).is_ok()).then_some(change)
    };
    (0..=letters.len()).filter(stands_well).find_map(reads)
}

/// Whether a letter stands right behind the end of a text, as in `"near "by`. The parser takes the
/// two for one piece and says nothing.
fn runs_into_a_word(line: &str) -> bool {
    let letters: Vec<char> = line.chars().collect();
    let mut is_inside = false;
    let mut at = 0;
    while at < letters.len() {
        match letters[at] {
            '\\' if is_inside => at += 1,
            '"' => {
                is_inside = !is_inside;
                let next = letters.get(at + 1);
                if !is_inside && next.is_some_and(|letter| letter.is_alphanumeric() || *letter == '_') {
                    return true;
                }
            }
            _ => {}
        }
        at += 1;
    }
    false
}

/// Whether the text of a print on this line has as many places as values stand behind it. A line
/// that prints nothing passes.
fn has_a_place_for_each(line: &str) -> bool {
    let bare = sketch::bare(line);
    let Some(at) = ["println!(", "print!(", "write!(", "writeln!("]
        .iter()
        .filter_map(|word| bare.find(word))
        .min()
    else {
        return true;
    };
    let open = at + bare[at..].find('(').unwrap_or(0);
    let Some((_, long)) = sketch::bracketed(&line[open..]) else {
        return false;
    };
    let values = sketch::arguments(&line[open + 1..open + long - 1]);
    let text = values.iter().position(|value| value.trim_start().starts_with('"'));
    // `"it "is {}` is no text, and `if far {" "far off" }` no value. Between the brackets of a print
    // the parser only tells the pieces apart, so each value is read by itself.
    text.is_some_and(|text| {
        let (said, shown) = (&values[text], &values[text + 1..]);
        said.ends_with('"')
            && elsewhere::places_in(said) == shown.len()
            && shown.iter().all(|value| syn::parse_str::<syn::Expr>(value).is_ok())
    })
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
        if too_many {
            return own(vec![slip.at_mark("")], "This bracket closes nothing.");
        }
        // `Board::start(];`: one kind opens, another closes.
        let partner = match opened_with {
            Some('(') => ")",
            Some('[') => "]",
            _ => "",
        };
        let is_on_one_line = opened.is_some_and(|mark| mark.line == slip.line);
        // Over a few lines: the call opens at the end of its line, and the last one only closes.
        let ends_its_line = opened.is_some_and(|mark| {
            let bare = sheet.bare(mark.line).trim_end();
            bare.chars().count() == mark.column
        });
        let is_the_last_line = ends_its_line && slip.before().trim().is_empty();
        if !partner.is_empty() && opened_with != Some(open) && (is_on_one_line || is_the_last_line) {
            let change = slip.at_mark(partner);
            return own(vec![change], "It closes with the partner of the one that opens.");
        }
        // `(60, 0, 0,` in a list: the `]` further down meets a bracket that was never closed.
        if !matches!(opened_with, Some('(' | '[')) || opened_with == Some(open) {
            return Mend::Drop;
        }
    }
    if let (Some(mark), Some(open @ ('(' | '['))) = (opened, opened_with) {
        let close = if open == '(' { ')' } else { ']' };
        return own_if(
            its_partner(sheet, mark, open, close),
            "It closes the bracket that was opened on this line.",
        );
    }
    if slip.begins("unexpected closing delimiter") {
        if let Some(change) = bracket_too_many(sheet) {
            return own(vec![change], "This bracket closes nothing.");
        }
        let brace = sheet.brace_too_many().or_else(|| brace_behind_a_statement(slip));
        return own_if(brace, "This closing brace has no partner.");
    }
    match sheet.missing_brace() {
        Some((change, closes)) => own(vec![change], format!("A closing brace for the one in line {closes}.")),
        None => Mend::Drop,
    }
}

/// `wait_ms(500));`: the first line on which more round brackets close than are open.
fn bracket_too_many(sheet: &Sheet) -> Option<Change> {
    let mut open = 0isize;
    for line in 1..=sheet.count() {
        for (at, letter) in sheet.bare(line).chars().enumerate() {
            open += isize::from(letter == '(') - isize::from(letter == ')');
            if open < 0 {
                return Some(sheet.change(line, at + 1, at + 2, ""));
            }
        }
    }
    None
}

/// `count += 1; }`: the only brace behind a statement on its line whose going makes the sketch
/// readable.
fn brace_behind_a_statement(slip: &Slip) -> Option<Change> {
    let sheet = &slip.sheet;
    let taken_out = |line: usize| {
        let bare = sheet.bare(line).trim_end();
        let code = bare
            .strip_suffix('}')
            .filter(|code| !code.contains('{') && code.contains(';'))?;
        let from = code.trim_end().chars().count() + 1;
        Some(sheet.change(line, from, bare.chars().count() + 1, ""))
    };
    let reads = |change: &Change| {
        let fix = Fix {
            changes: vec![change.clone()],
            says: String::new(),
            by: By::Lia,
        };
        holds(&fix, sheet.known) && written::reads_further(&fix, sheet.known)
    };
    let mut lines = (1..=sheet.count()).filter_map(taken_out).filter(reads);
    lines.next().filter(|_| lines.next().is_none())
}

/// The closing bracket for one that is opened on a line and missing at the end of it.
fn its_partner(sheet: &Sheet, mark: &Mark, open: char, close: char) -> Option<Change> {
    let bare = sheet.bare(mark.line).trim_end();
    let inside: String = bare.chars().skip(mark.column).collect();
    // `Some(far => {`, `fn main( -> ! {` and `sonar.distance_cm( else {`: it closes before what
    // cannot stand in brackets.
    let words: &[&str] = if inside.contains("if ") {
        &["=>", "->"]
    } else {
        &["=>", "->", "else"]
    };
    let ends = words.iter().filter_map(|word| inside.find(word));
    if let Some(at) = ends.min().filter(|_| more(bare, open, close) == 1) {
        let before = inside[..at].trim_end();
        let is_open = more(before, open, close) == 0;
        let behind = mark.column + 1 + before.chars().count();
        return is_open.then(|| sheet.change(mark.line, behind, behind, close.to_string()));
    }
    // `Keypad::new(` over a few lines, and the last one has only its semicolon.
    if inside.trim().is_empty() {
        let below = (mark.line + 1..=sheet.count())
            .take(12)
            .find(|line| sheet.bare(*line).trim() == ";")?;
        let column = sheet.bare(below).chars().take_while(|letter| *letter == ' ').count() + 1;
        return Some(sheet.change(below, column, column, close.to_string()));
    }
    // Behind the last value of a call stands no comma, but behind a case of a `match` does.
    let next = (mark.line + 1..=sheet.count())
        .map(|line| sheet.bare(line).trim())
        .find(|code| !code.is_empty());
    let is_over = next.is_some_and(|next| next.starts_with('}') || next.contains("=>"));
    // `(60, 0, 0,` among other pairs of a list.
    let is_one_of_a_list =
        bare.trim_start().starts_with(open) && next.is_some_and(|next| next.starts_with([open, ']']));
    let whole = bare
        .strip_suffix([';', '{'])
        .or_else(|| {
            let ends_here = is_over && bare.contains("=>") || is_one_of_a_list;
            bare.strip_suffix(',').filter(|_| ends_here)
        })?
        .trim_end();
    // Behind `=` begins something else: `let list: [u8; 3 = ...`.
    let up_to_its_brace = inside.trim_end().strip_suffix('{').unwrap_or(&inside);
    let goes_on = inside.contains(" = ") || more(up_to_its_brace, '{', '}') != 0;
    if more(bare, open, close) != 1 || goes_on {
        return None;
    }
    let behind = whole.chars().count() + 1;
    Some(sheet.change(mark.line, behind, behind, close.to_string()))
}

/// The one line of the sketch with a text that does not end, or does not begin.
pub(super) fn quotation_mark(slip: &Slip) -> Mend {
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
    // `write!(screen, ` names first where the text goes.
    let first = before.find("write!(").or(before.find("writeln!("));
    let behind_the_first = first.and_then(|at| before[at..].find(", ").map(|long| at + long + ", ".len()));
    let begins = behind_the_first
        .map(|at| before[..at].chars().count() + 1)
        .or_else(|| behind("!("))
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
    // A text on a line of its own: the values stand below it.
    let is_alone = ahead.trim().is_empty();
    if let Some(text) = code
        .strip_suffix(',')
        .filter(|text| is_alone && !text.trim().is_empty())
    {
        return Some(begin + 1 + text.chars().count());
    }
    let code = code.strip_suffix('{').map_or(code, str::trim_end);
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
    // `printn!` is a letter from `println!` and one from `print!`. The first is what sketches have.
    let far = |word: &str| crate::suggest::slips(name, word);
    if !attribute && name != "print" && far("println") <= 2 && far("println") <= far("print") {
        let mend = own(vec![slip.at_mark("println")], "It prints a line.");
        return say_with_line(slip, words::SPELLED, mend);
    }
    if slip.advises("similar name") {
        return say(words::SPELLED, Mend::Keep);
    }
    slip.to_be_brought_in()
}

/// `module.println!("AT")`: only a word that stands alone may carry a `!`.
fn a_mark_behind_a_dot(slip: &Slip) -> Option<Found> {
    if slip.marked() != "!" || !slip.behind().starts_with('(') {
        return None;
    }
    let bare = slip.bare();
    let before = cut(&bare, 1, slip.column);
    let (thing, word) = before.rsplit_once('.')?;
    if !sketch::is_a_name(word) {
        return None;
    }
    let general = words::NO_MARK_BEHIND_DOT;
    let dot = thing.chars().count() + 1;
    let from = sketch::value_before(&bare, dot)?;
    let port = cut(slip.source, from, dot);
    let inside = sketch::bracketed(&cut(slip.source, slip.end_column, usize::MAX));
    let is_a_port = slip.sheet.made(&port, slip.line).and_then(|made| things::kind_of(&made.value)) == Some("Serial");
    if let Some((inside, long)) = inside.filter(|_| is_a_port && matches!(word, "print" | "println")) {
        let handed = sketch::arguments(&inside);
        if handed.len() > 1 {
            let change = takes::filled_and_sent(slip, from, slip.end_column + long, &port, word, &handed)?;
            let mend = own(vec![change], "`write!` fills the braces, as `println!` does.");
            return say_with_line(slip, words::PORT_TAKES_ONE, mend);
        }
    }
    let mend = own(vec![slip.at_mark("")], "The word is asked of the thing, without the mark.");
    say_with_line(slip, general, mend)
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
        let more = slip.marks.iter().filter(|mark| mark.label.contains(unused)).count();
        if slip.source.contains('%') && shown.is_none_or(|shown| shown.contains('%')) {
            return match slip.read() {
                Some(said) if said.line.is_some() => slip.in_rust(said),
                _ => say(elsewhere::PRINTF, Mend::Keep),
            };
        }
        // `milsec() / 1,000`: the comma ends the value, and the zeros are one more.
        let zeros = slip
            .marks
            .iter()
            .find(|mark| mark.label.contains(unused) && mark.column > 2);
        let comma = zeros.filter(|mark| {
            let before = cut(&mark.source, mark.column - 2, mark.column);
            let is_a_thousand = kinds::text_of(mark).len() == 3 && kinds::whole_of(&kinds::text_of(mark)).is_some();
            is_a_thousand && before.ends_with(',') && before.starts_with(|letter: char| letter.is_ascii_digit())
        });
        if let Some(mark) = comma {
            let change = slip.sheet.change(mark.line, mark.column - 1, mark.column, "");
            return say_with_line(slip, words::NO_COMMA, own(vec![change], "The number in one piece."));
        }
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

/// `"%d C, {} %"`, wherever the text stands: in a `write!`, or on a line of its own.
fn marks_of_c(slip: &Slip) -> Option<Found> {
    const UNUSED: &str = "argument never used";
    let text = slip
        .mark_saying("formatting specifier missing")
        .filter(|_| slip.begins(UNUSED))?;
    let shown = cut(&text.source, text.column + 1, text.end_column.saturating_sub(1));
    let more = slip.marks.iter().filter(|mark| mark.label.contains(UNUSED)).count();
    let change = places_for_marks(slip, text, &shown, more)?;
    let mend = own(vec![change], "Rust has `{}` for every kind of value.");
    say_with_line(slip, elsewhere::PRINTF, mend)
}

/// `"%d C, {} %"` with a value too many: the marks of C become places of Rust. Only when there are
/// as many of them as values that have none.
fn places_for_marks(slip: &Slip, mark: &Mark, shown: &str, values: usize) -> Option<Change> {
    const MARKS: [&str; 9] = ["%d", "%i", "%u", "%s", "%f", "%c", "%x", "%ld", "%lu"];
    let found = |text: &str| {
        MARKS
            .iter()
            .filter_map(|mark| text.find(mark).map(|at| (at, *mark)))
            .min()
    };
    let many: usize = MARKS.iter().map(|mark| shown.matches(mark).count()).sum();
    if many == 0 || many != values || mark.line != mark.end_line {
        return None;
    }
    let mut anew = shown.to_string();
    while let Some((at, mark)) = found(&anew) {
        let place = if mark == "%x" { "{:x}" } else { "{}" };
        anew.replace_range(at..at + mark.len(), place);
    }
    Some(slip.sheet.change(mark.line, mark.column + 1, mark.end_column - 1, anew))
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
    let (inside, _) = sketch::bracketed_bare(&bare[open..])?;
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
            let line = as_it_is_used(slip, &line).unwrap_or(line);
            own(
                vec![slip.sheet.line_anew(slip.line, &line)],
                "A constant says its type.",
            )
        });
        return say(elsewhere::CONSTANT, mend);
    }
    if slip.begins("invalid suffix") {
        // `5OO`: the letter for the digit that looks like it.
        let as_digits = |letter: char| match letter {
            'O' | 'o' => '0',
            'I' | 'l' => '1',
            other => other,
        };
        let marked = slip.marked();
        let anew: String = marked.chars().map(as_digits).collect();
        if marked.contains(['O', 'o']) && kinds::whole_of(&anew).is_some() {
            let mend = own(vec![slip.at_mark(anew)], "The digits as they were meant.");
            return say_with_line(slip, words::LETTER_IN_NUMBER, mend);
        }
        let line = slip.read().and_then(|said| said.line).filter(|line| !line.is_empty());
        let change = line.map(|line| slip.sheet.line_anew(slip.line, &line));
        return say(elsewhere::SUFFIX, own_if(change, "The number alone."));
    }
    line_before(slip)
}

/// `const DRY: i32 = 2400;` for a `u32`, where `scale` takes the number, or where the constant beside
/// it is an `i32`. A number with no type of its own could be either.
pub(super) fn as_it_is_used(slip: &Slip, line: &str) -> Option<String> {
    let sheet = &slip.sheet;
    let is_a_constant = line.trim_start().starts_with("const ");
    let (before, value) = [": u32 = ", ": i32 = "]
        .iter()
        .find_map(|kind| line.split_once(kind))
        .filter(|_| is_a_constant)?;
    let number = kinds::whole_of(value.trim_end().strip_suffix(';')?)?;
    let name = before.rsplit(' ').next()?;
    let is_scaled = |(line, column): (usize, usize)| {
        let ahead = cut(sheet.bare(line), 1, column);
        ahead.rfind("scale(").is_some_and(|at| more(&ahead[at..], '(', ')') > 0)
    };
    let kind_on = |line: usize| {
        let code = sheet.bare(line).trim_start().strip_prefix("const ")?;
        let (kind, _) = code.split_once(':')?.1.split_once('=')?;
        Some(kind.trim().to_string()).filter(|kind| kinds::size_of(kind).is_some())
    };
    let kind = if sheet.places_of(name).into_iter().any(is_scaled) {
        "i32".to_string()
    } else {
        kind_on(slip.line - 1).or_else(|| kind_on(slip.line + 1))?
    };
    kinds::holds_number(&kind, number).then(|| format!("{before}: {kind} = {value}"))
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
    fn a_constant_gets_the_type_it_is_used_with() {
        let without = |lines: &str| {
            let sketch = super::super::by_hand::above_main(lines, "println!(\"{}\", scale(5, (DRY, 0), (0, 100)));");
            error("", "missing type for `const` item", &sketch)
        };
        assert_eq!(without("const DRY«» = 2400;").lines(), ["const DRY: i32 = 2400;"]);
        assert_eq!(
            without("const LOW: u8 = 1;\nconst HIGH«» = 200;").lines(),
            ["const HIGH: u8 = 200;"]
        );
        // The one beside it has no room for it.
        assert_eq!(
            without("const LOW: u8 = 1;\nconst HIGH«» = 2000;").lines(),
            ["const HIGH: u32 = 2000;"]
        );
    }

    /// What the compiler says where one kind of bracket meets another: the marks are the one that
    /// closes and the one that was never closed.
    fn never_closed(lines: &str) -> super::super::by_hand::ByHand {
        let sketch = in_the_loop(lines) + "»";
        let at = sketch.rfind("}\n»").expect("the last brace");
        let sketch = format!("{}«}}»\n", &sketch[..at]);
        error("", "mismatched closing delimiter: `}`", &sketch)
            .labels(&["mismatched closing delimiter", "unclosed delimiter"])
    }

    #[test]
    fn a_bracket_closes_before_what_cannot_stand_in_it() {
        for (line, wanted) in [
            (
                "let Some(far) = sonar.distance_cm‹(› else { continue };",
                "let Some(far) = sonar.distance_cm() else { continue };",
            ),
            ("if board.button.is_pressed‹(› {\n}", "if board.button.is_pressed() {"),
            ("let far = random‹(›6 + 1;", "let far = random(6 + 1);"),
            (
                "blink.set_ms‹(›if on { 120 } else { 500 };",
                "blink.set_ms(if on { 120 } else { 500 });",
            ),
        ] {
            assert_eq!(never_closed(line).lines(), [wanted], "{line}");
        }
        let arm = "match far {\n    Some‹(›near => {}\n    None => {}\n}";
        assert_eq!(never_closed(arm).lines(), ["Some(near) => {}"]);
        let last = "match far {\n    Some(near) => {}\n    None => println!‹(›\"nothing\",\n}";
        assert_eq!(never_closed(last).lines(), ["None => println!(\"nothing\"),"]);
        let call = "let mut keys = Keypad::new‹(›\n    [1, 2, 3, 4],\n    [5, 6, 7, 8],\n;";
        assert_eq!(never_closed(call).lines(), [");"]);
    }

    #[test]
    fn a_mark_that_is_missing_is_found_on_its_own_line() {
        let answer = "\nprintln!(\"no answer\");";
        let further_on = |line: &str| {
            let sketch = in_the_loop(&format!("{line}{answer}")).replace("answer", "«answer»");
            error("", "prefix `answer` is unknown", &sketch)
        };
        for (line, wanted) in [
            ("println!(\"far);", "println!(\"far\");"),
            ("println!(far\");", "println!(\"far\");"),
            ("if line.is(\"on) {\n}", "if line.is(\"on\") {"),
            ("println!(\n    \"{} of {},\n    done,\n    all\n);", "\"{} of {}\","),
            (
                "let _ = write!(screen, {} s\", seconds);",
                "let _ = write!(screen, \"{} s\", seconds);",
            ),
        ] {
            assert_eq!(further_on(line).lines(), [wanted], "{line}");
        }
    }

    #[test]
    fn a_mark_goes_where_the_sketch_can_be_read_with_it() {
        for (code, line, wanted) in [
            (
                "E0765",
                "println!(\"it is {}, if far > 5 { \"far\" } else { «\"near\" });»",
                "println!(\"it is {}\", if far > 5 { \"far\" } else { \"near\" });",
            ),
            (
                "E0765",
                "println!(\"{}\", if far > 5 { \"far off\" } else { «\"near by });»",
                "println!(\"{}\", if far > 5 { \"far off\" } else { \"near by\" });",
            ),
            (
                "E0768",
                "println!(at «0x»{:02X}\", place);",
                "println!(\"at 0x{:02X}\", place);",
            ),
        ] {
            let slip = error(code, "unterminated double quote string", &in_the_loop(line));
            assert_eq!(slip.lines(), [wanted], "{line}");
        }
    }

    #[test]
    fn a_thousand_has_no_comma_wherever_it_stands() {
        for (code, message, line, wanted) in [
            (
                "E0308",
                "mismatched types",
                "let far = scale(5, «(0, 1,000)», (0, 180));",
                "let far = scale(5, (0, 1000), (0, 180));",
            ),
            (
                "E0605",
                "non-primitive cast: `(u64, i32)` as `u32`",
                "let far = «(milsec() / 1,000) as u32»;",
                "let far = (milsec() / 1000) as u32;",
            ),
        ] {
            assert_eq!(error(code, message, &in_the_loop(line)).lines(), [wanted]);
        }
        // Two numbers of a pair stay two.
        let slip = error(
            "E0308",
            "mismatched types",
            &in_the_loop("let far = scale(5, «(0,100)», (0, 180));"),
        );
        assert_ne!(slip.title(), "A number has no comma in it");
    }

    #[test]
    fn a_bracket_too_many_and_one_of_the_wrong_kind_are_mended() {
        let at_the_end = |lines: &str| {
            let sketch = in_the_loop(lines) + "»";
            let at = sketch.rfind("}\n»").expect("the last brace");
            error(
                "",
                "unexpected closing delimiter: `}`",
                &format!("{}«}}»\n", &sketch[..at]),
            )
        };
        assert_eq!(at_the_end("wait_ms(500));").lines(), ["wait_ms(500);"]);
        assert_eq!(at_the_end("count += 1; }\nwait_ms(5);").lines(), ["count += 1;"]);
        let other = |line: &str| {
            error("", "mismatched closing delimiter: `]`", &in_the_loop(line))
                .labels(&["mismatched closing delimiter", "unclosed delimiter"])
        };
        assert_eq!(other("wait_ms‹(›500«]»;").lines(), ["wait_ms(500);"]);
    }

    #[test]
    fn digits_are_told_from_the_letters_that_look_like_them() {
        let slip = error(
            "",
            "invalid suffix `OO` for number literal",
            &in_the_loop("wait_ms(«5OO»);"),
        );
        assert_eq!(slip.lines(), ["wait_ms(500);"]);
        let sketch = in_the_loop("println!(‹\"{} s\"›, milsec() / 1,«000»);");
        let slip =
            error("", "argument never used", &sketch).labels(&["argument never used", "formatting specifier missing"]);
        assert_eq!(slip.lines(), ["println!(\"{} s\", milsec() / 1000);"]);
    }

    #[test]
    fn marks_of_c_become_places_where_a_value_has_none() {
        let unused = |lines: &str| {
            error("", "argument never used", &in_the_loop(lines))
                .labels(&["argument never used", "formatting specifier missing"])
        };
        assert_eq!(
            unused("println!(\n    ‹\"%d C, {} %\"›,\n    warm, «damp»\n);").lines(),
            ["\"{} C, {} %\","]
        );
        // A percent sign that shows itself, and a value without a place.
        assert_eq!(
            unused("println!(\n    ‹\"{} % wet \"›,\n    damp, «dry»\n);").lines(),
            ["\"{} % wet {}\","]
        );
    }

    #[test]
    fn a_print_that_is_a_letter_short_prints_a_line() {
        for (typed, wanted) in [("printn", "println"), ("prntln", "println"), ("prinln", "println")] {
            let message = format!("cannot find macro `{typed}` in this scope");
            let slip = error("", &message, &in_the_loop(&format!("«{typed}»!(\"on\");")));
            assert_eq!(slip.lines(), [format!("{wanted}!(\"on\");")]);
        }
    }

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
