//! What stands where a part takes a pin, and is none.
//!
//! A part of the libraries goes on a pin, and takes the pin itself or its number: `Servo::new(5)`,
//! `Servo::new(PIN_A)` and `Servo::new(board.pin(5))` are all right. What people write besides is
//! mostly near to that: the number as another kind, its name between quotation marks, a loan of
//! it, several in one list. The compiler says each time only that it is no pin. The rules here
//! look at what it is.

use super::kinds::{
    as_kind, bare_kind, inner, itself, short, size_of, sort_of, still_inside, text_of, thing_of, turned, turned_here,
    unquoted, whole_of, without_fraction, Sort,
};
use super::names::{brackets_at, makers_of};
use super::sketch::{
    arguments, arguments_bare, bracket_around, bracketed, bracketed_bare, is_a_name, is_one_piece, names_in, Made,
};
use super::*;
use crate::boards;
use crate::kit_guide::Word;

/// How far a call reaches at most: the rows and columns of a keypad seldom fit on one line.
const LINES_OF_A_CALL: usize = 12;

/// A place where a part takes its pins.
pub(super) struct Leg {
    /// The word that makes the part: `new` of `Servo`.
    pub word: &'static Word,
    /// Which value of the call stands there, counted from zero.
    pub at: usize,
    /// How many pins belong there: one, or the four of a motor in their list.
    pub pins: usize,
    /// Whether the part really has the word that is called. `Light::new(5)` means `Light::at(5)`.
    pub is_its_word: bool,
}

/// How many pins each value stands for that a part is made with: `[1, 1]` for `Ultrasonic::new`,
/// `[4]` for `Stepper::new`, and 0 for a value that is no pin.
pub(super) fn pins_of(word: &Word) -> Vec<usize> {
    let inside = word.written.find('(').and_then(|at| bracketed(&word.written[at..]));
    let values = inside.map_or_else(Vec::new, |(inside, _)| arguments(&inside));
    let in_a_list = |kind: &str| kind.strip_prefix("[Pin; ")?.strip_suffix(']')?.parse::<usize>().ok();
    let many = |value: &String| match value.split_once(": ") {
        Some((_, "Pin")) => 1,
        Some((_, kind)) => in_a_list(kind).unwrap_or(0),
        None => 0,
    };
    values.iter().map(many).collect()
}

/// The part that takes its pin at a column of a line. Nothing at every other place.
pub(super) fn leg(sheet: &Sheet, line: usize, column: usize) -> Option<Leg> {
    let mut before = String::new();
    for number in line.saturating_sub(LINES_OF_A_CALL).max(1)..line {
        before.push_str(sheet.bare(number));
        before.push(' ');
    }
    before.push_str(&cut(sheet.bare(line), 1, column));
    let end = before.chars().count() + 1;
    let (bracket, nearest) = bracket_around(&before, end)?;
    let (is_in_a_list, place, open) = if bracket == '[' {
        match bracket_around(&before, nearest)? {
            ('(', outer) => (true, nearest, outer),
            _ => return None,
        }
    } else {
        (false, end, nearest)
    };
    let at = arguments_bare(&format!("{}x", cut(&before, open + 1, place))).len() - 1;
    let head = cut(&before, 1, open);
    let is_no_path = |letter: char| !(letter.is_alphanumeric() || matches!(letter, '_' | ':'));
    let (owner, maker) = head.rsplit(is_no_path).next()?.rsplit_once("::")?;
    let owner = owner.rsplit("::").next().unwrap_or(owner);
    if sheet.known.makes(owner) {
        return None;
    }
    let makers = makers_of(owner);
    let its_word = makers.iter().copied().find(|word| word.name == maker);
    let word = its_word.or(makers.first().copied())?;
    let pins = match (is_in_a_list, *pins_of(word).get(at)?) {
        (_, 0) | (true, 1) => return None,
        (true, _) => 1,
        (false, pins) => pins,
    };
    Some(Leg {
        word,
        at,
        pins,
        is_its_word: its_word.is_some(),
    })
}

/// The pins that the parts of a sketch are made with, each with its line, as they are written
/// there: `5`, `PIN_A` and `board.pin(5)`. The kind behind a number is left out: `PIN` for
/// `PIN as u8`.
pub(super) fn handed_to_parts(sheet: &Sheet) -> Vec<(usize, String)> {
    let mut handed = Vec::new();
    for line in 1..=sheet.count() {
        let bare = sheet.bare(line);
        for (at, colons) in bare.match_indices("::") {
            let is_in_a_name = |letter: char| letter.is_alphanumeric() || letter == '_';
            let owner = bare[..at].rsplit(|letter| !is_in_a_name(letter)).next().unwrap_or("");
            let behind = &bare[at + colons.len()..];
            let (maker, values) = behind.split_at(behind.find(|letter| !is_in_a_name(letter)).unwrap_or(behind.len()));
            let word = makers_of(owner).into_iter().find(|word| word.name == maker);
            let Some(word) = word.filter(|_| values.starts_with('(') && !sheet.known.makes(owner)) else {
                continue;
            };
            // The brackets may close further down.
            let mut values = values.to_string();
            for next in line + 1..=sheet.count().min(line + LINES_OF_A_CALL) {
                if bracketed(&values).is_some() {
                    break;
                }
                values.push(' ');
                values.push_str(sheet.bare(next));
            }
            let values = bracketed(&values).map_or_else(Vec::new, |(inside, _)| arguments(&inside));
            let of_pins = values.into_iter().zip(pins_of(word)).filter(|(_, pins)| *pins > 0);
            let one_by_one = of_pins.flat_map(|(value, _)| values_of(&value).unwrap_or_else(|| vec![value]));
            handed.extend(one_by_one.map(|value| (line, without_its_kind(&value).to_string())));
        }
    }
    handed
}

/// Whether a chip has a pin of this number.
fn is_a_pins(number: i64) -> bool {
    (0..=i64::from(things::LAST_PIN)).contains(&number)
}

/// A number without the kind that is written to it: `5` for `5u32` and `5 as u32`, `PIN_A` for
/// `PIN_A as usize`.
pub(super) fn without_its_kind(value: &str) -> &str {
    const KINDS: [&str; 12] = [
        "usize", "isize", "u128", "i128", "u16", "u32", "u64", "i16", "i32", "i64", "u8", "i8",
    ];
    let value = match value.rsplit_once(" as ") {
        Some((before, kind)) if size_of(kind.trim()).is_some() => before.trim(),
        _ => value.trim(),
    };
    let number =
        |kind: &&str| Some(value.strip_suffix(*kind)?.trim_end_matches('_')).filter(|rest| whole_of(rest).is_some());
    KINDS.iter().find_map(number).unwrap_or(value)
}

/// What stands in the brackets of a call that is the whole value: `PIN_A` for `Some(PIN_A)`, and
/// for `board.analog(PIN_A)` when it is asked for `board.analog`.
fn inside_of(value: &str, called: &str) -> Option<String> {
    let behind = value.strip_prefix(called)?;
    let (inside, long) = bracketed(behind)?;
    (long == behind.chars().count()).then(|| inside.trim().to_string())
}

/// The values of a list or a pair that is written down here, and is the whole value.
fn values_of(value: &str) -> Option<Vec<String>> {
    let (inside, long) = bracketed(value).filter(|_| value.starts_with(['[', '(']))?;
    (long == value.chars().count()).then(|| arguments(&inside))
}

/// Whether a `u8` with this name, as its type is written or as the board names its pins.
fn is_a_u8(sheet: &Sheet, name: &str, line: usize) -> bool {
    if !is_a_name(name) {
        return false;
    }
    match sheet.made(name, line) {
        Some(made) => made.kind.is_some_and(|(kind, _)| kind == "u8"),
        None => PINS.contains(&name),
    }
}

