//! A pin is given out once.
//!
//! `if Button::at(board.pin(5)).is_pressed() {` inside the loop builds, and stops the program on
//! the second round: "Pin 5 is already in use by another part of the program." The compiler does
//! not see that, and neither does a rule that only looks at its own word. So whatever rule a
//! line comes from, it is looked at here before it is offered.
//!
//! A line that makes one thing with a name goes above the loop, where it belongs. With any other
//! the words speak alone.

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
    let Some((board, _)) = sheet.board() else {
        return Mend::Own(fix);
    };
    let takes_a_pin = |line: usize| {
        let bare = sheet.bare(line);
        GIVES_OUT.iter().any(|word| bare.contains(&format!("{board}.{word}(")))
    };
    let shown = fix.shown(known.text());
    let mut again = shown
        .iter()
        .map(|(line, _)| *line)
        .filter(|line| takes_a_pin(*line) && sheet.loop_around(*line).is_some());
    match (again.next(), again.next()) {
        (None, _) => Mend::Own(fix),
        (Some(line), None) => moved_up(&fix, line, known, &sheet).unwrap_or(Mend::Drop),
        _ => Mend::Drop,
    }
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
    let is_made_inside = |name: &String| {
        let made = mended.made(name, line - 1);
        made.is_some_and(|made| made.word == "let" && made.line >= place)
    };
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
        let known = Known::of(SKETCH);
        let sheet = Sheet::of(&known);
        let change = sheet.line_anew(9, &format!("        {line_anew}"));
        match given_out_once(own(vec![change], "The same, made with its own word."), &known) {
            Mend::Own(fix) => fix.applied(SKETCH).map(|(text, _)| text),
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
    fn a_line_that_takes_no_pin_stays_where_it_is() {
        let mended = after("servo.turn_to(90, 500);").expect("the line as it is");
        assert_eq!(mended.lines().nth(8), Some("        servo.turn_to(90, 500);"));
        // The board of another crate has other words.
        assert!(after("let level = port.input(5);").is_some());
    }
}
