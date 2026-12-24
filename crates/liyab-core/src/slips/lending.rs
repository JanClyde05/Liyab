//! What a function is handed: a copy, the thing itself, or a loan of it. And the copies that a
//! `for` hands out of a list.

use super::sketch::{arguments_bare, bracket_around, bracketed_bare, is_a_name, names_in, places_of, value_before};
use super::takes::{beginnings, made_to_change};
use super::*;

/// The signs that give a name a new value, with the space behind them.
const SETS: [&str; 6] = ["= ", "+= ", "-= ", "*= ", "/= ", "%= "];

/// One value that a function of the sketch takes.
struct Given {
    function: String,
    /// The line the function begins on.
    line: usize,
    /// Which of its values it is, counted from zero.
    which: usize,
    name: String,
    kind: String,
    /// The columns `name: Kind` stands at in that line: the first, and the one behind it.
    from: usize,
    to: usize,
}

impl Given {
    fn of(sheet: &Sheet, line: usize, function: &str, which: usize) -> Option<Given> {
        let bare = sheet.bare(line);
        let open = places_of(bare, function).first()? + function.chars().count();
        let (inside, taken) = bracketed_bare(&cut(bare, open, usize::MAX))?;
        let all = arguments_bare(&inside);
        let written = all.get(which)?;
        let (name, kind) = written.split_once(':')?;
        let name = name.trim();
        let name = name.strip_prefix("mut ").unwrap_or(name).trim();
        let kind = kind.trim();
        let back = cut(bare, open + taken, usize::MAX);
        let hands_it_back = back
            .split_once("->")
            .is_some_and(|(_, back)| names_in(back).iter().any(|word| word == kind));
        let is_a_method = names_in(all.first()?).iter().any(|word| word == "self");
        if is_a_method || hands_it_back || !is_a_name(name) || kind.starts_with('&') {
            return None;
        }
        let from = *beginnings(bare, open)?.get(which)?;
        Some(Given {
            function: function.to_string(),
            line,
            which,
            name: name.to_string(),
            kind: kind.to_string(),
            from,
            to: from + written.chars().count(),
        })
    }

    /// The value lent instead of given: in the function's own line and in every call.
    fn lent(&self, slip: &Slip) -> Option<Vec<Change>> {
        let sheet = &slip.sheet;
        let mut is_changed = names::library(&self.kind).is_some() && self.kind != "I2c";
        for line in self.line..=sheet.last_of(self.line) {
            let bare = sheet.bare(line);
            for column in places_of(bare, &self.name) {
                if line == self.line && column < self.to {
                    continue;
                }
                // Handed on as a whole: that is not for here.
                let behind = cut(bare, column + self.name.chars().count(), usize::MAX);
                let asked = behind.strip_prefix('.')?;
                let word = names_in(asked).into_iter().next()?;
                let rest = asked[word.len()..].trim_start();
                let gets_a_value = SETS.iter().any(|sign| rest.starts_with(sign));
                let may_change_it = sheet
                    .function_line(&word)
                    .is_some_and(|line| sheet.bare(line).contains("&mut self"));
                is_changed |= gets_a_value || may_change_it;
            }
        }
        let loan = if is_changed { "&mut " } else { "&" };
        let anew = format!("{}: {loan}{}", self.name, self.kind);
        let mut changes = vec![sheet.change(self.line, self.from, self.to, anew)];
        changes.extend(self.in_every_call(slip, loan, false)?);
        Some(changes)
    }

    fn in_every_call(&self, slip: &Slip, loan: &str, only_names: bool) -> Option<Vec<Change>> {
        let sheet = &slip.sheet;
        let mut changes: Vec<Change> = Vec::new();
        for (number, column) in sheet.places_of(&self.function) {
            let bare = sheet.bare(number);
            let open = column + self.function.chars().count();
            let is_a_call = cut(bare, open, open + 1) == "(" && !cut(bare, 1, column).ends_with('.');
            if number == self.line || !is_a_call {
                continue;
            }
            let from = *beginnings(bare, open)?.get(self.which)?;
            let handed = cut(bare, from, usize::MAX);
            let of = names_in(&handed).into_iter().next()?;
            if handed.starts_with('&') {
                return None;
            }
            if only_names {
                let is_alone = handed.strip_prefix(of.as_str())?.starts_with([',', ')']);
                let is_made_here = sheet.made(&of, number).is_some_and(|made| made.word == "let");
                if !is_alone || !is_made_here {
                    return None;
                }
            }
            let made = (loan == "&mut ").then(|| made_to_change(slip, &of, number)).flatten();
            for change in [Some(sheet.change(number, from, from, loan)), made]
                .into_iter()
                .flatten()
            {
                if !changes.contains(&change) {
                    changes.push(change);
                }
            }
        }
        (!changes.is_empty()).then_some(changes)
    }
}

