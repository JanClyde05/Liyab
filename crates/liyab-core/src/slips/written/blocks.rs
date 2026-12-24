//! The lines that open a block: `if`, `while`, `for`, `loop` and `fn`.

use super::*;

/// Words that open a block, in Rust or elsewhere.
const HEADS: [&str; 20] = [
    "if", "elif", "elsif", "elseif", "else_if", "else", "while", "for", "foreach", "loop", "fn", "def", "func", "fun",
    "function", "match", "unless", "until", "repeat", "forever",
];

/// `else if` in one word, as it is elsewhere.
const ELSE_IN_ONE: [&str; 4] = ["elif", "elsif", "elseif", "else_if"];

/// Words between a question and what is to be done.
const THEN: [&str; 3] = ["then", "do", "begin"];

/// Words that end a block where no brace does.
const ENDS: [&str; 10] = [
    "end", "endif", "fi", "done", "od", "endwhile", "endfor", "wend", "next", "esac",
];

/// Words that begin a function.
const FUNCTIONS: [&str; 8] = ["fn", "func", "fun", "function", "def", "procedure", "proc", "sub"];

// ----------------------------------------------------------------------------- what they all ask for

/// How far a line is set in. A tab counts four.
fn margin_of(bare: &str) -> usize {
    let room = bare.chars().take_while(|letter| letter.is_whitespace());
    room.map(|letter| if letter == '\t' { 4 } else { 1 }).sum()
}

/// Whether this stands where Rust has its brace: a colon, or `then`.
fn is_a_mark(word: &str) -> bool {
    word == ":" || THEN.iter().any(|then| then.eq_ignore_ascii_case(word))
}

/// Where a question ends: at its brace, or at what stands for it.
fn question_ends(line: &Written, from: usize) -> usize {
    line.find(from, line.count(), |word| word == "{" || is_a_mark(word))
        .unwrap_or(line.count())
}

/// A question as it stands, without the round brackets around all of it.
fn question(line: &Written, from: usize, behind: usize) -> String {
    match line.is_in_brackets(from, behind) && from + 2 < behind {
        true => line.raw(from + 1, behind - 1),
        false => line.raw(from, behind),
    }
}

/// Where the question begins behind an `if` or an `else if`.
fn asked_from(line: &Written, head: usize) -> usize {
    match line.is_one_of(head, &["else"]) && line.is_one_of(head + 1, &["if"]) {
        true => head + 2,
        false => head + 1,
    }
}

/// The code of a line written as these parts, with one space between them.
fn anew(line: &Written, parts: &[&str]) -> String {
    let there: Vec<&str> = parts.iter().copied().filter(|part| !part.is_empty()).collect();
    line.with(vec![(line.column(0), line.column(line.count()), there.join(" "))])
}

/// The words for what stands in the place of the brace.
fn words_for(line: &Written, mark: usize) -> Help {
    let asked = question(line, asked_from(line, line.head()).min(mark), mark);
    let never_ends = line.is_one_of(line.head(), &["while"]) && matches!(asked.as_str(), "True" | "true" | "1");
    match line.word(mark) {
        _ if never_ends => words::NEVER_ENDS,
        "" => elsewhere::BRACES,
        ":" => elsewhere::COLON,
        _ => words::NO_THEN,
    }
}

/// Whether a line begins a block and no brace opens it.
pub(super) fn begins_without_a_brace(slip: &Slip, line: usize) -> bool {
    Written::of(slip, &slip.sheet, line).is_some_and(|line| lacks_its_brace(&line))
}

/// The same for a line that is read already. Beside those that begin with the word, it is the
/// `else` at the end of a `let`, and a `match` whose value is kept.
fn lacks_its_brace(line: &Written) -> bool {
    let last = line.count() - 1;
    let ends_with_else = |at: usize| line.is_one_of(at, &["else"]);
    let is_a_match = line.find(0, line.count(), |word| word == "match").is_some();
    // A case of a `match` whose lines stand below it.
    let next = next_code(line.sheet, line.line).map_or("", |next| line.sheet.bare(next));
    let is_a_case = line.word(last) == "=>" && margin_of(next) > margin_of(line.sheet.bare(line.line));
    let begins_one = line.is_one_of(line.head(), &HEADS)
        || ends_with_else(last)
        || last > 0 && line.word(last) == ":" && ends_with_else(last - 1)
        || is_a_match
        || is_a_case;
    begins_one && line.word(last) != "{" && line.opens() == line.count() && !line.a_brace_follows()
}

/// `match count` and `let Some(far) = sonar.distance_cm() else:`. The block ends with its brace
/// further down, and only the one that opens it is missing.
pub(super) fn brace_left_out(line: &Written) -> Option<Anew> {
    let last = line.count() - 1;
    let has_a_colon = line.word(last) == ":";
    // `fn main() -> !` ends with a sign that is a type.
    let is_a_function = line.is_one_of(line.head(), &FUNCTIONS);
    let may_end_there =
        line.ends_a_value(last) || line.is_one_of(last, &["else", "loop"]) || line.word(last) == "=>" || is_a_function;
    let has_one = (0..line.count()).any(|at| line.word(at) == "{");
    if has_one || !lacks_its_brace(line) || !has_a_colon && !may_end_there {
        return None;
    }
    let put = match has_a_colon {
        true if line.stands_apart(last) => line.put(last, last + 1, "{"),
        true => line.put(last, last + 1, " {"),
        false => line.behind(last, " {"),
    };
    let help = if has_a_colon {
        elsewhere::COLON
    } else {
        words::BRACE_OPENS
    };
    several(
        line,
        help,
        vec![put],
        "The brace that opens the block stands there now.",
    )
}

