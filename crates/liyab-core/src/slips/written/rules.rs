//! The rules in the order they are asked, and those for single letters and words.

use super::*;

/// Each knows one habit. The first whose line a parser of Rust can read further is the one that is
/// offered, so those that touch less of a line stand before those that touch more.
pub(super) const RULES: [Rule; 38] = [
    invisible_letters,
    signs_of_paper,
    text_in_single_marks,
    remark_with_one_slash,
    small_letters,
    twice,
    given::goes_on_below,
    given::let_before_mut,
    given::with_equals,
    given::type_behind,
    given::list_in_square_brackets,
    blocks::all_held_by_the_margin,
    blocks::held_by_the_margin,
    blocks::brace_left_out,
    blocks::loop_by_itself,
    blocks::no_then,
    blocks::semicolon_before_brace,
    blocks::else_if,
    blocks::the_other_way_round,
    blocks::so_many_times,
    blocks::counted_up,
    blocks::function_line,
    units::unit_behind,
    asked::words_for_signs,
    asked::both_sides,
    handed::printed_values,
    name_in_two,
    handed::called_with_a_word,
    given::made_with_new,
    handed::call_brackets,
    handed::semicolon_outside,
    handed::one_dot,
    asked::dot_not_colons,
    listed::lines_of_a_list,
    listed::field_with_colon,
    handed::commas_between,
    handed::commas_between_names,
    handed::ends_with_semicolon,
];

// ------------------------------------------------------------------------------- single letters

/// Spaces that are none and letters without a width, as web pages and chats bring them along.
pub(super) fn invisible_letters(line: &Written) -> Option<Anew> {
    let is_a_space = |letter: char| matches!(letter, '\u{a0}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{3000}');
    let is_nothing = |letter: char| matches!(letter, '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{feff}');
    let sheet = line.sheet;
    let mut lines = Vec::new();
    for number in 1..=sheet.count() {
        let bare = sheet.bare(number);
        if !bare.contains(|letter| is_a_space(letter) || is_nothing(letter)) {
            continue;
        }
        // In a text they may stay, and there `bare` has only filling.
        let letters = sheet.line(number).chars().zip(bare.chars());
        let seen = letters.filter(|(_, in_code)| !is_nothing(*in_code));
        let anew: String = seen
            .map(|(letter, in_code)| if is_a_space(in_code) { ' ' } else { letter })
            .collect();
        lines.push((number, anew.trim_end().to_string()));
    }
    on_many_lines(words::INVISIBLE_LETTER, lines, "The letters nobody sees are out.")
}

/// `≤`, `×`, `–`, `→`: signs as they stand on paper.
pub(super) fn signs_of_paper(line: &Written) -> Option<Anew> {
    let sheet = line.sheet;
    let mut lines = Vec::new();
    for number in 1..=sheet.count() {
        if sheet.bare(number).is_ascii() {
            continue;
        }
        let Some(row) = Written::of(line.slip, sheet, number) else {
            continue;
        };
        let puts = (0..row.count()).filter(|at| row.is(*at, Is::Sign));
        let puts: Vec<Put> = puts
            .filter_map(|at| Some(row.put(at, at + 1, on_the_keys(row.word(at))?)))
            .collect();
        if !puts.is_empty() {
            lines.push((number, row.with(puts)));
        }
    }
    on_many_lines(words::OTHER_SIGN, lines, "The signs of the keyboard stand there now.")
}

/// `/ On its pin.`: a remark begins with two.
pub(super) fn remark_with_one_slash(line: &Written) -> Option<Anew> {
    let whole = line.whole();
    let code = whole.trim_start();
    // `a` and below it `/ b` is a sum over two lines.
    let above = code_above(line.sheet, line.line).map_or("", |above| line.sheet.bare(above).trim_end());
    let begins_anew = above.is_empty() || above.ends_with([';', '{', '}', ',', ']']);
    if !code.starts_with('/') || code.starts_with("//") || code.starts_with("/*") || !begins_anew {
        return None;
    }
    let margin = &whole[..whole.len() - code.len()];
    let anew = format!("{margin}/{code}");
    one(line, elsewhere::REMARK, anew, "A remark, for people only.")
}

/// `println!('hello')`: a text stands between double marks, a single letter between single ones.
pub(super) fn text_in_single_marks(line: &Written) -> Option<Anew> {
    let letters: Vec<char> = line.whole().chars().collect();
    let mut anew = String::new();
    let mut at = 0;
    let mut is_another = false;
    while let Some(letter) = letters.get(at).copied() {
        let end = |mark: char| (at + 1..letters.len()).find(|to| letters[*to] == mark && letters[*to - 1] != '\\');
        let (put, next) = match letter {
            '"' => {
                let end = end('"')?;
                (letters[at..=end].iter().collect::<String>(), end + 1)
            }
            '/' if letters.get(at + 1) == Some(&'/') => (letters[at..].iter().collect(), letters.len()),
            '\'' => {
                let end = end('\'')?;
                let inside: String = letters[at + 1..end].iter().collect();
                let is_one_letter = inside.chars().count() == 1 || inside.starts_with('\\') && !inside.contains(' ');
                let before = letters[..at].iter().rev().find(|letter| **letter != ' ');
                let begins_a_value = before.is_none_or(|before| "(,=[{>+&".contains(*before));
                if is_one_letter {
                    (format!("'{inside}'"), end + 1)
                } else if begins_a_value {
                    is_another = true;
                    (format!("\"{}\"", inside.replace('"', "\\\"")), end + 1)
                } else {
                    return None;
                }
            }
            other => (other.to_string(), at + 1),
        };
        anew.push_str(&put);
        at = next;
    }
    is_another
        .then(|| {
            one(
                line,
                words::TWO_MARKS,
                anew,
                "The text stands between double marks now.",
            )
        })
        .flatten()
}

