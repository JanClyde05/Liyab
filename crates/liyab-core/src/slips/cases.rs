//! What a `match` asks for: every case by its whole name, and a case for every value there can be.

use super::kinds::{fraction_of, whole_of};
use super::sketch::{arguments, is_a_name, names_in, places_of, plain_type, set_in_of};
use super::*;

/// `1, 2, 3 =>`, `1 or 2 =>`, `else =>`, `match count => {` and `let a, b = 5;`: a case, what opens
/// a `match`, and names side by side, as another language writes them.
pub(super) fn written_otherwise(slip: &Slip) -> Option<Found> {
    let bare = slip.bare();
    let first = bare.chars().take_while(|letter| letter.is_whitespace()).count() + 1;
    let code = bare.trim();
    let is_a_comma = slip.begins("unexpected `,` in pattern");
    if is_a_comma && code.starts_with("let ") {
        let mend = own_if(each_on_its_own_line(slip), "Each name with its own `let`.");
        return say_with_line(slip, words::LET_ONE_NAME, mend);
    }
    if slip.marked() == "=>" && code.ends_with('{') && (code.starts_with("match ") || code.contains("= match ")) {
        let from = cut(&bare, 1, slip.column).trim_end().chars().count() + 1;
        let change = slip.sheet.change(slip.line, from, slip.end_column, "");
        return say_with_line(
            slip,
            words::MATCH_OPENS,
            own(vec![change], "The brace follows the value at once."),
        );
    }
    let case = code.split_once("=>")?.0.trim_end();
    if case == "else" && slip.begins("expected identifier, found keyword `else`") {
        let mend = own(
            vec![slip.at_mark("_")],
            "It takes every value that no case above it named.",
        );
        return say_with_line(slip, words::REST_OF_A_MATCH, mend);
    }
    if slip.begins("unexpected token `||` in pattern") {
        return say_with_line(slip, words::SEVERAL_IN_A_CASE, Mend::Keep);
    }
    let between = match slip.marked().as_str() {
        _ if is_a_comma => ",",
        "or" => " or ",
        _ => return None,
    };
    let to = first + case.chars().count();
    let written = cut(slip.source, first, to);
    let values: Vec<&str> = written
        .split(between)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect();
    let is_sure = values.len() == case.split(between).filter(|value| !value.trim().is_empty()).count();
    let change = is_sure.then(|| slip.sheet.change(slip.line, first, to, values.join(" | ")));
    say_with_line(
        slip,
        words::SEVERAL_IN_A_CASE,
        own_if(change, "The same for each of them."),
    )
}

/// `let a, b = 5;` as one line for each. A call would be made twice, so only a written value is
/// set in twice.
fn each_on_its_own_line(slip: &Slip) -> Option<Change> {
    let line = slip.source.trim().strip_prefix("let ")?.strip_suffix(';')?;
    let (names, value) = line.split_once('=')?;
    let names: Vec<&str> = names.split(',').map(str::trim).collect();
    let values = arguments(value);
    let is_written = |value: &String| {
        let is_a_number = whole_of(value).is_some() || fraction_of(value).is_some();
        is_a_number || value.starts_with('"') || matches!(value.as_str(), "true" | "false")
    };
    let fits = values.len() == names.len() || values.len() == 1 && values.iter().all(is_written);
    if !fits
        || !names
            .iter()
            .all(|name| is_a_name(name.strip_prefix("mut ").unwrap_or(name)))
    {
        return None;
    }
    let set_in = set_in_of(slip.source);
    let one = |(at, name): (usize, &&str)| format!("{set_in}let {name} = {};", values.get(at).unwrap_or(&values[0]));
    let lines: Vec<String> = names.iter().enumerate().map(one).collect();
    Some(slip.sheet.line_anew(slip.line, &lines.join("\n")))
}

