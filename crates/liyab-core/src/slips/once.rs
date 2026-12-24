//! A pin is given out once.
//!
//! `if Button::at(board.pin(5)).is_pressed() {` inside the loop builds, and stops the program on
//! the second round: "Pin 5 is already in use by another part of the program." The compiler does
//! not see that, and neither does a rule that only looks at its own word. So whatever rule a
//! line comes from, it is looked at here before it is offered. A part takes its pin by number as
//! well, so `Servo::new(5)` counts like `Servo::new(board.pin(5))`.
//!
//! A line that makes one thing with a name goes above the loop, where it belongs. With any other
//! the words speak alone. So they do for a part on the pin of the board's own light or button:
//! the board has taken that one before the first line of the sketch.

use super::sketch::{names_in, set_in_of};
use super::*;

/// The words of the board that give a pin out.
const GIVES_OUT: [&str; 6] = ["pin", "output", "input", "input_pullup", "analog", "i2c"];
const SAYS: &str = "It stands above the loop: a pin is given out once.";

/// The mend, when it leaves the pins alone inside the loop, and else what becomes of it.
pub(super) fn given_out_once(mend: Mend, known: &Known) -> Mend {
    let Mend::Own(fix) = mend else {
        return mend;
    };
    let Some((mended, _)) = fix.applied(known.text()) else {
        return Mend::Own(fix);
    };
    let mended = Known::of(&mended);
    let sheet = Sheet::of(&mended);
    let board = sheet.board().map(|(name, _)| name);
    let parts = pins::handed_to_parts(&sheet);
    let takes_a_pin = |line: usize| {
        let bare = sheet.bare(line);
        let is_asked = |board: &String| GIVES_OUT.iter().any(|word| bare.contains(&format!("{board}.{word}(")));
        board.as_ref().is_some_and(is_asked) || parts.iter().any(|(of, _)| *of == line)
    };
    let shown = fix.shown(known.text());
    // The light and the button on the board have their pins from the start.
    let is_the_boards = |line: usize| {
        let bare = sheet.bare(line);
        let is_asked = |pin: &str| GIVES_OUT.iter().any(|word| bare.contains(&format!(".{word}({pin})")));
        let of_a_part = |pin: &str| parts.iter().any(|(of, value)| *of == line && value == pin);
        ["LED", "BUTTON"].iter().any(|pin| is_asked(pin) || of_a_part(pin))
    };
    if shown.iter().any(|(line, _)| is_the_boards(*line)) {
        return Mend::Drop;
    }
    let mut again = shown
        .iter()
        .map(|(line, _)| *line)
        .filter(|line| takes_a_pin(*line) && is_done_again(&sheet, *line));
    match (again.next(), again.next()) {
        (None, _) => Mend::Own(fix),
        (Some(line), None) => moved_up(&fix, line, known, &sheet).unwrap_or(Mend::Drop),
        _ => Mend::Drop,
    }
}

/// A line that makes one thing with a name, taken out of its loop and put in above it. Nothing when
/// it takes a value that is only made inside the loop.
pub(super) fn above_its_loop(sheet: &Sheet, line: usize) -> Option<Fix> {
    let code = sheet.bare(line).trim();
    let value = code
        .strip_prefix("let ")
        .filter(|code| code.ends_with(';') && code.matches(';').count() == 1)?
        .split_once('=')?
        .1;
    let place = sheet.loop_around(line)?;
    if names_in(value).iter().any(|name| sheet.is_made_inside(name, place, line)) {
        return None;
    }
    let above = format!("{}{}", set_in_of(sheet.line(place)), sheet.line(line).trim());
    Some(Fix {
        changes: vec![sheet.before_line(place, &above), sheet.line_out(line)],
        says: SAYS.to_string(),
        by: By::Lia,
    })
}

/// Whether a line is done a second time with the same pin. In `for spot in [5, 6, 7]` it is
/// another pin each time, when the line takes `spot` or something made of it.
pub(super) fn is_done_again(sheet: &Sheet, line: usize) -> bool {
    let around = sheet.loops_around(line);
    let Some(outermost) = around.first() else {
        return false;
    };
    let is_another_each_time = names_in(sheet.bare(line))
        .iter()
        .any(|name| sheet.is_made_inside(name, *outermost, line));
    let are_all_a_for = around.iter().all(|line| sheet.repeats(*line) == Some("for"));
    !(are_all_a_for && is_another_each_time)
}