/// The number of a pin as it is written without its kind: `5` for `5u32`, `PIN_A` for
/// `PIN_A as u32`. Nothing for what is no `u8` by itself.
fn as_a_u8(sheet: &Sheet, value: &str, line: usize) -> Option<String> {
    let alone = without_its_kind(value);
    let is_one = whole_of(alone).map_or_else(|| is_a_u8(sheet, alone, line), is_a_pins);
    is_one.then(|| alone.to_string())
}

/// What a `for` on this line calls each of a list, when the list stands behind `before`: `pin`
/// for `for pin in PINS {`.
fn each_of(before: &str) -> Option<&str> {
    let name = before
        .trim()
        .strip_prefix("for ")?
        .trim_end_matches('&')
        .trim_end()
        .strip_suffix(" in")?
        .trim();
    is_a_name(name).then_some(name)
}

/// Whether a `u8` does as well at a place where a name stands: turned into another number there,
/// printed, or as the number of a pin.
fn a_u8_does(sheet: &Sheet, name: &str, line: usize, column: usize) -> bool {
    const TAKES_A_PIN: [&str; 7] = [
        ".pin",
        ".output",
        ".input",
        ".input_pullup",
        ".analog",
        "print!",
        "println!",
    ];
    let bare = sheet.bare(line);
    let before = cut(bare, 1, column);
    let mut behind = cut(bare, column + name.chars().count(), usize::MAX);
    if behind.starts_with('[') {
        match bracketed(&behind) {
            Some((_, long)) => behind = cut(&behind, long + 1, usize::MAX),
            None => return false,
        }
    }
    let behind = behind.trim_start();
    if behind.starts_with("as ") || behind.starts_with(".len()") {
        return true;
    }
    if let Some(each) = each_of(&before).filter(|_| behind.starts_with('{')) {
        let last = sheet.last_of(line);
        let mut places = sheet
            .places_of(each)
            .into_iter()
            .filter(|(at, _)| (line + 1..=last).contains(at));
        return places.all(|(at, column)| a_u8_does(sheet, each, at, column));
    }
    let stands_alone = before.trim_end().ends_with(['(', ',', '[']) || before.trim().is_empty();
    let is_all_of_it = behind.is_empty() || behind.starts_with([')', ',', ']']);
    if !stands_alone || !is_all_of_it {
        return false;
    }
    let is_handed_to_one = || match bracket_around(bare, column) {
        Some(('(', open)) => {
            let call = cut(bare, 1, open);
            TAKES_A_PIN.iter().any(|word| call.ends_with(word))
        }
        _ => false,
    };
    is_handed_to_one() || leg(sheet, line, column).is_some()
}

/// The words of the board that hand out a pin.
const HANDS_ONE_OUT: [&str; 4] = [".pin(", ".output(", ".input(", ".input_pullup("];

/// Whether a value is a pin that the board has handed out: `board.pin(5)`, or a name for one.
pub(super) fn is_handed_out(sheet: &Sheet, value: &str, line: usize) -> bool {
    let is_a_name_for_one = || sheet.things_of("Pin", line).iter().any(|(name, _)| name == value);
    HANDS_ONE_OUT.iter().any(|word| value.contains(word)) || is_a_name_for_one()
}

/// The number in it, where the board is asked for a pin: `5` for `board.output(5)`.
pub(super) fn number_asked_for(value: &str) -> Option<&str> {
    let (_, inside) = HANDS_ONE_OUT.iter().find_map(|word| value.split_once(word))?;
    inside.strip_suffix(')').map(str::trim)
}

/// `board.i2c(board.pin(8), board.pin(9))`: what the board sets up itself it takes by its number.
pub(super) fn for_the_board(slip: &Slip, wanted: &str, found: &str) -> Option<Found> {
    if wanted != "u8" || thing_of(slip, found) != Some("Pin") {
        return None;
    }
    let bare = slip.bare();
    let ('(', open) = bracket_around(&bare, slip.column)? else {
        return None;
    };
    let call = cut(&bare, 1, open);
    unset::TAKES_A_NUMBER.iter().find(|word| call.ends_with(**word))?;
    let value = slip.marked();
    let value = value.trim();
    let change = match number_asked_for(value) {
        Some(number) => Some(slip.at_mark(number)),
        None => as_a_number_where_it_is_made(slip, value),
    };
    say_with_line(
        slip,
        words::NUMBER_FOR_THE_BOARD,
        own_if(change, "The number is all the board needs."),
    )
}

/// `let sda = 8;` for `let sda = board.pin(8);`, when the name is used at one place only.
fn as_a_number_where_it_is_made(slip: &Slip, name: &str) -> Option<Change> {
    let sheet = &slip.sheet;
    let made = sheet
        .made(name, slip.line)
        .filter(|made| made.word == "let" && made.kind.is_none())?;
    let number = number_asked_for(&made.value)?;
    let is_used_once = is_a_name(name) && sheet.places_of(name).len() == 2;
    let bare = sheet.bare(made.line);
    let at = bare.find(made.value.as_str()).filter(|_| is_used_once)?;
    let from = bare[..at].chars().count() + 1;
    Some(sheet.change(made.line, from, from + made.value.chars().count(), number))
}

/// Pins in the places a part has for them: `5, 6` for one that takes two, `[5, 6, 7, 8]` for a
/// motor.
pub(super) fn in_their_places(taken: &[usize], every: &[String]) -> Vec<String> {
    let mut every = every.iter().map(String::as_str);
    let mut next = |pins: usize| every.by_ref().take(pins).collect::<Vec<&str>>().join(", ");
    let places = taken.iter().map(|pins| {
        if *pins == 1 {
            next(1)
        } else {
            format!("[{}]", next(*pins))
        }
    });
    places.collect()
}

/// The words with the part that stands there: `Buzzer::new(PIN_A)` for `Servo::new(PIN_A)`, and
/// `Ultrasonic::new(PIN_A, PIN_B)` for one with two pins. A keypad needs more of them than have
/// a name on every board, so for that one they stay as they are.
fn of_the_part(leg: &Leg, help: Help) -> Help {
    const NAMES: [&str; 4] = ["PIN_A", "PIN_B", "PIN_C", "PIN_D"];
    const NUMBERS: [&str; 4] = ["5", "6", "7", "8"];
    let taken = pins_of(leg.word);
    if taken.contains(&0) || taken.iter().sum::<usize>() > NAMES.len() {
        return help;
    }
    let called = format!("{}::{}", leg.word.owner, leg.word.name);
    let with = |pins: [&str; 4]| {
        let values = in_their_places(&taken, &pins.map(str::to_string));
        format!("{called}({})", values.join(", "))
    };
    let steps = help.try_this.iter().map(|step| {
        let step = step
            .replace("Servo::new(PIN_A)", &with(NAMES))
            .replace("Servo::new(5)", &with(NUMBERS));
        kept(if taken == [1] {
            step.replace("Servo::new", &called)
        } else {
            step
        })
    });
    Help {
        try_this: kept_steps(steps.collect()),
        ..help
    }
}

/// The words with the call that gives each wire of a part a pin of its own.
pub(super) fn a_pin_for_each(word: &'static Word, help: Help) -> Help {
    const NAMES: [&str; 4] = ["PIN_A", "PIN_B", "PIN_C", "PIN_D"];
    let taken = pins_of(word);
    if taken.contains(&0) || taken.iter().sum::<usize>() > NAMES.len() {
        return help;
    }
    let values = in_their_places(&taken, &NAMES.map(str::to_string)).join(", ");
    let step = format!("One for each wire: `{}::{}({values})`.", word.owner, word.name);
    Help {
        try_this: kept_steps(vec![kept(step)]),
        ..help
    }
}

