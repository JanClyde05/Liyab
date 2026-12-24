//! What stands where a part of the libraries takes the I2C bus, and is none.
//!
//! A display or a sensor on the bus has no pins of its own. It borrows the bus, `Oled::new(&bus)`,
//! and shares its two wires with the others. What people write there instead comes from other
//! libraries: the two pins, the address, the size of the glass, the whole board. The compiler
//! says of all of them only that they are no bus.

use super::kinds::{sort_of, thing_of, whole_of, Sort};
use super::names::{brackets_at, makers_of};
use super::pins::number_asked_for;
use super::sketch::{arguments, bracket_around, is_a_name, titled, value_before};
use super::*;

/// The names of the two pins that every board has for the bus.
const ITS_PINS: [&str; 2] = ["SDA", "SCL"];

/// The sizes an LCD is sold in: so many letters, so many rows.
const SIZES_OF_AN_LCD: [[&str; 2]; 2] = [["16", "2"], ["20", "4"]];

/// The addresses that a part on the bus can have.
const ADDRESSES: std::ops::RangeInclusive<u8> = 0x03..=0x77;

/// A longer line is no easy reading in a step.
const READABLE: usize = 72;

/// The call that makes a part which hangs on the bus.
struct Call<'s, 'a> {
    slip: &'s Slip<'a>,
    part: &'static str,
    /// The columns of its line it goes from and to, with the brackets.
    from: usize,
    to: usize,
    handed: Vec<String>,
}

/// The part that is made by a path like `Oled::new`, when it hangs on the bus.
fn made_with_it(sheet: &Sheet, path: &str) -> Option<&'static str> {
    let (part, maker) = path.rsplit_once("::")?;
    let part = part
        .rsplit(|letter: char| !(letter.is_alphanumeric() || letter == '_'))
        .next()?;
    if sheet.known.makes(part) {
        return None;
    }
    let mut words = makers_of(part).into_iter();
    let word = words.find(|word| word.name == maker && word.written.contains("(bus: "))?;
    Some(word.owner.as_str())
}

/// `Oled::new(PIN_A)`: something else stands where the bus belongs.
pub(super) fn found(slip: &Slip) -> Option<Found> {
    let kind = slip.name(0).strip_suffix(": embedded_hal::i2c::I2c")?;
    // A type of the sketch, or one from another crate, may be meant to do the work of a bus.
    let is_of_the_libraries = thing_of(slip, kind).is_some();
    if !is_of_the_libraries && matches!(sort_of(kind), Sort::Other | Sort::Function) {
        return None;
    }
    let mark = slip.mark_saying("introduced by this call")?;
    if mark.line != slip.line || mark.end_line != slip.line {
        return None;
    }
    Call::at(slip, mark.column, mark.end_column)?.with_the_bus()
}

/// `Oled::new()`, `Oled::new(&bus, 0x3C)`, `Lcd::new(&bus, 16, 2)`: too few or too many values.
pub(super) fn with_other_values(slip: &Slip) -> Option<Found> {
    Call::at(slip, slip.column, slip.end_column)?.with_the_bus()
}

/// `Oled::new(I2c)` and `Oled::new(&Wire)`: a word for the bus that is no bus of this sketch.
pub(super) fn by_name(slip: &Slip, name: &str) -> Option<Found> {
    if !matches!(name, "I2c" | "Wire" | "Wire1") || slip.sheet.known.makes(name) {
        return None;
    }
    let bare = slip.bare();
    let ('(', open) = bracket_around(&bare, slip.column)? else {
        return None;
    };
    Call::at(slip, value_before(&bare, open)?, open)?.with_the_bus()
}

impl<'s, 'a> Call<'s, 'a> {
    /// The call whose path begins at a column, and whose brackets open at another.
    fn at(slip: &'s Slip<'a>, from: usize, open: usize) -> Option<Self> {
        let part = made_with_it(&slip.sheet, &cut(slip.source, from, open))?;
        let (inside, to) = brackets_at(slip, open)?;
        let mut handed = arguments(&inside);
        handed.retain(|value| !value.is_empty());
        Some(Call {
            slip,
            part,
            from,
            to,
            handed,
        })
    }

    /// The address among the values: a number written like `0x3C`, or a name for one.
    fn address(&self) -> Option<String> {
        let is_one = |value: &str| {
            let digits = value.strip_prefix("0x").or(value.strip_prefix("0X"))?;
            u8::from_str_radix(digits, 16)
                .ok()
                .filter(|number| ADDRESSES.contains(number))
        };
        let slip = self.slip;
        self.handed.iter().find_map(|value| {
            if is_one(value).is_some() {
                return Some(value.clone());
            }
            let made = slip.sheet.made(value, slip.line).filter(|_| is_a_name(value))?;
            is_one(&made.value).map(|_| things::as_a_pin(slip, value))
        })
    }

