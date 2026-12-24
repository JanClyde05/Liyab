//! What builds, and still stops the board or does something else than it says.
//!
//! The compiler is content with a sketch that gives one pin to two parts, that makes a servo anew in
//! every round, or that measures on a pin that cannot. The board is not: the program stops at that
//! line, and says why in the serial monitor, where a beginner does not look. A light that goes on
//! and off with nothing between is no error anywhere, and nobody sees it blink.
//!
//! So a sketch that has built is read once more, and what is sure to go wrong is said before it goes
//! to the board. Sure is the word: every program of the lessons, the examples and the recipes is read
//! by the same rules in a test, and not one may get a tip. The words of the message are those the
//! board itself would write.

use super::pins::{self, without_its_kind};
use super::sketch::{arguments, bracketed, names_in};
use super::*;
use crate::boards::{pin_number, Board};

/// The words of the board that give a pin out, and whether the pin has to measure.
const GIVES_OUT: [(&str, bool); 6] = [
    ("output", false),
    ("input", false),
    ("input_pullup", false),
    ("pin", false),
    ("analog", true),
    ("i2c", false),
];
/// Words that let time pass, or wait for something: a loop that has one is no race.
const LETS_TIME_PASS: [&str; 14] = [
    "wait_ms", "wait_us", "wait", "milsec", "microsec", "is_due", "heard", "turn_to", "play", "tone", "beep", "read",
    "delay", "block",
];

/// A pin that the sketch takes: on which line, where in it, and how it is written.
struct Claim {
    line: usize,
    column: usize,
    value: String,
    number: u8,
    has_to_measure: bool,
}

/// The first of what is sure to go wrong with a sketch that builds, and the rest behind it.
pub fn of(text: &str, board: &Board) -> Vec<Diagnostic> {
    if !project::uses_kit(text) || syn::parse_file(text).is_err() {
        return Vec::new();
    }
    let known = Known::of(text);
    let sheet = Sheet::of(&known);
    let claims = claims_of(&sheet, board);
    let mut found = started_twice(&sheet);
    found.extend(on_pins_that_cannot(&claims, &sheet, board));
    found.extend(made_again(&claims, &sheet));
    found.extend(taken_twice(&claims, &sheet, board));
    found.extend(minus_behind_equals(&sheet));
    found.extend(too_fast(&sheet));
    found.sort_by_key(|tip| (tip.line, tip.column));
    // One line, one tip: the first thing that stops it is what counts.
    found.dedup_by_key(|tip| tip.line);
    found
}

/// A tip as a warning of the compiler looks, so that everything that shows one shows it too.
fn tip(sheet: &Sheet, place: (usize, usize, usize), message: String, help: Help, fix: Option<Fix>) -> Diagnostic {
    let (line, column, end_column) = place;
    let source = sheet.line(line).to_string();
    Diagnostic {
        level: Level::Warning,
        code: None,
        rendered: format!("{}{message}\n --> line {line}\n  | {}", crate::runner::LIAS_OWN, source.trim_end()),
        message,
        line,
        column,
        end_line: line,
        end_column,
        label: String::new(),
        help: Vec::new(),
        in_sketch: true,
        one_primary: true,
        fix,
        said: Some(help),
    }
}

// ------------------------------------------------------------------------- the pins that are taken

/// The number of a pin as a sketch writes it: `5`, `PIN_A`, or a constant of its own for one.
fn number_of(sheet: &Sheet, board: &Board, value: &str, line: usize) -> Option<u8> {
    let value = without_its_kind(value);
    if let Ok(number) = value.parse::<u8>() {
        return Some(number);
    }
    if let Some(made) = sheet.made(value, line) {
        let is_fixed = made.word == "const" || made.word == "let" && !sheet.bare(made.line).contains("let mut ");
        return made.value.trim().parse().ok().filter(|_| is_fixed);
    }
    let of_the_board = match value {
        "LED" => board.led.map(|led| led.pin),
        "BUTTON" => board.button,
        _ => board.wires()?.list().into_iter().find(|(job, _)| *job == value).map(|(_, pin)| pin),
    };
    pin_number(of_the_board?)
}