/// A number that is no pin on any board: `Servo::new(300)`, `board.output(-1)`.
pub(super) fn no_such_pin(slip: &Slip, number: &str) -> Option<Found> {
    let general = words::NO_PIN_WITH_NUMBER;
    let help = match leg(&slip.sheet, slip.line, slip.column) {
        Some(leg) => of_the_part(&leg, general),
        None => {
            let asked = asked_of_the_board(slip)?;
            let steps = general
                .try_this
                .iter()
                .map(|step| kept(step.replace("Servo::new", &asked)));
            Help {
                try_this: kept_steps(steps.collect()),
                ..general
            }
        }
    };
    let help = Help {
        title: sketch::titled(format!("No board has a pin {number}"), general.title),
        ..help
    };
    say(help, Mend::Drop)
}

/// What was handed to a part where it takes a pin.
struct Handed<'s, 'a> {
    slip: &'s Slip<'a>,
    /// As it stands there.
    value: String,
    /// `u32`, `&u8`.
    kind: &'a str,
}

/// Looks at what stands where a part takes a pin.
pub(super) fn found(slip: &Slip) -> Option<Found> {
    if slip.has(": Neg` is not satisfied") {
        // `Servo::new(-1)`: the number of a pin is a `u8`, and that one goes from zero up.
        return no_such_pin(slip, slip.marked().trim());
    }
    if !slip.begins("a part goes on a pin") {
        return None;
    }
    let handed = Handed {
        slip,
        value: slip.marked().trim().to_string(),
        kind: slip.name(0),
    };
    let rules: [&dyn Fn() -> Option<Found>; 10] = [
        &|| handed.the_whole_board(),
        &|| handed.the_boards_own(),
        &|| handed.another_part(),
        &|| handed.the_chips_own(),
        &|| handed.lent(),
        &|| handed.another_number(),
        &|| handed.in_its_option(),
        &|| handed.in_brackets(),
        &|| handed.in_quotes(),
        &|| handed.with_a_point(),
    ];
    let found = rules.iter().find_map(|rule| rule());
    found.or_else(|| say(handed.of_this_part(words::PIN_WANTED), Mend::Drop))
}

impl Handed<'_, '_> {
    /// `Servo::new`, as the call stands there.
    fn called(&self) -> String {
        let mark = self.slip.mark_saying("introduced by this call");
        mark.map_or_else(String::new, text_of)
    }

    fn leg(&self) -> Option<Leg> {
        leg(&self.slip.sheet, self.slip.line, self.slip.column)
    }

    /// The words with the part that stands there.
    fn of_this_part(&self, help: Help) -> Help {
        self.leg().map_or(help, |leg| of_the_part(&leg, help))
    }

    /// The change that puts something in place of the value.
    fn put(&self, put: impl Into<String>, says: &str) -> Mend {
        own(vec![self.slip.at_mark(put)], says)
    }

    /// The whole call written anew, when it stands on one line.
    fn in_place_of_the_call(&self, put: &str) -> Option<Change> {
        let slip = self.slip;
        let mark = slip.mark_saying("introduced by this call")?;
        if mark.line != slip.line || mark.end_line != slip.line {
            return None;
        }
        let (_, to) = brackets_at(slip, mark.end_column)?;
        Some(slip.sheet.change(slip.line, mark.column, to, put))
    }

    /// Whether the place stands in a loop that begins below a line: what is made above that loop
    /// is then handed over again and again.
    fn goes_round(&self, from: usize) -> bool {
        let (sheet, place) = (&self.slip.sheet, self.slip.line);
        (from + 1..place).any(|line| sheet.repeats(line).is_some() && sheet.last_of(line) >= place)
    }

    /// `Servo::new(board)`.
    fn the_whole_board(&self) -> Option<Found> {
        if short(self.kind) != "Board" || self.slip.sheet.known.makes("Board") {
            return None;
        }
        say(self.of_this_part(words::WHOLE_BOARD), Mend::Drop)
    }

    /// `Light::at(board.led)`: the board has made that one already.
    fn the_boards_own(&self) -> Option<Found> {
        let slip = self.slip;
        let (board, part) = self.value.rsplit_once('.')?;
        let called = self.called();
        let is_one = matches!(
            (thing_of(slip, self.kind)?, part, called.as_str()),
            ("Light", "led", "Light::at") | ("Button", "button", "Button::at")
        );
        if !is_one {
            return None;
        }
        let change = self
            .in_place_of_the_call(&self.value)
            .filter(|_| is_asked_no_more(slip, board));
        say_with_line(
            slip,
            words::PART_OF_THE_BOARD,
            own_if(change, "It is taken over as it is."),
        )
    }

    /// `Servo::new(lamp)`: each part sits on pins of its own.
    fn another_part(&self) -> Option<Found> {
        let slip = self.slip;
        let part = thing_of(slip, self.kind).filter(|part| *part != "Pin")?;
        let of_the_board = slip.board().map(|board| format!("{board}.analog"));
        let pin = of_the_board
            .filter(|_| part == "Analog")
            .and_then(|call| inside_of(&self.value, &call));
        let mend = pin.map_or(Mend::Drop, |pin| {
            self.put(pin, "The pin by itself: the part sets it up as it needs it.")
        });
        say_with_line(slip, self.of_this_part(words::PART_IS_NO_PIN), mend)
    }

    /// `Servo::new(peripherals.GPIO5)`: a pin as the chip's own crate hands it out.
    fn the_chips_own(&self) -> Option<Found> {
        const HOLDS_ONE: [&str; 6] = ["AnyPin", "Flex", "Input", "Output", "OutputOpenDrain", "Peri"];
        let slip = self.slip;
        let name = short(self.kind);
        let has_a_number = name.contains(|letter: char| letter.is_ascii_digit());
        let is_one = HOLDS_ONE.contains(&name)
            || has_a_number && size_of(name).is_none() && (is_a_port(name) || things::pin_in(name).is_some());
        if !is_one || slip.sheet.known.makes(name) {
            return None;
        }
        let last = self.value.rsplit('.').next().unwrap_or("");
        let is_a_pins_name = is_a_name(last) && (is_a_port(last) || things::pin_in(last).is_some());
        let number = boards::pin_number(last).filter(|_| is_a_pins_name);
        let mend = number.map_or(Mend::Drop, |number| {
            self.put(number.to_string(), "The number of the same pin.")
        });
        say_with_line(slip, self.of_this_part(words::CHIPS_PIN), mend)
    }

    /// `Servo::new(&pin)`: a part keeps its pin, and a number is handed over as it is.
    fn lent(&self) -> Option<Found> {
        let slip = self.slip;
        if !self.kind.starts_with('&') {
            return None;
        }
        let kind = bare_kind(self.kind);
        let own_value = itself(&self.value, self.kind);
        if thing_of(slip, kind) == Some("Pin") {
            let is_there_each_time = |made: Made| made.line == slip.line || !self.goes_round(made.line);
            let can_go = self.value.starts_with('&')
                && is_a_name(&own_value)
                && slip.sheet.made(&own_value, slip.line).is_some_and(is_there_each_time);
            let mend = if can_go {
                self.put(own_value, "The pin goes to the part for good.")
            } else {
                Mend::Drop
            };
            return say_with_line(slip, self.of_this_part(words::PIN_FOR_GOOD), mend);
        }
        let is_a_number = kind == "{integer}" || size_of(kind).is_some();
        if !is_a_number {
            return None;
        }
        let put = if matches!(kind, "u8" | "{integer}") {
            own_value
        } else {
            as_kind(&own_value, "u8")
        };
        let help = if self.value.starts_with('&') {
            words::ITSELF_WANTED
        } else {
            words::POINTS_TO
        };
        say_with_line(slip, help, self.put(put, "The number itself."))
    }

