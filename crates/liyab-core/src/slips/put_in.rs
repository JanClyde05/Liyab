//! Lines of an answer, put into a sketch where the student says.
//!
//! "Here runs again and again" stands in the frame of every new sketch, and that is where a beginner
//! puts the cursor. A recipe begins with what it makes: a light on a pin, a servo, a count that starts
//! at zero. Put into the loop with the rest, a part takes its pin a second time in the second round and
//! the program stops, and a count starts at zero for ever. So what a recipe makes goes above the loop,
//! and only what it does goes under the line of the cursor.

use super::sketch::set_in_of;
use super::*;

/// The sketch with the lines in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PutIn {
    pub text: String,
    /// Behind the last of them, in bytes: where the cursor goes.
    pub after: usize,
    /// How many went under the line, and how many above the loop.
    pub under: usize,
    pub above: usize,
}

/// Puts lines under a line of a sketch, as far in as that line stands, and a step further where it
/// opens a block. An empty line takes them itself.
pub fn lines_put_in(sketch: &str, line: usize, lines: &str) -> PutIn {
    let block: Vec<&str> = lines.trim_matches('\n').lines().collect();
    let known = Known::of(sketch);
    let sheet = Sheet::of(&known);
    let is_the_loop = sheet.repeats(line).is_some() && sheet.bare(line).trim_end().ends_with('{');
    let around = sheet.loop_around(line).or(Some(line).filter(|_| is_the_loop));
    // What stands in front of a loop of their own runs once, whatever it is.
    let its_loop = block.iter().position(|line| line.trim_end() == "loop {").filter(|at| around.is_some() && inside_of_a_loop(&block[*at..]).is_some());
    let made = its_loop.unwrap_or_else(|| if around.is_some() { first_made(&block) } else { 0 });
    let (above, under) = block.split_at(made);
    let in_the_loop = its_loop.and_then(|_| inside_of_a_loop(under));
    let under = in_the_loop.as_deref().unwrap_or(under);
    let mut whole: Vec<String> = sketch.split_inclusive('\n').map(str::to_string).collect();
    if whole.is_empty() {
        whole.push(String::new());
    }
    let end = if sketch.contains("\r\n") { "\r\n" } else { "\n" };
    let at = line.clamp(1, whole.len());
    let here = whole[at - 1].trim_end_matches(['\n', '\r']).to_string();
    let step = if here.trim_end().ends_with('{') { "    " } else { "" };
    let put = |set_in: &str, line: &str| if line.trim().is_empty() { String::new() } else { format!("{set_in}{line}") };
    let set_in = format!("{}{step}", set_in_of(&here));
    let written: Vec<String> = under.iter().map(|line| put(&set_in, line)).collect();
    let mut last = at;
    if !written.is_empty() {
        let ends_open = !whole[at - 1].ends_with('\n');
        let body = written.join(end);
        if here.trim().is_empty() {
            let its_end = if ends_open { "" } else { end };
            whole[at - 1] = format!("{body}{its_end}");
            last = at;
        } else if ends_open {
            whole[at - 1] = format!("{here}{end}{body}");
        } else {
            whole.insert(at, format!("{body}{end}"));
            last = at + 1;
        }
    }
    if let Some(around) = around.filter(|_| !above.is_empty()) {
        let set_in = set_in_of(sheet.line(around));
        let body: String = above.iter().map(|line| format!("{}{end}", put(set_in, line))).collect();
        whole.insert(around - 1, body);
        last += 1;
    }
    let after = whole[..last].concat().trim_end_matches(['\n', '\r']).len();
    PutIn { text: whole.concat(), after, under: under.len(), above: above.len() }
}

