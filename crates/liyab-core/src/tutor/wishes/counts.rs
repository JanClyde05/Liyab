//! How often something happens: "count how many times i press the button", "count the people that walk past and show it on the oled".
//!
//! What sets something off is the same here as in `wishes.rs`. It is counted at the moment it begins, and not for as long as it
//! lasts.

use super::*;

/// Words of counting that say nothing of what is counted.
const COUNTS: &str = "count counts counted counting counter how many times often number of track tally total keep record log up each every all together one add adds \
    show shows display displays print prints see on the to it them and result sum amount in for of from please write code screen event events occurs entry entries pulses signals save saves forever running";
const COUNTED_BY: &str = "count counts counted counting counter tally";

/// What is counted, and where the number is shown, where every word of the wish is known.
pub(super) fn counted_in(question: &str) -> Option<(Caused, &'static Place)> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    // To keep something is a complaint in other wishes, and here it is what is asked for.
    let mut said = question.to_lowercase();
    for (long, short) in [
        ("keep track of every time", "count when"),
        ("keep track of each time", "count when"),
        ("keep track of", "count"),
        ("keep running total of", "count"),
        ("keep a running total of", "count"),
        ("running total of", "count"),
        ("the number of", "count"),
        ("keep count", "count"),
        ("keep a count", "count"),
        ("track door entries", "count door entries"),
    ] {
        said = said.replace(long, short);
    }
    let mut words = words_in(&said);
    // "Every second" says how often it is shown, and it is shown as soon as it changes.
    take_times(&mut words)?;
    let how_many = words.windows(2).any(|pair| pair[0] == "how" && is_in(&pair[1], "many often"));
    let counts = has(COUNTED_BY, &words) || (how_many && has("track print show display log", &words));
    if words.len() > 24 || !counts || has(REFUSED, &words) || has("down startup every-other", &words) || words.first().is_some_and(|first| is_in(first, "is are will was has my does did")) {
        return None;
    }
    let place = pieces().place.iter().find(|place| is_said(&place.ways, &words) && (place.name != "in the Serial tab" || !has("oled lcd screen", &words)));
    // What is left without the words of counting and of the place is what is counted.
    let left: Vec<String> = words
        .iter()
        .filter(|word| !is_in(word, COUNTS) && !is_in(word, ASK) && !matches!(word.as_str(), "when" | "while") && !place.is_some_and(|place| belongs(word, &place.ways, &place.beside)))
        .cloned()
        .collect();
    if left.is_empty() || left.iter().any(|word| number(word).is_some()) {
        return None;
    }
    // "A counter for the door": each time it opens.
    let mut left = left;
    if left.iter().all(|word| is_in(word, "door doors window gate drawer fridge lid")) {
        left.push("opens".into());
    }
    Some((cause_in(&left)?, place.or_else(|| pieces().place.first())?))
}

pub(super) fn count_made(caused: &Caused, place: &'static Place, draft: &mut Draft) -> Made {
    let cause = caused.cause;
    let filled = |piece: &str| {
        let limit = caused.limit.unwrap_or(cause.limit);
        piece.replace("{limit}", &limit.to_string()).replace("{back}", &back_of(limit, cause.gap).to_string()).replace("{thing}", &caused.thing)
    };
    if place.write.contains("write!(") {
        draft.setup.push("use core::fmt::Write;  // for write!, which puts a number into the text".into());
    }
    let seen = caused.seen();
    draft.take_at(&seen.setup, &seen.part, &seen.short, cause.bus, &[], caused.pin);
    draft.take(&place.setup, &place.part, &place.short, place.bus);
    draft.say(&filled(&cause.told));
    draft.say(&place.told);
    let write = place.write.replace("{text}", "{}").replace("{plot}", "count={}").replace("{value}", "count").replace("{digits}", "count");
    let one_more = joined(&["count += 1;".into(), write]);
    let (test, over) = (without_the_line(&filled(&seen.test)), filled(&cause.over));
    let (before, choice) = match cause.kind {
        Kind::Moment => ("", format!("if {test} {{\n{}}}", moved_in(&joined(&[one_more, cause.after.clone()]), 1))),
        Kind::State => ("let mut was_so = false;", format!("let is_so = {test};\nif is_so && !was_so {{  // it has just begun\n{}}}\nwas_so = is_so;", moved_in(&one_more, 1))),
        Kind::Level => (
            "let mut is_counted = false;",
            format!("if {test} && !is_counted {{\n{}    is_counted = true;\n}} else if {over} {{\n    is_counted = false;\n}}", moved_in(&one_more, 1)),
        ),
    };
    let pause = wait(cause.look);
    let body = if cause.read.contains("continue") { [pause, cause.read.clone(), choice] } else { [cause.read.clone(), choice, pause] };
    let mut code = draft.setup.clone();
    code.push("let mut count = 0;".into());
    if !before.is_empty() {
        code.push(before.into());
    }
    code.push(format!("loop {{\n{}}}", moved_in(&joined(&body), 1)));
    Made { title: format!("How often {}, {}", filled(&cause.said), place.name), voice: "wish-count", code: code.join("\n"), lesson: &cause.lesson }
}