/// Every pin that is taken in `main`, by the board or for a part.
fn claims_of(sheet: &Sheet, board: &Board) -> Vec<Claim> {
    let Some((first, last)) = sheet.main() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut take = |line: usize, column: usize, value: &str, has_to_measure: bool| {
        if let Some(number) = number_of(sheet, board, value, line) {
            found.push(Claim { line, column, value: value.trim().to_string(), number, has_to_measure });
        }
    };
    if let Some((name, _)) = sheet.board() {
        for line in first..=last {
            let bare = sheet.bare(line);
            for (word, has_to_measure) in GIVES_OUT {
                let asks = format!("{name}.{word}(");
                for (at, _) in bare.match_indices(&asks) {
                    let is_whole = !bare[..at].ends_with(|letter: char| letter.is_alphanumeric() || letter == '_');
                    let open = at + asks.len() - 1;
                    let Some((inside, _)) = bracketed(&bare[open..]).filter(|_| is_whole) else {
                        continue;
                    };
                    let mut column = bare[..=open].chars().count() + 1;
                    for value in arguments(&inside) {
                        take(line, column, &value, has_to_measure);
                        column += value.chars().count() + 2;
                    }
                }
            }
        }
    }
    for (line, value) in pins::handed_to_parts(sheet) {
        let is_in_main = first <= line && line <= last;
        // `board.pin(5)` was counted with the words of the board.
        if is_in_main && !value.contains('(') {
            let column = sheet.bare(line).find(value.as_str()).map_or(1, |at| sheet.bare(line)[..at].chars().count() + 1);
            take(line, column, &value, false);
        }
    }
    found.sort_by_key(|claim| (claim.line, claim.column));
    found
}

fn place_of(claim: &Claim) -> (usize, usize, usize) {
    (claim.line, claim.column, claim.column + claim.value.chars().count())
}

/// The pins that can measure a voltage, by the chip: `RawAnalog::take` of the libraries.
fn measures(board: &Board) -> &'static [u8] {
    match board.chip_name {
        "esp32c3" => &[0, 1, 2, 3, 4],
        "esp32c6" => &[0, 1, 2, 3, 4, 5, 6],
        "esp32" => &[32, 33, 34, 35, 36, 39],
        "esp32s2" | "esp32s3" => &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        "rp2040" => &[26, 27, 28, 29],
        name if name.starts_with("stm32") => &[0, 1, 2, 3, 4, 5, 6, 7, 16, 17],
        _ => &[],
    }
}

fn on_pins_that_cannot(claims: &[Claim], sheet: &Sheet, board: &Board) -> Vec<Diagnostic> {
    let there = project::kit_pins(board);
    let measuring = measures(board);
    let mut found = Vec::new();
    for claim in claims {
        if !there.is_empty() && !there.contains(&claim.number) {
            let message = format!("The {} has no pin {} for a program to use.", board.name, claim.number);
            found.push(tip(sheet, place_of(claim), message, words::PIN_NOT_FREE, None));
        } else if claim.has_to_measure && !measuring.is_empty() && !measuring.contains(&claim.number) {
            let message = format!("Pin {} of this board cannot measure a voltage.", claim.number);
            let is_free = |name: &str| {
                let number = number_of(sheet, board, name, claim.line);
                number.is_some() && !claims.iter().any(|other| Some(other.number) == number)
            };
            let other = ["ANALOG", "ANALOG_B"].into_iter().find(|name| is_free(name) && !sheet.known.makes(name));
            let fix = other.map(|name| {
                let (line, from, to) = place_of(claim);
                Fix {
                    changes: vec![sheet.change(line, from, to, name)],
                    says: format!("`{name}` is a pin of this board that can."),
                    by: By::Lia,
                }
            });
            found.push(tip(sheet, place_of(claim), message, words::CANNOT_MEASURE, fix));
        }
    }
    found
}

/// A part that is made inside the loop. In the second round its pin is taken: by itself.
fn made_again(claims: &[Claim], sheet: &Sheet) -> Vec<Diagnostic> {
    let mut found: Vec<Diagnostic> = Vec::new();
    for claim in claims.iter().filter(|claim| once::is_done_again(sheet, claim.line)) {
        if found.iter().any(|tip| tip.line == claim.line) {
            continue;
        }
        let message = format!("Pin {} is already in use by another part of the program.", claim.number);
        let fix = once::above_its_loop(sheet, claim.line);
        found.push(tip(sheet, place_of(claim), message, words::MADE_IN_EVERY_ROUND, fix));
    }
    found
}