    /// The two pins that were handed over, as the board takes them for its bus: `8` and `9` for
    /// `board.pin(8), board.pin(9)`.
    fn two_pins(&self) -> Option<[String; 2]> {
        let slip = self.slip;
        let as_a_pin = |value: &String| {
            let number = number_asked_for(value).unwrap_or(value);
            let is_a_number =
                whole_of(number).is_some_and(|number| (0..=i64::from(things::LAST_PIN)).contains(&number));
            (is_a_number || things::is_a_pins_name(slip, number)).then(|| number.to_string())
        };
        let [first, second, ..] = self.handed.as_slice() else {
            return None;
        };
        let is_a_size = self.part == "Lcd" && SIZES_OF_AN_LCD.contains(&[first.as_str(), second.as_str()]);
        if is_a_size {
            return None;
        }
        Some([as_a_pin(first)?, as_a_pin(second)?])
    }

    /// The call as it should be: `Oled::new(&bus)`, and `Oled::at(&bus, 0x3C)` when the address was
    /// handed over.
    fn anew(&self, bus: &str) -> String {
        let part = self.part;
        let takes_an_address = makers_of(part).iter().any(|word| word.name == "at");
        match self.address().filter(|_| takes_an_address) {
            Some(address) => format!("{part}::at(&{bus}, {address})"),
            None => format!("{part}::new(&{bus})"),
        }
    }

    /// The whole line with the call written anew, when it can be read in a sentence.
    fn line_with(&self, call: &str) -> String {
        let source = self.slip.source;
        let line = format!(
            "{}{call}{}",
            cut(source, 1, self.from),
            cut(source, self.to, usize::MAX)
        );
        let line = line.trim();
        let is_readable = line.chars().count() <= READABLE && !line.contains('`');
        if is_readable { line } else { call }.to_string()
    }

    fn with_the_bus(&self) -> Option<Found> {
        let slip = self.slip;
        let general = words::ON_THE_BUS;
        let buses = slip.sheet.things_of("I2c", slip.line);
        let called = |call: &str| Help {
            title: titled(format!("`{}` hangs on the I2C bus: `{call}`", self.part), general.title),
            ..general
        };
        match buses.as_slice() {
            [(bus, _)] => {
                let call = self.anew(bus);
                let mut steps = vec![kept(format!("Write `{}`.", self.line_with(&call)))];
                steps.extend(self.with_its_address(&call));
                let help = Help {
                    try_this: kept_steps(steps),
                    ..called(&call)
                };
                let change = slip.sheet.change(slip.line, self.from, self.to, call);
                say(help, own(vec![change], "It borrows the bus, and finds its part there."))
            }
            [] => {
                let call = self.anew("bus");
                let [data, clock] = self.two_pins().unwrap_or(ITS_PINS.map(str::to_string));
                let line = format!("let bus = board.i2c({data}, {clock});");
                let lines = things::with_its_start(slip, vec![line]);
                let mut steps = things::said_in_steps(slip, "Make the bus", &lines);
                steps.push(format!("Then write `{}`.", self.line_with(&call)));
                let mut steps: Vec<&'static str> = steps.into_iter().map(kept).collect();
                steps.extend(self.with_its_address(&call));
                let help = Help {
                    try_this: kept_steps(steps),
                    ..called(&call)
                };
                let are_free = data != ITS_PINS[0] || ITS_PINS.iter().all(|pin| things::is_free(slip, pin));
                let name_is_free = slip.sheet.every_made("bus").is_empty();
                let changes = things::put_in(slip, &lines).filter(|_| are_free && name_is_free);
                let changes = changes.map(|mut changes| {
                    changes.push(slip.sheet.change(slip.line, self.from, self.to, call));
                    changes
                });
                let says = "The bus is made once, and every part on it borrows it.";
                say(help, own(changes.unwrap_or_default(), says))
            }
            _ => {
                let names: Vec<String> = buses.iter().map(|(name, _)| name.clone()).collect();
                let step = format!(
                    "This sketch has {}: write the one it hangs on, with an `&` before it.",
                    things::in_a_row(&names)
                );
                let help = Help {
                    try_this: kept_steps(vec![kept(step)]),
                    ..called(&self.anew("bus"))
                };
                say(help, Mend::Drop)
            }
        }
    }