/// `void loop() {` and `fn loop() {` inside `main`: here it is one word that repeats what stands
/// between its braces.
pub(super) fn loop_by_itself(line: &Written) -> Option<Anew> {
    let head = line.head();
    let from_c = line.is_one_of(head, &["void", "fn", "def"]);
    let at = head + usize::from(from_c);
    let is_it = line.word(at) == "loop" && line.word(at + 1) == "(" && line.word(at + 2) == ")";
    if !is_it || line.stands_in().is_none() {
        return None;
    }
    let put = line.put(head, at + 3, "loop");
    several(
        line,
        words::LOOP_IS_ONE_WORD,
        vec![put],
        "The word alone begins what is repeated.",
    )
}

// ------------------------------------------------------------------------ blocks held by their margin

/// Where the first line of a block ends that is held by its margin alone: at a colon or a `then`,
/// or behind its last piece.
fn margin_mark(line: &Written) -> Option<usize> {
    const ASK: [&str; 13] = [
        "if", "elif", "elsif", "elseif", "else_if", "else", "while", "for", "loop", "until", "unless", "repeat",
        "forever",
    ];
    let head = line.head();
    let next = line.sheet.bare(next_code(line.sheet, line.line)?);
    let is_deeper = margin_of(next) > margin_of(line.sheet.bare(line.line));
    let begins_a_line = next
        .trim_start()
        .starts_with(|letter: char| letter.is_alphanumeric() || letter == '_');
    if !line.is_one_of(head, &HEADS) || line.opens() < line.count() || !is_deeper || !begins_a_line {
        return None;
    }
    let last = line.count() - 1;
    if last > head && is_a_mark(line.word(last)) {
        return Some(last);
    }
    let is_whole = last == head || line.ends_a_value(last);
    (line.is_one_of(head, &ASK) && is_whole).then_some(line.count())
}

/// The first line of a block with its brace. With `closes`, the brace that ends the block above
/// comes with it.
fn with_a_brace(line: &Written, mark: usize, closes: bool) -> String {
    let head = line.head();
    let from = asked_from(line, head).min(mark);
    let asked = question(line, from, mark);
    let code = match asked.is_empty() {
        true => format!("{} {{", line.raw(head, from)),
        false => format!("{} {asked} {{", line.raw(head, from)),
    };
    let in_rust = elsewhere::read(&code, line.sheet.known, line.line).and_then(|said| said.line);
    let code = in_rust.filter(|code| code.ends_with('{')).unwrap_or(code);
    let before = match (closes, head) {
        (true, _) => "} ".to_string(),
        (false, 0) => String::new(),
        (false, _) => format!("{} ", line.raw(0, head)),
    };
    format!("{}{before}{}{}", line.set_in(), code.trim_start(), line.remark())
        .trim_end()
        .to_string()
}

/// A block that is held by its margin.
struct Block {
    margin: usize,
    set_in: String,
    /// Whether its last line is what a function gives back.
    gives_back: bool,
}

impl Block {
    fn of(line: &Written) -> Block {
        let is_a_function = line.is_one_of(line.head(), &FUNCTIONS);
        Block {
            margin: margin_of(line.sheet.bare(line.line)),
            set_in: line.set_in(),
            gives_back: is_a_function && line.find(0, line.count(), |word| word == "->").is_some(),
        }
    }

    fn end(&self) -> String {
        format!("{}}}", self.set_in)
    }
}

/// `end`, `endif;`, `end while`.
fn is_an_end(line: &Written) -> bool {
    let rest = line.raw(1, line.count());
    let of_what = rest.trim_end_matches(';').trim_end();
    line.is_one_of(0, &ENDS) && matches!(of_what, "" | "if" | "while" | "for" | "loop" | "repeat" | "function")
}

/// Whether a line in a block does something and lacks the semicolon.
pub(super) fn lacks_a_semicolon(line: &Written) -> bool {
    let last = line.count() - 1;
    let is_whole = match line.word(last) {
        "}" => false,
        "break" | "continue" | "return" => true,
        _ => line.ends_a_value(last),
    };
    let mut depth = 0i32;
    for at in 0..line.count() {
        match line.word(at) {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            "=>" => return false,
            _ => {}
        }
        if depth < 0 {
            return false;
        }
    }
    let goes_on = next_code(line.sheet, line.line).is_some_and(|next| {
        let first = line.sheet.bare(next).trim_start().chars().next().unwrap_or(' ');
        ".+/%|=<>,)]?:".contains(first)
    });
    let stands_in_a_list = line.stands_in().is_some_and(|(number, column)| {
        let bracket = line.sheet.bare(number).chars().nth(column - 1);
        bracket != Some('{')
    });
    is_whole && depth == 0 && !goes_on && !stands_in_a_list
}