/// One pin for two parts, or for a part and for the light the board has on it.
fn taken_twice(claims: &[Claim], sheet: &Sheet, board: &Board) -> Vec<Diagnostic> {
    let of_the_board = |pin: Option<&str>| pin.and_then(pin_number);
    let light = of_the_board(board.led.filter(|led| !led.pixel).map(|led| led.pin));
    let button = of_the_board(board.button);
    let Some((main, last)) = sheet.main() else {
        return Vec::new();
    };
    // Only what stands in no block of its own: one of two branches is done, and not both.
    let is_always_done = |claim: &&Claim| depth(sheet, main, claim.line) == 1 && claim.line <= last;
    let mut taken: Vec<(u8, usize)> = Vec::new();
    let mut found = Vec::new();
    for claim in claims.iter().filter(is_always_done) {
        let message = format!("Pin {} is already in use by another part of the program.", claim.number);
        if Some(claim.number) == light || Some(claim.number) == button {
            let help = if Some(claim.number) == light { words::PIN_OF_THE_LIGHT } else { words::PIN_OF_THE_BUTTON };
            found.push(tip(sheet, place_of(claim), message, help, None));
        } else if let Some((_, first)) = taken.iter().find(|(number, _)| *number == claim.number) {
            let help = Help {
                means: kept(format!("Line {first} has this pin. {}", words::PIN_TAKEN_TWICE.means)),
                ..words::PIN_TAKEN_TWICE
            };
            found.push(tip(sheet, place_of(claim), message, help, None));
        } else {
            taken.push((claim.number, claim.line));
        }
    }
    found
}

/// How many braces are open where a line begins, from the line of `main` on.
fn depth(sheet: &Sheet, main: usize, line: usize) -> usize {
    let letters = (main..line).flat_map(|number| sheet.bare(number).chars().collect::<Vec<char>>());
    letters.fold(0, |open: usize, letter| match letter {
        '{' => open + 1,
        '}' => open.saturating_sub(1),
        _ => open,
    })
}

fn started_twice(sheet: &Sheet) -> Vec<Diagnostic> {
    let starts: Vec<usize> = (1..=sheet.count()).filter(|line| sheet.bare(*line).contains("Board::start(")).collect();
    let is_again = |line: &usize| once::is_done_again(sheet, *line);
    let second = starts.get(1).or_else(|| starts.first().filter(|line| is_again(line)));
    let Some(&line) = second else { return Vec::new() };
    let bare = sheet.bare(line);
    let column = bare.find("Board::start(").map_or(1, |at| bare[..at].chars().count() + 1);
    let message = "Board::start() was called twice. A board is started once.".to_string();
    vec![tip(sheet, (line, column, column + 14), message, words::STARTED_AGAIN, None)]
}

// ------------------------------------------------------------------- what is said by one sign too few

/// `count =- 1;`: one is not taken away. The name is made minus one.
fn minus_behind_equals(sheet: &Sheet) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for line in 1..=sheet.count() {
        let bare = sheet.bare(line);
        for (signs, right) in [("=-", "-="), ("=+", "+=")] {
            for (at, _) in bare.match_indices(signs) {
                let before = &bare[..at];
                let behind = &bare[at + signs.len()..];
                let stands_alone = !before.ends_with(['=', '<', '>', '!', '+', '-', '*', '/', '%', '&', '|', '^']);
                let is_a_name = before.trim_end().ends_with(|letter: char| letter.is_alphanumeric() || letter == '_');
                let is_new = before.contains("let ") || before.contains("const ") || before.contains("static ");
                let has_a_gap = behind.starts_with(' ') && !behind.trim_start().starts_with(['-', '+']);
                if !(stands_alone && is_a_name && has_a_gap) || is_new {
                    continue;
                }
                let column = before.chars().count() + 1;
                let fix = Fix {
                    changes: vec![sheet.change(line, column, column + 2, right)],
                    says: "The sign stands before the `=`.".to_string(),
                    by: By::Lia,
                };
                let message = format!("`{signs}` gives the name a value with that sign. It takes nothing away and adds nothing.");
                found.push(tip(sheet, (line, column, column + 2), message, words::SIGN_BEFORE_EQUALS, Some(fix)));
            }
        }
    }
    found
}

// ------------------------------------------------------------------------------ faster than an eye