    /// What to know of its address when one was announced and none was given: `Oled::at(&bus)`.
    fn with_its_address(&self, call: &str) -> Option<&'static str> {
        let asked_for_one = cut(self.slip.source, self.from, self.to).contains("::at(");
        let has_none = call.contains("::new(");
        let step = || {
            kept(format!(
                "`new` takes the address that most of them have. For another one write `{}::at(&bus, 0x..)`, with \
                 the address `bus.scan()` finds.",
                self.part
            ))
        };
        (asked_for_one && has_none).then(step)
    }
}

// ------------------------------------------------------------------------------ the bus given away

/// `Oled::new(bus)` and then `Bh1750::new(bus)`: the first of them keeps it. And `&mut bus` for
/// two parts at once.
pub(super) fn given_away(slip: &Slip) -> Option<Found> {
    let name = slip.name(0);
    let sheet = &slip.sheet;
    let made = sheet.made(name, slip.line)?.line;
    if things::kind_of(&sheet.made(name, slip.line)?.value) != Some("I2c") {
        return None;
    }
    let function = sheet.function_of(slip.line);
    let mut changes = Vec::new();
    for (line, column) in sheet.places_of(name) {
        if line == made || sheet.function_of(line) != function {
            continue;
        }
        let bare = sheet.bare(line);
        let behind = column + name.chars().count();
        let before = cut(bare, 1, column);
        let is_asked = cut(bare, behind, behind + 1) == ".";
        if is_asked || before.ends_with('&') {
            continue;
        }
        let from = if before.ends_with("&mut ") {
            column - "&mut ".len()
        } else {
            column
        };
        let ('(', open) = bracket_around(bare, from)? else {
            return None;
        };
        // Handed to something else, it may well be meant for good.
        made_with_it(sheet, &cut(bare, value_before(bare, open)?, open))?;
        changes.push(sheet.change(line, from, behind, format!("&{name}")));
    }
    let mend = own(changes, "Each part borrows it, and nobody keeps it.");
    say_with_line(slip, words::BUS_IS_LENT, mend)
}