/// The braces for a block that is held by its margin. With `deep`, for every such block inside it
/// too.
fn by_the_margin(first: &Written, deep: bool) -> Option<Anew> {
    let mark = margin_mark(first)?;
    let sheet = first.sheet;
    let mut lines = vec![(first.line, with_a_brace(first, mark, false))];
    let mut added = Vec::new();
    let mut open = vec![Block::of(first)];
    let mut last = first.line;
    while let Some(number) = next_code(sheet, last) {
        let line = Written::of(first.slip, sheet, number)?;
        let margin = margin_of(sheet.bare(number));
        let has_its_brace = line.word(0) == "}";
        let goes_on = line.is_one_of(line.head(), &["else"]) || line.is_one_of(line.head(), &ELSE_IN_ONE);
        let mut is_done = false;
        while let Some(block) = open.pop() {
            if margin > block.margin {
                open.push(block);
                break;
            }
            let is_its_margin = margin == block.margin;
            if is_its_margin && (has_its_brace || goes_on) {
                match margin_mark(&line).filter(|_| goes_on) {
                    Some(mark) => {
                        lines.push((number, with_a_brace(&line, mark, !has_its_brace)));
                        open.push(Block::of(&line));
                    }
                    None if !has_its_brace => {
                        lines.push((number, format!("{} {}", block.end(), line.whole().trim())));
                    }
                    None => {}
                }
                is_done = true;
                break;
            }
            if is_its_margin && is_an_end(&line) {
                lines.push((number, block.end()));
                is_done = true;
                break;
            }
            added.push((last + 1, block.end()));
        }
        let Some(block) = open.last() else {
            break;
        };
        if !is_done {
            let below = next_code(sheet, number);
            let is_its_last = below.is_none_or(|below| margin_of(sheet.bare(below)) <= block.margin);
            if let Some(mark) = margin_mark(&line).filter(|_| deep) {
                lines.push((number, with_a_brace(&line, mark, false)));
                open.push(Block::of(&line));
            } else if line.word(0) == "pass" && line.count() <= 2 {
                lines.push((number, String::new()));
            } else if lacks_a_semicolon(&line) && !(block.gives_back && is_its_last) {
                lines.push((number, line.with(vec![line.behind(line.count() - 1, ";")])));
            }
        }
        last = number;
    }
    added.extend(open.iter().rev().map(|block| (last + 1, block.end())));
    Some(Anew {
        help: words_for(first, mark),
        lines,
        added,
        says: "The braces say where the block begins and where it ends.",
    })
}

pub(super) fn all_held_by_the_margin(line: &Written) -> Option<Anew> {
    by_the_margin(line, true)
}

pub(super) fn held_by_the_margin(line: &Written) -> Option<Anew> {
    by_the_margin(line, false)
}

// ----------------------------------------------------------------------------- `if` and `else`

/// `if count > 5 then {`, `while count > 5: {`, `if count > 5 then board.led.on();`.
pub(super) fn no_then(line: &Written) -> Option<Anew> {
    let head = line.head();
    if !line.is_one_of(head, &HEADS) {
        return None;
    }
    let from = asked_from(line, head);
    let mark = line.find(from, line.count(), is_a_mark)?;
    let help = words_for(line, mark);
    let before = line.raw(0, from);
    let asked = question(line, from, mark);
    let next = mark + 1;
    let has_a_brace = line.word(next) == "{";
    if has_a_brace || next == line.count() && line.a_brace_follows() {
        let rest = line.raw(next, line.count());
        return one(
            line,
            help,
            anew(line, &[&before, &asked, &rest]),
            "The brace stands right behind the question.",
        );
    }
    let done = in_one_line(line, next)?;
    one(
        line,
        help,
        anew(line, &[&before, &asked, &done]),
        "What is to be done stands in braces.",
    )
}

/// What is to be done, when all of it stands behind the question: `led.on(); else led.off(); end`.
fn in_one_line(line: &Written, from: usize) -> Option<String> {
    let mut behind = line.count();
    if line.word(behind - 1) == ";" && line.is_one_of(behind - 2, &ENDS) {
        behind -= 1;
    }
    if line.is_one_of(behind - 2, &["end"]) && line.is_a_word_of_rust(behind - 1) {
        behind -= 1;
    }
    if behind > from + 1 && line.is_one_of(behind - 1, &ENDS) {
        behind -= 1;
    }
    let other = line.find(from, behind, |word| word.eq_ignore_ascii_case("else"));
    let first = line.statement(from, other.unwrap_or(behind))?;
    let Some(other) = other else {
        return Some(format!("{{ {first} }}"));
    };
    let next = other + 1 + usize::from(is_a_mark(line.word(other + 1)));
    if line.is_a_word_of_rust(next) {
        return None;
    }
    let second = line.statement(next, behind)?;
    Some(format!("{{ {first} }} else {{ {second} }}"))
}

/// `while count > 5; {`.
pub(super) fn semicolon_before_brace(line: &Written) -> Option<Anew> {
    let head = line.head();
    if !line.is_one_of(head, &HEADS) {
        return None;
    }
    let at = line.find(head + 1, line.count(), |word| word == ";")?;
    let says = "The semicolon before the brace is out.";
    if line.word(at + 1) == "{" {
        return several(
            line,
            words::SEMICOLON_BEFORE_BRACE,
            vec![line.gap(at - 1, at + 1, " ")],
            says,
        );
    }
    let is_the_last = at + 1 == line.count() && line.a_brace_follows();
    is_the_last.then(|| several(line, words::SEMICOLON_BEFORE_BRACE, vec![line.out(at, at + 1)], says))?
}