/// `On => board.led.on(),` in a `match`: a case that stands alone is a new name, and a new name
/// fits every value. The compiler marks one of them, and the others are the same slip.
pub(super) fn cases_alone(slip: &Slip) -> Option<Found> {
    let case = slip.marked();
    let written = slip
        .fix
        .and_then(|fix| fix.changes.first())
        .map_or("", |change| change.put.as_str());
    let Some(front) = written
        .strip_suffix(case.as_str())
        .filter(|front| front.ends_with("::"))
    else {
        return say(words::CASE_OF_ENUM, Mend::Keep);
    };
    let sheet = &slip.sheet;
    let mut cases = sheet.inside_of("enum", plain_type(slip.name(1))).unwrap_or_default();
    if !cases.contains(&case) {
        cases.push(case);
    }
    let begins = |line: &usize| !places_of(sheet.bare(*line), "match").is_empty();
    let first = (1..=slip.line).rev().find(begins).unwrap_or(slip.line);
    let mut changes = Vec::new();
    for line in first..=sheet.last_of(first).max(slip.line) {
        for name in &cases {
            let bare = sheet.bare(line);
            let alone = places_of(bare, name)
                .into_iter()
                .filter(|column| is_a_case(bare, *column, name.chars().count()));
            changes.extend(alone.map(|column| sheet.change(line, column, column, front)));
        }
    }
    let help = Help {
        try_this: kept_steps(vec![kept(format!(
            "Write `{written}`, with the name of the enum in front."
        ))]),
        ..words::CASE_OF_ENUM
    };
    let is_seen = changes
        .iter()
        .any(|change| (change.line, change.column) == (slip.line, slip.column));
    if !is_seen {
        return say(help, Mend::Keep);
    }
    say(help, own(changes, "Each case with the name of its enum."))
}

/// Whether a name stands alone where a `match` has its cases: before `=>`, `|` or an `if`.
fn is_a_case(bare: &str, column: usize, long: usize) -> bool {
    let (before, behind) = (cut(bare, 1, column), cut(bare, column + long, usize::MAX));
    let (before, behind) = (before.trim_end(), behind.trim_start());
    let begins_here = before.is_empty() || before.ends_with(['{', '}', ',', '|']);
    begins_here && ["=>", "|", "if "].iter().any(|next| behind.starts_with(next)) && !behind.starts_with("||")
}

/// `match count {` with a case for 1 and one for 2, and none for the other numbers. The compiler
/// would write `todo!()` there, which stops the board.
pub(super) fn a_case_left_out(slip: &Slip) -> Option<Found> {
    if !slip.has("not covered") {
        return None;
    }
    let mend = the_cases_missing(slip).map_or(Mend::Drop, |(changes, says)| own(changes, says));
    say_with_line(slip, words::CASE_LEFT_OUT, mend)
}

/// A line for each case that is missing, put in below the others, and what is said about it.
fn the_cases_missing(slip: &Slip) -> Option<(Vec<Change>, &'static str)> {
    let sheet = &slip.sheet;
    let (first, last) = (slip.line, sheet.last_of(slip.line));
    let head = sheet.bare(first).trim();
    let opens_here = head.ends_with('{') && head.matches(['{', '}']).count() == 1;
    let mut inside = (first + 1..last).filter(|line| !sheet.bare(*line).trim().is_empty());
    let above = inside.next()?;
    let below = inside.last().unwrap_or(above);
    if !opens_here || !sheet.bare(last).trim_start().starts_with('}') {
        return None;
    }
    let does = if head.starts_with("match ") && !gives_the_value(sheet, first, last) {
        "{}"
    } else {
        (above..=below).find_map(|line| to_begin_with(sheet.line(line).rsplit_once("=>")?.1))?
    };
    let is_every_one = !slip.has("more not covered");
    let named: Vec<&str> = slip.names.iter().copied().filter(|case| is_named(slip, case)).collect();
    let (cases, says) = match (is_every_one && named.len() == slip.names.len(), does) {
        (true, "{}") => (named, "What was left out. Write between the braces what happens then."),
        (true, _) => (named, "What was left out. Change the value to what suits you."),
        (false, "{}") => (
            vec!["_"],
            "`_` stands for everything else. Write between the braces what happens then.",
        ),
        (false, _) => (
            vec!["_"],
            "`_` stands for everything else. Change the value to what suits you.",
        ),
    };
    let set_in = set_in_of(sheet.line(above));
    let lines: Vec<String> = cases.iter().map(|case| format!("{set_in}{case} => {does},")).collect();
    let lines = lines.join("\n").replace("{},", "{}");
    let written = sheet.bare(below).trim_end();
    let behind = written.chars().count() + 1;
    let comma = (!written.ends_with([',', '}'])).then(|| sheet.change(below, behind, behind, ","));
    let changes = comma.into_iter().chain([sheet.before_line(last, &lines)]).collect();
    Some((changes, says))
}