/// `Oled::new(&board.i2c(SDA, SCL))`: a bus without a name is gone at the end of the line.
pub(super) fn gone_at_once(slip: &Slip) -> Option<Found> {
    let made = slip.marked();
    if !made.contains(".i2c(") || !slip.before().ends_with('&') {
        return None;
    }
    let line = format!("let bus = {made};");
    let help = Help {
        try_this: kept_steps(vec![
            kept(format!("Make it {}: `{line}`.", slip.sheet.above_what(slip.line))),
            "Then lend it by its name: `Oled::new(&bus)`.",
        ]),
        ..words::BUS_WITHOUT_A_NAME
    };
    let above = slip.sheet.right_above_the_loop(slip.line, &[line]);
    let changes = above
        .filter(|_| slip.sheet.every_made("bus").is_empty())
        .map(|above| vec![above, slip.at_mark("bus")]);
    say(help, own(changes.unwrap_or_default(), "With a name it stays."))
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_main, in_the_loop, lead_to, ByHand};

    const BUS: &str = "let bus = board.i2c(SDA, SCL);";

    fn below_the_board(lines: &str) -> String {
        let lines: String = lines.lines().map(|line| format!("    {line}\n")).collect();
        in_main(&format!("{lines}    loop {{}}\n"))
    }

    /// Something of another kind where the bus belongs. The call stands between `‹` and `›`.
    fn no_bus(kind: &str, lines: &str) -> ByHand {
        let message = format!("the trait bound `{kind}: embedded_hal::i2c::I2c` is not satisfied");
        error("E0277", &message, &below_the_board(lines)).labels(&[
            "the trait is not implemented for it",
            "required by a bound introduced by this call",
        ])
    }

    fn too_few_or_too_many(lines: &str) -> ByHand {
        let message = "this function takes 1 argument but 2 arguments were supplied";
        error("E0061", message, &below_the_board(lines))
    }

    #[test]
    fn whatever_stands_where_the_bus_belongs_the_part_gets_the_bus() {
        let call = "let mut screen = Oled::new(&bus).unwrap();";
        lead_to(&[
            (
                no_bus("u8", "let mut screen = ‹Oled::new›(«PIN_A»).unwrap();"),
                &[BUS, call],
            ),
            (
                no_bus("{integer}", "let mut screen = ‹Oled::new›(«128», 64).unwrap();"),
                &[BUS, call],
            ),
            (
                no_bus("liyab::Board", "let mut screen = ‹Oled::new›(&mut «board»).unwrap();"),
                &[BUS, call],
            ),
            // It is there already.
            (
                no_bus(
                    "&str",
                    &format!("{BUS}\nlet mut screen = ‹Oled::new›(«\"bus\"»).unwrap();"),
                ),
                &[call],
            ),
            (
                too_few_or_too_many(&format!("{BUS}\nlet mut screen = «Oled::at»(&bus).unwrap();")),
                &[call],
            ),
            // A type of the sketch may do the work of a bus.
            (no_bus("MyBus", "let mut screen = ‹Oled::new›(«own»).unwrap();"), &[]),
        ]);
    }

    #[test]
    fn two_pins_go_to_the_bus_and_an_address_to_the_part() {
        lead_to(&[
            (
                no_bus("{integer}", "let mut light = ‹Bh1750::new›(«8», 9);"),
                &["let bus = board.i2c(8, 9);", "let mut light = Bh1750::new(&bus);"],
            ),
            (
                no_bus(
                    "liyab::Pin",
                    "let mut light = ‹Bh1750::new›(«board.pin(8)», board.pin(9));",
                ),
                &["let bus = board.i2c(8, 9);", "let mut light = Bh1750::new(&bus);"],
            ),
            // The size of an LCD is not two pins.
            (
                no_bus("{integer}", "let mut screen = ‹Lcd::new›(«0x3F», 16, 2).unwrap();"),
                &[BUS, "let mut screen = Lcd::at(&bus, 0x3F).unwrap();"],
            ),
            (
                no_bus("{integer}", "let mut screen = ‹Lcd::new›(«16», 2).unwrap();"),
                &[BUS, "let mut screen = Lcd::new(&bus).unwrap();"],
            ),
            (
                too_few_or_too_many(&format!("{BUS}\nlet mut screen = «Oled::new»(&bus, 0x3D).unwrap();")),
                &["let mut screen = Oled::at(&bus, 0x3D).unwrap();"],
            ),
            // This one has the same address everywhere.
            (
                too_few_or_too_many(&format!("{BUS}\nlet mut clock = «Ds3231::new»(&bus, 0x68);")),
                &["let mut clock = Ds3231::new(&bus);"],
            ),
        ]);
    }

    #[test]
    fn a_word_for_the_bus_that_is_none_becomes_the_bus() {
        let named = |code: &str, name: &str| {
            let line = format!("let mut light = Bh1750::new(«{name}»);");
            error(
                code,
                &format!("cannot find value `{name}` in this scope"),
                &below_the_board(&line),
            )
        };
        let wanted: &[&str] = &[BUS, "let mut light = Bh1750::new(&bus);"];
        lead_to(&[(named("E0425", "Wire"), wanted), (named("E0423", "I2c"), wanted)]);
    }

    #[test]
    fn a_bus_that_was_given_away_is_lent_to_every_part() {
        let given = |code: &str, message: &str, first: &str, second: &str| {
            let lines =
                format!("{BUS}\nlet mut screen = Oled::new({first}).unwrap();\nlet mut light = Bh1750::new({second});");
            error(code, message, &below_the_board(&lines))
        };
        let both: &[&str] = &[
            "let mut screen = Oled::new(&bus).unwrap();",
            "let mut light = Bh1750::new(&bus);",
        ];
        lead_to(&[
            (given("E0382", "use of moved value: `bus`", "bus", "«bus»"), both),
            (
                given("E0382", "borrow of moved value: `bus`", "bus", "«&bus»"),
                &both[..1],
            ),
            (
                given(
                    "E0505",
                    "cannot move out of `bus` because it is borrowed",
                    "&bus",
                    "«bus»",
                ),
                &both[1..],
            ),
            (
                given(
                    "E0499",
                    "cannot borrow `bus` as mutable more than once at a time",
                    "&mut bus",
                    "«&mut bus»",
                ),
                both,
            ),
        ]);
        // Handed to something else, it may be meant for good.
        let kept = format!("{BUS}\nlet other = bus;\nlet mut light = Bh1750::new(«bus»);");
        let slip = error("E0382", "use of moved value: `bus`", &below_the_board(&kept));
        assert!(slip.lines().is_empty(), "{:?}", slip.lines());
    }

    #[test]
    fn a_bus_without_a_name_gets_one_above_the_loop() {
        let line = "let mut light = Bh1750::new(&«board.i2c(SDA, SCL)»);";
        let slip = error("E0716", "temporary value dropped while borrowed", &in_the_loop(line));
        let wanted = format!("    {BUS}\n    loop {{\n        let mut light = Bh1750::new(&bus);\n");
        assert!(slip.after().contains(&wanted), "{}", slip.after());
    }
}