/// `elseif count > 5 {`, `else count > 5 {`, `else if {`.
pub(super) fn else_if(line: &Written) -> Option<Anew> {
    let head = line.head();
    let before = line.raw(0, head);
    let ends = question_ends(line, head + 1);
    let asked = question(line, head + 1, ends);
    let rest = line.raw(ends, line.count());
    let with_a_question = anew(line, &[&before, "else if", &asked, &rest]);
    if line.is_one_of(head, &ELSE_IN_ONE) && !asked.is_empty() {
        let help = match line.is_one_of(head, &["elif"]) {
            true => elsewhere::ELIF,
            false => words::TWO_WORDS,
        };
        return one(line, help, with_a_question, "Two words: `else` and `if`.");
    }
    if line.is_one_of(head, &["if"]) && line.word(head + 1) == "{" {
        return only_words(words::IF_WITHOUT_QUESTION);
    }
    if !line.is_one_of(head, &["else"]) {
        return None;
    }
    if line.is_one_of(head + 1, &["if"]) && line.word(head + 2) == "{" {
        let rest = line.raw(head + 2, line.count());
        let anew = anew(line, &[&before, "else", &rest]);
        return one(
            line,
            words::IF_WITHOUT_QUESTION,
            anew,
            "`else` alone takes all that is left over.",
        );
    }
    let is_a_question = !asked.is_empty() && line.word(ends) == "{" && !line.is_a_word_of_rust(head + 1);
    is_a_question.then(|| {
        one(
            line,
            words::ELSE_IF,
            with_a_question,
            "With a question it is `else if`.",
        )
    })?
}

// ------------------------------------------------------------------------- `until` and `unless`

/// `until count > 5 {`, `unless button.is_pressed() {`.
pub(super) fn the_other_way_round(line: &Written) -> Option<Anew> {
    let head = line.head();
    let goes_round = line.is_one_of(head, &["loop", "repeat", "do", "while"]) && line.is_one_of(head + 1, &["until"]);
    let (from, word) = if goes_round {
        (head + 2, "while")
    } else if line.is_one_of(head, &["until"]) {
        (head + 1, "while")
    } else if line.is_one_of(head, &["unless"]) {
        (head + 1, "if")
    } else {
        return None;
    };
    let ends = question_ends(line, from);
    if ends <= from {
        return None;
    }
    let asked = turned(line, &question(line, from, ends));
    let code = anew(line, &[&line.raw(0, head), word, &asked, &line.raw(ends, line.count())]);
    one(line, words::UNTIL, code, "The question is turned round.")
}

/// The opposite of a question.
fn turned(line: &Written, asked: &str) -> String {
    let in_signs = line
        .alone(asked)
        .map(|words| words.with(asked::signs_for_words(&words, 0, words.count()).puts));
    let asked = in_signs.unwrap_or_else(|| asked.to_string());
    let as_it_is = format!("!({asked})");
    let Some(alone) = line.alone(&asked) else {
        return as_it_is;
    };
    let count = alone.count();
    if alone.find(0, count, |word| matches!(word, "&&" | "||")).is_some() {
        return as_it_is;
    }
    let sign = alone.find(0, count, |word| asked::opposite(word).is_some());
    let turned = sign.and_then(|at| Some(alone.put(at, at + 1, asked::opposite(alone.word(at))?)));
    if let Some(put) = turned {
        return alone.with(vec![put]);
    }
    if alone.word(0) == "!" {
        return question(&alone, 1, count);
    }
    match sketch::is_one_piece(&asked) {
        true => format!("!{asked}"),
        false => as_it_is,
    }
}

// ----------------------------------------------------------------------------- again and again

/// Whether a name of the sketch stands for a list.
fn is_a_list(line: &Written, name: &str) -> bool {
    line.sheet.made(name, line.line).is_some_and(|made| {
        let begins = |words: &str| words.trim_start_matches('&').starts_with('[');
        begins(&made.value) || made.kind.as_ref().is_some_and(|(kind, _)| begins(kind))
    })
}

/// A name for the rounds that the sketch does not have yet.
fn a_new_name(line: &Written) -> &'static str {
    ["i", "round", "turn"]
        .into_iter()
        .find(|name| !line.has_name(name))
        .unwrap_or("number")
}

