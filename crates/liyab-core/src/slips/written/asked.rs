//! Questions in words and with other signs: `if count is greater than 5 and not done {`,
//! `if button is pressed {`, `while count =< 5 {`.

use super::*;

/// The changes that put signs where words or other signs stand.
pub(super) struct Signs {
    pub puts: Vec<Put>,
    /// The first habit that was met, and one sentence about the change.
    pub said: Option<(Help, &'static str)>,
}

struct Swap {
    puts: Vec<Put>,
    /// The piece to go on with.
    behind: usize,
    /// Whether what stands there now is a value, so that a sign can follow.
    is_a_value: bool,
    said: (Help, &'static str),
}

const COMPARED: (Help, &str) = (words::COMPARED_WITH_SIGNS, "A comparison is written with a sign.");
const JOINED: (Help, &str) = (elsewhere::SIGN_WORDS, "`&&` is and, `||` is or, `!` is not.");
const ONE_PIECE: (Help, &str) = (
    words::SIGN_IN_ONE_PIECE,
    "The sign stands in one piece, with the `=` last.",
);
const EQUAL: (Help, &str) = (words::EQUAL_IS_TWO, "Two signs are enough to compare.");
const BOTH: (Help, &str) = (words::BOTH_SIDES, "Each comparison has both its sides now.");
const TWO: (Help, &str) = (words::TWO_ANDS, "Two signs join two questions.");

const COMPARISONS: [&str; 6] = ["==", "!=", "<=", ">=", "<", ">"];

/// Words that look like names and are no values.
const NO_VALUES: [&str; 12] = [
    "is", "are", "was", "were", "be", "does", "not", "and", "or", "xor", "than", "equal",
];

/// How a thing is asked: its kind, what people say of it, the question, and whether that asks for
/// the opposite.
const STATES: [(&str, &[&str], &str, bool); 7] = [
    (
        "Button",
        &["pressed", "down", "pushed", "held", "on"],
        "is_pressed",
        false,
    ),
    ("Button", &["released", "up", "off"], "is_pressed", true),
    ("Light", &["on", "lit", "high"], "is_on", false),
    ("Light", &["off", "dark", "low"], "is_on", true),
    ("Pin", &["high", "on"], "is_high", false),
    ("Pin", &["low", "off"], "is_low", false),
    ("Every", &["due", "over", "ready"], "is_due", false),
];

/// The sign that asks for the opposite.
pub(super) fn opposite(sign: &str) -> Option<&'static str> {
    Some(match sign {
        "==" => "!=",
        "!=" => "==",
        ">" => "<=",
        "<" => ">=",
        ">=" => "<",
        "<=" => ">",
        _ => return None,
    })
}

fn or_equal(sign: &'static str) -> &'static str {
    match sign {
        ">" => ">=",
        "<" => "<=",
        other => other,
    }
}

pub(super) fn words_for_signs(line: &Written) -> Option<Anew> {
    // `#[cfg(not(test))]` is Rust.
    if line.word(0) == "#" {
        return None;
    }
    let signs = signs_for_words(line, line.head(), line.count());
    let (help, says) = signs.said?;
    // `if count == 5 or 6 {`: behind the new sign the second question still lacks its own side.
    let code = line.with(signs.puts.clone());
    let anew = line.alone(&code).and_then(|line| each_with_its_own_side(&line));
    if let Some((_, both)) = anew.and_then(|anew| anew.lines.into_iter().next()) {
        return one(line, help, both, says);
    }
    several(line, help, signs.puts, says)
}

pub(super) fn signs_for_words(line: &Written, from: usize, behind: usize) -> Signs {
    let mut signs = Signs {
        puts: Vec::new(),
        said: None,
    };
    let mut has_a_value = false;
    let mut at = from;
    while at < behind {
        let swap = match has_a_value {
            true => asked_of_a_thing(line, at)
                .or_else(|| compared(line, at))
                .or_else(|| joined(line, at))
                .or_else(|| reckoned(line, at)),
            false => turned_round(line, at, behind),
        };
        match swap.or_else(|| another_sign(line, at, has_a_value)) {
            Some(swap) => {
                signs.puts.extend(swap.puts);
                signs.said.get_or_insert(swap.said);
                has_a_value = swap.is_a_value;
                at = swap.behind;
            }
            None => {
                has_a_value = line.ends_a_value(at) && !line.is_one_of(at, &NO_VALUES);
                at += 1;
            }
        }
    }
    signs
}

/// Goes on by one piece when it is one of these words.
fn takes(line: &Written, at: &mut usize, words: &[&str]) -> bool {
    let is_it = line.is_one_of(*at, words);
    *at += usize::from(is_it);
    is_it
}

/// `is`, `is not`, `isn't`, `does not`: whether one stands here, and whether it turns the question
/// round.
fn said_of_it(line: &Written, at: &mut usize) -> (bool, bool) {
    let mut has_is = takes(line, at, &["is", "are", "was", "were", "be", "does"]);
    let mut is_turned = false;
    if takes(line, at, &["isnt", "arent", "wasnt", "doesnt"]) {
        (has_is, is_turned) = (true, true);
    } else if line.is_one_of(*at, &["isn", "aren", "wasn", "doesn"]) && line.word(*at + 1) == "'t" {
        *at += 2;
        (has_is, is_turned) = (true, true);
    }
    is_turned ^= takes(line, at, &["not"]);
    (has_is, is_turned)
}

/// Where a chain like `board.button` or `list[0].x` begins that ends with this piece.
fn chain_begins(line: &Written, last: usize) -> usize {
    let mut at = last;
    loop {
        if matches!(line.word(at), ")" | "]") {
            let Some(open) = (0..at).rev().find(|open| line.partner(*open) == Some(at)) else {
                return at;
            };
            if open == 0 || line.stands_apart(open) || !line.ends_a_value(open - 1) {
                return open;
            }
            at = open - 1;
        } else if at >= 2 && matches!(line.word(at - 1), "." | "::") {
            at -= 2;
        } else {
            return at;
        }
    }
}

/// How a thing of this kind is called in the sketch, when these words name one.
fn a_thing(line: &Written, named: &str, kind: &str) -> Option<String> {
    let made = line.sheet.things_of(kind, line.line);
    if made.iter().any(|(name, _)| name == named) {
        return Some(named.to_string());
    }
    let (part, names): (&str, &[&str]) = match kind {
        "Button" => ("button", &things::BUTTONS),
        "Light" => ("led", &things::LIGHTS),
        _ => return None,
    };
    let on_the_board = format!("{}.{part}", line.slip.board()?);
    let small = named.to_ascii_lowercase();
    let is_meant = named == on_the_board || names.contains(&small.as_str()) && !line.sheet.known.makes(named);
    is_meant.then_some(on_the_board)
}

/// `button is pressed`, `led is not on`, `distance is None`.
fn asked_of_a_thing(line: &Written, at: usize) -> Option<Swap> {
    let from = chain_begins(line, at - 1);
    let named = line.raw(from, at);
    let mut next = at;
    let (has_is, is_turned) = said_of_it(line, &mut next);
    let swap = |asked: String, behind: usize| Swap {
        puts: vec![line.put(from, behind, asked)],
        behind,
        is_a_value: true,
        said: (words::ASKED_OF_THE_THING, "First the thing, then the question."),
    };
    if has_is && line.is_one_of(next, &["None", "null", "nil", "nothing"]) {
        let question = if is_turned { "is_some" } else { "is_none" };
        return Some(swap(format!("{named}.{question}()"), next + 1));
    }
    STATES.iter().find_map(|(kind, words, question, is_opposite)| {
        if !line.is_one_of(next, words) {
            return None;
        }
        let thing = a_thing(line, &named, kind)?;
        let mut behind = next + 1;
        takes(line, &mut behind, &["down"]);
        if line.word(behind) == "(" && line.word(behind + 1) == ")" {
            behind += 2;
        }
        let mark = if is_turned != *is_opposite { "!" } else { "" };
        Some(swap(format!("{mark}{thing}.{question}()"), behind))
    })
}

/// A comparison in words, up to its value: `greater than`, `at least`, `equal to`.
fn in_words(line: &Written, at: &mut usize) -> Option<&'static str> {
    const MORE: [&str; 7] = ["greater", "bigger", "higher", "larger", "more", "above", "over"];
    const LESS: [&str; 6] = ["less", "smaller", "lower", "fewer", "below", "under"];
    const SHORT: [(&str, &str); 7] = [
        ("ne", "!="),
        ("gt", ">"),
        ("lt", "<"),
        ("ge", ">="),
        ("le", "<="),
        ("gte", ">="),
        ("lte", "<="),
    ];
    let mut next = *at;
    let sign = if takes(line, &mut next, &["at"]) {
        if takes(line, &mut next, &["least"]) {
            ">="
        } else if takes(line, &mut next, &["most"]) {
            "<="
        } else {
            return None;
        }
    } else if takes(line, &mut next, &["no"]) {
        if takes(line, &mut next, &MORE) {
            "<="
        } else if takes(line, &mut next, &LESS) {
            ">="
        } else {
            return None;
        }
    } else if takes(line, &mut next, &MORE) || takes(line, &mut next, &["exceeds"]) {
        ">"
    } else if takes(line, &mut next, &LESS) {
        "<"
    } else if takes(line, &mut next, &["different", "unequal", "differs"]) {
        "!="
    } else {
        takes(line, &mut next, &["the"]);
        let short = SHORT.iter().find(|(word, _)| line.is_one_of(next, &[*word]));
        match short {
            Some((_, sign)) => {
                next += 1;
                sign
            }
            None if takes(line, &mut next, &["equal", "equals", "same", "eq"]) => "==",
            None => return None,
        }
    };
    takes(line, &mut next, &["than", "then", "to", "as", "with", "from", "of"]);
    *at = next;
    Some(sign)
}

/// `is greater than`, `equals`, `is at least`, `is not`, `is > 5`, `> or equal to`.
fn compared(line: &Written, at: usize) -> Option<Swap> {
    let mut next = at;
    let (has_is, is_turned) = said_of_it(line, &mut next);
    if line.is_one_of(next, &["between"]) {
        return between(line, at, next + 1, is_turned);
    }
    let by_words = in_words(line, &mut next);
    let by_sign = COMPARISONS.iter().find(|sign| **sign == line.word(next)).copied();
    let mut sign = match (by_words, by_sign) {
        (Some(sign), _) => sign,
        (None, Some(sign)) => {
            next += 1;
            sign
        }
        (None, None) if has_is => "==",
        _ => return None,
    };
    let mut behind = next;
    if takes(line, &mut behind, &["or"]) {
        if takes(line, &mut behind, &["equal", "equals"]) {
            takes(line, &mut behind, &["to", "than"]);
            (sign, next) = (or_equal(sign), behind);
        } else if let Some(other) = in_words(line, &mut behind).filter(|_| sign == "==") {
            (sign, next) = (or_equal(other), behind);
        }
    }
    let is_rust = by_words.is_none() && next == at + 1 && !has_is && !is_turned;
    if is_rust || !given::is_a_value(line, next) {
        return None;
    }
    let sign = if is_turned { opposite(sign)? } else { sign };
    Some(Swap {
        puts: vec![line.put_apart(at, next, sign)],
        behind: next,
        is_a_value: false,
        said: COMPARED,
    })
}

/// `count between 5 and 9`.
fn between(line: &Written, at: usize, low: usize, is_turned: bool) -> Option<Swap> {
    let is_one = |at: usize| line.is(at, Is::Number) || line.is(at, Is::Word) && !line.is_a_word_of_rust(at);
    let is_linked = line.is_one_of(low + 1, &["and", "to"]) || line.word(low + 1) == "&&";
    if !is_one(low) || !is_linked || !is_one(low + 2) {
        return None;
    }
    let from = chain_begins(line, at - 1);
    let (named, first, last) = (line.raw(from, at), line.word(low), line.word(low + 2));
    let asked = match is_turned {
        true => format!("({named} < {first} || {named} > {last})"),
        false => format!("{named} >= {first} && {named} <= {last}"),
    };
    Some(Swap {
        puts: vec![line.put(from, low + 3, asked)],
        behind: low + 3,
        is_a_value: true,
        said: (words::TWO_COMPARISONS, "Two comparisons, with a sign between them."),
    })
}

/// `count > 5 and done`. What follows may be a comparison without its left side.
fn joined(line: &Written, at: usize) -> Option<Swap> {
    let sign = match line.word(at).to_ascii_lowercase().as_str() {
        "and" => "&&",
        "or" => "||",
        _ => return None,
    };
    let mut puts = vec![line.put(at, at + 1, sign)];
    let mut behind = at + 1;
    let in_words = in_words(line, &mut behind).filter(|_| given::is_a_value(line, behind));
    if let Some(sign) = in_words {
        puts.push(line.put_apart(at + 1, behind, sign));
    } else if line.begins_a_value(at + 1) || COMPARISONS.contains(&line.word(at + 1)) {
        behind = at + 1;
    } else {
        return None;
    }
    Some(Swap {
        puts,
        behind,
        is_a_value: false,
        said: JOINED,
    })
}

/// `count mod 2`, `count plus 1`, `count divided by 2`.
fn reckoned(line: &Written, at: usize) -> Option<Swap> {
    const SUMS: [(&[&str], &str); 6] = [
        (&["plus"], "+"),
        (&["minus"], "-"),
        (&["times", "multiplied"], "*"),
        (&["div", "divided"], "/"),
        (&["mod", "modulo", "modulus"], "%"),
        (&["xor"], "^"),
    ];
    let (_, sign) = SUMS.iter().find(|(words, _)| line.is_one_of(at, words))?;
    let mut next = at + 1;
    takes(line, &mut next, &["by"]);
    if !given::is_a_value(line, next) {
        return None;
    }
    let said = match *sign {
        "%" => (words::REST_OF_A_DIVISION, "`%` gives the rest of a division."),
        _ => (words::SUMS_WITH_SIGNS, "A sum is written with its signs."),
    };
    Some(Swap {
        puts: vec![line.put_apart(at, next, sign)],
        behind: next,
        is_a_value: false,
        said,
    })
}

/// `not done`, `not count > 5`: Python asks for the opposite of all that follows.
fn turned_round(line: &Written, at: usize, behind: usize) -> Option<Swap> {
    if !line.is_one_of(at, &["not"]) || !line.begins_a_value(at + 1) {
        return None;
    }
    let is_an_end = |word: &str| {
        matches!(word, "&&" | "||" | "{" | ";" | "," | ")" | "]" | "=>")
            || ["and", "or", "then", "do"]
                .iter()
                .any(|end| end.eq_ignore_ascii_case(word))
    };
    let ends = line.find(at + 1, behind, is_an_end).unwrap_or(behind);
    let inside = line.alone(&line.raw(at + 1, ends))?;
    let asked = inside.with(signs_for_words(&inside, 0, inside.count()).puts);
    let put = match sketch::is_one_piece(&asked) {
        true => format!("!{asked}"),
        false => format!("!({asked})"),
    };
    Some(Swap {
        puts: vec![line.put(at, ends, put)],
        behind: ends,
        is_a_value: true,
        said: JOINED,
    })
}

/// Whether a piece stands in a brace that this line opened before it.
fn is_in_a_block(line: &Written, at: usize) -> bool {
    (0..at).any(|open| line.word(open) == "{" && line.partner(open).is_none_or(|close| close > at))
}

/// Whether a comparison may stand here: behind `if` or `while`, or in the value a name gets.
fn is_a_question(line: &Written, at: usize) -> bool {
    const ASKS: [&str; 11] = [
        "if", "else", "elif", "elsif", "elseif", "else_if", "while", "until", "unless", "return", "when",
    ];
    let head = line.head();
    let gets_a_value = line
        .find(head, at, |word| word == "=")
        .is_some_and(|equals| equals + 1 < at);
    (line.is_one_of(head, &ASKS) || gets_a_value) && !is_in_a_block(line, at)
}

/// Whether this is a number's place in the brackets of a call: `println!("{}", count => 5)`.
fn is_handed_over(line: &Written, at: usize) -> bool {
    let is_around = |open: usize| line.word(open) == "(" && line.partner(open).is_some_and(|close| close > at);
    line.is(at + 1, Is::Number) && (0..at).any(is_around) && !is_in_a_block(line, at)
}

/// `if count =! 5 {`. Elsewhere `x =! y` gives `x` the opposite of `y`.
fn is_asked_by_a_block(line: &Written) -> bool {
    let has_let = (0..line.count()).any(|at| line.word(at) == "let");
    line.is_one_of(line.head(), &["if", "while", "else"]) && !has_let
}

/// Signs that are none in Rust, and those with a gap in them.
fn another_sign(line: &Written, at: usize, has_a_value: bool) -> Option<Swap> {
    let word = line.word(at);
    let has_a_gap = has_a_value && line.word(at + 1) == "=" && is_a_question(line, at);
    let is_turned = |other: &str| has_a_value && line.word(at + 1) == other && is_asked_by_a_block(line);
    let (sign, long, said) = match word {
        "=<" => ("<=", 1, ONE_PIECE),
        "===" => ("==", 1, EQUAL),
        "!==" => ("!=", 1, EQUAL),
        "=>" if is_a_question(line, at) || is_handed_over(line, at) => (">=", 1, ONE_PIECE),
        "=!" if has_a_value && is_asked_by_a_block(line) => ("!=", 1, ONE_PIECE),
        "<>" if has_a_value && line.begins_a_value(at + 1) => ("!=", 1, ONE_PIECE),
        "<" if has_a_gap => ("<=", 2, ONE_PIECE),
        ">" if has_a_gap => (">=", 2, ONE_PIECE),
        "=" if has_a_gap => ("==", 2, ONE_PIECE),
        "=" if is_turned(">") => (">=", 2, ONE_PIECE),
        "=" if is_turned("<") => ("<=", 2, ONE_PIECE),
        "!" if has_a_gap => ("!=", 2, ONE_PIECE),
        "&" if has_a_value && joins_comparisons(line, at) => ("&&", 1, TWO),
        "|" if has_a_value && joins_comparisons(line, at) => ("||", 1, TWO),
        _ => return None,
    };
    let behind = at + long;
    Some(Swap {
        puts: vec![line.put_apart(at, behind, sign)],
        behind,
        is_a_value: false,
        said,
    })
}

/// Where the part of a question begins that ends before this piece.
fn part_begins(line: &Written, at: usize) -> usize {
    let mut depth = 0usize;
    for before in (0..at).rev() {
        let word = line.word(before);
        match word {
            ")" | "]" | "}" => depth += 1,
            "(" | "[" | "{" if depth == 0 => return before + 1,
            "(" | "[" | "{" => depth -= 1,
            "&&" | "||" | "&" | "|" | "=" | "," | ";" | "=>" if depth == 0 => return before + 1,
            _ if depth == 0 && line.is_a_word_of_rust(before) => return before + 1,
            _ => {}
        }
    }
    0
}

/// Whether a comparison stands on both sides of a sign.
fn joins_comparisons(line: &Written, sign: usize) -> bool {
    let is_compared =
        |from: usize, behind: usize| line.find(from, behind, |word| COMPARISONS.contains(&word)).is_some();
    let is_an_end = |word: &str| matches!(word, "&&" | "||" | "&" | "|" | "{" | ";" | "," | ")" | "]" | "=>");
    let ends = line.find(sign + 1, line.count(), is_an_end).unwrap_or(line.count());
    is_compared(part_begins(line, sign), sign) && is_compared(sign + 1, ends)
}

/// `count =! 5`, which the parser reads as a new value.
pub(super) fn not_equal_turned_round(line: &Written) -> Option<Anew> {
    let is_it = |at: &usize| line.word(*at) == "=!" && is_asked_by_a_block(line);
    let puts = (1..line.count())
        .filter(is_it)
        .map(|at| line.put_apart(at, at + 1, "!="))
        .collect();
    several(line, ONE_PIECE.0, puts, ONE_PIECE.1)
}

/// `count < 5 || > 9`: the second comparison lacks its left side.
pub(super) fn both_sides(line: &Written) -> Option<Anew> {
    let mut left = String::new();
    let mut puts = Vec::new();
    for at in (1..line.count()).filter(|at| COMPARISONS.contains(&line.word(*at))) {
        match line.word(at - 1) {
            "&&" | "||" if left.is_empty() => return None,
            "&&" | "||" => puts.push(line.behind(at - 1, format!(" {left}"))),
            _ => left = line.raw(part_begins(line, at), at),
        }
    }
    several(line, BOTH.0, puts, BOTH.1)
}

/// `count == 1 || 2`: the second value is compared with nothing.
pub(super) fn each_with_its_own_side(line: &Written) -> Option<Anew> {
    let mut asked = String::new();
    let mut puts = Vec::new();
    for at in 1..line.count() {
        let word = line.word(at);
        if COMPARISONS.contains(&word) {
            asked = line.raw(part_begins(line, at), at + 1);
        } else if matches!(word, "&&" | "||") && !asked.is_empty() {
            let is_a_value = line.is(at + 1, Is::Number) || line.is(at + 1, Is::Text);
            let is_alone = matches!(line.word(at + 2), "" | "&&" | "||" | "{" | ")" | ";" | ",");
            if is_a_value && is_alone {
                puts.push(line.before(at + 1, format!("{asked} ")));
            }
        }
    }
    several(line, BOTH.0, puts, BOTH.1)
}

/// `board.led::off();` and `servo::turn_to(90, 500);`: two colons belong to a kind of thing, and
/// this is a thing.
pub(super) fn dot_not_colons(line: &Written) -> Option<Anew> {
    let begins_small = |at: usize| line.word(at).starts_with(|letter: char| letter.is_lowercase());
    let is_a_thing = |at: usize| {
        let is_part_of_one = at > 0 && line.word(at - 1) == ".";
        line.is(at, Is::Word) && begins_small(at) && (is_part_of_one || line.has_name(line.word(at)))
    };
    let is_asked =
        |at: &usize| line.word(*at) == "::" && is_a_thing(at - 1) && line.is(at + 1, Is::Word) && begins_small(at + 1);
    let puts = (1..line.count()).filter(is_asked);
    let puts = puts.map(|at| line.put(at, at + 1, ".")).collect();
    several(
        line,
        words::DOT_NOT_COLONS,
        puts,
        "A thing that is there is asked with a dot.",
    )
}