/// How many of the first lines make what the rest uses: `let`, `const` or `use` on one line each, with the
/// remarks behind them, and the remarks and the empty lines between them. "let Some(mut screen) = Oled::new(&bus)
/// else {" makes a part as well, and ends with its "};" some lines below.
fn first_made(block: &[&str]) -> usize {
    let is_whole = |line: &str| line.trim_end().ends_with(';');
    let is_made = |line: &str| {
        ["let ", "const ", "use "].iter().any(|begins| line.starts_with(begins))
            && (is_whole(line) || line.rsplit_once("//").is_some_and(|(code, _)| is_whole(code)))
    };
    // And so does a row that is too long for one line: "const LOGO: [u8; 32] = [", with its "];" some lines below.
    let made_over_lines = |at: usize| {
        let first = block[at].trim_end();
        let end = match first {
            _ if first.starts_with("let ") && first.ends_with("else {") => "};",
            _ if (first.starts_with("let ") || first.starts_with("const ")) && first.ends_with('[') => "];",
            _ => return None,
        };
        block[at..].iter().position(|line| line.trim_end() == end).map(|end| end + 1)
    };
    // A remark behind the last of them belongs to what follows.
    let (mut at, mut made) = (0, 0);
    while at < block.len() {
        if is_made(block[at]) {
            at += 1;
            made = at;
        } else if let Some(length) = made_over_lines(at) {
            at += length;
            made = at;
        } else if block[at].trim().is_empty() || block[at].starts_with("//") || warms_up(block[at]) {
            at += 1;
        } else {
            break;
        }
    }
    made
}

/// "wait_ms(20_000);  // it has to get warm first": a gas sensor has its time before what is made of it, and a scale is set to zero.
fn warms_up(line: &str) -> bool {
    line.starts_with("wait_ms(") && line.trim_end().ends_with(" first") || line.split("//").next().is_some_and(|code| code.trim_end().ends_with(".tare();"))
}