/// `repeat 3 times {`, `forever {`, `while {`, `for 5 {`, `for 0..5 {`.
pub(super) fn so_many_times(line: &Written) -> Option<Anew> {
    const LOOPS: [&str; 7] = ["repeat", "while", "for", "loop", "do", "forever", "always"];
    const ENDLESSLY: [&str; 5] = ["forever", "always", "endless", "endlessly", "ever"];
    let head = line.head();
    let has_a_word = line.is_one_of(head, &LOOPS);
    let begins = head + usize::from(has_a_word);
    let ends = question_ends(line, begins);
    let before = line.raw(0, head);
    let rest = line.raw(ends, line.count());
    let has_empty_brackets = ends == begins + 2 && line.word(begins) == "(";
    let says_forever = ends == begins + 1 && line.is_one_of(begins, &ENDLESSLY);
    let is_plain = line.is_one_of(head, &["do"]) || line.is_one_of(head, &["loop"]) && ends == begins;
    if has_a_word && !is_plain && !rest.is_empty() && (ends == begins || has_empty_brackets || says_forever) {
        let code = anew(line, &[&before, "loop", &rest]);
        return one(
            line,
            elsewhere::ENDLESS,
            code,
            "`loop` goes round until the power goes.",
        );
    }
    let (mut from, mut behind) = (begins, ends);
    if line.is_in_brackets(from, behind) {
        from += 1;
        behind -= 1;
    }
    let has_times = behind > from + 1 && line.is_one_of(behind - 1, &["times", "time", "x"]);
    behind -= usize::from(has_times);
    if line.is_in_brackets(from, behind) {
        from += 1;
        behind -= 1;
    }
    if from >= behind || !line.begins_a_value(from) || !line.ends_a_value(behind - 1) {
        return None;
    }
    let value = line.raw(from, behind);
    let is_single = behind == from + 1;
    if line.is_one_of(head, &["for"]) && is_the_beginning_of_a_list(line, from, is_single) {
        let code = anew(line, &[&before, "for value in", &value, &rest]);
        return one(
            line,
            words::FOR_IN,
            code,
            "`value` holds one part of the list after the other.",
        );
    }
    let is_a_row = line.find(from, behind, |word| matches!(word, ".." | "..=")).is_some();
    let has_a_link = line.find(from, behind, |word| word == "in").is_some();
    if line.is_one_of(head, &["for"]) && is_a_row && !has_a_link && line.is(from, Is::Number) {
        let code = anew(line, &[&before, "for", a_new_name(line), "in", &value, &rest]);
        return one(line, words::FOR_IN, code, "The name holds the number of the round.");
    }
    let is_a_number = is_single && (line.is(from, Is::Number) || line.has_name(line.word(from)));
    let counts = line.is_one_of(head, &["repeat", "loop", "for", "do"]) && is_a_number;
    let goes_on_well = ends < line.count() || line.a_brace_follows();
    (goes_on_well && (has_times || counts)).then(|| {
        let row = format!("for _ in 0..{value}");
        one(
            line,
            words::SO_MANY_TIMES,
            anew(line, &[&before, &row, &rest]),
            "The row `0..` has as many numbers as rounds.",
        )
    })?
}

fn is_the_beginning_of_a_list(line: &Written, from: usize, is_single: bool) -> bool {
    line.word(from) == "[" || is_single && is_a_list(line, line.word(from))
}

// ------------------------------------------------------------------------------- `for`, counted up

/// Words between the name and what it goes through.
const LINKS: [&str; 8] = ["in", "of", "from", "within", "through", "over", "between", "inside"];

/// The name behind a `for`, and what it goes through.
struct Named {
    name: String,
    /// The word or the sign between the two. Empty when there is none.
    link: String,
    /// The first piece of what it goes through, and the one behind it.
    from: usize,
    behind: usize,
    /// Whether something stands with the name that does not belong there.
    has_more: bool,
    is_a_pair: bool,
}

fn named(line: &Written, from: usize, behind: usize) -> Option<Named> {
    const NOT_NEEDED: [&str; 8] = ["each", "every", "all", "let", "mut", "var", "auto", "const"];
    let is_a_link = |at: usize| {
        at < behind && (line.is_one_of(at, &LINKS) || matches!(line.word(at), "=" | ":=" | "<-" | ":" | "=="))
    };
    // `foreach (list as value)`
    if behind == from + 3 && line.word(from + 1) == "as" {
        return Some(Named {
            name: line.word(from + 2).to_string(),
            link: "as".to_string(),
            from,
            behind: from + 1,
            has_more: true,
            is_a_pair: false,
        });
    }
    let mut first = from;
    let is_not_needed = |at: usize| line.is_one_of(at, &NOT_NEEDED) || a_type(line.word(at)).is_some();
    while first + 1 < behind && is_not_needed(first) && !is_a_link(first + 1) {
        first += 1;
    }
    let mut has_more = first > from;
    let mut is_a_pair = false;
    let is_a_name = line.is(first, Is::Word) && !line.is_a_word_of_rust(first);
    let (name, mut at) = if line.word(first) == "(" {
        let close = line.partner(first)?;
        (line.raw(first, close + 1), close + 1)
    } else if line.word(first) == "&" && line.is(first + 1, Is::Word) {
        (line.raw(first, first + 2), first + 2)
    } else if is_a_name && line.word(first + 1) == "," && line.is(first + 2, Is::Word) && is_a_link(first + 3) {
        is_a_pair = true;
        (format!("({}, {})", line.word(first), line.word(first + 2)), first + 3)
    } else if is_a_name && line.word(first + 1) == ":" && is_a_link(first + 3) {
        has_more = true;
        (line.word(first).to_string(), first + 3)
    } else if is_a_name && !is_between(line.word(first + 1), "") && first + 1 < behind {
        (line.word(first).to_string(), first + 1)
    } else {
        (a_new_name(line).to_string(), first)
    };
    let mut link = String::new();
    if is_a_link(at) {
        link = line.word(at).to_ascii_lowercase();
        at += 1;
    }
    let is_not_needed = |at: usize| line.is_one_of(at, &["from", "between", "range", "the"]) || line.word(at) == "=";
    while at + 1 < behind && is_not_needed(at) && line.begins_a_value(at + 1) && line.word(at + 1) != "(" {
        link = line.word(at).to_ascii_lowercase();
        at += 1;
    }
    (at < behind).then_some(Named {
        name,
        link,
        from: at,
        behind,
        has_more,
        is_a_pair,
    })
}

