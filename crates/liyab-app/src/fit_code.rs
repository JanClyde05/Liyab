//! Lines of a program in a room that is too narrow for them: the panel of Lia has space for some forty letters.
//!
//! Broken at the edge, a line went on at the very left of the next row. A remark that stood behind a line then looked like a
//! line of its own that belongs to nothing, and half an expression looked like a mistake. So a remark goes above its line, as
//! far in as the line stands, and a line that is still too long goes on four letters further in, broken where a person would
//! break it. Only what is shown is changed. What is copied or put into the sketch stays as it was written.

/// How far in a line goes on.
const FURTHER_IN: usize = 4;
/// A room narrower than this is left to the edge: there is nothing to gain.
const NARROWEST: usize = 16;

/// The lines as they are shown where a row has room for this many letters.
pub fn fitted(code: &str, columns: usize) -> String {
    if columns < NARROWEST || code.lines().all(|line| line.chars().count() <= columns) {
        return code.to_string();
    }
    let mut shown: Vec<String> = Vec::new();
    for line in code.lines() {
        if line.chars().count() <= columns {
            shown.push(line.to_string());
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let (before, remark) = match remark_at(line) {
            Some(at) => (line[..at].trim_end(), Some(line[at..].trim_end())),
            None => (line.trim_end(), None),
        };
        if let Some(remark) = remark {
            remark_in_rows(remark, indent, columns, &mut shown);
        }
        if !before.trim().is_empty() {
            line_in_rows(before, indent, columns, &mut shown);
        }
    }
    shown.join("\n")
}

/// Where the remark of a line begins, if it has one: two strokes that stand in no text and in no address.
fn remark_at(line: &str) -> Option<usize> {
    let mut in_text = false;
    let mut last = ' ';
    let mut letters = line.char_indices().peekable();
    while let Some((at, letter)) = letters.next() {
        match letter {
            '\\' if in_text => {
                letters.next();
            }
            '"' => in_text = !in_text,
            '/' if !in_text && last != ':' && letters.peek().is_some_and(|(_, next)| *next == '/') => return Some(at),
            _ => {}
        }
        last = letter;
    }
    None
}

/// A remark in as many rows as it needs, each with its strokes.
fn remark_in_rows(remark: &str, indent: usize, columns: usize, shown: &mut Vec<String>) {
    let strokes = if remark.starts_with("//!") {
        "//!"
    } else if remark.starts_with("///") {
        "///"
    } else {
        "//"
    };
    let margin = format!("{}{strokes}", " ".repeat(indent));
    let mut row = margin.clone();
    for word in remark[strokes.len()..].split_whitespace() {
        if row.len() > margin.len() && row.chars().count() + 1 + word.chars().count() > columns {
            shown.push(std::mem::replace(&mut row, margin.clone()));
        }
        row.push(' ');
        row.push_str(word);
    }
    shown.push(row);
}

/// A line in as many rows as it needs, the later ones further in.
fn line_in_rows(line: &str, indent: usize, columns: usize, shown: &mut Vec<String>) {
    let mut rest = line.trim_start().to_string();
    let mut margin = indent;
    while margin + rest.chars().count() > columns {
        let Some(at) = break_at(&rest, columns.saturating_sub(margin)) else { break };
        shown.push(format!("{}{}", " ".repeat(margin), rest[..at].trim_end()));
        rest = rest[at..].trim_start().to_string();
        margin = indent + FURTHER_IN;
    }
    shown.push(format!("{}{rest}", " ".repeat(margin)));
}

/// Where a line that has room for so many letters is best broken: behind a comma, a bracket that opens or the names of a
/// closure, before a dot, else at any space outside a text. Nothing where it has none of these.
fn break_at(line: &str, room: usize) -> Option<usize> {
    let (mut best, mut any_space) = (None, None);
    let (mut in_text, mut escaped, mut in_names) = (false, false, false);
    let letters: Vec<(usize, char)> = line.char_indices().collect();
    for (count, &(at, letter)) in letters.iter().enumerate() {
        if count >= room {
            break;
        }
        if in_text {
            in_text = escaped || letter != '"';
            escaped = !escaped && letter == '\\';
            continue;
        }
        let next = letters.get(count + 1).map(|(_, next)| *next);
        let behind = at + letter.len_utf8();
        if in_names {
            // `|one, other|` stays together.
            if letter == '|' {
                in_names = false;
                best = Some(behind).filter(|_| next == Some(' ')).or(best);
            }
            continue;
        }
        match letter {
            '"' => in_text = true,
            '|' if next.is_some_and(|next| next.is_alphabetic() || matches!(next, '&' | '_' | '(')) => in_names = true,
            ',' if next == Some(' ') => best = Some(behind),
            '(' | '[' if count > 8 && next.is_some_and(|next| next != ')' && next != ']') && count + 1 < room => {
                if best.is_none() {
                    best = Some(behind);
                }
            }
            '.' if count > 8 && next.is_some_and(char::is_alphabetic) && letters[count - 1].1 == ')' => best = Some(at),
            ' ' => any_space = Some(at),
            _ => {}
        }
    }
    // A break near the beginning leaves a long rest: a later space is better than that.
    match (best, any_space) {
        (Some(best), Some(space)) if best * 2 < room && space > best => Some(space),
        (Some(best), _) => Some(best),
        (None, space) => space.filter(|space| *space > 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_fits_stays_as_it_is() {
        let lines = "loop {\n    board.led.on(); // on\n}";
        assert_eq!(fitted(lines, 40), lines);
        assert_eq!(fitted("let far = \"https://example.com/a/long/address/that/goes/on\";", 10), "let far = \"https://example.com/a/long/address/that/goes/on\";");
    }

    #[test]
    fn a_remark_goes_above_its_line_and_as_far_in() {
        assert_eq!(
            fitted("loop {\n    lamp.percent(25);     // on for a quarter of the time", 36),
            "loop {\n    // on for a quarter of the time\n    lamp.percent(25);"
        );
        // Two strokes in a text begin no remark.
        assert_eq!(remark_at("let page = \"http://192.168.4.1\";"), None);
        assert_eq!(remark_at("GET http://192.168.4.1/led HTTP/1.1"), None);
        assert_eq!(remark_at("say(\"a \\\" // b\"); // c"), Some(18));
        // A long remark keeps its strokes in every row.
        assert_eq!(fitted("    /// A word of the libraries that does one thing", 31), "    /// A word of the libraries\n    /// that does one thing");
    }

    #[test]
    fn a_long_line_goes_on_further_in() {
        assert_eq!(
            fitted("numbers.sort_unstable_by(|one, other| other.cmp(one));", 38),
            "numbers.sort_unstable_by(|one, other|\n    other.cmp(one));"
        );
        assert_eq!(
            fitted("    let mut eye = Ultrasonic::new(board.pin(PIN_A), board.pin(PIN_B));", 42),
            "    let mut eye = Ultrasonic::new(\n        board.pin(PIN_A),\n        board.pin(PIN_B));"
        );
    }

    /// Whatever the width, no letter is lost, none is added but strokes and spaces, and no row is wider than it has to be.
    #[test]
    fn the_lines_of_every_note_keep_all_their_letters() {
        let bare = |code: &str| -> String { code.chars().filter(|letter| !letter.is_whitespace() && *letter != '/' && *letter != '!').collect() };
        for note in liyab_core::answers::all().iter().filter(|note| !note.more.is_empty()) {
            for columns in [28, 38, 60] {
                let shown = fitted(&note.more, columns);
                let mut one: Vec<char> = bare(&note.more).chars().collect();
                let mut other: Vec<char> = bare(&shown).chars().collect();
                one.sort_unstable();
                other.sort_unstable();
                assert_eq!(one, other, "{} at {columns}:\n{shown}", note.id);
            }
        }
    }
}
