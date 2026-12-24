//! What a text cannot do on a chip: be multiplied, or be asked for a letter with brackets. And what
//! cannot stand in one: a sum between the braces, or one backslash alone.

use super::kinds::{text_of, whole_of};
use super::names::brackets_at;
use super::signs::{is_of_a_word, letters};
use super::sketch::{arguments, bracket_around, bracketed, is_a_name, is_one_piece, set_in_of};
use super::*;

/// What the compiler finds wrong inside a text, or right before it.
pub(super) fn between_the_marks(slip: &Slip) -> Option<Found> {
    if slip.begins("unknown character escape") {
        // The mark stands on the letter behind the backslash.
        let change = slip
            .column
            .checked_sub(1)
            .map(|at| slip.sheet.change(slip.line, at, slip.column, "\\\\"));
        let mend = own_if(change, "Written twice, it is one backslash in the text.");
        return say_with_line(slip, words::BACKSLASH_IN_TEXT, mend);
    }
    if slip.begins("prefix `") && slip.has("` is unknown") {
        // `print(f"count {count}")`: the whole line is Python.
        let said = slip.read().filter(|said| said.line.is_some());
        if let Some(said) = said.filter(|_| matches!(slip.marked().as_str(), "f" | "F")) {
            return slip.in_rust(said);
        }
    }
    if slip.begins("prefix `") && slip.has("` is unknown") && slip.behind().starts_with('"') {
        let mend = own(vec![slip.at_mark("")], "The braces in the text are looked at anyway.");
        return say_with_line(slip, words::LETTER_BEFORE_TEXT, mend);
    }
    if slip.begins("invalid format string") {
        return in_the_braces(slip);
    }
    marks_of_c_beside_braces(slip)
}

/// `{count + 1}`, `{board.led}` and `{ on }`: what a text has no place for between its braces.
fn in_the_braces(slip: &Slip) -> Option<Found> {
    let line = slip.source;
    let as_it_was = || say(words::BRACE_IN_TEXT, Mend::Keep);
    let before = cut(line, 1, slip.column + 1);
    let Some(open) = before.rfind('{').map(|at| letters(&before[..at]) + 1) else {
        return as_it_was();
    };
    let rest = cut(line, open + 1, usize::MAX);
    let Some(close) = rest.find('}') else {
        return as_it_was();
    };
    let inside = rest[..close].trim();
    let behind = open + 1 + letters(&rest[..close]) + 1;
    let over = |put: String| slip.sheet.change(slip.line, open, behind, put);
    let first: String = inside.chars().take_while(|letter| is_of_a_word(*letter)).collect();
    let board = slip.board().unwrap_or_default();
    let is_there =
        !first.is_empty() && (first == board || first == "self" || slip.sheet.made(&first, slip.line).is_some());
    if is_a_name(inside) && is_there {
        let mend = own(
            vec![over(format!("{{{inside}}}"))],
            "The name alone, without a space beside it.",
        );
        return say_with_line(slip, words::BRACE_IN_TEXT, mend);
    }
    if is_a_name(inside) {
        let mend = own(
            vec![over(format!("{{{{ {inside} }}}}"))],
            "Each brace written twice is shown once.",
        );
        return say_with_line(slip, words::BRACES_SHOWN, mend);
    }
    // The column behind the mark that closes the text.
    let ends = rest[close..]
        .find('"')
        .map(|at| behind + letters(&rest[close..close + at]));
    let is_alone =
        line.matches('{').count() == 1 && ends.is_some_and(|ends| cut(line, ends, usize::MAX).starts_with(')'));
    let Some(ends) = ends.filter(|_| is_there && is_alone) else {
        return as_it_was();
    };
    let value = match inside.strip_prefix(&format!("{board}.")) {
        Some("led") => format!("{inside}.is_on()"),
        Some("button") => format!("{inside}.is_pressed()"),
        _ => inside.to_string(),
    };
    let changes = vec![
        over("{}".to_string()),
        slip.sheet.change(slip.line, ends, ends, format!(", {value}")),
    ];
    say_with_line(
        slip,
        words::CODE_IN_BRACES,
        own(changes, "The place stays in the text, the value comes behind it."),
    )
}

/// `println!("Full: {}%d", 5, 6);`: two ways of holding a place in one text.
fn marks_of_c_beside_braces(slip: &Slip) -> Option<Found> {
    let text = slip.mark_saying("formatting specifier missing")?;
    let said = text_of(text);
    let marks = ["%ld", "%lu", "%d", "%i", "%u", "%s", "%f", "%c"];
    let anew = marks.iter().fold(said.clone(), |anew, mark| anew.replace(mark, "{}"));
    if anew == said || !said.contains("{}") || text.line != slip.line {
        return None;
    }
    let (_, open) = bracket_around(&slip.bare(), text.column)?;
    let (inside, _) = brackets_at(slip, open)?;
    let is_even = anew.matches("{}").count() + 1 == arguments(&inside).len();
    let change = is_even.then(|| slip.in_place_of(text, anew));
    say_with_line(
        slip,
        elsewhere::PRINTF,
        own_if(change, "Every value has its place in the text."),
    )
}

/// `println!("{}", "-" * 10);`
pub(super) fn repeated(slip: &Slip) -> Option<Found> {
    if !slip.begins("cannot multiply") || !slip.has("`&str`") {
        return None;
    }
    let says = "The piece is printed again and again, and then the line ends.";
    say(words::TEXT_REPEATED, own_if(piece_by_piece(slip), says))
}

fn piece_by_piece(slip: &Slip) -> Option<Change> {
    let values = arguments(slip.source.trim().strip_prefix("println!(")?.strip_suffix(");")?);
    let [places, product] = values.as_slice() else {
        return None;
    };
    let (piece, times) = product.rsplit_once(" * ").filter(|_| places == "\"{}\"")?;
    let is_a_text = piece.starts_with('"') && piece.ends_with('"') && piece.matches('"').count() == 2;
    let printed = if is_a_text && !piece.contains(['{', '}']) {
        piece.to_string()
    } else if is_a_name(piece) {
        format!("\"{{}}\", {piece}")
    } else {
        return None;
    };
    if !is_one_piece(times) {
        return None;
    }
    let set_in = set_in_of(slip.source);
    let lines = [
        format!("for _ in 0..{times} {{"),
        format!("    print!({printed});"),
        "}".to_string(),
        "println!();".to_string(),
    ];
    let lines: Vec<String> = lines.iter().map(|line| format!("{set_in}{line}")).collect();
    Some(slip.sheet.line_anew(slip.line, &lines.join("\n")))
}

/// `word.chars()[0]`
pub(super) fn a_letter_by_its_number(slip: &Slip) -> Option<Found> {
    if !slip.has("`Chars<") {
        return None;
    }
    let change = bracketed(&slip.marked()).map(|(inside, _)| {
        let which = match whole_of(&inside) {
            Some(_) => inside,
            None => format!("({inside}) as usize"),
        };
        slip.at_mark(format!(".nth({which}).unwrap_or(' ')"))
    });
    let says = "Counted from zero. Where the text is shorter, a space stands for it.";
    say_with_line(slip, words::LETTERS_ONE_BY_ONE, own_if(change, says))
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_the_loop, lead_to};

    #[test]
    fn a_letter_of_python_before_a_text_goes() {
        let slip = error(
            "",
            "prefix `f` is unknown",
            &in_the_loop("let count = 5;\nprintln!(«f»\"{count}\");"),
        );
        lead_to(&[(slip.proposes(11, 19, " "), &["println!(\"{count}\");"])]);
    }
}