    /// `const SERVO: u32 = 5;`: the number of a pin, as another kind of number.
    fn another_number(&self) -> Option<Found> {
        const OR_AT_ITS_NAME: &str = "Or give the number that type where it gets its name: `const SERVO: u8 = 5;`.";
        let slip = self.slip;
        size_of(self.kind).filter(|_| self.kind != "u8")?;
        let help = words::PIN_IS_U8;
        let [at_its_name, at_this_place] = *help.try_this else {
            return say(help, Mend::Drop);
        };
        let with_steps = |steps: Vec<&'static str>| Help {
            try_this: kept_steps(steps),
            ..help
        };
        if let Some(number) = self.number().filter(|number| !is_a_pins(*number)) {
            return no_such_pin(slip, &number.to_string()).or_else(|| say(help, Mend::Drop));
        }
        if let Some(mend) = self.by_itself() {
            return say_with_line(slip, with_steps(vec![at_its_name]), mend);
        }
        if let Some(mend) = self.from_the_start() {
            return say_with_line(slip, help, mend);
        }
        const SMALL: &str = "A pin's number is small, so nothing is lost.";
        let here = |put: String| {
            let steps = if self.could_be_a_u8() {
                vec![at_this_place, OR_AT_ITS_NAME]
            } else {
                vec![at_this_place]
            };
            say_with_line(slip, with_steps(steps), self.put(put, SMALL))
        };
        match self.leg() {
            Some(leg) if leg.pins == 1 => here(self.as_a_small_one()),
            // The name of a list: each number in it is turned.
            Some(_) if is_a_name(&self.value) => here(format!("{}.map(|pin| pin as u8)", self.value)),
            _ => say(help, Mend::Drop),
        }
    }

    /// The number as a `u8` at this place: `(FIRST + 1) as u8`. One that is turned already is
    /// turned into the right kind: `SPOTS[0] as u8` for `SPOTS[0] as u32`.
    fn as_a_small_one(&self) -> String {
        let value = match self.value.rsplit_once(" as ") {
            Some((before, kind)) if size_of(kind.trim()).is_some() && is_one_piece(before.trim()) => before.trim(),
            _ => self.value.as_str(),
        };
        turned_here(self.slip, value, "u8")
    }

    /// The number itself, when it can be read in the sketch.
    fn number(&self) -> Option<i64> {
        let value = without_its_kind(&self.value);
        if !is_a_name(value) {
            return whole_of(value);
        }
        let made = self.slip.sheet.made(value, self.slip.line)?;
        whole_of(without_its_kind(&made.value))
    }

    /// `Servo::new(5u32)`: without the kind it is a `u8` by itself.
    fn by_itself(&self) -> Option<Mend> {
        const SAYS: &str = "The number of the pin, by itself.";
        let slip = self.slip;
        let as_a_u8 = |value: &String| as_a_u8(&slip.sheet, value, slip.line);
        let put = if self.value.starts_with('[') {
            let values = values_of(&self.value)?;
            let values = values
                .iter()
                .map(|value| as_a_u8(value).unwrap_or_else(|| turned(value, "u8")));
            format!("[{}]", values.collect::<Vec<String>>().join(", "))
        } else {
            as_a_u8(&self.value)?
        };
        Some(self.put(put, SAYS))
    }

    /// `const SERVO: u32 = 5;` can be a `u8` from the start, when the sketch wants nothing else
    /// of it than which pin it is.
    fn from_the_start(&self) -> Option<Mend> {
        let sheet = &self.slip.sheet;
        let (name, made) = self.where_it_is_made()?;
        if !self.only_tells_which_pin(&name, &made) {
            return None;
        }
        if made.word == "fn" && !self.is_always_called_with_a_u8(&name, &made) {
            return None;
        }
        let mut changes = Vec::new();
        if let Some((kind, column)) = &made.kind {
            let (kind, column) = match kind.strip_prefix('[') {
                Some(list) => (list.split(';').next().unwrap_or("").trim_end(), column + 1),
                None => (kind.as_str(), *column),
            };
            if kind != self.kind {
                return None;
            }
            changes.push(sheet.change(made.line, column, column + kind.chars().count(), "u8"));
        }
        if made.word != "fn" {
            changes.extend(self.its_value_as_a_u8(&made)?);
        }
        if changes.is_empty() {
            return None;
        }
        Some(own(
            changes,
            format!("`{name}` only tells which pin, so it can be a `u8` from the start."),
        ))
    }

    /// Whether a name is made once, and a `u8` does wherever else it stands.
    fn only_tells_which_pin(&self, name: &str, made: &Made) -> bool {
        let slip = self.slip;
        let sheet = &slip.sheet;
        let (first, last) = match (made.word, sheet.function_of(slip.line)) {
            ("const" | "static", _) => (1, sheet.count()),
            (_, Some(function)) if sheet.function_of(made.line) == Some(function) => {
                (made.line, sheet.last_of(function))
            }
            _ => return false,
        };
        let every = sheet.every_made(name);
        let is_made_once = every.iter().filter(|made| (first..=last).contains(&made.line)).count() == 1;
        let its_own_place = (made.line, made.behind - name.chars().count());
        let is_this_one =
            |(line, column): (usize, usize)| line == slip.line && (slip.column..slip.end_column).contains(&column);
        let others = sheet.places_of(name).into_iter();
        let mut others =
            others.filter(|place| *place != its_own_place && !is_this_one(*place) && (first..=last).contains(&place.0));
        is_made_once && others.all(|(line, column)| a_u8_does(sheet, name, line, column))
    }

    /// Whether every name in the value could be a `u8` from the start: `FIRST` in `FIRST + 1`.
    fn could_be_a_u8(&self) -> bool {
        let could_be = |name: &String| {
            let made = self.slip.sheet.made(name, self.slip.line);
            made.is_some_and(|made| made.word != "fn" && self.only_tells_which_pin(name, &made))
        };
        let names = names_in(&self.value);
        !names.is_empty() && names.iter().all(could_be)
    }

    /// Where the number gets its type: the name that stands here, the list of `PINS[0]`, or the
    /// one a `for` goes through.
    fn where_it_is_made(&self) -> Option<(String, Made)> {
        let (sheet, place) = (&self.slip.sheet, self.slip.line);
        let name = match self.value.split_once('[') {
            Some((name, index)) if index.ends_with(']') => name,
            _ => self.value.as_str(),
        };
        if !is_a_name(name) {
            return None;
        }
        let list = (1..place).rev().find_map(|line| {
            let (before, list) = sheet.bare(line).split_once(" in ")?;
            let is_its_loop = each_of(&format!("{before} in ")) == Some(name) && sheet.last_of(line) >= place;
            is_its_loop.then(|| list.trim_end().trim_end_matches('{').trim().to_string())
        });
        let name = list.unwrap_or_else(|| name.to_string());
        let made = sheet.made(&name, place).filter(|_| is_a_name(&name))?;
        Some((name, made))
    }

    /// The change that writes what stands behind the `=` as a `u8`. No change when it is one
    /// already, and nothing at all when it is no number of a pin.
    fn its_value_as_a_u8(&self, made: &Made) -> Option<Option<Change>> {
        let sheet = &self.slip.sheet;
        let one = |value: &String| as_a_u8(sheet, value, made.line);
        let anew = if made.value.starts_with('[') {
            let values: Option<Vec<String>> = values_of(&made.value)?.iter().map(one).collect();
            format!("[{}]", values?.join(", "))
        } else {
            one(&made.value)?
        };
        if anew == made.value {
            return Some(None);
        }
        let from = made
            .kind
            .as_ref()
            .map_or(made.behind, |(kind, column)| column + kind.chars().count());
        let behind = cut(sheet.bare(made.line), from, usize::MAX);
        let sign = behind.chars().position(|letter| letter == '=')? + 1;
        let spaces = behind.chars().skip(sign).take_while(|letter| *letter == ' ').count();
        let at = from + sign + spaces;
        Some(Some(sheet.change(made.line, at, at + made.value.chars().count(), anew)))
    }

    /// Whether every call of a function hands over a `u8` at the place of this value.
    fn is_always_called_with_a_u8(&self, name: &str, made: &Made) -> bool {
        let sheet = &self.slip.sheet;
        let is_a_u8 = |(line, value): &(usize, String)| as_a_u8(sheet, value, *line).as_ref() == Some(value);
        handed_by_each_call(sheet, made.line, name).is_some_and(|handed| handed.iter().all(is_a_u8))
    }

    /// `Servo::new(Some(PIN_A))`.
    fn in_its_option(&self) -> Option<Found> {
        let slip = self.slip;
        if !matches!(sort_of(self.kind), Sort::Maybe | Sort::Outcome) {
            return None;
        }
        let kind = inner(self.kind);
        let is_a_pin = matches!(kind, "u8" | "{integer}") || thing_of(slip, kind) == Some("Pin");
        let written = ["Some", "Ok"].iter().find_map(|case| inside_of(&self.value, case));
        match written.filter(|_| is_a_pin) {
            Some(put) => say_with_line(
                slip,
                self.of_this_part(words::PIN_WANTED),
                self.put(put, "What is inside, by itself."),
            ),
            None => say(still_inside(&self.value, self.kind), Mend::Drop),
        }
    }

    /// `Servo::new([PIN_A])`, `Ultrasonic::new((PIN_A, PIN_B), PIN_C)`.
    fn in_brackets(&self) -> Option<Found> {
        let slip = self.slip;
        let kind = bare_kind(self.kind);
        if sort_of(kind) != Sort::Row {
            return None;
        }
        let values = self.values_in_them(kind);
        let taken = self.leg().map_or_else(Vec::new, |leg| pins_of(leg.word));
        let bare = slip.bare();
        let stands_alone = matches!(bracket_around(&bare, slip.column), Some(('(', open)) if {
            names::brackets_at(slip, open).is_some_and(|(inside, _)| arguments(&inside).len() == 1)
        });
        let one_place_each = taken.len() == values.len() && taken.iter().all(|pins| *pins == 1);
        let mend = match values.as_slice() {
            [one] => self.put(one.clone(), "The pin by itself."),
            [_, ..] if stands_alone && one_place_each => self.put(values.join(", "), "Each pin as a value of its own."),
            _ => Mend::Drop,
        };
        let help = if taken == [1] || values.len() == 1 {
            self.of_this_part(words::PIN_WANTED)
        } else {
            words::PINS_ONE_BY_ONE
        };
        say_with_line(slip, help, mend)
    }

    /// The pins of a list or a pair: as they are written here, or `pins[0], pins[1]` for a name.
    fn values_in_them(&self, kind: &str) -> Vec<String> {
        let value = self.value.trim_start_matches('&').trim_start();
        if let Some(values) = values_of(value) {
            return values;
        }
        let is_a_number = |kind: &str| matches!(kind.trim(), "u8" | "{integer}");
        if !is_a_name(value) {
            return Vec::new();
        }
        if let Some((one, many)) = kind
            .strip_prefix('[')
            .and_then(|list| list.strip_suffix(']')?.split_once(';'))
        {
            let many = many.trim().parse().unwrap_or(0).min(8usize);
            return (0..many)
                .filter(|_| is_a_number(one))
                .map(|at| format!("{value}[{at}]"))
                .collect();
        }
        let inside = kind
            .strip_prefix('(')
            .and_then(|pair| pair.strip_suffix(')'))
            .unwrap_or("");
        let kinds: Vec<&str> = inside.split(',').filter(|one| !one.trim().is_empty()).collect();
        if !kinds.iter().all(|one| is_a_number(one)) {
            return Vec::new();
        }
        (0..kinds.len()).map(|at| format!("{value}.{at}")).collect()
    }

    /// `Servo::new("PIN_A")`, `Servo::new("5")`, `Servo::new('5')`.
    fn in_quotes(&self) -> Option<Found> {
        let slip = self.slip;
        if !matches!(sort_of(self.kind), Sort::Text | Sort::Letter) {
            return None;
        }
        let Some(written) = unquoted(self.value.trim_start_matches('&')) else {
            return say(self.of_this_part(words::PIN_WANTED), Mend::Drop);
        };
        let written = written.trim();
        let pin = if whole_of(written).is_some_and(is_a_pins) || PINS.contains(&written) && !is_on_the_board(written) {
            Some(written.to_string())
        } else {
            things::pin_in(written).map(|pin| pin.to_string())
        };
        let mend = pin.map_or(Mend::Drop, |pin| self.put(pin, "The same, without the marks."));
        say_with_line(slip, self.of_this_part(words::PIN_IN_QUOTES), mend)
    }

    /// `Servo::new(5.0)`.
    fn with_a_point(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Fraction {
            return None;
        }
        let whole = without_fraction(&self.value).filter(|number| whole_of(number).is_some_and(is_a_pins));
        let mend = whole.map_or(Mend::Drop, |whole| self.put(whole, "The same as a whole number."));
        say_with_line(self.slip, self.of_this_part(words::PIN_WANTED), mend)
    }
}