/// Every cause counted in the Serial tab, and one of them in every place, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let counted = |cause: &'static Cause, place: &'static Place| {
        let caused = Caused { cause, limit: None, back: None, upper: None, thing: "door".into(), held_for: None, pin: None, is_a_moment: false };
        (format!("how often {} {}", cause.name, place.name), count_made(&caused, place, &mut Draft::on(on)).code)
    };
    let pieces = pieces();
    let mut programs: Vec<_> = pieces.cause.iter().map(|cause| counted(cause, &pieces.place[0])).collect();
    programs.extend(pieces.place.iter().skip(1).map(|place| counted(&pieces.cause[0], place)));
    programs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_happens_is_counted_when_it_begins() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        for (question, title, pieces) in [
            ("count how many times i press the button", "How often the button is pressed, in the Serial tab", &["let mut count = 0;", "if board.button.was_pressed() {\n        count += 1;\n        println!(\"{}\", count);"][..]),
            ("count motion events", "How often somebody moves, in the Serial tab", &["if is_so && !was_so {  // it has just begun\n        count += 1;"][..]),
            ("count every clap and show it on the oled", "How often it hears a clap, on the OLED", &["screen.go_to(0, 0);", "count += 1;"][..]),
            ("count how often the door opens on the tm1637", "How often the door is open, on the four digits", &["digits.show_number(count);"][..]),
            ("keep track of how many people walk by", "How often somebody moves, in the Serial tab", &["motion.is_high()"][..]),
            ("can you make a program that counts every time i push the button", "How often the button is pressed, in the Serial tab", &["count += 1;"][..]),
            ("counter for the button presses on the lcd", "How often the button is pressed, on the LCD", &["Lcd::new(&bus)"][..]),
            ("keep track of every time the door shuts", "How often the door is shut, in the Serial tab", &["door.is_low()"][..]),
            ("count how many times the magnet passes by", "How often a magnet is near, in the Serial tab", &["hall.is_low()"][..]),
            ("make a counter for the door", "How often the door is open, in the Serial tab", &["door.is_high()"][..]),
            ("count people walking through the door", "How often somebody moves, in the Serial tab", &["motion.is_high()"][..]),
            ("keep track of button presses forever", "How often the button is pressed, in the Serial tab", &["count += 1;"][..]),
            ("print the number of button presses to the serial monitor every second", "How often the button is pressed, in the Serial tab", &["count += 1;"][..]),
            ("count how often the button on pin 4 is pressed", "How often the button is pressed, in the Serial tab", &["Button::at(4)", "if button.was_pressed()"][..]),
        ] {
            let told = answer(question, board).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
        }
        for question in ["count to ten", "count down from 10", "why does it count twice when i press the button", "count the letters of a word", "how do i count", "is there a counter for the button"] {
            assert!(answer(question, board).is_none_or(|told| !told.title.starts_with("How often")), "{question}");
        }
    }
}