/// Whether a piece stands between two ends: `0 to 5`, `0..5`.
fn is_between(word: &str, link: &str) -> bool {
    const BETWEEN: [&str; 12] = [
        "to", "upto", "up", "down", "downto", "through", "thru", "till", "until", "..", "..=", "...",
    ];
    BETWEEN.iter().any(|between| between.eq_ignore_ascii_case(word))
        || word == "~"
        || word == "and" && link == "between"
}

/// From where to where.
struct Row {
    first: String,
    last: String,
    has_the_last: bool,
    goes_down: bool,
    step: Option<String>,
    /// Whether it was written as in Rust.
    is_rust: bool,
}

impl Row {
    fn whole(&self) -> String {
        let number = |value: &str| value.replace('_', "").parse::<i64>().ok();
        let (first, last) = (&self.first, &self.last);
        let step = self.step.as_deref().map(str::trim);
        let is_a_step_down = step.is_some_and(|step| step.starts_with('-'));
        let is_backwards = number(first)
            .zip(number(last))
            .is_some_and(|(first, last)| first > last);
        let goes_down = self.goes_down || is_a_step_down || is_backwards;
        let row = match (goes_down, self.has_the_last) {
            (false, true) => format!("{first}..={last}"),
            (false, false) => format!("{first}..{last}"),
            (true, true) => format!("({last}..={first}).rev()"),
            (true, false) => match number(last) {
                Some(last) => format!("({}..={first}).rev()", last + 1),
                None => format!("({last} + 1..={first}).rev()"),
            },
        };
        match step
            .map(|step| step.trim_start_matches(['-', '+']))
            .filter(|step| *step != "1")
        {
            None => row,
            Some(step) if goes_down => format!("{row}.step_by({step})"),
            Some(step) => format!("({row}).step_by({step})"),
        }
    }
}

/// Reads `0 to 10 step 2` and the like. Nothing when there are no two ends.
fn row_of(line: &Written, link: &str, from: usize, behind: usize) -> Option<Row> {
    let is_a_step = |word: &str| matches!(word.to_ascii_lowercase().as_str(), "step" | "steps" | "by");
    let mut ends = behind;
    let mut step = None;
    if let Some(at) = line
        .find(from, behind, is_a_step)
        .filter(|at| *at > from && at + 1 < behind)
    {
        let mut value = at + 1;
        while value + 1 < behind && (line.is_one_of(value, &["by", "of"]) || matches!(line.word(value), "=" | ":")) {
            value += 1;
        }
        step = Some(line.raw(value, behind));
        ends = at;
        while ends > from + 1 && (line.word(ends - 1) == "," || line.is_one_of(ends - 1, &["with", "in"])) {
            ends -= 1;
        }
    }
    let is_given_with_equals = matches!(link, "=" | ":=" | "<-" | "==");
    let parts = line.split(from, ends, &[","]);
    let row = |first: String, last: String, has_the_last: bool, step: Option<String>| Row {
        first: if first.is_empty() { "0".to_string() } else { first },
        last,
        has_the_last,
        goes_down: false,
        step,
        is_rust: false,
    };
    let (_, ends) = *parts.first()?;
    if let Some(at) = line.find(from, ends, |word| is_between(word, link)) {
        let word = line.word(at).to_ascii_lowercase();
        let next = line.word(at + 1).to_ascii_lowercase();
        let (long, has_the_last, goes_down) = match (word.as_str(), next.as_str()) {
            ("up", "to") => (2, true, false),
            ("down", "to") => (2, true, true),
            ("up" | "down", _) => return None,
            ("downto", _) => (1, true, true),
            ("..", "=") => (2, true, false),
            ("..", "<") => (2, false, false),
            (".." | "..." | "till" | "until" | "~", _) => (1, false, false),
            _ => (1, true, false),
        };
        let step = step.or_else(|| parts.get(1).map(|(from, behind)| line.raw(*from, *behind)));
        let is_rust = long == 1 && word.starts_with("..") && word != "..." && step.is_none();
        let last = line.raw(at + long, ends);
        return (!last.is_empty() && parts.len() <= 2).then(|| Row {
            goes_down,
            is_rust,
            ..row(line.raw(from, at), last, has_the_last, step)
        });
    }
    match parts[..] {
        [(first, first_ends), (last, last_ends)] => Some(row(
            line.raw(first, first_ends),
            line.raw(last, last_ends),
            is_given_with_equals,
            step,
        )),
        [(first, first_ends), (last, last_ends), (by, by_ends)] if is_given_with_equals => {
            let by = Some(line.raw(by, by_ends));
            Some(row(line.raw(first, first_ends), line.raw(last, last_ends), true, by))
        }
        [(first, first_ends)] => {
            let is_a_number = |at: usize| line.is(at, Is::Number);
            let has_a_minus = first_ends == first + 3 && line.word(first + 1) == "-";
            if has_a_minus && is_a_number(first) && is_a_number(first + 2) {
                return Some(row(
                    line.raw(first, first + 1),
                    line.raw(first + 2, first_ends),
                    false,
                    step,
                ));
            }
            let colon = line.find(first, first_ends, |word| word == ":")?;
            Some(row(
                line.raw(first, colon),
                line.raw(colon + 1, first_ends),
                is_given_with_equals,
                step,
            ))
        }
        _ => None,
    }
}