/// What each call of a function hands over for one of its values, with the line of the call. The
/// function is the one whose first line this is. Nothing when a call cannot be read.
fn handed_by_each_call(sheet: &Sheet, line: usize, name: &str) -> Option<Vec<(usize, String)>> {
    let bare = sheet.bare(line);
    let (before, rest) = bare.split_once("fn ")?;
    let its_own_place = before.chars().count() + "fn ".len() + 1;
    // `fn make_lamp<P: Copy>(pin: P)`: what stands in the pointed brackets is no part of the name.
    let function = rest.split(['(', '<']).next()?.trim();
    let open = its_own_place + rest[..rest.find('(')?].chars().count();
    let (values, _) = bracketed_bare(&cut(bare, open, usize::MAX))?;
    let values = arguments_bare(&values);
    if !is_a_name(function) || values.iter().any(|value| value.contains("self")) {
        return None;
    }
    let is_this_one = |value: &String| value.split(':').next().is_some_and(|before| before.trim() == name);
    let place = values.iter().position(is_this_one)?;
    let calls = sheet
        .places_of(function)
        .into_iter()
        .filter(|call| *call != (line, its_own_place));
    let handed_by = |(line, column): (usize, usize)| {
        let behind = cut(sheet.bare(line), column + function.chars().count(), usize::MAX);
        let (inside, _) = bracketed_bare(&behind).filter(|_| behind.starts_with('('))?;
        Some((line, arguments_bare(&inside).into_iter().nth(place)?))
    };
    calls.map(handed_by).collect()
}

/// `fn make_lamp(pin: impl PinOrNumber) -> Light {`: the word with which the libraries say it
/// themselves. A function of a sketch takes one of the two.
pub(super) fn the_libraries_own_word(slip: &Slip) -> Option<Found> {
    let before = slip.before();
    let named = before.trim_end().strip_suffix("impl");
    let change = named.and_then(|before| {
        let name = before.trim_end().strip_suffix(':')?.rsplit(['(', ',']).next()?.trim();
        let name = name.strip_prefix("mut ").unwrap_or(name).trim();
        let handed = handed_by_each_call(&slip.sheet, slip.line, name)?;
        let is_a_pin = |(line, value): &(usize, String)| is_handed_out(&slip.sheet, value, *line);
        let put = match handed.iter().filter(|call| is_a_pin(call)).count() {
            0 => "u8",
            pins if pins == handed.len() => "Pin",
            // Called with both, so one of the calls has to change as well.
            _ => return None,
        };
        let from = before.chars().count() + 1;
        Some(slip.sheet.change(slip.line, from, slip.end_column, put))
    });
    say_with_line(
        slip,
        words::NUMBER_IN_A_FUNCTION,
        own_if(change, "What it is called with, and nothing more."),
    )
}