/// `Light::at(spot)` for the second time, `spot.high()` after a part was made on it: a part keeps
/// its pin.
pub(super) fn a_pin_that_is_gone(slip: &Slip) -> Option<Found> {
    let kind = slip.mark_saying("move occurs because")?.label.split('`').nth(3)?;
    let mark = slip.mark_saying("value moved here")?;
    if super::kinds::thing_of(slip, kind) != Some("Pin") {
        return None;
    }
    let its_word = pins::leg(&slip.sheet, mark.line, mark.column)?.word;
    let owner = its_word.owner.as_str();
    if mark.label.contains("previous iteration") {
        return say(words::PART_MADE_EACH_ROUND, Mend::Drop);
    }
    let another = pins::leg(&slip.sheet, slip.line, slip.column);
    let between = cut(slip.sheet.bare(slip.line), mark.end_column, slip.column);
    if another.is_some() && mark.line == slip.line && !between.contains("::") {
        return say(pins::a_pin_for_each(its_word, words::ONE_PIN_FOR_EACH), Mend::Drop);
    }
    // The name behind the `let` of the first part.
    let line = slip.sheet.bare(mark.line);
    let made = line.split_once("let ").and_then(|(_, made)| made.split_once('='));
    let part = made.map(|(name, _)| name.trim().trim_start_matches("mut ").trim());
    let part = part.filter(|name| is_a_name(name));
    let title = sketch::titled(
        format!("This pin belongs to the `{owner}` that was made on it"),
        words::PIN_IS_GONE.title,
    );
    // `relay.high()` once `lamp` was made on it is `lamp.on()`.
    let asked = calls::Asked::of(&slip.behind());
    let is_there = |part: &&str| {
        slip.sheet
            .things_of(owner, slip.line)
            .iter()
            .any(|(name, _)| name == part)
    };
    if let (Some(part), Some(asked)) = (part.filter(is_there), &asked) {
        if calls::does(owner, &asked.word).is_some() || calls::in_its_words(owner, asked).is_some() {
            let change = things::asked_of(slip, part, owner, Some(asked));
            let help = Help {
                title,
                ..words::PIN_IS_GONE
            };
            let mend = own(vec![change], "The part has the pin now, so it is the one to ask.");
            return say_with_line(slip, help, mend);
        }
    }
    let mut steps = Vec::new();
    if let Some(leg) = &another {
        let other = things::free_pins(slip, false, 1, |_| true).map_or("6".to_string(), |pins| pins.concat());
        if super::pins::pins_of(leg.word) == [1] {
            steps.push(format!(
                "Give this one a pin of its own: `{}::{}({other})`.",
                leg.word.owner, leg.word.name
            ));
        } else {
            steps.push(format!("Give this one pins of its own, such as `{other}`."));
        }
    }
    if let Some(part) = part {
        steps.push(if another.is_some() {
            format!("If both are meant to be one and the same, `{part}` is there already: use that.")
        } else {
            format!("Ask the part that has it: `{part}`. Its card in the Libraries list shows its words.")
        });
    }
    let help = Help {
        title,
        ..words::PIN_IS_GONE
    };
    if steps.is_empty() {
        return say(help, Mend::Drop);
    }
    let help = Help {
        try_this: kept_steps(steps.into_iter().map(kept).collect()),
        ..help
    };
    say(help, Mend::Drop)
}

/// A value handed to a function in one round of the loop, and gone in the next.
pub(super) fn given_away(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let mark = slip.mark_saying("value moved here")?;
    let bare = sheet.bare(mark.line);
    let ('(', open) = bracket_around(bare, mark.column)? else {
        return None;
    };
    let which = beginnings(bare, open)?.iter().position(|from| *from == mark.column)?;
    let function = names_in(&cut(bare, 1, open)).pop()?;
    let given = Given::of(sheet, sheet.function_line(&function)?, &function, which)?;
    let is_of_the_sketch = ["struct", "enum"]
        .iter()
        .any(|word| sheet.type_line(word, &given.kind).is_some());
    if let Some(change) = is_of_the_sketch
        .then(|| sheet.derive_above(&given.kind, "Clone, Copy"))
        .flatten()
    {
        let says = "A copy goes to the function, and the name keeps its value.";
        return say(words::NOT_COPIED, own(vec![change], says));
    }
    only(own(
        given.lent(slip)?,
        "The function borrows it, and each line that calls it lends it.",
    ))
}