fn on_many_lines(help: Help, lines: Vec<(usize, String)>, says: &'static str) -> Option<Anew> {
    (!lines.is_empty()).then(|| Anew {
        help,
        lines,
        added: Vec::new(),
        says,
    })
}

/// How a sign of paper is written with the keys. The degree has none: it is a unit.
fn on_the_keys(sign: &str) -> Option<String> {
    const ON_PAPER: [(&str, &str); 22] = [
        ("×", "*"),
        ("·", "*"),
        ("∙", "*"),
        ("∗", "*"),
        ("÷", "/"),
        ("∕", "/"),
        ("⁄", "/"),
        ("≤", "<="),
        ("≥", ">="),
        ("≠", "!="),
        ("≡", "=="),
        ("−", "-"),
        ("–", "-"),
        ("—", "-"),
        ("‐", "-"),
        ("‑", "-"),
        ("…", ".."),
        ("→", "->"),
        ("⇒", "=>"),
        ("¬", "!"),
        ("∧", "&&"),
        ("∨", "||"),
    ];
    if let Some((_, keys)) = ON_PAPER.iter().find(|(paper, _)| *paper == sign) {
        return Some(keys.to_string());
    }
    // Keyboards for Chinese and Japanese write these signs as wide as their letters.
    let number = u32::from(sign.chars().next()?);
    let is_wide = (0xff01..=0xff5e).contains(&number);
    is_wide
        .then(|| char::from_u32(number - 0xfee0))
        .flatten()
        .map(String::from)
}

// --------------------------------------------------------------------------------- single words

/// `If count > 5 {`, `LET x = 5;`.
pub(super) fn small_letters(line: &Written) -> Option<Anew> {
    let is_written_large = |at: &usize| {
        let word = line.word(*at);
        let small = word.to_lowercase();
        let is_one_of_rust = line.is(*at, Is::Word) && small != word && pieces::RUST.contains(&small.as_str());
        let is_asked_of_something = at
            .checked_sub(1)
            .is_some_and(|before| matches!(line.word(before), "." | "::"));
        // `Fn(i32) -> i32` is the skill of a function, and is written so.
        let is_a_skill = word == "Fn" && *at != line.head();
        let is_a_name = line.sheet.known.makes(word) || is_asked_of_something || line.word(at + 1) == "::";
        is_one_of_rust && !is_a_skill && !is_a_name
    };
    let puts = (0..line.count()).filter(is_written_large);
    let puts = puts
        .map(|at| line.put(at, at + 1, line.word(at).to_lowercase()))
        .collect();
    several(line, words::SMALL_LETTERS, puts, "Rust's own words are written small.")
}

/// `let let count = 5;`. Between brackets, a name that stands there twice is two values that lack
/// a comma: `println!("{} {}", count count);`.
pub(super) fn twice(line: &Written) -> Option<Anew> {
    let is_the_same = |at: &usize| line.is(*at, Is::Word) && line.word(*at) == line.word(at - 1);
    let is_no_value = |at: &usize| line.is_a_word_of_rust(*at) || !line.is_between_brackets(*at);
    let too_many = (1..line.count()).filter(is_the_same).filter(is_no_value);
    let puts = too_many.map(|at| line.out(at, at + 1)).collect();
    several(line, words::TWICE, puts, "The word stands there once now.")
}

/// The most words a name is put together from.
const WORDS_OF_A_NAME: usize = 4;

/// `wait ms(500);`, `board.led.turn on();`: two words that are one name of the sketch or the kit.
pub(super) fn name_in_two(line: &Written) -> Option<Anew> {
    in_one_name(
        line,
        "",
        words::SPACE_IN_NAME,
        "The words of a name are joined with `_`.",
    )
}

/// `wait-ms(500);`: Rust reads a sum in it.
pub(super) fn name_with_dashes(line: &Written) -> Option<Anew> {
    in_one_name(
        line,
        "-",
        words::DASH_IN_NAME,
        "The words of a name are joined with `_`.",
    )
}

/// Words that make a known name when they are joined. `between` is what stands between them.
fn in_one_name(line: &Written, between: &str, help: Help, says: &'static str) -> Option<Anew> {
    let sheet = line.sheet;
    let is_known = |name: &str| {
        !kit_guide::named(name).is_empty() || sheet.known.makes(name) || sheet.function_line(name).is_some()
    };
    let far = if between.is_empty() { 1 } else { 2 };
    let mut puts = Vec::new();
    let mut at = 0;
    while at < line.count() {
        let joined = (2..=WORDS_OF_A_NAME).rev().find_map(|long| {
            let places: Vec<usize> = (0..long).map(|word| at + word * far).collect();
            let are_words = places.iter().all(|place| line.is(*place, Is::Word)) && !line.is_a_word_of_rust(at);
            let are_joined = far == 1 || places[1..].iter().all(|place| line.word(place - 1) == between);
            let name = places
                .iter()
                .map(|place| line.word(*place))
                .collect::<Vec<_>>()
                .join("_");
            (are_words && are_joined && is_known(&name)).then(|| (places[long - 1] + 1, name))
        });
        match joined {
            Some((behind, name)) => {
                puts.push(line.put(at, behind, name));
                at = behind;
            }
            None => at += 1,
        }
    }
    several(line, help, puts, says)
}