/// Whether the board is asked for nothing more below the place. Once a part of it is taken over,
/// it cannot be.
fn is_asked_no_more(slip: &Slip, board: &str) -> bool {
    let place = (slip.line, slip.column);
    is_a_name(board)
        && slip.sheet.places_of(board).iter().all(|other| *other <= place)
        && slip.sheet.loop_around(slip.line).is_none()
}

/// `Light::at(LED_BUILTIN)`: the light on the board is made already, and its pin is in use.
fn the_light_of_the_board(slip: &Slip, leg: &Leg) -> Option<Found> {
    let bare = slip.bare();
    let ('(', open) = bracket_around(&bare, slip.column)? else {
        return None;
    };
    let (_, to) = brackets_at(slip, open)?;
    let from = sketch::value_before(&bare, open)?;
    let board = slip
        .board()
        .filter(|board| leg.word.owner == "Light" && is_asked_no_more(slip, board));
    let change = board.map(|board| slip.sheet.change(slip.line, from, to, format!("{board}.led")));
    say(
        elsewhere::BOARD_LIGHT,
        own_if(change, "The light that the board has made, taken over as it is."),
    )
}

/// `Light::at(pins[0])` with pins the board has handed out: none of them can leave the list. The
/// number of a pin can, as often as one likes.
pub(super) fn out_of_a_list(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    leg(sheet, slip.line, slip.column).filter(|_| slip.has("liyab::Pin;"))?;
    let marked = slip.marked();
    let (list, _) = marked.split_once('[')?;
    let made = sheet.made(list, slip.line)?;
    let numbers = values_of(&made.value).and_then(|values| {
        let numbers: Option<Vec<&str>> = values.iter().map(|value| number_asked_for(value)).collect();
        Some(format!("[{}]", numbers?.join(", ")))
    });
    let goes_to_a_part = |(line, column): (usize, usize)| {
        let behind = cut(sheet.bare(line), column + list.chars().count(), usize::MAX);
        line == made.line || behind.starts_with('[') && leg(sheet, line, column).is_some()
    };
    let bare = sheet.bare(made.line);
    let at = bare.find(made.value.as_str()).map(|at| bare[..at].chars().count() + 1);
    let only_for_parts = made.kind.is_none() && sheet.places_of(list).into_iter().all(goes_to_a_part);
    let change = at.zip(numbers).filter(|_| only_for_parts).map(|(from, numbers)| {
        let to = from + made.value.chars().count();
        sheet.change(made.line, from, to, numbers)
    });
    say_with_line(
        slip,
        words::NUMBERS_IN_THE_LIST,
        own_if(change, "Numbers stay in the list when they are used."),
    )
}

/// The names of the pins on which the light and the button of a board sit.
pub(super) fn is_on_the_board(name: &str) -> bool {
    matches!(name, "LED" | "BUTTON")
}

/// `PA5`: a pin of an STM32, named by its letter and its number.
fn is_a_port(name: &str) -> bool {
    matches!(name.as_bytes(), [b'P', b'A'..=b'K', number @ ..]
        if !number.is_empty() && number.iter().all(u8::is_ascii_digit))
}

/// A name that nothing in the sketch has, where a part takes its pin: `Servo::new(D5)`,
/// `Servo::new(PIN_E)`.
pub(super) fn by_name(slip: &Slip, name: &str) -> Option<Found> {
    let taken_by = leg(&slip.sheet, slip.line, slip.column).filter(|leg| leg.pins == 1);
    if name == "Pin" && slip.code == "E0423" {
        taken_by?;
        return without_the_plan(slip, slip.column, slip.column + "Pin".len());
    }
    if name == "pin" && slip.begins("cannot find function") {
        taken_by?;
        return without_the_plan(slip, slip.column, slip.column + "pin".len());
    }
    if slip.code != "E0425" || !slip.sheet.every_made(name).is_empty() {
        return None;
    }
    let behind = slip.behind();
    let is_all_of_it = behind.trim().is_empty() || behind.trim_start().starts_with([')', ',', ']']);
    if !is_all_of_it || taken_by.is_none() && asked_of_the_board(slip).is_none() {
        return None;
    }
    if is_a_letter_too_far(name) {
        return say(words::FOUR_LETTERS, Mend::Drop);
    }
    let taken_by = taken_by?;
    if matches!(name, "LED_BUILTIN" | "BUILTIN_LED") {
        return the_light_of_the_board(slip, &taken_by);
    }
    if things::pin_in(name).is_some() {
        return say_with_line(slip, words::PIN_WANTED, unset::numbers_of_the_names(slip, name));
    }
    let is_one_of_arduino = matches!(name.as_bytes(), [b'A', b'0'..=b'7']);
    is_one_of_arduino.then(|| say(words::PIN_WANTED, Mend::Drop)).flatten()
}

/// `PIN_E`: the boards have the letters from A to D.
fn is_a_letter_too_far(name: &str) -> bool {
    matches!(name.as_bytes(), [b'P', b'I', b'N', b'_', b'E'..=b'Z'])
}

/// The call at this place, when it asks the board for a pin by its number: `board.output` for
/// `board.output(PIN_E)`.
fn asked_of_the_board(slip: &Slip) -> Option<String> {
    let bare = slip.bare();
    let ('(', open) = bracket_around(&bare, slip.column)? else {
        return None;
    };
    let call = cut(&bare, 1, open);
    let gives = [".pin", ".output", ".input", ".input_pullup", ".analog"];
    gives.iter().find(|word| call.ends_with(**word))?;
    let from = sketch::value_before(&bare, open)?;
    Some(cut(&bare, from, open))
}

/// `Servo::new(Pin(5))`, `Servo::new(Pin::new(5))` and `Servo::new(pin(5))`: the number alone is
/// enough. The brackets open at the second column.
fn without_the_plan(slip: &Slip, from: usize, open: usize) -> Option<Found> {
    let (inside, to) = brackets_at(slip, open)?;
    let values = arguments(&inside);
    let [value] = values.as_slice() else {
        return None;
    };
    let is_a_pin = as_a_u8(&slip.sheet, value, slip.line).as_ref() == Some(value)
        || slip.sheet.numbers(slip.line).iter().any(|name| name == value);
    let change = is_a_pin.then(|| slip.sheet.change(slip.line, from, to, value.as_str()));
    say_with_line(slip, words::PIN_WANTED, own_if(change, "The pin by itself."))
}

/// `Pin::new(5)` where a part takes its pin, and `Pin::output(5)`: a pin is not made, the board
/// has it.
pub(super) fn asked_of_the_plan(slip: &Slip) -> Option<Found> {
    let before = slip.before();
    if slip.code != "E0599" || !before.ends_with("Pin::") || slip.sheet.known.makes("Pin") {
        return None;
    }
    let from = slip.column - "Pin::".len();
    let word = slip.marked();
    match word.as_str() {
        "new" | "at" | "from" => {
            leg(&slip.sheet, slip.line, from).filter(|leg| leg.pins == 1)?;
            without_the_plan(slip, from, slip.end_column)
        }
        "output" | "input" | "input_pullup" | "analog" => {
            let board = slip.board()?;
            let change = slip
                .sheet
                .change(slip.line, from, slip.end_column, format!("{board}.{word}"));
            say_with_line(
                slip,
                words::PIN_BY_NUMBER,
                own(vec![change], "The board hands the pin over."),
            )
        }
        _ => None,
    }
}

/// The words about a list of pins, for the part that stands there: a motor takes one list, and
/// a keypad takes two.
pub(super) fn a_list_for(owner: &str, help: Help) -> Help {
    let of_the_other = if owner == "Stepper" { "keypad" } else { "Stepper" };
    let steps: Vec<&'static str> = help
        .try_this
        .iter()
        .copied()
        .filter(|step| !step.contains(of_the_other))
        .collect();
    if steps.is_empty() {
        return help;
    }
    Help {
        try_this: kept_steps(steps),
        ..help
    }
}