/// `fn add_one(count: u32) { count += 1; }`: what is counted there is a copy.
pub(super) fn changes_a_copy(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let name = if slip.has("immutable argument") {
        slip.name(0)
    } else if slip.begins("cannot assign to") && slip.has("is not declared as mutable") {
        slip.name(1)
    } else {
        return None;
    };
    let line = sheet.function_of(slip.line)?;
    let header = sheet.bare(line);
    let function = names_in(header).into_iter().skip_while(|word| word != "fn").nth(1)?;
    let open = places_of(header, &function).first()? + function.chars().count();
    let (inside, _) = bracketed_bare(&cut(header, open, usize::MAX))?;
    let is_it = |one: &String| names_in(one).first().is_some_and(|first| first == name);
    let which = arguments_bare(&inside).iter().position(is_it)?;
    let given = Given::of(sheet, line, &function, which)?;
    if header.contains("->") {
        return None;
    }
    let long = name.chars().count();
    let mut changes = vec![sheet.change(line, given.from, given.to, format!("{name}: &mut {}", given.kind))];
    for number in line + 1..=sheet.last_of(line) {
        let bare = sheet.bare(number);
        let places = places_of(bare, name);
        if places.is_empty() {
            continue;
        }
        // Used in any other way it is a copy on purpose.
        let mut behind = bare.trim_start().strip_prefix(name)?;
        if behind.starts_with('[') {
            let long: usize = behind.chars().take(bracketed_bare(behind)?.1).map(char::len_utf8).sum();
            behind = &behind[long..];
        } else if let Some(rest) = behind.strip_prefix('.') {
            behind = rest.trim_start_matches(|letter: char| letter.is_alphanumeric() || letter == '_');
        }
        if !SETS.iter().any(|sign| behind.trim_start().starts_with(sign)) {
            return None;
        }
        for column in places {
            let next = cut(bare, column + long, column + long + 1);
            if next != "[" && next != "." {
                changes.push(sheet.change(number, column, column, "*"));
            }
        }
    }
    changes.extend(given.in_every_call(slip, "&mut ", true)?);
    let says = "The function borrows it, changes it itself, and each line that calls it lends it.";
    say(words::CHANGES_A_COPY, own(changes, says))
}

/// `width = width;` in `fn set(&mut self, width: i32)`.
pub(super) fn set_in_self(slip: &Slip) -> Option<Found> {
    let name = slip.has("immutable argument").then(|| slip.name(0))?;
    let sheet = &slip.sheet;
    let line = sheet.function_of(slip.line)?;
    let header = sheet.bare(line);
    let parts = sheet.inside_of("struct", &structs::type_around(sheet, line)?)?;
    let has_self = names_in(header).iter().any(|word| word == "self");
    if !has_self || !parts.iter().any(|part| part == name) {
        return None;
    }
    let mut changes = vec![slip.before_mark("self.")];
    if let Some(at) = header.find("&self") {
        let column = header[..at].chars().count() + 2;
        changes.push(sheet.change(line, column, column, "mut "));
    }
    let says = "The part of the struct gets the value that was handed in.";
    say_with_line(slip, words::SELF_NEEDED, own(changes, says))
}

/// `for value in list { value += 1; }`: what changes is a copy.
pub(super) fn changed_in_a_for(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let name = slip.has("cannot assign twice").then(|| slip.name(0))?;
    let mark = slip.mark_saying("first assignment to")?;
    let bare = sheet.bare(mark.line);
    let (walks, behind) = bare.trim_start().strip_prefix("for ")?.split_once(" in ")?;
    let list = behind.trim_end().strip_suffix('{')?.trim();
    if walks.trim() != name {
        return None;
    }
    if list.contains("..") {
        return say(words::COUNTED_BY_FOR, Mend::Drop);
    }
    let is_made_here = sheet.made(list, mark.line).is_some_and(|made| made.word == "let");
    if !is_a_name(list) || !is_made_here {
        return say(words::CHANGED_IN_A_LIST, Mend::Drop);
    }
    let at = *places_of(bare, list).last()?;
    let mut changes = vec![sheet.change(mark.line, at, at, "&mut ")];
    changes.extend(made_to_change(slip, list, mark.line));
    for line in mark.line + 1..sheet.last_of(mark.line) {
        let bare = sheet.bare(line);
        for column in places_of(bare, name) {
            if cut(bare, column + name.chars().count(), column + name.chars().count() + 1) != "." {
                changes.push(sheet.change(line, column, column, "*"));
            }
        }
    }
    let says = "The list lends its values one by one, and the star reaches each of them.";
    say(words::CHANGED_IN_A_LIST, own(changes, says))
}