/// `for i in 0 to 5 {`, `for (i = 0 to 5) {`, `for each value in list {`, `for i, value in list {`.
pub(super) fn counted_up(line: &Written) -> Option<Anew> {
    let head = line.head();
    if !line.is_one_of(head, &["for", "foreach"]) {
        return None;
    }
    let brace = line.opens();
    let mut behind = brace;
    while behind > head + 1 && (is_a_mark(line.word(behind - 1)) || line.is_one_of(behind - 1, &["loop"])) {
        behind -= 1;
    }
    let has_a_mark = behind < brace;
    let mark = behind;
    // Without a brace the mark says where the question ends, and another rule needs it.
    let rest = match brace < line.count() {
        true => line.raw(brace, line.count()),
        false => line.raw(behind, line.count()),
    };
    let mut from = head + 1;
    let is_held = line.is_in_brackets(from, behind);
    if is_held {
        from += 1;
        behind -= 1;
    }
    let is_another_way =
        |at: usize| matches!(line.word(at), ";" | "{") || line.word(at) == "range" && line.word(at + 1) == "(";
    if from >= behind || (from..behind).any(is_another_way) {
        return None;
    }
    let named = named(line, from, behind)?;
    let (mut from, mut behind) = (named.from, named.behind);
    if line.is_in_brackets(from, behind) && line.split(from + 1, behind - 1, &[","]).len() == 1 {
        from += 1;
        behind -= 1;
    }
    let row = row_of(line, &named.link, from, behind);
    let value = line.raw(from, behind);
    let (goes_through, is_rust) = match &row {
        Some(row) => (row.whole(), row.is_rust),
        None if named.is_a_pair => {
            let is_enumerated = line.word(from) == "enumerate" && line.partner(from + 1) == Some(behind - 1);
            let list = if is_enumerated {
                line.raw(from + 2, behind - 1)
            } else {
                value
            };
            (format!("{list}.iter().enumerate()"), true)
        }
        None if line.split(from, behind, &[","]).len() > 2 => (format!("[{value}]"), false),
        None if behind == from + 1 && line.is(from, Is::Number) => (format!("0..{value}"), false),
        None => (value, true),
    };
    let (help, says) = if named.is_a_pair {
        (
            words::PAIR_OF_NAMES,
            "The first name counts along, the second holds the value.",
        )
    } else if !is_rust {
        (words::COUNTED_UP, "The two dots stand for all the numbers in between.")
    } else if named.has_more || !line.is_one_of(head, &["for"]) {
        (words::FOR_MAKES_ITS_NAME, "The name alone stands behind `for`.")
    } else if is_held {
        (words::NO_ROUND_BRACKETS, "No round brackets around it.")
    } else if named.link != "in" {
        (words::FOR_IN, "Between the name and the row stands `in`.")
    } else if has_a_mark {
        (words_for(line, mark), "The brace stands right behind it.")
    } else {
        return None;
    };
    let code = anew(
        line,
        &[&line.raw(0, head), "for", &named.name, "in", &goes_through, &rest],
    );
    one(line, help, code, says)
}

/// `for i in 0-5 {`: Rust reads a sum in it, and goes through no number.
pub(super) fn counted_with_a_minus(line: &Written) -> Option<Anew> {
    let is_between_numbers =
        |at: usize| line.word(at) == "-" && line.is(at - 1, Is::Number) && line.is(at + 1, Is::Number);
    (1..line.count()).any(is_between_numbers).then(|| counted_up(line))?
}

// ---------------------------------------------------------------------------- the line of a function

/// `fn add(int a, int b): int {`, `function blink {`, `fn blink() -> void {`.
pub(super) fn function_line(line: &Written) -> Option<Anew> {
    let begins = line.head();
    let is_before = |at: &usize| line.is_one_of(*at, &["pub", "const", "async", "unsafe"]);
    let head = begins + (begins..line.count()).take_while(is_before).count();
    if !line.is_one_of(head, &FUNCTIONS) {
        return None;
    }
    let mut name = head + 1;
    let mut kind_before = None;
    if line.is(name, Is::Word) && line.is(name + 1, Is::Word) && !line.is_one_of(name + 1, &THEN) {
        kind_before = match line.is_one_of(name, &["void"]) {
            true => Some(""),
            false => Some(a_type(line.word(name))?),
        };
        name += 1;
    }
    if !line.is(name, Is::Word) || line.word(name + 1) == "<" {
        return None;
    }
    let mut ends = line
        .find(name + 1, line.count(), |word| matches!(word, "{" | ";"))
        .unwrap_or(line.count());
    if line.word(ends) == ";" {
        return None;
    }
    if ends == line.count() && !line.a_brace_follows() {
        // The mark says where the block begins, and another rule needs it.
        ends -= 1;
        if !is_a_mark(line.word(ends)) {
            return None;
        }
    }
    let has_brackets = line.word(name + 1) == "(";
    let (taken, after) = match has_brackets {
        true => {
            let close = line.partner(name + 1)?;
            let parts = line.split(name + 2, close, &[",", ";"]);
            let taken: Option<Vec<String>> = parts
                .iter()
                .map(|(from, behind)| what_is_taken(line, *from, *behind))
                .collect();
            (taken?.join(", "), close + 1)
        }
        false => (String::new(), name + 1),
    };
    let as_it_was = line.raw(name + 2, after.max(name + 3) - 1);
    let is_taken_otherwise = has_brackets && taken != as_it_was;
    let is_lent = taken.contains('&');
    let given = what_is_given(line, after, ends, is_lent);
    let given = match (kind_before, given.as_str()) {
        (Some(kind), "") if !kind.is_empty() => format!("-> {kind}"),
        _ => given,
    };
    let is_new_word = line.word(head) != "fn";
    let is_given_otherwise = given != line.raw(after, ends);
    let help = if is_new_word {
        elsewhere::FUNCTION
    } else if !has_brackets {
        words::NEEDS_BRACKETS
    } else if is_taken_otherwise || kind_before.is_some() {
        words::TYPE_BEHIND
    } else if is_given_otherwise {
        words::ARROW_TO_THE_TYPE
    } else {
        return None;
    };
    let called = format!("{}({taken})", line.word(name));
    let rest = line.raw(ends, line.count());
    let code = anew(line, &[&line.raw(0, head), "fn", &called, &given, &rest]);
    one(
        line,
        help,
        code,
        "The name, what it takes, and behind the arrow what it gives back.",
    )
}