/// `[board.pin(5), 6, 7, 8]`: a list holds pins, or the numbers of pins, and not both.
pub(super) fn both_in_a_list(slip: &Slip, wanted: &str, found: &str) -> Option<Found> {
    let is_a_pin = |kind: &str| thing_of(slip, kind) == Some("Pin");
    let is_a_number = |kind: &str| matches!(kind, "integer" | "{integer}") || size_of(kind).is_some();
    let wants_pins = is_a_pin(wanted) && is_a_number(found);
    let wants_numbers = is_a_number(wanted) && is_a_pin(found);
    if !wants_pins && !wants_numbers {
        return None;
    }
    let (sheet, line) = (&slip.sheet, slip.line);
    let bare = slip.bare();
    let is_for_a_part = leg(sheet, line, slip.column);
    let Some(('[', open)) = bracket_around(&bare, slip.column) else {
        // The list may begin further up.
        let leg = is_for_a_part?;
        let is_in_its_list = pins_of(leg.word).get(leg.at).is_some_and(|pins| *pins > 1);
        return is_in_its_list
            .then(|| say(words::SAME_WAY_IN_A_LIST, Mend::Drop))
            .flatten();
    };
    let places = sketch::values_in(&bare, open);
    let values: Vec<String> = places.iter().map(|(from, to)| cut(slip.source, *from, *to)).collect();
    let holds_a_pin = values.iter().any(|value| is_handed_out(sheet, value, line));
    let holds_a_number = values.iter().any(|value| as_a_u8(sheet, value, line).is_some());
    if !holds_a_pin || !holds_a_number {
        return None;
    }
    // Each value that has to change, or nothing when one of them cannot be written the other way.
    let written_as = |anew: &dyn Fn(&str) -> Option<String>| -> Option<Vec<Change>> {
        let anew: Option<Vec<String>> = values.iter().map(|value| anew(value)).collect();
        let changed = places
            .iter()
            .zip(&values)
            .zip(anew?)
            .filter(|((_, value), anew)| *value != anew);
        Some(
            changed
                .map(|(((from, to), _), anew)| sheet.change(line, *from, *to, anew))
                .collect(),
        )
    };
    let as_pins = || {
        let is_one = |value: &str| is_handed_out(sheet, value, line).then(|| value.to_string());
        let changes = written_as(&|value| is_one(value).or_else(|| names::as_a_pin_of_the_board(slip, value)))?;
        Some(own(changes, "Each of them is a pin of the board."))
    };
    let as_numbers = || {
        let inside = |value: &str| number_asked_for(value).map(str::to_string);
        let changes = written_as(&|value| inside(value).or_else(|| as_a_u8(sheet, value, line)))?;
        Some(own(changes, "Each of them is the number of a pin."))
    };
    // Without this list nothing would ask the board, and the compiler would wonder about its name.
    let is_asked_here_alone = || {
        let elsewhere = |board: &String| sheet.places_of(board).iter().filter(|(at, _)| *at != line).count();
        slip.board().is_some_and(|board| elsewhere(&board) == 1)
    };
    let mend = if wants_pins || is_for_a_part.is_some() && is_asked_here_alone() {
        as_pins()
    } else {
        as_numbers()
    };
    say_with_line(slip, words::SAME_WAY_IN_A_LIST, mend.unwrap_or(Mend::Drop))
}

/// A part that takes a list of pins gets something else: a pair in round brackets, one pin alone
/// or a list of another length.
pub(super) fn a_list_wanted(slip: &Slip, found: &str) -> Option<Found> {
    let leg = leg(&slip.sheet, slip.line, slip.column).filter(|leg| leg.pins > 1)?;
    let value = slip.marked();
    let value = value.trim();
    let written = values_of(value);
    let is_in_round_ones = value.starts_with('(');
    let owner = leg.word.owner.as_str();
    let (in_square_brackets, of_four) = (
        a_list_for(owner, words::LIST_IN_SQUARE_BRACKETS),
        a_list_for(owner, words::LIST_OF_FOUR),
    );
    match written {
        Some(values) if is_in_round_ones && values.len() == leg.pins => {
            let put = format!("[{}]", values.join(", "));
            say_with_line(
                slip,
                in_square_brackets,
                own(vec![slip.at_mark(put)], "The same as a list."),
            )
        }
        Some(values) if !is_in_round_ones && values.len() != leg.pins => {
            let title = format!("Four pins belong in this list, and here are {}", values.len());
            let help = Help {
                title: sketch::titled(title, of_four.title),
                ..of_four
            };
            say(if leg.pins == 4 { help } else { in_square_brackets }, Mend::Drop)
        }
        Some(values) if is_in_round_ones && !values.is_empty() => say(of_four, Mend::Drop),
        Some(_) => None,
        None if is_one_pin(slip, found) => say(in_square_brackets, Mend::Drop),
        None => None,
    }
}

/// Whether a kind is that of one pin alone, or of its number.
fn is_one_pin(slip: &Slip, kind: &str) -> bool {
    matches!(kind, "integer" | "{integer}") || size_of(kind).is_some() || thing_of(slip, kind) == Some("Pin")
}

/// The pins that were handed over as the lists a part takes: `[[5, 6, 7, 8], [9, 10, 2, 3]]` for
/// a keypad that got eight pins in one row. Nothing when there are more of them, or less.
pub(super) fn in_its_lists(word: &Word, handed: &[String]) -> Option<Vec<String>> {
    let taken = pins_of(word);
    if taken.contains(&0) || taken.iter().all(|pins| *pins == 1) {
        return None;
    }
    let every: Vec<String> = handed
        .iter()
        .flat_map(|value| values_of(value).unwrap_or_else(|| vec![value.clone()]))
        .collect();
    if every.len() != taken.iter().sum::<usize>() {
        return None;
    }
    Some(in_their_places(&taken, &every))
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_main, lead_to};
    use super::*;

    const SKETCH: &str = "\
use liyab::prelude::*;