/// Whether a `match` is the last thing in a function that hands something back.
fn gives_the_value(sheet: &Sheet, first: usize, last: usize) -> bool {
    let next = (last + 1..=sheet.count()).find(|line| !sheet.bare(*line).trim().is_empty());
    sheet.function_of(first).is_some_and(|of| {
        let head = sheet.bare(of);
        head.contains("->") && !head.contains("-> !") && next == Some(sheet.last_of(of))
    })
}

/// A value of the same kind, for what is not decided yet.
fn to_begin_with(value: &str) -> Option<&'static str> {
    let value = value.trim().trim_end_matches(',').trim_end();
    match value {
        "true" | "false" => Some("false"),
        "None" => Some("None"),
        _ if value.starts_with("Some(") => Some("None"),
        _ if value.len() > 1 && value.starts_with('"') && value.ends_with('"') => Some("\"?\""),
        _ if whole_of(value).is_some() => Some("0"),
        _ if fraction_of(value).is_some() => Some("0.0"),
        _ => None,
    }
}

/// Whether the compiler names a case the way it is written in a sketch: `State::Off`, `None`. A
/// row of numbers (`2_i32..=i32::MAX`) is better said as everything else.
fn is_named(slip: &Slip, case: &str) -> bool {
    const OF_RUST: [&str; 6] = ["Some", "None", "Ok", "Err", "true", "false"];
    let plain = case.replace("{ .. }", "").replace("(..)", "");
    let first = names_in(&plain).into_iter().next();
    !plain.contains("..")
        && first.is_some_and(|name| {
            let is_a_type =
                name.starts_with(|letter: char| letter.is_uppercase()) && slip.sheet.has(&format!("{name}::"));
            OF_RUST.contains(&name.as_str()) || is_a_type
        })
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{above_main, error, in_the_loop, lead_to};
    use super::*;

    const STATE: &str = "enum State {\n    On,\n    Off,\n    Blink { times: u32 },\n    At(u8),\n}";

    fn left_out(missing: &str, sketch: &str) -> by_hand::ByHand {
        error(
            "E0004",
            &format!("non-exhaustive patterns: {missing} not covered"),
            sketch,
        )
    }

    #[test]
    fn what_a_match_leaves_out_gets_a_case() {
        let numbers = "`i32::MIN..=0_i32` and `3_i32..=i32::MAX`";
        let of_a_number = |arms: &str| in_the_loop(&format!("match «count» {{\n{arms}\n}}"));
        let of_a_state = |code: &str| above_main(STATE, code);
        lead_to(&[
            (
                left_out(numbers, &of_a_number("    1 => board.led.on(),\n    2 => board.led.off(),")),
                &["_ => {}"],
            ),
            // The comma that the last case could do without.
            (
                left_out(numbers, &of_a_number("    1 => board.led.on(),\n    2 => board.led.off() // dark")),
                &["2 => board.led.off(), // dark", "_ => {}"],
            ),
            (left_out(numbers, &of_a_number("    1 => {\n        board.led.on();\n    }")), &["_ => {}"]),
            (left_out("`&_`", &in_the_loop("match «line.text()» {\n    \"on\" => board.led.on(),\n}")), &["_ => {}"]),
            // A value is wanted: one of the same kind, to be changed.
            (
                left_out(numbers, &in_the_loop("let name = match «count» {\n    1 => \"one\",\n    2 => \"two\",\n};")),
                &["_ => \"?\","],
            ),
            (left_out("`2_u8..=u8::MAX`", &in_the_loop("let ms = match «mode» {\n    0 => 100,\n    1 => 500,\n};")), &["_ => 0,"]),
            // What the others hand over is not known, so no line is made up.
            (left_out(numbers, &in_the_loop("let far = match «count» {\n    1 => near(),\n    2 => far_off(),\n};")), &[]),
            (
                left_out(
                    numbers,
                    &above_main(
                        "fn name(count: i32) -> &'static str {\n    match «count» {\n        1 => \"one\",\n        2 => \"two\",\n    }\n}",
                        "println!(\"{}\", name(1));",
                    ),
                ),
                &["_ => \"?\","],
            ),
            // The cases of an enum by their names, as far as the compiler names them all.
            (left_out("`State::Off`", &of_a_state("match «state» {\n    State::On => board.led.on(),\n}")), &["State::Off => {}"]),
            (
                left_out(
                    "`State::Blink { .. }` and `State::At(_)`",
                    &of_a_state("match «state» {\n    State::On => board.led.on(),\n    State::Off => board.led.off(),\n}"),
                ),
                &["State::Blink { .. } => {}", "State::At(_) => {}"],
            ),
            (
                left_out("`State::On`, `State::Off`, `State::Blink { .. }` and 1 more", &of_a_state("match «state» {\n    State::At(8) => {}\n}")),
                &["_ => {}"],
            ),
            (left_out("`None`", &in_the_loop("match «heard()» {\n    Some(line) => println!(\"{}\", line),\n}")), &["None => {}"]),
            // Everything on one line: the words are enough.
            (left_out("`_`", &in_the_loop("match «count» { 1 => board.led.on() }")), &[]),
        ]);
    }

    #[test]
    fn a_case_that_stands_alone_gets_its_enum_and_so_do_the_others() {
        let message = "pattern binding `On` is named the same as one of the variants of the type `State`";
        let arms = "match state {\n    «On» => board.led.on(),\n    Off if count > 5 => board.led.off(),\n    Off | At(8) => {}\n    _ => {}\n}";
        let slip = error("E0170", message, &above_main(STATE, arms)).proposes_instead("State::On");
        lead_to(&[(
            slip,
            &[
                "State::On => board.led.on(),",
                "State::Off if count > 5 => board.led.off(),",
                "State::Off | At(8) => {}",
            ],
        )]);
    }

    #[test]
    fn two_numbers_of_one_case_get_a_bar_between_them() {
        let of_a_number = |arms: &str| {
            in_the_loop(&format!(
                "match count {{\n    {arms} => board.led.on(),\n    _ => {{}}\n}}"
            ))
        };
        let bar =
            |marked: &str| error("", "unexpected token `||` in pattern", &of_a_number(marked)).proposes_instead("|");
        let comma = |marked: &str| error("", "unexpected `,` in pattern", &of_a_number(marked));
        lead_to(&[
            (bar("1 «||» 2"), &["1 | 2 => board.led.on(),"]),
            (comma("1«,» 2, 3"), &["1 | 2 | 3 => board.led.on(),"]),
            (
                error(
                    "",
                    "expected identifier, found keyword `else`",
                    &in_the_loop("match count {\n    1 => board.led.on(),\n    «else» => board.led.off(),\n}"),
                ),
                &["_ => board.led.off(),"],
            ),
        ]);
    }
}