/// What a function takes, with the name first. Nothing when it cannot be told apart.
pub(super) fn what_is_taken(line: &Written, from: usize, behind: usize) -> Option<String> {
    let as_it_is = line.raw(from, behind);
    if (from..behind).any(|at| line.word(at) == "self") {
        return Some(as_it_is);
    }
    if let Some(colon) = line.find(from, behind, |word| word == ":") {
        let name = line.raw(from, colon);
        let is_an_open_list = behind == colon + 4 && line.word(colon + 2) == "[" && line.word(colon + 3) == "]";
        let kind = a_type(line.word(colon + 1));
        return Some(match kind {
            Some(kind) if is_an_open_list => format!("{name}: &[{kind}]"),
            Some(kind) if behind == colon + 2 && kind != line.word(colon + 1) => format!("{name}: {kind}"),
            _ => as_it_is,
        });
    }
    let mut words = Vec::new();
    let (mut is_lent, mut is_a_list, mut is_fixed) = (false, false, false);
    let mut at = from;
    while at < behind {
        match line.word(at) {
            "&" | "*" => is_lent = true,
            "const" => is_fixed = true,
            "[" => {
                is_a_list = true;
                at = line.partner(at)?;
            }
            word if line.is(at, Is::Word) && !line.is_a_word_of_rust(at) => words.push(word),
            _ => return None,
        }
        at += 1;
    }
    let is_unsigned = words.first() == Some(&"unsigned");
    if is_unsigned {
        words.remove(0);
    }
    let (one, two) = match words[..] {
        [_] if !is_unsigned && !is_lent && !is_a_list => return Some(as_it_is),
        [name] if is_unsigned => ("int", name),
        [one, two] => (one, two),
        _ => return None,
    };
    let is_a_type_here = |word: &str| word.starts_with(|letter: char| letter.is_uppercase());
    let (kind, name) = match (a_type(one), a_type(two)) {
        (Some(kind), None) => (kind, two),
        (None, Some(kind)) => (kind, one),
        (None, None) if is_a_type_here(one) && !is_a_type_here(two) => (one, two),
        (None, None) if is_a_type_here(two) && !is_a_type_here(one) => (two, one),
        _ => return None,
    };
    let kind = match (is_unsigned, kind) {
        (true, "i8" | "char") => "u8",
        (true, "i16") => "u16",
        (true, "i32") => "u32",
        (true, "i64") => "u64",
        _ => kind,
    };
    let is_a_text = kind == "&str" || one == "char" && (is_lent || is_a_list);
    let is_a_number = a_type(kind).is_some();
    Some(if is_a_text {
        format!("{name}: &str")
    } else if is_a_list {
        format!("{name}: &[{kind}]")
    } else if is_lent && !(is_fixed && is_a_number) {
        format!("{name}: &mut {kind}")
    } else {
        format!("{name}: {kind}")
    })
}

/// What stands behind the round brackets of a function, with its arrow. Empty when nothing comes
/// back.
fn what_is_given(line: &Written, from: usize, behind: usize, is_lent: bool) -> String {
    let is_an_arrow = |at: usize| {
        matches!(line.word(at), "->" | ":" | "=>" | "-" | ">")
            || line.is_one_of(at, &["returns", "return", "gives", "as"])
    };
    let begins = (from..behind).find(|at| !is_an_arrow(*at)).unwrap_or(behind);
    let kind = line.raw(begins, behind);
    let is_single = behind == begins + 1;
    let gives_nothing = is_single && line.is_one_of(begins, &["void", "none", "nothing", "null", "nil"]);
    if kind.is_empty() || kind == "()" || gives_nothing {
        return String::new();
    }
    let known = is_single.then(|| a_type(&kind)).flatten();
    match known {
        Some("&str") if !is_lent => "-> &'static str".to_string(),
        Some(known) => format!("-> {known}"),
        None => format!("-> {kind}"),
    }
}