const TRIG: u32 = 5;
const ECHO: u8 = 6;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let mut servo = Servo::new(board.pin(PIN_A));
    let mut far = Ultrasonic::new(TRIG as u8, ECHO);
    let mut keys = Keypad::new(
        [1, 2, 3, 4],
        [board.pin(7), 8, 9, PIN_D],
    );
    let mut lamp = Light::at(5u8);
    let row = Vec::new(3);
    loop {
        servo.turn_to(90, 500);
    }
}
";

    fn made_by(owner: &str, name: &str) -> Vec<usize> {
        let words = makers_of(owner);
        let word = words.into_iter().find(|word| word.name == name);
        pins_of(word.expect("a word of the libraries"))
    }

    #[test]
    fn what_a_part_is_made_with_is_counted_in_pins() {
        assert_eq!(made_by("Servo", "new"), [1]);
        assert_eq!(made_by("Dht", "dht11"), [1]);
        assert_eq!(made_by("Ultrasonic", "new"), [1, 1]);
        assert_eq!(made_by("Max7219", "new"), [1, 1, 1]);
        assert_eq!(made_by("Stepper", "new"), [4]);
        assert_eq!(made_by("Keypad", "new"), [4, 4]);
        // A bus is no pin, and neither is its address.
        assert_eq!(made_by("Oled", "new"), [0]);
        assert_eq!(made_by("Oled", "at"), [0, 0]);
    }

    /// Which part takes a pin where these letters stand: its name, the value counted from zero,
    /// and how many pins belong there.
    fn taken_at(line: usize, letters: &str) -> Option<(String, usize, usize)> {
        let known = Known::of(SKETCH);
        let sheet = Sheet::of(&known);
        let before = sheet.bare(line).split(letters).next().expect("the letters");
        let column = before.chars().count() + 1;
        leg(&sheet, line, column).map(|leg| (leg.word.owner.clone(), leg.at, leg.pins))
    }

    #[test]
    fn the_part_that_takes_a_pin_at_a_place_is_found() {
        let of = |owner: &str, at: usize, pins: usize| Some((owner.to_string(), at, pins));
        assert_eq!(taken_at(9, "board.pin(PIN_A)"), of("Servo", 0, 1));
        assert_eq!(taken_at(10, "TRIG"), of("Ultrasonic", 0, 1));
        assert_eq!(taken_at(10, "ECHO"), of("Ultrasonic", 1, 1));
        // A list as a whole, and one of the pins in it. The call begins further up.
        assert_eq!(taken_at(12, "[1"), of("Keypad", 0, 4));
        assert_eq!(taken_at(13, "[board"), of("Keypad", 1, 4));
        assert_eq!(taken_at(13, "8"), of("Keypad", 1, 1));
        // The board is asked there, and no part.
        assert_eq!(taken_at(9, "PIN_A"), None);
        assert_eq!(taken_at(16, "3"), None);
        assert_eq!(taken_at(18, "90"), None);
    }

    #[test]
    fn a_part_of_the_sketch_is_none_of_the_libraries() {
        let own = SKETCH.replace("const ECHO", "struct Servo;\n\nconst ECHO");
        let known = Known::of(&own);
        let sheet = Sheet::of(&known);
        assert!(leg(&sheet, 11, 32).is_none());
        assert!(handed_to_parts(&sheet).iter().all(|(line, _)| *line != 11));
    }

    #[test]
    fn every_pin_that_goes_to_a_part_is_listed() {
        let known = Known::of(SKETCH);
        let handed = handed_to_parts(&Sheet::of(&known));
        let of = |line: usize| -> Vec<&str> {
            let on_it = handed.iter().filter(|(of, _)| *of == line);
            on_it.map(|(_, value)| value.as_str()).collect()
        };
        assert_eq!(of(9), ["board.pin(PIN_A)"]);
        assert_eq!(of(10), ["TRIG", "ECHO"]);
        assert_eq!(of(11), ["1", "2", "3", "4", "board.pin(7)", "8", "9", "PIN_D"]);
        assert_eq!(of(15), ["5"]);
        assert_eq!(handed.len(), 12);
    }

    #[test]
    fn a_number_stands_there_without_its_kind() {
        for (value, alone) in [
            ("5", "5"),
            ("5u32", "5"),
            ("5_u8", "5"),
            ("5 as u32", "5"),
            ("PIN_A as usize", "PIN_A"),
            ("  SERVO ", "SERVO"),
            // A name that ends like a kind is a name.
            ("PINu8", "PINu8"),
            ("lamp as Pin", "lamp as Pin"),
        ] {
            assert_eq!(without_its_kind(value), alone, "{value}");
        }
    }

    #[test]
    fn pins_go_to_the_places_a_part_has_for_them() {
        let pins = ["1", "2", "3", "4", "5", "6", "7", "8"].map(str::to_string);
        assert_eq!(in_their_places(&[1, 1], &pins), ["1", "2"]);
        assert_eq!(in_their_places(&[4], &pins), ["[1, 2, 3, 4]"]);
        assert_eq!(in_their_places(&[4, 4], &pins), ["[1, 2, 3, 4]", "[5, 6, 7, 8]"]);
    }

    fn below_the_board(lines: &str) -> String {
        let lines: String = lines.lines().map(|line| format!("    {line}\n")).collect();
        in_main(&format!("{lines}    loop {{}}\n"))
    }

    #[test]
    fn the_board_takes_numbers_and_no_pins() {
        let pin = |lines: &str| {
            error("E0308", "mismatched types", &below_the_board(lines)).labels(&["expected `u8`, found `Pin`"])
        };
        lead_to(&[
            (
                pin("let mut lamp = board.output(«board.pin(5)»);"),
                &["let mut lamp = board.output(5);"],
            ),
            (
                pin("let relay = board.pin(5);\nlet mut lamp = board.output(«relay»);"),
                &["let relay = 5;"],
            ),
            // It is used for something else as well.
            (
                pin("let relay = board.pin(5);\nrelay.high();\nlet mut lamp = board.output(«relay»);"),
                &[],
            ),
        ]);
        let two = "let bus = board.i2c(‹board.pin(8)›, ‹board.pin(9)›);";
        let slip = error(
            "E0308",
            "arguments to this method are incorrect",
            &below_the_board(two).replace("board.i2c(", "board.«i2c»("),
        )
        .labels(&["", "expected `u8`, found `Pin`", "expected `u8`, found `Pin`"]);
        assert_eq!(slip.lines(), ["let bus = board.i2c(8, 9);"]);
    }

    #[test]
    fn a_list_keeps_numbers_and_no_pins() {
        let taken = |lines: &str| {
            let message = "cannot move out of type `[liyab::Pin; 2]`, a non-copy array";
            error("E0508", message, &below_the_board(lines))
        };
        lead_to(&[
            (
                taken("let pins = [board.pin(5), board.pin(6)];\nlet mut lamp = Light::at(«pins[0]»);"),
                &["let pins = [5, 6];"],
            ),
            // One of them is asked itself: a number cannot be.
            (
                taken(
                    "let pins = [board.pin(5), board.pin(6)];\npins[1].high();\nlet mut lamp = Light::at(«pins[0]»);",
                ),
                &[],
            ),
        ]);
    }

    #[test]
    fn the_light_on_the_board_is_the_boards_under_its_arduino_name_too() {
        let named = |lines: &str| {
            let message = "cannot find value `LED_BUILTIN` in this scope";
            error("E0425", message, &below_the_board(lines))
        };
        let line = "let mut lamp = Light::at(«LED_BUILTIN»);";
        lead_to(&[
            (named(line), &["let mut lamp = board.led;"]),
            // The board is asked for a pin below, so it cannot give a part of itself away.
            (named(&format!("{line}\nlet mut relay = board.output(5);")), &[]),
        ]);
    }

    #[test]
    fn a_number_of_another_kind_is_turned_where_it_has_to_stay_what_it_is() {
        let other = |kind: &str, lines: &str| {
            let message = format!("a part goes on a pin, and `{kind}` is neither a pin nor the number of one");
            error("E0277", &message, &below_the_board(lines))
        };
        lead_to(&[
            (
                other("u32", "let spot: u32 = 5;\nlet mut servo = Servo::new(«spot»);"),
                &["let spot: u8 = 5;"],
            ),
            (
                other(
                    "u32",
                    "let spot: u32 = 5;\nwait_ms(spot);\nlet mut servo = Servo::new(«spot»);",
                ),
                &["let mut servo = Servo::new(spot as u8);"],
            ),
            (
                other("u32", "let mut servo = Servo::new(«SPOTS[0] as u32»);"),
                &["let mut servo = Servo::new(SPOTS[0] as u8);"],
            ),
            (
                other(
                    "u32",
                    "let coils = [1, 2, 3, 4];\nlet all: [u32; 4] = coils;\nlet mut motor = Stepper::new(«coils»);",
                ),
                &["let mut motor = Stepper::new(coils.map(|pin| pin as u8));"],
            ),
        ]);
    }

    #[test]
    fn a_line_of_an_example_does_without_the_board() {
        for (line, short) in [
            (
                "let mut servo = Servo::new(board.pin(PIN_A));",
                "let mut servo = Servo::new(PIN_A);",
            ),
            (
                "let far = Ultrasonic::new(board.pin(PIN_A), board.pin(PIN_B));",
                "let far = Ultrasonic::new(PIN_A, PIN_B);",
            ),
            ("let bus = board.i2c(SDA, SCL);", "let bus = board.i2c(SDA, SCL);"),
            ("board.pin", "board.pin"),
        ] {
            assert_eq!(names::by_its_number(line), short, "{line}");
        }
    }
}