/// What a `for` or a `filter` lends out of a list, used as if it were the value itself.
pub(super) fn from_a_list(slip: &Slip) -> Option<Found> {
    the_pair_turned(slip)
        .or_else(|| added_up(slip))
        .or_else(|| reached_to_compare(slip))
}

/// `for (value, place) in list.iter().enumerate()`: the place comes first.
fn the_pair_turned(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    let name = slip.marked();
    if !slip.label.contains("found `usize`") || !is_a_name(&name) {
        return None;
    }
    let is_around = |line: &usize| {
        let bare = sheet.bare(*line).trim_start();
        bare.starts_with("for (") && bare.contains(".enumerate()") && sheet.last_of(*line) >= slip.line
    };
    let line = (1..slip.line).rev().find(is_around)?;
    let bare = sheet.bare(line);
    let open = bare.chars().position(|letter| letter == '(')? + 1;
    let (inside, taken) = bracketed_bare(&cut(bare, open, usize::MAX))?;
    let [first, second] = <[String; 2]>::try_from(arguments_bare(&inside)).ok()?;
    if first != name || !is_a_name(&second) {
        return None;
    }
    let mut changes = vec![sheet.change(line, open, open + taken, format!("({second}, {first})"))];
    if bare.contains(".iter()") {
        changes.push(slip.before_mark("*"));
    }
    say(
        words::PAIR_TURNED,
        own(changes, "The place first, then what stands there."),
    )
}

/// `sum = value;` where a `for` lends the values one by one.
fn added_up(slip: &Slip) -> Option<Found> {
    const ADDED: [&str; 3] = ["sum", "total", "average"];
    const NUMBERS: [&str; 11] = [
        "{integer}",
        "{float}",
        "i32",
        "u32",
        "f32",
        "u8",
        "u16",
        "i16",
        "usize",
        "u64",
        "i64",
    ];
    let is_a_lent_number = NUMBERS
        .iter()
        .any(|kind| slip.label.contains(&format!("found `&{kind}`")));
    let before = slip.before();
    let name = before.trim().strip_suffix('=')?.trim();
    let walks = format!("for {} in ", slip.marked());
    let is_walked =
        |line: usize| slip.sheet.bare(line).trim_start().starts_with(&walks) && slip.sheet.last_of(line) >= slip.line;
    if !is_a_lent_number || !is_a_name(name) || !(1..slip.line).any(is_walked) {
        return None;
    }
    if ADDED.iter().any(|word| name.contains(word)) {
        let change = slip.sheet.change(slip.line, slip.column - 2, slip.column - 1, "+=");
        return say_with_line(
            slip,
            words::ADDS_UP,
            own(vec![change], "Every round adds one more value."),
        );
    }
    say_with_line(
        slip,
        words::POINTS_TO,
        own(vec![slip.before_mark("*")], "The star reaches the number itself."),
    )
}

/// `list.iter().filter(|value| value > 3)`: what is compared is lent.
fn reached_to_compare(slip: &Slip) -> Option<Found> {
    let wanted = *in_backticks(slip.label).first()?;
    let loans = wanted.chars().take_while(|letter| *letter == '&').count();
    let is_a_number = slip.label.ends_with("found integer") || slip.label.ends_with("found floating-point number");
    if loans == 0 || !matches!(&wanted[loans..], "_" | "{integer}" | "{float}") || !is_a_number {
        return None;
    }
    let bare = slip.bare();
    let before = cut(&bare, 1, slip.column);
    let ahead = before.trim_end();
    let sign = [">=", "<=", "==", "!=", ">", "<"]
        .into_iter()
        .find(|sign| ahead.ends_with(sign))?;
    let from = value_before(&bare, ahead.chars().count() - sign.len() + 1)?;
    let change = slip.sheet.change(slip.line, from, from, "*".repeat(loans));
    say_with_line(
        slip,
        words::POINTS_TO,
        own(vec![change], "The stars reach the number itself."),
    )
}