/// The one line that changes, taken out of the loop and put in above it. Not when it takes a
/// value that is only made inside the loop.
fn moved_up(fix: &Fix, line: usize, known: &Known, mended: &Sheet) -> Option<Mend> {
    let is_the_only_one =
        |change: &Change| change.line == line && change.end_line == line && !change.put.contains('\n');
    let code = mended.bare(line).trim();
    let value = code
        .strip_prefix("let ")
        .filter(|code| code.ends_with(';'))?
        .split_once('=')?
        .1;
    let place = mended.loop_around(line)?;
    let is_made_inside = |name: &String| mended.is_made_inside(name, place, line);
    if !fix.changes.iter().all(is_the_only_one) || names_in(value).iter().any(is_made_inside) {
        return None;
    }
    let sheet = Sheet::of(known);
    let above = format!("{}{}", set_in_of(sheet.line(place)), mended.line(line).trim());
    let changes = vec![sheet.before_line(place, &above), sheet.line_out(line)];
    Some(own(changes, format!("{} {SAYS}", fix.says)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKETCH: &str = "\
use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let steps = 3;
    loop {
        let far = 7;
        let mut servo = Servo.new(board.pin(5));
        wait_ms(500);
    }
}
";

    /// The sketch behind the mend, when line nine is written anew like this.
    fn after(line_anew: &str) -> Option<String> {
        after_in(SKETCH, line_anew)
    }

    fn after_in(sketch: &str, line_anew: &str) -> Option<String> {
        let known = Known::of(sketch);
        let sheet = Sheet::of(&known);
        let change = sheet.line_anew(9, &format!("        {line_anew}"));
        match given_out_once(own(vec![change], "The same, made with its own word."), &known) {
            Mend::Own(fix) => fix.applied(sketch).map(|(text, _)| text),
            _ => None,
        }
    }

    #[test]
    fn a_line_that_makes_one_thing_goes_above_the_loop() {
        let mended = after("let mut servo = Servo::new(board.pin(5));").expect("a line that can be moved");
        let lines: Vec<&str> = mended.lines().collect();
        assert_eq!(lines[6], "    let mut servo = Servo::new(board.pin(5));");
        assert_eq!(lines[7], "    loop {");
        assert_eq!(lines[9], "        wait_ms(500);");
        // What it takes from above the loop is there above the loop too.
        assert!(after("let mut servo = Servo::new(board.pin(steps));").is_some());
    }

    #[test]
    fn a_line_that_cannot_be_moved_is_not_offered() {
        // Asked in the same breath, so it has no name to be asked by.
        assert_eq!(after("if Button::at(board.pin(5)).is_pressed() { wait_ms(1); }"), None);
        // `far` is made inside the loop.
        assert_eq!(after("let mut servo = Servo::new(board.pin(far));"), None);
    }

    #[test]
    fn the_pins_of_the_light_and_the_button_on_the_board_are_taken_from_the_start() {
        for line in [
            "let mut lamp = Light::at(LED);",
            "let mut lamp = Light::at(board.pin(LED));",
            "let mut lamp = board.output(LED);",
            "let mut door = Button::at(BUTTON);",
        ] {
            assert_eq!(after(line), None, "{line}");
        }
        assert!(after("println!(\"{}\", LED);").is_some());
    }

    #[test]
    fn a_part_made_with_the_number_of_its_pin_takes_that_pin_too() {
        // The board may have no name then: nothing asks for it.
        let nameless = SKETCH.replace("let mut board = Board::start();", "Board::start();");
        for sketch in [SKETCH, nameless.as_str()] {
            let mended = after_in(sketch, "let mut servo = Servo::new(5);").expect("a line that can be moved");
            let lines: Vec<&str> = mended.lines().collect();
            assert_eq!(lines[6], "    let mut servo = Servo::new(5);");
            assert_eq!(lines[7], "    loop {");
            assert_eq!(after_in(sketch, "if Button::at(5).is_pressed() { wait_ms(1); }"), None);
            // `far` is made inside the loop.
            assert_eq!(after_in(sketch, "let mut servo = Servo::new(far);"), None);
            // Nothing else is a part.
            assert!(after_in(sketch, "let mut row = Rows::new(5);").is_some());
        }
    }

    /// The sketch with another line in place of its `loop {`.
    fn repeated_by(words: &str) -> String {
        SKETCH.replace("loop {", words)
    }

    #[test]
    fn a_while_and_a_for_do_a_line_again_too() {
        let line = "let mut servo = Servo::new(5);";
        for words in ["while true {", "'outer: loop {", "for round in 0..3 {"] {
            let mended = after_in(&repeated_by(words), line).expect("a line that can be moved");
            let lines: Vec<&str> = mended.lines().collect();
            assert_eq!(lines[6], "    let mut servo = Servo::new(5);", "{words}");
            assert_eq!(lines[7], format!("    {words}"));
        }
    }

    #[test]
    fn a_for_that_goes_from_pin_to_pin_keeps_its_line() {
        let by_pin = repeated_by("for spot in [5, 6, 7] {");
        for line in [
            "let mut servo = Servo::new(spot);",
            "let mut servo = Servo::new(spot as u8);",
        ] {
            let mended = after_in(&by_pin, line).expect("the line as it is");
            assert_eq!(mended.lines().nth(8).map(str::trim), Some(line));
        }
        // Made of it on the way.
        let by_number = repeated_by("for index in 0..3 {").replace("let far = 7;", "let far = PINS[index];");
        assert!(after_in(&by_number, "let mut servo = Servo::new(far);").is_some());
        // In a `loop` the same pins come again, and the line cannot be moved.
        let twice = SKETCH
            .replace("let far = 7;", "for spot in [5, 6, 7] {")
            .replace("wait_ms(500);", "wait_ms(500);\n        }");
        assert_eq!(after_in(&twice, "let mut servo = Servo::new(spot);"), None);
    }

    #[test]
    fn a_line_that_takes_no_pin_stays_where_it_is() {
        let mended = after("servo.turn_to(90, 500);").expect("the line as it is");
        assert_eq!(mended.lines().nth(8), Some("        servo.turn_to(90, 500);"));
        // The board of another crate has other words.
        assert!(after("let level = port.input(5);").is_some());
    }
}