/// `light.on();` and `light.off();` with nothing between them, and a loop that toggles a light and
/// never waits.
fn too_fast(sheet: &Sheet) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    let asked = |line: usize| {
        let code = sheet.bare(line).trim().strip_suffix("();")?;
        let (who, word) = code.rsplit_once('.')?;
        Some((who.to_string(), word.to_string()))
    };
    let next_of = |line: usize| (line + 1..=sheet.count()).find(|next| !sheet.bare(*next).trim().is_empty());
    for line in 1..=sheet.count() {
        let Some((who, word)) = asked(line).filter(|(_, word)| word == "on" || word == "off") else {
            continue;
        };
        let other = next_of(line).and_then(|next| Some((next, asked(next)?)));
        let Some((next, (_, _))) = other.filter(|(_, (whose, what))| *whose == who && *what != word && (what == "on" || what == "off")) else {
            continue;
        };
        if word == "off" {
            // Off and on again: what is seen is a light that is on. That can be meant.
            continue;
        }
        let set_in: String = sheet.line(next).chars().take_while(|letter| letter.is_whitespace()).collect();
        let mut changes = vec![sheet.before_line(next, &format!("{set_in}wait_ms(500);"))];
        let waits = |line: usize| LETS_TIME_PASS.iter().any(|word| names_in(sheet.bare(line)).iter().any(|name| name == word));
        if let Some(behind) = next_of(next).filter(|behind| !waits(*behind)) {
            changes.push(sheet.before_line(behind, &format!("{set_in}wait_ms(500);")));
        }
        let fix = Fix { changes, says: "Half a second on, half a second off.".to_string(), by: By::Lia };
        let long = sheet.line(next).trim_end().chars().count() + 1;
        let place = (next, set_in.chars().count() + 1, long);
        let message = "Between on and off no time passes, so nobody sees this light go on.".to_string();
        found.push(tip(sheet, place, message, words::TOO_FAST_TO_SEE, Some(fix)));
    }
    if let Some((first, last)) = sheet.main() {
        for line in first..=last {
            if sheet.repeats(line) != Some("loop") {
                continue;
            }
            let inside: Vec<usize> = (line + 1..sheet.last_of(line)).filter(|line| !sheet.bare(*line).trim().is_empty()).collect();
            let is_plain = inside.iter().all(|line| {
                let code = sheet.bare(*line).trim();
                code.ends_with(");") && !code.contains(['{', '}'])
            });
            let passes = |line: &usize| {
                names_in(sheet.bare(*line)).iter().any(|name| LETS_TIME_PASS.iter().any(|word| name.contains(word)))
            };
            let toggles = inside.iter().find(|line| sheet.bare(**line).trim().ends_with(".toggle();"));
            let (Some(&toggles), true, false) = (toggles, is_plain, inside.iter().any(passes)) else {
                continue;
            };
            let set_in: String = sheet.line(toggles).chars().take_while(|letter| letter.is_whitespace()).collect();
            let fix = Fix {
                changes: vec![sheet.before_line(toggles + 1, &format!("{set_in}wait_ms(500);"))],
                says: "It changes twice a second then.".to_string(),
                by: By::Lia,
            };
            let long = sheet.line(toggles).trim_end().chars().count() + 1;
            let place = (toggles, set_in.chars().count() + 1, long);
            let message = "The loop has no wait, so the light changes thousands of times a second.".to_string();
            found.push(tip(sheet, place, message, words::TOO_FAST_TO_SEE, Some(fix)));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::in_the_loop;
    use super::*;
    use crate::{answers, boards, examples, lessons};

    fn small() -> &'static Board {
        boards::find("esp32-c3-supermini").unwrap()
    }

    fn sketch(above: &str, inside: &str) -> String {
        format!(
            "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {{\n    let mut board = Board::start();\n{above}\n    loop {{\n{inside}\n    }}\n}}\n"
        )
    }

    /// The titles of the tips, each with its line.
    fn titles(text: &str, board: &Board) -> Vec<(usize, &'static str)> {
        of(text, board).iter().map(|tip| (tip.line, tip.said.unwrap().title)).collect()
    }

    fn mended(text: &str) -> String {
        let tip = of(text, small()).into_iter().next().expect("a tip");
        tip.fix.expect("a line that mends it").applied(text).expect("a change that goes in").0
    }

    /// Whatever Liyab shows as right gets no tip, on any board: this is what "sure" means.
    #[test]
    fn no_program_of_our_own_gets_a_tip() {
        let mut read = 0;
        for board in boards::all().iter().filter(|board| board.can_build()) {
            let mut programs: Vec<(String, String)> = examples::for_family(board.family)
                .into_iter()
                .map(|example| (format!("example {}", example.id), example.for_board(board)))
                .collect();
            for lesson in lessons::all().iter().filter(|lesson| lesson.fits(board.family)) {
                for step in &lesson.steps {
                    let Some(name) = &step.code else { continue };
                    if step.check.as_deref() == Some("fails") {
                        continue;
                    }
                    if let Some(code) = lesson.code_for(name, board) {
                        programs.push((format!("{} / {name}", lesson.id), code));
                    }
                }
            }
            for note in answers::all().iter().filter(|note| note.put) {
                programs.push((format!("recipe {}", note.id), sketch(&note.more, "        wait_ms(500);")));
            }
            for (name, text) in programs {
                read += 1;
                let found = titles(&text, board);
                assert!(found.is_empty(), "{name} for {}: {found:?}\n{text}", board.id);
            }
        }
        assert!(read > 1000, "only {read} programs were read");
    }

    #[test]
    fn a_part_that_is_made_in_the_loop_goes_above_it() {
        for line in ["let mut servo = Servo::new(PIN_A);", "let mut lamp = board.output(5);", "let mut lamp = Light::at(board.pin(PIN_B));"] {
            let text = sketch("", &format!("        {line}\n        wait_ms(500);"));
            assert_eq!(titles(&text, small()), [(11, words::MADE_IN_EVERY_ROUND.title)], "{line}");
            let after = mended(&text);
            assert!(titles(&after, small()).is_empty(), "{after}");
            assert_eq!(after.lines().nth(9).map(str::trim), Some(line), "{after}");
        }
        // Another pin in every round is no fault.
        let row = sketch("    for spot in [5, 6, 7] {\n        let mut lamp = Light::at(spot);\n        lamp.on();\n    }", "        wait_ms(500);");
        assert!(titles(&row, small()).is_empty());
    }

    #[test]
    fn one_pin_for_two_parts_is_told_with_the_line_of_the_first() {
        let text = sketch("    let mut servo = Servo::new(5);\n    let mut lamp = board.output(PIN_LAMP);", "        wait_ms(500);")
            .replace("#[entry]", "const PIN_LAMP: u8 = 5;\n\n#[entry]");
        let tips = of(&text, small());
        assert_eq!(tips.len(), 1);
        assert_eq!((tips[0].line, tips[0].message.as_str()), (12, "Pin 5 is already in use by another part of the program."));
        assert!(tips[0].said.unwrap().means.starts_with("Line 11 has this pin."));
        // One of two branches is done, and not both.
        let either = sketch(
            "    let far = board.button.is_pressed();\n    if far {\n        let _lamp = board.output(5);\n    } else {\n        let _lamp = board.output(5);\n    }",
            "        wait_ms(500);",
        );
        assert!(titles(&either, small()).is_empty());
    }

    #[test]
    fn what_the_board_holds_itself_and_what_a_pin_cannot_is_told_for_the_board_that_is_chosen() {
        let light = sketch("    let mut lamp = board.output(LED);", "        wait_ms(500);");
        assert_eq!(titles(&light, small()), [(9, words::PIN_OF_THE_LIGHT.title)]);
        // The light of the RP2040-Zero is a colored one, which is no plain pin of the libraries.
        let knob = sketch("    let mut knob = board.analog(PIN_A);", "        println!(\"{}\", knob.percent());\n        wait_ms(500);");
        for board in boards::all().iter().filter(|board| board.can_build()) {
            let number = board.wires().and_then(|wires| {
                wires.list().into_iter().find(|(job, _)| *job == "PIN_A").and_then(|(_, pin)| pin_number(pin))
            });
            let can = number.is_some_and(|number| measures(board).contains(&number));
            let found = titles(&knob, board);
            assert_eq!(found.is_empty(), can, "{}: {found:?}", board.id);
        }
        let after = mended(&knob.replace("PIN_A", "10"));
        assert!(after.contains("board.analog(ANALOG)"), "{after}");
        let far = sketch("    let mut lamp = board.output(99);", "        wait_ms(500);");
        assert_eq!(titles(&far, small()), [(9, words::PIN_NOT_FREE.title)]);
    }

    #[test]
    fn a_sign_behind_the_equals_and_a_light_too_fast_to_see_are_told() {
        let count = in_the_loop("let mut count = 5;\ncount =- 1;\nprintln!(\"{count}\");");
        assert_eq!(titles(&count, small()).first().map(|(_, title)| *title), Some(words::SIGN_BEFORE_EQUALS.title));
        assert!(mended(&count).contains("count -= 1;"));
        for fine in ["let mut low = -1;\nlow = -low;\nprintln!(\"{low}\");", "let far = 5;\nif far >= -1 { println!(\"{far}\"); }"] {
            assert!(titles(&in_the_loop(fine), small()).is_empty(), "{fine}");
        }
        let quick = sketch("", "        board.led.on();\n        board.led.off();");
        assert_eq!(titles(&quick, small()), [(12, words::TOO_FAST_TO_SEE.title)]);
        let after = mended(&quick);
        assert_eq!(after.matches("wait_ms(500);").count(), 2, "{after}");
        assert!(titles(&after, small()).is_empty());
        let race = sketch("", "        board.led.toggle();");
        assert_eq!(titles(&race, small()), [(11, words::TOO_FAST_TO_SEE.title)]);
        assert!(titles(&mended(&race), small()).is_empty());
    }
}