/// The lines inside of a loop, where a loop is all there is: put into the loop of the sketch, it is that one that goes round.
/// A loop within it would never let the lines behind it run. A loop that ends by itself stays one.
fn inside_of_a_loop<'a>(under: &[&'a str]) -> Option<Vec<&'a str>> {
    let from = under.iter().position(|line| !line.trim().is_empty())?;
    let to = under.iter().rposition(|line| !line.trim().is_empty())?;
    let is_a_loop = under[from].trim_end() == "loop {" && under[to].trim_end() == "}";
    let inside = &under[from + 1..to.max(from + 1)];
    let is_one = inside.iter().all(|line| line.trim().is_empty() || line.starts_with("    "));
    let ends = inside.iter().any(|line| line.split("//").next().is_some_and(|code| code.contains("break")));
    (is_a_loop && is_one && !ends).then(|| inside.iter().map(|line| line.strip_prefix("    ").unwrap_or(line)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{answers, boards};

    const FRAME: &str = "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {\n    let mut board = Board::start();\n\n    // Once.\n\n    loop {\n        // Again and again.\n    }\n}\n";

    #[test]
    fn what_is_made_goes_above_the_loop_and_what_is_done_stays_in_it() {
        let lines = "// A light of your own.\nlet mut lamp = Light::at(PIN_A);\nlamp.on();\nwait_ms(1000);\nlamp.off();";
        let done = lines_put_in(FRAME, 13, lines);
        assert_eq!((done.above, done.under), (2, 3));
        let shown: Vec<&str> = done.text.lines().collect();
        assert_eq!(&shown[11..19], [
            "    // A light of your own.",
            "    let mut lamp = Light::at(PIN_A);",
            "    loop {",
            "        // Again and again.",
            "        lamp.on();",
            "        wait_ms(1000);",
            "        lamp.off();",
            "    }",
        ]);
        assert!(done.text[..done.after].ends_with("lamp.off();"));
        // On the line of the loop itself, they stand in it too.
        assert_eq!(lines_put_in(FRAME, 12, lines).above, 2);
        // A pin that gets a name first goes above with the part that wants the name.
        let named = "const PUMP: u8 = PIN_A;  // or a number\n\nlet mut pump = board.output(PUMP);\npump.high();";
        assert_eq!((lines_put_in(FRAME, 13, named).above, lines_put_in(FRAME, 13, named).under), (3, 1));
        // Round 22: what the lines bring in goes above with it, for a bus is taken once as well.
        let brought = "use core::fmt::Write;  // for write!\nlet bus = board.i2c(SDA, SCL);\nlet mut screen = Oled::new(&bus).unwrap();\nwrite!(screen, \"{}\", 1).ok();";
        assert_eq!((lines_put_in(FRAME, 13, brought).above, lines_put_in(FRAME, 13, brought).under), (3, 1));
        // Above the loop all of it stays together.
        let once = lines_put_in(FRAME, 10, lines);
        assert_eq!((once.above, once.under), (0, 5));
        assert!(once.text.contains("    // Once.\n    // A light of your own.\n    let mut lamp"));
    }

    #[test]
    fn an_empty_line_takes_them_and_the_ends_of_the_lines_stay() {
        let done = lines_put_in("fn main() {\n\n}\n", 2, "a();\nb();");
        assert_eq!(done.text, "fn main() {\na();\nb();\n}\n");
        assert_eq!(&done.text[..done.after], "fn main() {\na();\nb();");
        let windows = FRAME.replace('\n', "\r\n");
        let done = lines_put_in(&windows, 13, "let far = 5;\nprintln!(\"{far}\");");
        assert_eq!(done.text.matches('\n').count(), done.text.matches("\r\n").count());
        assert_eq!(lines_put_in("", 1, "a();").text, "a();");
        assert_eq!(lines_put_in("x();", 1, "a();").text, "x();\na();");
    }

    /// The button "Put it in the sketch", pressed for every recipe with the cursor where the frame
    /// says that things run again and again.
    #[test]
    fn no_recipe_stops_the_board_in_the_second_round() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let mut count = 0;
        for note in answers::all().iter().filter(|note| note.put) {
            let done = lines_put_in(FRAME, 13, &note.more);
            assert!(syn::parse_file(&done.text).is_ok(), "{}\n{}", note.id, done.text);
            let tips = tips::of(&done.text, board);
            assert!(tips.is_empty(), "{}: {}\n{}", note.id, tips[0].message, done.text);
            count += 1;
        }
        assert!(count >= 40, "only {count} recipes");
    }

    /// The same for what is put together for a wish, and for the cards of the parts and the projects.
    #[test]
    fn no_program_that_is_put_together_stops_there_either() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let mut wrong = Vec::new();
        // What is put together for a wish has the pins of a board, and is looked at below.
        for (of, name, lines) in crate::tutor::card_programs().filter(|(of, ..)| *of != "wishes") {
            let done = lines_put_in(FRAME, 13, lines);
            if syn::parse_file(&done.text).is_err() {
                wrong.push(format!("{of} {name}: it is no Rust any more"));
            } else if let Some(tip) = tips::of(&done.text, board).first() {
                wrong.push(format!("{of} {name}: {}", tip.message));
            }
        }
        assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// Round 30: and with the pins that each board has for them, as whoever asks gets them. The key of a keypad over a serial port had
    /// two wires on one pin, on the smallest board there is.
    #[test]
    fn no_program_for_a_board_takes_a_pin_twice() {
        let mut wrong = Vec::new();
        for board in boards::all().iter().filter(|board| board.can_build() && board.wires().is_some()) {
            for (name, lines) in crate::tutor::wish_programs_on(board) {
                let done = lines_put_in(FRAME, 13, &lines);
                if syn::parse_file(&done.text).is_err() {
                    wrong.push(format!("{} {name}: it is no Rust any more", board.id));
                } else if let Some(tip) = tips::of(&done.text, board).first() {
                    wrong.push(format!("{} {name}: {}", board.id, tip.message));
                }
            }
        }
        assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
    }

    #[test]
    fn a_loop_put_into_the_loop_is_that_one() {
        let lines = "let bus = board.i2c(SDA, SCL);\nlet Some(mut screen) = Oled::new(&bus) else {\n    loop {\n        wait_ms(1000);\n    }\n};\nloop {\n    screen.print(\"hi\");\n    wait_ms(500);\n}";
        let done = lines_put_in(FRAME, 13, lines);
        assert_eq!((done.above, done.under), (6, 2));
        assert_eq!(done.text.matches("loop {").count(), 2, "{}", done.text);
        assert!(done.text.contains("        screen.print(\"hi\");\n        wait_ms(500);\n    }\n}"), "{}", done.text);
        // Above the loop it stays what it was, and so does one that ends by itself.
        assert_eq!(lines_put_in(FRAME, 10, lines).text.matches("loop {").count(), 3);
        let ends = "loop {\n    if board.button.was_pressed() {\n        break;\n    }\n}";
        assert_eq!(lines_put_in(FRAME, 13, ends).text.matches("loop {").count(), 2);
    }
}