/// `str` without its `&`, wherever the sketch writes it: `&str`, and `&'static str` where the
/// text has to stay for good, in a struct and where a function hands it back.
pub(super) fn texts_held(sheet: &Sheet) -> Vec<Change> {
    let mut changes = Vec::new();
    for (line, column) in sheet.places_of("str") {
        let bare = sheet.bare(line);
        let before = cut(bare, 1, column);
        let before = before.trim_end();
        let is_behind_a_colon = before.ends_with([':', '[', '(', ',']) && !before.ends_with("::");
        let is_a_kind = is_behind_a_colon || before.ends_with("->") || before.ends_with("Option<");
        if !is_a_kind || cut(bare, column + 3, usize::MAX).starts_with("::") {
            continue;
        }
        let is_made_here = ["const ", "static ", "let ", "fn "]
            .iter()
            .any(|word| before.contains(word));
        let is_a_part = sheet.function_of(line).is_none() && !is_made_here;
        let put = if before.contains("->") || is_a_part {
            "&'static "
        } else {
            "&"
        };
        changes.push(sheet.change(line, column, column, put));
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_main, in_the_loop, ByHand};

    const GONE: &str = "move occurs because `spot` has type `liyab::Pin`, which does not implement the `Copy` trait";

    /// `spot` is made, handed over and wanted once more, in this order.
    fn wanted_again(lines: &str) -> ByHand {
        let lines: String = lines.lines().map(|line| format!("    {line}\n")).collect();
        let sketch = in_main(&format!("    let ‹spot› = board.pin(5);\n{lines}    loop {{}}\n"));
        error("E0382", "use of moved value: `spot`", &sketch).labels(&[
            "value used here after move",
            GONE,
            "value moved here",
        ])
    }

    fn steps(slip: &ByHand) -> String {
        let help = slip.found().and_then(|found| found.help).expect("words");
        help.try_this.join("\n")
    }

    #[test]
    fn a_pin_stays_with_the_part_that_was_made_on_it() {
        // Two parts: the second needs a pin of its own, and which one that is, is not known.
        let slip = wanted_again("let mut lamp = Light::at(‹spot›);\nlet mut door = Button::at(«spot»);");
        assert_eq!(slip.title(), "This pin belongs to the `Light` that was made on it");
        assert!(steps(&slip).contains("`Button::at(PIN_B)`"), "{}", steps(&slip));
        assert!(steps(&slip).contains("`lamp` is there already"), "{}", steps(&slip));
        assert!(slip.lines().is_empty(), "{:?}", slip.lines());
        // The pin itself: what is asked of it, the part can do.
        let slip = wanted_again("let mut lamp = Light::at(‹spot›);\n«spot».high();");
        assert_eq!(slip.lines(), ["lamp.on();"]);
        // A servo is turned, and knows no high.
        let slip = wanted_again("let mut servo = Servo::new(‹spot›);\n«spot».high();");
        assert!(slip.lines().is_empty(), "{:?}", slip.lines());
        assert!(steps(&slip).contains("`servo`"), "{}", steps(&slip));
    }

    #[test]
    fn two_wires_of_a_part_do_not_share_a_pin() {
        let slip = wanted_again("let mut far = Ultrasonic::new(‹spot›, «spot»);");
        assert_eq!(slip.title(), "Each wire of a part needs a pin of its own");
        assert!(
            steps(&slip).contains("`Ultrasonic::new(PIN_A, PIN_B)`"),
            "{}",
            steps(&slip)
        );
        // Two calls on one line are two parts.
        let slip = wanted_again("let lamps = [Light::at(‹spot›), Light::at(«spot»)];");
        assert_eq!(slip.title(), "This pin belongs to the `Light` that was made on it");
    }

    #[test]
    fn a_part_that_is_made_in_every_round_is_told_from_two_parts() {
        let sketch = in_the_loop("let mut lamp = Light::at(«spot»);")
            .replace("    loop {", "    let ‹spot› = board.pin(5);\n    loop {");
        let slip = error("E0382", "use of moved value: `spot`", &sketch)
            .labels(&["value moved here, in previous iteration of loop", GONE]);
        assert_eq!(
            slip.title(),
            "The part is made anew in every round, and has its pin already"
        );
    }
}
