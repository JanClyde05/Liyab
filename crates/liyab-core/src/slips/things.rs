//! A name that should be a thing of the board: `servo` in `servo.turn_to(90, 500);` where no
//! servo was made.
//!
//! "Not found in this scope" is all the compiler can say of it. The sketch shows more: the name
//! itself, what is asked of it, the pins that have names, and the things that are there already
//! under another one. Out of these the line that is missing can be written.
//!
//! A line that goes in with one press and is wrong is worse than none. So it is offered only
//! when one kind of thing fits; otherwise the words name what could be meant.

use super::calls::{self, Asked};
use super::sketch::{self, arguments, arguments_bare, bracketed, bracketed_bare, is_a_name, set_in_of, titled};
use super::*;
use crate::boards::{self, Board};
use crate::elsewhere::{handle_of, kept, kept_steps, maker_of, PARTS};
use crate::kit_guide::{handle, Kind};
use crate::project::{KitLibrary, KIT_LIBRARIES};

/// Names for the light on the board, in small letters.
pub(super) const LIGHTS: [&str; 9] = [
    "led",
    "light",
    "onboard_led",
    "on_board_led",
    "builtin_led",
    "led_builtin",
    "board_led",
    "status_led",
    "user_led",
];

/// Names for the button on the board, in small letters.
pub(super) const BUTTONS: [&str; 7] = [
    "button",
    "btn",
    "boot",
    "boot_button",
    "board_button",
    "user_button",
    "onboard_button",
];

/// Kinds a sketch may well have several of. That one is there already does not say it was meant.
pub(super) const SEVERAL: [&str; 5] = ["Pin", "Light", "Button", "Analog", "Every"];

/// Words in a name that do not say which thing it is.
const FILLERS: [&str; 7] = ["my", "the", "a", "pin", "sensor", "module", "test"];

/// Words that say a number with a name is no pin.
const NO_PINS: [&str; 36] = [
    "min",
    "max",
    "count",
    "counter",
    "time",
    "ms",
    "us",
    "delay",
    "wait",
    "pause",
    "speed",
    "angle",
    "degrees",
    "step",
    "steps",
    "limit",
    "width",
    "height",
    "size",
    "length",
    "threshold",
    "interval",
    "period",
    "address",
    "addr",
    "baud",
    "rate",
    "frequency",
    "freq",
    "hertz",
    "hz",
    "level",
    "brightness",
    "total",
    "value",
    "times",
];

/// Names students give to things that the libraries are not looked for under.
const SPOKEN: [(&str, &[&str]); 3] = [
    ("Light", &["red", "yellow", "green", "blue", "white", "orange"]),
    (
        "Analog",
        &["pot", "ldr", "photoresistor", "moisture", "mic", "joystick"],
    ),
    ("Pin", &["fan", "pump", "valve", "siren", "solenoid", "coil"]),
];

/// The legs of a part, and what their pins are called in sketches.
const LEGS: [(&str, &[&str]); 6] = [
    ("trigger", &["trigger", "trig"]),
    ("echo", &["echo"]),
    ("data", &["data", "dat", "dt", "dio", "dout", "din", "ds"]),
    ("clock", &["clock", "clk", "sck", "sclk", "shcp"]),
    ("load", &["load", "cs"]),
    ("latch", &["latch", "rclk", "stcp"]),
];

/// No chip here has a pin of a higher number.
pub(super) const LAST_PIN: u8 = 48;

/// What a thing is called in the sketch, and of which kind it is.
pub(super) type Thing = (String, &'static str);

/// What a name that nothing was made for may stand for. `asked` is what stands behind it.
pub(super) fn found(slip: &Slip, name: &str, asked: Option<&Asked>) -> Option<Found> {
    if !project::uses_kit(slip.sheet.known.text()) {
        return None;
    }
    if slip.begins("cannot find function") {
        return a_wait(slip, name).or_else(|| asked_of_nothing(slip, name));
    }
    if !slip.begins("cannot find value") {
        return None;
    }
    if name == "board" {
        return the_board(slip);
    }
    let a_pin = asked.is_none().then(|| unset::found(slip, name)).flatten();
    a_pin
        .or_else(|| the_boards_own(slip, name, asked?))
        .or_else(|| not_made_yet(slip, name, asked))
}

/// The lesson about a kind of thing.
pub(super) fn lesson_of(kind: &str) -> &'static str {
    match kind {
        "Board" => "the-board",
        "Light" => "the-light",
        "Button" => "the-button",
        "Pin" => "pins-by-number",
        "Analog" => "analog-input",
        "I2c" => "many-parts-one-bus",
        "Line" => "the-board-listens",
        "Pwm" => "part-of-the-time",
        "Serial" => "a-part-that-talks",
        "Every" => "every-so-often",
        "Buzzer" => "a-buzzer",
        "ShiftRegister" => "a-shift-register",
        _ => PARTS
            .iter()
            .find(|part| part.here == kind)
            .map_or("a-sensor-in-three-lines", |part| part.lesson),
    }
}

/// What a line makes: `Servo` for `Servo::new(...)`, and `Pin` for `board.output(5)`.
pub(super) fn kind_of(value: &str) -> Option<&'static str> {
    const BY_THE_BOARD: [(&str, &str); 8] = [
        (".output(", "Pin"),
        (".input(", "Pin"),
        (".input_pullup(", "Pin"),
        (".pin(", "Pin"),
        (".analog(", "Analog"),
        (".pwm(", "Pwm"),
        (".serial(", "Serial"),
        (".i2c(", "I2c"),
    ];
    let value = value.trim();
    let is_made_of = |library: &&KitLibrary| {
        value
            .strip_prefix(library.word)
            .is_some_and(|rest| rest.starts_with("::"))
    };
    if let Some(library) = KIT_LIBRARIES.iter().find(is_made_of) {
        return Some(library.word);
    }
    let by_the_board = BY_THE_BOARD.iter().find(|(part, _)| value.contains(part));
    by_the_board.filter(|_| !value.contains("::")).map(|(_, kind)| *kind)
}

// ------------------------------------------------------------------------- what is there

/// What the sketch has of these kinds at the place of the error.
pub(super) fn things(slip: &Slip, kinds: &[&'static str]) -> Vec<Thing> {
    let of_a_kind = |kind: &&'static str| {
        let kind = *kind;
        slip.sheet
            .things_of(kind, slip.line)
            .into_iter()
            .map(move |(name, _)| (name, kind))
            .collect::<Vec<Thing>>()
    };
    kinds.iter().flat_map(of_a_kind).collect()
}

/// The things of the libraries that have this word: `Pin` and `Light` for `toggle`.
pub(super) fn owners_of(word: &str) -> Vec<&'static str> {
    let mut owners: Vec<&'static str> = Vec::new();
    for known in kit_guide::named(word) {
        let library = KIT_LIBRARIES.iter().find(|library| library.word == known.owner);
        let Some(library) = library.filter(|library| library.word != "Board") else {
            continue;
        };
        if known.kind == Kind::Does && !owners.contains(&library.word) {
            owners.push(library.word);
        }
    }
    owners
}

/// What is asked of the name, as it stands in the sketch.
fn stands(slip: &Slip, asked: &Asked) -> String {
    cut(slip.source, slip.end_column + 1, slip.end_column + asked.long)
}

/// The same asked of `thing`, in the words such a thing has.
pub(super) fn asked_of(slip: &Slip, thing: &str, kind: &str, asked: Option<&Asked>) -> Change {
    let other_words = asked.and_then(|asked| {
        let written = calls::in_its_words(kind, asked)?;
        (written != stands(slip, asked)).then_some((written, asked.long))
    });
    match other_words {
        Some((written, long)) => {
            let to = slip.end_column + long;
            slip.sheet
                .change(slip.line, slip.column, to, format!("{thing}.{written}"))
        }
        None => slip.at_mark(thing),
    }
}

/// The thing is there, under another name.
pub(super) fn called_here(slip: &Slip, thing: &str, kind: &str, asked: Option<&Asked>) -> Option<Found> {
    let long = format!("In this sketch it is called `{thing}`");
    let help = Help {
        title: titled(long, words::CALLED_HERE.title),
        ..words::CALLED_HERE
    };
    let change = asked_of(slip, thing, kind, asked);
    say(help, own(vec![change], "The name the sketch gave it."))
}

/// Names in a row: `a`, `b` and `c`.
pub(super) fn in_a_row(names: &[String]) -> String {
    let marked: Vec<String> = names.iter().take(4).map(|name| format!("`{name}`")).collect();
    match marked.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, others)) => format!("{} and {last}", others.join(", ")),
        None => String::new(),
    }
}

fn listed(things: &[Thing]) -> String {
    let names: Vec<String> = things.iter().map(|(name, _)| name.clone()).collect();
    in_a_row(&names)
}

/// Several things could be meant.
pub(super) fn one_of(things: &[Thing]) -> Option<Found> {
    let step = format!("This sketch has {}: write the one you mean.", listed(things));
    let help = Help {
        try_this: kept_steps(vec![kept(step)]),
        ..words::NO_NAME
    };
    say(help, Mend::Drop)
}

fn is_in_main(slip: &Slip) -> bool {
    let main = slip.sheet.main();
    main.is_some_and(|(first, last)| first < slip.line && slip.line <= last)
}

// ------------------------------------------------------------------------------ the board

/// `board` where there is none: it has another name, was started in another function, or not
/// at all.
pub(super) fn the_board(slip: &Slip) -> Option<Found> {
    let sheet = &slip.sheet;
    if let Some((name, _)) = sheet.things_of("Board", slip.line).pop() {
        let long = format!("The board is called `{name}` in this sketch");
        let help = Help {
            title: titled(long, words::BOARD_NAME.title),
            ..words::BOARD_NAME
        };
        return say(help, own(vec![slip.at_mark(name)], "The name the sketch gave it."));
    }
    let starts_it = |line: &usize| sheet.bare(*line).contains("Board::start(");
    let Some(started) = (1..=sheet.count()).find(starts_it) else {
        return say(words::BOARD_MISSING, started_first(slip));
    };
    if sheet.function_of(started) != sheet.function_of(slip.line) {
        return say(handed_over(slip, "board", "&mut Board", "&mut board"), Mend::Drop);
    }
    if let Some(change) = named_where_it_is_started(slip) {
        const SAYS: &str = "What it gives back needs a name.";
        if slip.marked() != "Board" {
            return say(words::BOARD_WITHOUT_A_NAME, own(vec![change], SAYS));
        }
        // `Board.pin(5)`: the name begins small.
        let mut steps = words::BOARD_WITHOUT_A_NAME.try_this.to_vec();
        steps.push("Then ask it by that name, which begins small: `board`.");
        let help = Help {
            try_this: kept_steps(steps),
            ..words::BOARD_WITHOUT_A_NAME
        };
        return say(help, own(vec![change, slip.at_mark("board")], SAYS));
    }
    say(words::BOARD_MISSING, Mend::Drop)
}

/// The line that starts the board, as the first one of `main`.
fn started_first(slip: &Slip) -> Mend {
    own_if(
        first_in_main(slip, STARTS_IT_NAMED),
        "The first line of every program: it sets the chip up.",
    )
}

/// The line that starts the board of a sketch whose parts take their pins by number.
const STARTS_IT: &str = "Board::start();";

/// The one for a sketch that asks the board for something.
const STARTS_IT_NAMED: &str = "let mut board = Board::start();";

/// The line of `main` that starts the board without a name for it. For a slip in `main` one
/// above it.
fn nameless_start(slip: &Slip) -> Option<usize> {
    let (first, last) = slip.sheet.main()?;
    let last = if is_in_main(slip) { slip.line - 1 } else { last };
    (first + 1..=last).find(|line| slip.sheet.bare(*line).trim() == STARTS_IT)
}

/// The change that gives the board its name on that line. A remark behind it stays.
fn named_where_it_is_started(slip: &Slip) -> Option<Change> {
    let line = nameless_start(slip)?;
    let column = set_in_of(slip.sheet.line(line)).chars().count() + 1;
    let name = STARTS_IT_NAMED.strip_suffix(STARTS_IT)?;
    Some(slip.sheet.change(line, column, column, name))
}

/// The line that has to stand before these: it starts the board, with a name for it when they
/// ask it for something. Nothing when the sketch has such a line, or runs without the board.
fn its_start(slip: &Slip, lines: &[String]) -> Option<&'static str> {
    slip.sheet.main()?;
    let has_a_name = if is_in_main(slip) {
        slip.board().is_some()
    } else {
        slip.sheet.board().is_some()
    };
    if has_a_name || slip.is_written_with_the_chips_crate() {
        return None;
    }
    let is_asked = lines.iter().any(|line| sketch::is_asked_of(line, "board"));
    let is_started = slip.sheet.has("Board::start(");
    match (is_asked, is_started) {
        (true, true) => nameless_start(slip).map(|_| STARTS_IT_NAMED),
        (true, false) => Some(STARTS_IT_NAMED),
        (false, true) => None,
        (false, false) => Some(STARTS_IT),
    }
}

/// These lines, behind the one that starts the board when they need it.
pub(super) fn with_its_start(slip: &Slip, mut lines: Vec<String>) -> Vec<String> {
    if let Some(start) = its_start(slip, &lines) {
        lines.insert(0, start.to_string());
    }
    lines
}

/// The steps for lines that make something: `begins` says what they are for, "Make it".
pub(super) fn said_in_steps(slip: &Slip, begins: &str, lines: &[String]) -> Vec<String> {
    let place = if is_in_main(slip) {
        slip.sheet.above_what(slip.line)
    } else {
        "in `main`, above the `loop`"
    };
    let says = |lines: &[String]| format!("{begins} {place}: {}.", in_a_row(lines));
    match lines.split_first() {
        Some((start, others)) if start == STARTS_IT_NAMED && nameless_start(slip).is_some() => vec![
            format!("Give the board a name where it is started: `{start}`."),
            says(others),
        ],
        _ => vec![says(lines)],
    }
}

/// The change that puts a line in as the first one of `main`. Nothing for a slip in another
/// function.
fn first_in_main(slip: &Slip, line: &str) -> Option<Change> {
    let sheet = &slip.sheet;
    let (first, _) = sheet.main().filter(|_| is_in_main(slip))?;
    if !sheet.bare(first).trim_end().ends_with('{') {
        return None;
    }
    let line = format!("{}    {line}", set_in_of(sheet.line(first)));
    Some(sheet.before_line(first + 1, &line))
}

/// The words for a thing that lives in another function, with the first line of this one as it
/// is when the thing is handed to it.
pub(super) fn handed_over(slip: &Slip, name: &str, kind: &str, lent: &str) -> Help {
    match steps_to_hand_it_over(slip, name, kind, lent) {
        Some(steps) => Help {
            try_this: kept_steps(steps.into_iter().map(kept).collect()),
            ..words::OTHER_FUNCTION
        },
        None => words::OTHER_FUNCTION,
    }
}

/// The two steps for that. Nothing when the function's first line is not one to show.
fn steps_to_hand_it_over(slip: &Slip, name: &str, kind: &str, lent: &str) -> Option<Vec<String>> {
    /// A first line longer than this is no easy reading in a step.
    const LONGEST: usize = 100;
    let first = slip.sheet.bare(slip.sheet.function_of(slip.line)?).trim();
    let (function, takes, behind) = head_of(first)?;
    if function == "main" || first.chars().count() > LONGEST {
        return None;
    }
    let (head, call) = if takes.trim().is_empty() {
        (
            format!("fn {function}({name}: {kind}){behind}"),
            format!("Where it is called, hand it in: `{function}({lent});`."),
        )
    } else {
        (
            format!("fn {function}({takes}, {name}: {kind}){behind}"),
            format!("Where it is called, hand it in as well: `{lent}`."),
        )
    };
    Some(vec![format!("Let the function take it: `{head}`."), call])
}

/// A function's first line in parts: its name, what it takes, and what follows the brackets.
fn head_of(line: &str) -> Option<(&str, String, String)> {
    let (_, rest) = line.split_once("fn ")?;
    let open = rest.find('(')?;
    let name = rest[..open].trim();
    let (takes, taken) = bracketed(&rest[open..])?;
    let behind = rest[open..].chars().skip(taken).collect();
    is_a_name(name).then_some((name, takes, behind))
}

/// `led.toggle()` and `button.is_pressed()`: the light and the button on the board belong to it.
fn the_boards_own(slip: &Slip, name: &str, asked: &Asked) -> Option<Found> {
    let small = name.to_lowercase();
    let (kind, part, help) = if LIGHTS.contains(&small.as_str()) {
        ("Light", "led", words::LIGHT_ON_THE_BOARD)
    } else if BUTTONS.contains(&small.as_str()) {
        ("Button", "button", words::BUTTON_ON_THE_BOARD)
    } else {
        return None;
    };
    let written = calls::in_its_words(kind, asked).unwrap_or_else(|| stands(slip, asked));
    let owners = owners_of(&asked.word);
    // `light.lux()` is a sensor's word.
    if !owners.is_empty() && !owners.contains(&kind) && calls::in_its_words(kind, asked).is_none() {
        return None;
    }
    let started = slip.sheet.board();
    let board = started.as_ref().map_or("board", |(name, _)| name.as_str());
    let its_own = format!("{board}.{part}");
    if let Some(pin) = its_constant(slip, name) {
        // A light with a pin of its own. Unless that is the pin the board's own light sits on:
        // then the board has it already, and it cannot be taken a second time.
        if !is_on_a_board(part, slip, &pin) {
            return None;
        }
        let made = format!(
            "let mut {} = {kind}::at({board}.pin({}));",
            name.to_lowercase(),
            as_a_pin(slip, &pin)
        );
        let made = if slip.board().is_some() {
            made
        } else {
            names::by_its_number(&made)
        };
        let place = slip.sheet.above_what(slip.line);
        let steps = vec![
            kept(format!("For the one on the board write `{its_own}.{written}`.")),
            kept(format!("For one of your own on that pin, {place}: `{made}`.")),
        ];
        let help = Help {
            try_this: kept_steps(steps),
            ..help
        };
        return say(help, Mend::Drop);
    }
    let named_so = |(thing, _): &Thing| pieces(thing).contains(&small.replace('_', ""));
    let related: Vec<Thing> = things(slip, &[kind, "Pin"]).into_iter().filter(named_so).collect();
    match related.as_slice() {
        [(thing, of)] => return called_here(slip, thing, of, Some(asked)),
        [] => {}
        _ => return one_of(&related),
    }
    if let Some((thing, _)) = things(slip, &[kind]).pop() {
        let steps = vec![
            kept(format!("For the one on the board write `{its_own}.{written}`.")),
            kept(format!("For the one this sketch makes write `{thing}.{written}`.")),
        ];
        let help = Help {
            try_this: kept_steps(steps),
            ..help
        };
        return say(help, Mend::Drop);
    }
    // Without a board it is still the right word: the line that starts it is the next thing.
    let can_be_asked = slip.board().is_some() || started.is_none() && is_in_main(slip);
    if !can_be_asked {
        let help = handed_over(slip, name, &format!("&mut {kind}"), &format!("&mut {its_own}"));
        return say(help, Mend::Drop);
    }
    let mut steps = vec![kept(format!("Write `{its_own}.{written}`."))];
    steps.extend(help.try_this.get(1));
    let help = Help {
        try_this: kept_steps(steps),
        ..help
    };
    let change = asked_of(slip, &its_own, kind, Some(asked));
    say(help, own(vec![change], "The board has set it up already."))
}

/// Whether a pin, a number or one the sketch has a name for, is that of the light or the
/// button on one of the boards.
pub(super) fn is_on_a_board(part: &str, slip: &Slip, pin: &str) -> bool {
    let named = || {
        let numbers = numbers_for_pins(slip);
        numbers.iter().find(|(name, _)| name == pin).map(|(_, number)| *number)
    };
    let Some(number) = pin.parse::<u8>().ok().or_else(named) else {
        return false;
    };
    let its_pin = |board: &Board| match part {
        "led" => board.led.filter(|led| led.on_board).map(|led| led.pin),
        _ => board.button,
    };
    boards::all()
        .iter()
        .filter(|board| board.can_build())
        .filter_map(its_pin)
        .any(|name| boards::pin_number(name) == Some(number))
}

/// Whether the sketch asks its board for a pin somewhere, or makes a part with it: by its number
/// or by a name for it.
fn is_asked_for(slip: &Slip, pin: &str) -> bool {
    const GIVES: [&str; 5] = ["pin", "output", "input", "input_pullup", "analog"];
    let number = pin.parse::<u8>().ok();
    let named = numbers_for_pins(slip)
        .into_iter()
        .filter(|(_, its)| Some(*its) == number)
        .map(|(name, _)| name);
    let of_the_parts = pins::handed_to_parts(&slip.sheet);
    std::iter::once(pin.to_string()).chain(named).any(|pin| {
        let by_the_board = GIVES.iter().any(|word| slip.sheet.has(&format!(".{word}({pin})")));
        by_the_board || of_the_parts.iter().any(|(_, handed)| *handed == pin)
    })
}

/// Whether the sketch or the board has a pin in use. A pin is given out once.
pub(super) fn is_given_out(slip: &Slip, pin: &str) -> bool {
    ["led", "button"].iter().any(|part| is_on_a_board(part, slip, pin)) || is_asked_for(slip, pin)
}

/// Whether a pin with a name is still free in this sketch, whichever board it runs on. The
/// light and the button are not asked for: 2 is `PIN_A` of a Pico and the light of an ESP32.
pub(super) fn is_free_everywhere(slip: &Slip, name: &str) -> bool {
    let mut numbers = boards::all()
        .iter()
        .filter(|board| board.can_build())
        .filter_map(|board| board.wires())
        .flat_map(|wires| wires.list())
        .filter(|(job, _)| *job == name)
        .filter_map(|(_, pin)| boards::pin_number(pin));
    slip.sheet.places_of(name).is_empty() && !numbers.any(|pin| is_asked_for(slip, &pin.to_string()))
}

// -------------------------------------------------------------------- what a name says

fn without_number(word: &str) -> &str {
    word.trim_end_matches(|letter: char| letter.is_ascii_digit())
}

/// The words in a name, in small letters: `red`, `led` and `pin` for `RED_LED_PIN` and
/// `redLedPin`. One with a number behind it stands there without it too.
fn pieces(name: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut after_a_small_one = false;
    for letter in name.chars() {
        if letter == '_' || letter.is_uppercase() && after_a_small_one {
            parts.push(String::new());
        }
        if let Some(part) = parts.last_mut().filter(|_| letter != '_') {
            part.extend(letter.to_lowercase());
        }
        after_a_small_one = letter.is_lowercase() || letter.is_numeric();
    }
    let mut pieces = Vec::new();
    for part in parts.into_iter().filter(|part| !part.is_empty()) {
        let short = without_number(&part).to_string();
        let has_a_number = !short.is_empty() && short != part;
        pieces.push(part);
        pieces.extend(has_a_number.then_some(short));
    }
    pieces
}

/// The words that say which thing a name is, and its number: `red` and `led` with `2` for
/// `redLedPin2`.
fn telling(name: &str) -> (Vec<String>, String) {
    let says_something =
        |word: &String| !FILLERS.contains(&word.as_str()) && !word.ends_with(|letter: char| letter.is_ascii_digit());
    let words = pieces(name).into_iter().filter(says_something).collect();
    (words, name.chars().filter(char::is_ascii_digit).collect())
}

/// Whether a name says no more than that it is one of these: `led` and `LED_PIN` do, `RED_LED`
/// and `led2` say which.
pub(super) fn says_only(name: &str, words: &[&str]) -> bool {
    let (telling, number) = telling(name);
    number.is_empty() && words.contains(&telling.join("_").as_str())
}

/// Whether two names can be of one thing: `led` and `red_led`, `servoMotor` and `servo`. Not
/// `servo2` and `servo`; but `dht22` and `dht`, where the number is that of the part.
fn are_related(asked: &str, thing: &str) -> bool {
    let (asked, number) = telling(asked);
    let (thing, its_number) = telling(thing);
    let within = |inner: &[String], outer: &[String]| inner.iter().all(|word| outer.contains(word));
    numbers_agree(&number, &its_number) && (within(&asked, &thing) || !thing.is_empty() && within(&thing, &asked))
}

fn numbers_agree(asked: &str, its: &str) -> bool {
    asked.is_empty() || asked == its || its.is_empty() && asked.len() > 1
}

/// The pin a name speaks of: 5 for `GPIO5`, `D5` and `pin_5`.
pub(super) fn pin_in(name: &str) -> Option<u8> {
    const SAID: [&str; 8] = ["pin", "gpio", "gpionum", "d", "io", "gp", "dio", "p"];
    let small = name.replace('_', "").to_lowercase();
    let at = small.find(|letter: char| letter.is_ascii_digit())?;
    let (word, number) = small.split_at(at);
    let is_a_pin = SAID.contains(&word) || word.ends_with("pin") || word.ends_with("gpio");
    number.parse().ok().filter(|pin| is_a_pin && *pin <= LAST_PIN)
}

// -------------------------------------------------------------------- the pins of the sketch

/// The numbers with a name that may be pins: `LED_PIN` with 5 for `const LED_PIN: u8 = 5;`.
fn numbers_for_pins(slip: &Slip) -> Vec<(String, u8)> {
    let number_of = |name: &str| {
        let made = slip.sheet.made(name, slip.line)?;
        let value = made.value.strip_suffix("u8").unwrap_or(&made.value);
        let pin = value.trim_end_matches('_').parse::<u8>().ok()?;
        (pin <= LAST_PIN).then_some(pin)
    };
    let is_no_pin = |name: &str| pieces(name).iter().any(|piece| NO_PINS.contains(&piece.as_str()));
    let numbers = slip.sheet.numbers(slip.line).into_iter();
    numbers
        .filter(|name| handle_of(name).is_some() && !is_no_pin(name))
        .filter_map(|name| number_of(&name).map(|pin| (name, pin)))
        .collect()
}

/// The number the sketch names for a thing: `RELAY` for `relay`, `LED_PIN` for `red_led`.
fn its_constant(slip: &Slip, name: &str) -> Option<String> {
    let letters = |name: &str| name.replace('_', "").to_lowercase();
    let numbers = numbers_for_pins(slip);
    if let Some((same, _)) = numbers.iter().find(|(known, _)| letters(known) == letters(name)) {
        return Some(same.clone());
    }
    let says_which = |name: &str| !telling(name).0.is_empty();
    let is_for_it = |known: &str| says_which(name) && says_which(known) && are_related(name, known);
    let mut fitting = numbers.iter().filter(|(known, _)| is_for_it(known));
    let (first, _) = fitting.next()?;
    fitting.next().is_none().then(|| first.clone())
}

/// How a number with a name is handed to the board, which takes a `u8`.
pub(super) fn as_a_pin(slip: &Slip, name: &str) -> String {
    let kind = slip.sheet.made(name, slip.line).and_then(|made| made.kind);
    match kind.as_ref().map(|(kind, _)| kind.as_str()) {
        None | Some("u8") => name.to_string(),
        _ => format!("{name} as u8"),
    }
}

/// What sits on a pin already: `fan` for `RELAY` after `let mut fan = board.output(RELAY);`.
fn made_with(slip: &Slip, pin: &str) -> Option<Thing> {
    let kinds: Vec<&'static str> = KIT_LIBRARIES.iter().map(|library| library.word).collect();
    things(slip, &kinds).into_iter().find(|(thing, _)| {
        let made = slip.sheet.made(thing, slip.line);
        made.is_some_and(|made| !sketch::places_of(&made.value, pin).is_empty())
    })
}

/// Whether a value stands for a pin by a name: one that every board has, one that the board
/// handed out, or a number the sketch has a name for.
pub(super) fn is_a_pins_name(slip: &Slip, value: &str) -> bool {
    let name = value.trim().trim_end_matches(" as u8");
    PINS.contains(&name)
        || pins::is_handed_out(&slip.sheet, value.trim(), slip.line)
        || numbers_for_pins(slip).iter().any(|(known, _)| known == name)
}

/// The pins that have a name in the sketch and stand at no other place yet: `ECHO` where only
/// `Ultrasonic::new(TRIG)` is written.
pub(super) fn pins_waiting(slip: &Slip) -> Vec<String> {
    let waits = |name: &String| slip.sheet.places_of(name).len() == 1;
    let names = numbers_for_pins(slip).into_iter().map(|(name, _)| name);
    names.filter(waits).map(|name| as_a_pin(slip, &name)).collect()
}

/// The pins of the sketch for a part that goes on several, when their names say which leg each
/// is for: `TRIG` and `ECHO` for an `Ultrasonic`.
pub(super) fn pins_for_its_legs(slip: &Slip, owner: &str, wanted: usize) -> Option<Vec<String>> {
    (wanted > 1).then(|| named_pins(slip, "", owner, wanted)).flatten()
}

/// Whether a pin with a name can be meant for a part: `SERVO_PIN` and `SIGNAL` for a servo, and
/// not `BUZZER`.
pub(super) fn may_be_for(pin: &str, owner: &str) -> bool {
    meant(pin.trim_end_matches(" as u8"), None).is_none_or(|meant| meant.kind == owner)
}

/// The pins the sketch asks for by number, and every number with a name that may be one.
pub(super) fn pins_by_number(slip: &Slip) -> Vec<u8> {
    const ASKED_FOR: [&str; 6] = [".pin(", ".output(", ".input(", ".input_pullup(", ".analog(", ".i2c("];
    let mut pins: Vec<u8> = numbers_for_pins(slip).into_iter().map(|(_, pin)| pin).collect();
    let of_the_parts = pins::handed_to_parts(&slip.sheet);
    pins.extend(of_the_parts.iter().filter_map(|(_, pin)| pin.parse::<u8>().ok()));
    for line in 1..=slip.sheet.count() {
        let bare = slip.sheet.bare(line);
        for call in ASKED_FOR {
            for (at, _) in bare.match_indices(call) {
                let handed = bracketed_bare(&bare[at + call.len() - 1..]);
                let handed = handed.map_or_else(Vec::new, |(inside, _)| arguments_bare(&inside));
                pins.extend(handed.iter().filter_map(|value| value.trim().parse::<u8>().ok()));
            }
        }
    }
    pins
}

/// Whether nothing else in the sketch sits on a pin with a name, whichever board it is for. What
/// stands on the line of the slip is not looked at.
pub(super) fn is_free(slip: &Slip, pin: &str) -> bool {
    is_free_on(slip, pin, |line| line != slip.line)
}

/// The same, with the lines on which a name of a pin counts.
fn is_free_on(slip: &Slip, pin: &str, counts: impl Fn(usize) -> bool) -> bool {
    let taken = pins_by_number(slip);
    let stands_there = |job: &str| slip.sheet.places_of(job).iter().any(|(line, _)| counts(*line));
    let is_free_on = |wires: &boards::Wires| {
        let list = wires.list();
        let number = list.iter().find(|(job, _)| *job == pin);
        let Some(number) = number.and_then(|(_, name)| boards::pin_number(name)) else {
            return false;
        };
        let shares = |name: &str| boards::pin_number(name) == Some(number);
        !taken.contains(&number) && !list.iter().any(|(job, name)| shares(name) && stands_there(job))
    };
    boards::all()
        .iter()
        .filter(|board| board.can_build())
        .filter_map(Board::wires)
        .all(is_free_on)
}

/// Pins with a name that are still free, as many as are wanted. Only two of them can measure a
/// voltage. `counts` says on which lines a name of a pin counts.
pub(super) fn free_pins(
    slip: &Slip,
    measures: bool,
    wanted: usize,
    counts: impl Fn(usize) -> bool,
) -> Option<Vec<String>> {
    let every: &[&str] = if measures {
        &["ANALOG", "ANALOG_B"]
    } else {
        &["PIN_A", "PIN_B", "PIN_C", "PIN_D"]
    };
    let is_free = |pin: &&&str| is_free_on(slip, pin, &counts);
    let free: Vec<String> = every
        .iter()
        .filter(is_free)
        .take(wanted)
        .map(|pin| pin.to_string())
        .collect();
    (free.len() == wanted).then_some(free)
}

/// What is said of a line with pins that were only free.
pub(super) fn change_them(pins: &[String]) -> String {
    match pins {
        [pin] => format!("The pin is `{pin}`: change it if yours hangs on another."),
        _ => format!("The pins are {}: change them if yours are others.", in_a_row(pins)),
    }
}

// --------------------------------------------------------------------- what kind it should be

/// What a name most likely stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Meant {
    kind: &'static str,
    /// Whether the line that makes it can go in with one press.
    sure: bool,
}

/// The names the sample of a library gives to its things.
fn names_in_the_sample(library: &KitLibrary) -> Vec<String> {
    let name_on = |line: &str| {
        let (before, value) = line.split_once(" = ")?;
        let (_, made) = before.split_once("let ")?;
        let made = made.trim_start_matches("Some(").trim_start_matches("mut ");
        let name = made.trim_end_matches(')').replace('_', "");
        (kind_of(value) == Some(library.word)).then_some(name)
    };
    library.sample.lines().filter_map(name_on).collect()
}

/// How well a name fits a library: 4 for its own word, 3 for the name in its sample, 2 when one
/// of these is a part of the name, 1 when it is only spoken of so, 0 when it is not.
fn rank(library: &KitLibrary, name: &str) -> u8 {
    let whole = name.replace('_', "").to_lowercase();
    let own = [library.word.to_lowercase(), handle(library.word).replace('_', "")];
    let sample = names_in_the_sample(library);
    let is_own = |name: &str| own.iter().any(|known| known == name);
    let is_in_the_sample = |name: &str| sample.iter().any(|known| known == name);
    if is_own(&whole) || is_own(without_number(&whole)) {
        return 4;
    }
    if is_in_the_sample(&whole) || is_in_the_sample(without_number(&whole)) {
        return 3;
    }
    let small = library.word.to_lowercase();
    // `bme` for `Bme280`. `max` alone is no name for a display.
    let stem = Some(without_number(&small)).filter(|stem| stem.len() >= 3 && *stem != "max");
    let spoken = SPOKEN.iter().find(|(word, _)| *word == library.word);
    let is_spoken_of = |piece: &str| {
        library.known_as(piece)
            || spoken.is_some_and(|(_, names)| names.contains(&piece))
            || own
                .iter()
                .any(|known| known.len() >= 4 && piece.ends_with(known.as_str()))
    };
    let pieces: Vec<String> = pieces(name)
        .into_iter()
        .filter(|piece| !FILLERS.contains(&piece.as_str()))
        .collect();
    if pieces
        .iter()
        .any(|piece| is_own(piece) || is_in_the_sample(piece) || stem == Some(piece.as_str()))
    {
        2
    } else {
        u8::from(pieces.iter().any(|piece| is_spoken_of(piece)))
    }
}

/// The kind of thing a name stands for, by the name and by what is asked of it.
fn meant(name: &str, asked: Option<&Asked>) -> Option<Meant> {
    let ranked: Vec<(u8, &'static str)> = KIT_LIBRARIES
        .iter()
        .filter(|library| !matches!(library.word, "Board" | "println!" | "Line"))
        .map(|library| (rank(library, name), library.word))
        .filter(|(rank, _)| *rank > 0)
        .collect();
    let those = |fits: &dyn Fn(u8, &str) -> bool| -> Vec<(u8, &'static str)> {
        let fitting = ranked.iter().filter(|(rank, kind)| fits(*rank, kind));
        fitting.copied().collect()
    };
    let mut fitting = those(&|_, kind| asked.is_none_or(|asked| calls::does(kind, &asked.word).is_some()));
    if fitting.is_empty() {
        fitting = those(&|_, kind| asked.is_some_and(|asked| calls::in_its_words(kind, asked).is_some()));
    }
    if fitting.is_empty() {
        fitting = those(&|rank, _| rank >= 3);
    }
    let best = fitting.iter().map(|(rank, _)| *rank).max().unwrap_or(0);
    let mut first = fitting.iter().filter(|(rank, _)| *rank == best);
    match (first.next(), first.next()) {
        (Some((rank, kind)), None) => {
            let only_it_can = asked.is_some_and(|asked| owners_of(&asked.word) == [*kind]);
            Some(Meant {
                kind,
                sure: *rank >= 2 || SEVERAL.contains(kind) || only_it_can,
            })
        }
        _ => by_what_is_asked(asked?),
    }
}

/// The kind of thing by the word asked of it alone, for a name that says nothing.
fn by_what_is_asked(asked: &Asked) -> Option<Meant> {
    const SIMPLE: [&str; 7] = ["Light", "Pin", "Button", "Analog", "Every", "Buzzer", "Servo"];
    let inside = asked.inside.as_deref()?;
    let owners = owners_of(&asked.word);
    let of_lights_and_pins = |kinds: &[&str]| kinds.iter().all(|kind| matches!(*kind, "Light" | "Pin"));
    let kind = match owners.as_slice() {
        [only] => *only,
        [] => {
            let fits = |kind: &&'static str| calls::in_its_words(kind, asked).is_some();
            let fitting: Vec<&'static str> = SIMPLE.iter().copied().filter(fits).collect();
            let says_on = || pieces(&asked.word).iter().any(|piece| piece == "on" || piece == "off");
            match fitting.as_slice() {
                [only] => *only,
                [] => return None,
                several if of_lights_and_pins(several) && says_on() => "Light",
                several if of_lights_and_pins(several) => "Pin",
                _ => return None,
            }
        }
        several if of_lights_and_pins(several) => "Pin",
        several if several.contains(&"Analog") && inside.trim().is_empty() => "Analog",
        _ => return None,
    };
    Some(Meant {
        kind,
        sure: SIMPLE.contains(&kind) || owners == [kind],
    })
}

// ------------------------------------------------------------------- the line that is missing

/// A thing of this kind that is there already and was meant.
fn already_there(slip: &Slip, name: &str, asked: Option<&Asked>, kinds: &[&'static str]) -> Option<Found> {
    let there = things(slip, kinds);
    let related: Vec<Thing> = there
        .iter()
        .filter(|(thing, _)| are_related(name, thing))
        .cloned()
        .collect();
    match related.as_slice() {
        [(thing, kind)] => return called_here(slip, thing, kind, asked),
        [] => {}
        _ => return one_of(&related),
    }
    // One servo is there and a servo is meant, whatever it is called. Of lights and pins a
    // sketch may well have several, and this may be a new one.
    let mut single = there.iter().filter(|(_, kind)| !SEVERAL.contains(kind));
    let (thing, kind) = single.next()?;
    let agrees = numbers_agree(&telling(name).1, &telling(thing).1);
    let is_the_only_one = single.next().is_none();
    (agrees && is_the_only_one)
        .then(|| called_here(slip, thing, kind, asked))
        .flatten()
}

/// A line that makes something, with another name in it.
fn named_anew(line: &str, name: &str) -> Option<String> {
    let (before, value) = line.split_once(" = ")?;
    let mutable = if before.starts_with("let mut ") { "mut " } else { "" };
    Some(format!("let {mutable}{name} = {value}"))
}

/// The line that makes the bus for the parts that hang on it.
const BUS: &str = "let bus = board.i2c(SDA, SCL);";

/// The lines that make such a thing, and one short sentence about them. Nothing when there is
/// no pin left for it, or when it may not be there at all and is made in an `if let`.
///
/// A part takes the number of its pin by itself, so a sketch without a name for its board needs
/// none. But started it has to be: when nothing does that, the line for it comes first.
fn lines_that_make(slip: &Slip, name: &str, kind: &str, asked: Option<&Asked>) -> Option<(Vec<String>, String)> {
    const ON_THE_BUS: &str = "It hangs on the I2C pins of the board.";
    let line = match kind {
        "Pin" => {
            let written = asked
                .and_then(|asked| calls::in_its_words("Pin", asked))
                .unwrap_or_default();
            let is_read = ["is_", "wait_for(", "pulse_us("]
                .iter()
                .any(|word| written.starts_with(word));
            let drives_its_wire = pieces(name).iter().any(|piece| piece == "pir" || piece == "motion");
            match (is_read, drives_its_wire) {
                (false, _) => format!("let mut {name} = board.output(PIN_A);"),
                (true, true) => format!("let {name} = board.input(PIN_A);"),
                (true, false) => format!("let {name} = board.input_pullup(PIN_A);"),
            }
        }
        "Analog" => format!("let mut {name} = board.analog(ANALOG);"),
        "Pwm" => format!("let mut {name} = board.pwm(PIN_A);"),
        "Serial" => format!("let mut {name} = board.serial(RX, TX, 9600);"),
        "I2c" => format!("let {name} = board.i2c(SDA, SCL);"),
        _ => named_anew(maker_of(kind)?, name)?,
    };
    let bus_is_free = || is_free(slip, "SDA") && is_free(slip, "SCL");
    let on_the_bus = |lines: Vec<String>| (with_its_start(slip, lines), ON_THE_BUS.to_string());
    if kind == "I2c" {
        return bus_is_free().then(|| on_the_bus(vec![line]));
    }
    if line.contains("&bus") {
        if let Some((bus, _)) = things(slip, &["I2c"]).pop() {
            let line = line.replace("&bus", &format!("&{bus}"));
            return Some((vec![line], ON_THE_BUS.to_string()));
        }
        return bus_is_free().then(|| on_the_bus(vec![BUS.to_string(), line]));
    }
    if kind == "Every" {
        let says = "It is due every half second: change the number as you like.";
        return Some((with_its_start(slip, vec![line]), says.to_string()));
    }
    let line = if kind == "Dht" && name.contains("11") {
        line.replace("dht22(", "dht11(")
    } else {
        line
    };
    let (line, says) = with_its_pins(slip, name, kind, &line)?;
    let line = if slip.board().is_some() || matches!(kind, "Pin" | "Analog" | "Pwm" | "Serial") {
        line
    } else {
        names::by_its_number(&line)
    };
    Some((with_its_start(slip, vec![line]), says))
}

/// The line with the pins the sketch means set in for the names that stand in it: first those
/// it has names for, then the one the name speaks of, and else pins that are free.
fn with_its_pins(slip: &Slip, name: &str, kind: &str, line: &str) -> Option<(String, String)> {
    let every: &[&str] = if kind == "Analog" {
        &["ANALOG", "ANALOG_B"]
    } else {
        &["PIN_A", "PIN_B", "PIN_C", "PIN_D"]
    };
    let stands_in_it = |pin: &&str| !sketch::places_of(line, pin).is_empty();
    let places: Vec<&str> = every.iter().copied().filter(stands_in_it).collect();
    // From the last to the first: `PIN_B` may take the place of `PIN_A`.
    let set_in = |pins: &[String]| {
        let pairs = places.iter().zip(pins).rev();
        pairs.fold(line.to_string(), |line, (place, pin)| line.replace(place, pin))
    };
    if let Some(pins) = named_pins(slip, name, kind, places.len()) {
        let says = match pins.as_slice() {
            [pin] => format!(
                "It hangs on `{}`, the pin the sketch names.",
                pin.trim_end_matches(" as u8")
            ),
            _ => "They are the pins the sketch names.".to_string(),
        };
        return Some((set_in(&pins), says));
    }
    if let Some(pin) = pin_in(name).filter(|_| places.len() == 1 && kind != "Analog") {
        return Some((set_in(&[pin.to_string()]), format!("Pin {pin}, as the name says.")));
    }
    let free = free_pins(slip, kind == "Analog", places.len(), |line| line != slip.line)?;
    Some((set_in(&free), change_them(&free)))
}

/// The pins that have names in the sketch already, one for every leg of the part.
fn named_pins(slip: &Slip, name: &str, kind: &str, wanted: usize) -> Option<Vec<String>> {
    if wanted == 1 {
        return its_constant(slip, name).map(|pin| vec![as_a_pin(slip, &pin)]);
    }
    let maker = kit_guide::named("new").into_iter().find(|word| word.owner == kind)?;
    let (inside, _) = bracketed(&maker.written[maker.written.find('(')?..])?;
    let legs = arguments(&inside);
    if legs.len() != wanted {
        return None;
    }
    let numbers = numbers_for_pins(slip);
    let pin_of = |leg: &String| {
        let leg = leg.split(':').next()?.trim().trim_start_matches("mut ");
        let (_, names) = LEGS.iter().find(|(known, _)| *known == leg)?;
        let speaks_of_it = |number: &str| pieces(number).iter().any(|piece| names.contains(&piece.as_str()));
        let mut fitting = numbers.iter().filter(|(number, _)| speaks_of_it(number));
        let (first, _) = fitting.next()?;
        fitting.next().is_none().then(|| as_a_pin(slip, first))
    };
    legs.iter().map(pin_of).collect()
}

/// The words for a thing that was not made, with the lines that make it.
fn not_made(slip: &Slip, name: &str, kind: &str, lines: Option<&[String]>, others: &[Thing]) -> Help {
    let mut steps = Vec::new();
    if !others.is_empty() {
        let there = listed(others);
        steps.push(format!(
            "This sketch has {there} already. If that is the one, write its name."
        ));
    }
    match (lines, kind) {
        (Some(lines), _) => {
            let begins = if others.is_empty() {
                "Make it"
            } else {
                "If it is new, make it"
            };
            steps.extend(said_in_steps(slip, begins, lines));
            if is_in_main(slip) {
                steps.push("Its card in the Libraries list shows what it can do.".to_string());
            } else {
                let changes = lines.iter().any(|line| line.starts_with(&format!("let mut {name} ")));
                let lent = if changes { "&mut " } else { "&" };
                let handed = steps_to_hand_it_over(slip, name, &format!("{lent}{kind}"), &format!("{lent}{name}"));
                steps.extend(handed.unwrap_or_else(|| vec![words::OTHER_FUNCTION.try_this[0].to_string()]));
            }
        }
        (None, "Oled" | "Lcd" | "Bme280") => {
            if things(slip, &["I2c"]).is_empty() {
                let bus = with_its_start(slip, vec![BUS.to_string()]);
                steps.extend(said_in_steps(slip, "Make the bus", &bus));
            }
            steps.push(format!(
                "Then `if let Some(mut {name}) = {kind}::new(&bus) {{ ... }}` around what uses it, because it \
                 may not be there."
            ));
        }
        (None, _) => {
            let place = if is_in_main(slip) {
                slip.sheet.above_what(slip.line)
            } else {
                "in `main`, above the `loop`"
            };
            steps.push(format!(
                "Make it {place}. Its card in the Libraries list shows the lines."
            ));
        }
    }
    Help {
        title: titled(format!("`{name}` has not been made yet"), words::NOT_MADE_YET.title),
        try_this: kept_steps(steps.into_iter().map(kept).collect()),
        lesson: Some(lesson_of(kind)),
        ..words::NOT_MADE_YET
    }
}

/// `servo.turn_to(90, 500)` without a servo: the line that makes one.
fn not_made_yet(slip: &Slip, name: &str, asked: Option<&Asked>) -> Option<Found> {
    let before = slip.before();
    let is_lent = before.trim_end().ends_with('&') || before.trim_end().ends_with("&mut");
    if asked.is_none() && !is_lent {
        return None;
    }
    if let Some(found) = a_line_or_a_reading(name, asked) {
        return Some(found);
    }
    let Some(Meant { kind, sure }) = meant(name, asked) else {
        return of_an_unknown_kind(slip, name, asked?);
    };
    let mut kinds = vec![kind];
    match kind {
        "Light" | "Button" => kinds.push("Pin"),
        "Pin" => kinds.push("Light"),
        _ => {}
    }
    if let Some(found) = already_there(slip, name, asked, &kinds) {
        return Some(found);
    }
    let its_pin = its_constant(slip, name).or_else(|| pin_in(name).map(|pin| pin.to_string()));
    if let Some((thing, kind)) = its_pin.as_deref().and_then(|pin| made_with(slip, pin)) {
        return called_here(slip, &thing, kind, asked);
    }
    // One with a pin of its own is a new one, however many are there. So is a `green` beside a
    // `red` and a `yellow`.
    let is_a_color = |name: &str| {
        SPOKEN[0]
            .1
            .iter()
            .any(|color| pieces(name).iter().any(|piece| piece == color))
    };
    let are_colors = is_a_color(name) && things(slip, &[kind]).iter().all(|(thing, _)| is_a_color(thing));
    let others = if its_pin.is_some() || are_colors {
        Vec::new()
    } else {
        things(slip, &[kind])
    };
    let made = lines_that_make(slip, name, kind, asked);
    let lines = made.as_ref().map(|(lines, _)| lines.as_slice());
    let help = not_made(slip, name, kind, lines, &others);
    let Some((lines, says)) = made.filter(|_| sure && others.is_empty()) else {
        return say(help, Mend::Drop);
    };
    let Some(mut changes) = put_in(slip, &lines) else {
        return say(help, Mend::Drop);
    };
    let call = asked_of(slip, name, kind, asked);
    if call.put != name {
        changes.push(call);
    }
    say(help, own(changes, says))
}

/// The changes that put such lines in: above the `loop`, and the one that starts the board as
/// the first of `main`, or gives it a name where it is started already.
pub(super) fn put_in(slip: &Slip, lines: &[String]) -> Option<Vec<Change>> {
    let is_a_start = |line: &str| line == STARTS_IT || line == STARTS_IT_NAMED;
    let Some((start, others)) = lines.split_first().filter(|(first, _)| is_a_start(first)) else {
        return Some(vec![slip.sheet.above_the_loop(slip.line, lines)?]);
    };
    let mut above = slip.sheet.right_above_the_loop(slip.line, others)?;
    if let Some(named) = named_where_it_is_started(slip) {
        return (named.line < above.line).then(|| vec![named, above]);
    }
    let start = first_in_main(slip, start)?;
    if start.line < above.line {
        return Some(vec![start, above]);
    }
    // The `loop` is the first thing in `main`: both go in at one place.
    above.put.insert_str(0, &start.put);
    Some(vec![above])
}

/// `line.is("on")` and `climate.temperature`: both live only between the braces of an `if let`.
fn a_line_or_a_reading(name: &str, asked: Option<&Asked>) -> Option<Found> {
    let asked = asked?;
    let (step, lesson) = if name == "line" || owners_of(&asked.word) == ["Line"] {
        (
            format!("`if let Some({name}) = heard() {{ ... }}` hands you the line that was typed."),
            "the-board-listens",
        )
    } else {
        let is_a_value = |word: &&'static kit_guide::Word| {
            word.kind == Kind::Holds && matches!(word.owner.as_str(), "Climate" | "Weather" | "Motion")
        };
        let known = kit_guide::named(&asked.word);
        known.iter().find(|word| is_a_value(word) && asked.inside.is_none())?;
        (
            format!(
                "A reading comes from its sensor: `if let Some({name}) = sensor.read() {{ ... }}`, and lives \
                 between those braces."
            ),
            "a-sensor-in-three-lines",
        )
    };
    let help = Help {
        title: titled(format!("`{name}` has not been made yet"), words::NOT_MADE_YET.title),
        try_this: kept_steps(vec![kept(step)]),
        lesson: Some(lesson),
        ..words::NOT_MADE_YET
    };
    say(help, Mend::Drop)
}

/// A name that says nothing, asked for something that several things can do.
fn of_an_unknown_kind(slip: &Slip, name: &str, asked: &Asked) -> Option<Found> {
    let mut owners = owners_of(&asked.word);
    if owners.is_empty() || asked.inside.is_none() {
        return None;
    }
    // Several things can be cleared. Of a `screen` the name says that it is a display.
    let is_named_so = |owner: &&'static str| {
        let library = KIT_LIBRARIES.iter().find(|library| library.word == *owner);
        library.is_some_and(|library| rank(library, name) > 0)
    };
    if owners.iter().any(is_named_so) {
        owners.retain(is_named_so);
    }
    already_there(slip, name, Some(asked), &owners).or_else(|| {
        let writes = owners.iter().all(|owner| matches!(*owner, "Oled" | "Lcd"));
        let kind = if writes { "Oled" } else { "" };
        let help = not_made(slip, name, kind, None, &things(slip, &owners));
        say(help, Mend::Drop)
    })
}

// ------------------------------------------------------------------ functions that are not there

/// `delay_ms(500)` and `sleep(2)`: the words that other places have for waiting.
fn a_wait(slip: &Slip, name: &str) -> Option<Found> {
    const THOUSANDTHS: [&str; 10] = [
        "delay_ms",
        "sleep_ms",
        "delay_millis",
        "sleep_millis",
        "wait_millis",
        "waitMs",
        "delayMs",
        "sleepMs",
        "pause_ms",
        "msleep",
    ];
    const MILLIONTHS: [&str; 5] = ["delay_us", "sleep_us", "delay_micros", "wait_micros", "usleep"];
    const SECONDS: [&str; 6] = [
        "wait_s",
        "sleep_s",
        "delay_s",
        "wait_seconds",
        "sleep_seconds",
        "delay_seconds",
    ];
    const ANY: [&str; 4] = ["wait", "pause", "sleep", "delay"];
    const SAYS: &str = "The number is in thousandths of a second.";
    let word = if MILLIONTHS.contains(&name) {
        "wait_us"
    } else {
        "wait_ms"
    };
    let mend = if THOUSANDTHS.contains(&name) {
        own(vec![slip.at_mark(word)], SAYS)
    } else if MILLIONTHS.contains(&name) {
        own(vec![slip.at_mark(word)], "The number is in millionths of a second.")
    } else if SECONDS.contains(&name) || ANY.contains(&name) {
        let (inside, taken) = bracketed(&slip.behind())?;
        let put = if ANY.contains(&name) {
            big_library::waited(&inside)
        } else {
            let seconds = inside.trim().parse::<u32>().ok();
            seconds.map(|seconds| format!("wait_ms({})", u64::from(seconds) * 1000))
        };
        let whole = |put| slip.sheet.change(slip.line, slip.column, slip.end_column + taken, put);
        own_if(put.map(whole), SAYS)
    } else {
        return None;
    };
    let help = Help {
        title: titled(format!("`{name}` is called `{word}` here"), elsewhere::DELAY.title),
        ..elsewhere::DELAY
    };
    say(help, mend)
}

/// `toggle()` by itself: the word is asked of a thing.
fn asked_of_nothing(slip: &Slip, name: &str) -> Option<Found> {
    let asked = Asked::of(&format!(".{name}{}", slip.behind())).filter(|asked| asked.inside.is_some())?;
    let board = slip.board();
    let named = |example: String| Help {
        title: titled(
            format!("`{name}` is asked of a thing: `{example}`"),
            words::ASKED_OF_A_THING.title,
        ),
        ..words::ASKED_OF_A_THING
    };
    if calls::does("Board", name).is_some() {
        let change = board.as_ref().map(|board| slip.before_mark(format!("{board}.")));
        let board = board.as_deref().unwrap_or("board");
        return say(
            named(format!("{board}.{name}(...)")),
            own_if(change, "It is the board that is asked."),
        );
    }
    let owners = owners_of(name);
    let mut there = things(slip, &owners);
    for (kind, part) in [("Light", "led"), ("Button", "button")] {
        if let Some(board) = board.as_ref().filter(|_| owners.contains(&kind)) {
            there.push((format!("{board}.{part}"), kind));
        }
    }
    // `color(board.led, 40, 0, 0)`: the thing stands among the values, where it is handed over to a
    // function.
    let inside = asked.inside.as_deref().unwrap_or("");
    let handed = arguments(inside);
    let first = handed.first().map_or("", |first| first.trim_start_matches('&'));
    let first = first.strip_prefix("mut ").unwrap_or(first).trim();
    if let Some((thing, _)) = there.iter().find(|(thing, _)| thing == first) {
        let call = format!("{thing}.{name}({})", handed[1..].join(", "));
        let to = slip.column + asked.long - 1;
        let change = slip.sheet.change(slip.line, slip.column, to, call.clone());
        let mend = own(
            vec![change],
            format!("`{thing}` stands before the dot, and the rest in the brackets."),
        );
        return say_with_line(slip, named(call), mend);
    }
    match there.as_slice() {
        [] if owners.is_empty() => said_of_the_board(slip, name, &asked, board.as_deref()?),
        [] if owners.len() > 2 => None,
        [] => say(words::ASKED_OF_A_THING, Mend::Drop),
        [(thing, _)] => {
            let change = slip.before_mark(format!("{thing}."));
            say(
                named(format!("{thing}.{name}()")),
                own(vec![change], format!("It is `{thing}` that is asked.")),
            )
        }
        several => {
            let step = format!(
                "This sketch has {}. Write the one you mean before the dot.",
                listed(several)
            );
            let help = Help {
                try_this: kept_steps(vec![kept(step)]),
                ..named(format!("{}.{name}()", several[0].0))
            };
            say(help, Mend::Drop)
        }
    }
}

/// What the light or the button on the board is asked with a word that can only be about them:
/// `led.on()` for `turn_on()`.
pub(super) fn light_or_button(name: &str, asked: &Asked) -> Option<&'static str> {
    const WORDS: [(&str, &str); 8] = [
        ("on", "led.on()"),
        ("off", "led.off()"),
        ("flip", "led.toggle()"),
        ("toggle", "led.toggle()"),
        ("pressed", "button.is_pressed()"),
        ("press", "button.was_pressed()"),
        ("clicked", "button.was_pressed()"),
        ("click", "button.was_pressed()"),
    ];
    const BESIDE: [&str; 14] = [
        "turn", "switch", "set", "led", "light", "lamp", "is", "was", "button", "btn", "key", "boot", "board",
        "builtin",
    ];
    let pieces = pieces(name);
    if !asked.inside.as_deref()?.trim().is_empty() {
        return None;
    }
    let (word, here) = WORDS
        .iter()
        .find(|(word, _)| pieces.iter().any(|piece| piece == word))?;
    let is_known = |piece: &String| piece == word || BESIDE.contains(&piece.as_str());
    pieces.iter().all(is_known).then_some(*here)
}

/// `turn_on()` and `button_pressed()`: words that can only be about the light and the button.
fn said_of_the_board(slip: &Slip, name: &str, asked: &Asked, board: &str) -> Option<Found> {
    let here = light_or_button(name, asked)?;
    let to = slip.column + asked.long - 1;
    let change = slip.sheet.change(slip.line, slip.column, to, format!("{board}.{here}"));
    let help = Help {
        title: titled(
            format!("This is written `{board}.{here}` here"),
            words::ASKED_OF_A_THING.title,
        ),
        ..words::ASKED_OF_A_THING
    };
    say(
        help,
        own(vec![change], "The light and the button on the board belong to it."),
    )
}

/// Whether a part is asked to begin, as it is in Arduino: `servo.attach(9)`, `lcd.init()`.
pub(super) fn begins_a_part(asked: &Asked) -> bool {
    const BEGINS: [&str; 6] = ["attach", "begin", "init", "initialize", "setup", "start"];
    BEGINS.contains(&asked.word.as_str()) && asked.inside.is_some()
}

/// `servo.attach(9)`: in Arduino a part is made and then begun, here it is ready at once.
pub(super) fn ready_once_made(slip: &Slip, asked: &Asked) -> Option<Found> {
    if !begins_a_part(asked) {
        return None;
    }
    let bare = slip.bare();
    let is_all_of_the_line = || {
        let at = bare.find(&format!(".{}(", asked.word))?;
        let (_, taken) = bracketed_bare(&bare[at + 1 + asked.word.len()..])?;
        let behind: String = bare[at + 1 + asked.word.len()..].chars().skip(taken).collect();
        let before = bare[..at].trim();
        let is_a_path = |letter: char| letter.is_alphanumeric() || matches!(letter, '_' | '.');
        Some(!before.is_empty() && before.chars().all(is_a_path) && behind.trim() == ";")
    };
    let mend = if is_all_of_the_line() == Some(true) {
        own(
            vec![slip.sheet.line_out(slip.line)],
            "The part is ready without this line.",
        )
    } else {
        Mend::Drop
    };
    say(words::READY_ONCE_MADE, mend)
}

/// `RELAY.high()`, where `RELAY` is no more than the number of a pin: the pin itself has to be
/// made of it. The mark stands on `high`.
pub(super) fn a_number_asked_like_a_pin(slip: &Slip) -> Option<Found> {
    let before = slip.before();
    let number: String = sketch::names_in(&before).pop()?;
    if !before.trim_end().ends_with(&format!("{number}.")) || !slip.sheet.numbers(slip.line).contains(&number) {
        return None;
    }
    let asked = Asked::of(&format!(".{}{}", slip.marked(), slip.behind())).filter(|asked| asked.inside.is_some())?;
    let from = slip.column.checked_sub(number.chars().count() + 1)?;
    let to = slip.column - 1 + asked.long;
    let written = |kind: &str| calls::in_its_words(kind, &asked).unwrap_or_else(|| cut(slip.source, slip.column, to));
    if let Some((thing, kind)) = made_with(slip, &number) {
        let long = format!("In this sketch it is called `{thing}`");
        let help = Help {
            title: titled(long, words::CALLED_HERE.title),
            ..words::CALLED_HERE
        };
        let change = slip
            .sheet
            .change(slip.line, from, to, format!("{thing}.{}", written(kind)));
        return say(help, own(vec![change], "The name the sketch gave it."));
    }
    let name = handle_of(&number)?;
    let Meant { kind, .. } = meant(&name, Some(&asked))
        .filter(|meant| matches!(meant.kind, "Pin" | "Light" | "Button" | "Analog" | "Buzzer" | "Servo"))?;
    let (lines, _) = lines_that_make(slip, &name, kind, Some(&asked))?;
    let is_made_of_it = lines.iter().any(|line| !sketch::places_of(line, &number).is_empty());
    let mut steps = if is_made_of_it {
        said_in_steps(slip, "Make the thing itself", &lines)
    } else {
        Vec::new()
    };
    steps.push(format!("Then it is asked by that name: `{name}.{}`.", written(kind)));
    let help = Help {
        title: titled(format!("`{number}` is only a number"), words::NUMBER_HAS_NO_PARTS.title),
        try_this: kept_steps(steps.into_iter().map(kept).collect()),
        lesson: Some(lesson_of(kind)),
        ..words::NUMBER_HAS_NO_PARTS
    };
    let made = put_in(slip, &lines).filter(|_| is_made_of_it);
    let mend = made.map_or(Mend::Drop, |mut changes| {
        let call = format!("{name}.{}", written(kind));
        changes.push(slip.sheet.change(slip.line, from, to, call));
        own(changes, format!("The pin itself, made of the number `{number}`."))
    });
    say(help, mend)
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{error, in_the_loop, lead_to};
    use super::*;
    use crate::lessons;

    fn known(sketch: &str) -> Known {
        Known::of(sketch)
    }

    /// The error about a name in a sketch, as far as the rules of this file look at it.
    fn slip<'a>(known: &'a Known, name: &str) -> Slip<'a> {
        let sheet = Sheet::of(known);
        let (line, column) = sheet.places_of(name).pop().expect(name);
        Slip {
            code: "E0425",
            message: "cannot find value",
            names: Vec::new(),
            label: "",
            advice: &[],
            fix: None,
            rendered: "",
            line,
            column,
            end_line: line,
            end_column: column + name.chars().count(),
            source: known.text().lines().nth(line - 1).unwrap_or(""),
            marks: &[],
            sheet,
        }
    }

    fn sketch(before: &str, line: &str) -> String {
        format!(
            "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n{before}#[entry]\nfn main() -> ! {{\n    let mut \
             board = Board::start();\n    loop {{\n        {line}\n    }}\n}}\n"
        )
    }

    /// The sketch after the press, or nothing when no change is offered.
    fn after(sketch: &str, name: &str) -> Option<String> {
        let known = known(sketch);
        let slip = slip(&known, name);
        let asked = Asked::of(&slip.behind());
        match found(&slip, name, asked.as_ref())?.mend {
            Mend::Own(fix) => fix.applied(sketch).map(|(text, _)| text),
            _ => None,
        }
    }

    #[test]
    fn a_name_is_taken_apart_into_its_words() {
        assert_eq!(pieces("redLedPin2"), ["red", "led", "pin2", "pin"]);
        assert_eq!(pieces("RED_LED_PIN"), ["red", "led", "pin"]);
        assert_eq!(pieces("GPIO5"), ["gpio5", "gpio"]);
        assert_eq!(
            telling("redLedPin2"),
            (vec!["red".to_string(), "led".to_string()], "2".to_string())
        );
        assert_eq!(telling("sensor"), (Vec::new(), String::new()));
    }

    #[test]
    fn names_of_one_thing_are_told_from_names_of_two() {
        for (asked, thing) in [
            ("led", "red_led"),
            ("servoMotor", "servo"),
            ("dht22", "dht"),
            ("relay", "RELAY_PIN"),
            ("sensor", "sonar"),
            ("servo2", "servo_2"),
        ] {
            assert!(are_related(asked, thing), "{asked} and {thing}");
        }
        for (asked, thing) in [
            ("servo2", "servo"),
            ("red_led", "blue_led"),
            ("fan", "relay"),
            ("dht11", "dht22"),
            ("pin5", "pin_6"),
        ] {
            assert!(!are_related(asked, thing), "{asked} and {thing}");
        }
    }

    #[test]
    fn a_pin_is_read_out_of_its_name() {
        for (name, pin) in [
            ("GPIO5", 5),
            ("D5", 5),
            ("pin_5", 5),
            ("GP25", 25),
            ("ledPin4", 4),
            ("IO21", 21),
        ] {
            assert_eq!(pin_in(name), Some(pin), "{name}");
        }
        for name in ["led2", "servo1", "PIN_A", "GPIO99", "count", "bme280"] {
            assert_eq!(pin_in(name), None, "{name}");
        }
    }

    #[test]
    fn every_library_is_found_by_the_name_its_things_get() {
        for library in KIT_LIBRARIES {
            if matches!(library.word, "Board" | "println!" | "Line") {
                continue;
            }
            let name = handle(library.word);
            assert_eq!(meant(&name, None).map(|meant| meant.kind), Some(library.word), "{name}");
            assert!(lessons::find(lesson_of(library.word)).is_some(), "{}", library.word);
        }
    }

    #[test]
    fn a_name_and_what_is_asked_of_it_say_what_it_is() {
        for (line, kind, sure) in [
            ("relay.high()", "Pin", true),
            ("fan.on()", "Pin", true),
            ("lamp.toggle()", "Light", true),
            ("my_servo.turn_to(90, 500)", "Servo", true),
            ("servoMotor.write(90)", "Servo", true),
            ("motor.turn(90)", "Stepper", true),
            ("pot.kilo()", "Analog", true),
            ("soil.read()", "Analog", true),
            ("dht.read()", "Dht", true),
            ("bme.read()", "Bme280", true),
            ("door.is_low()", "Pin", true),
            ("x.wait_for_press()", "Button", true),
            ("x.distance_cm()", "Ultrasonic", true),
        ] {
            let at = line.find('.').expect(line);
            let asked = Asked::of(&line[at..]).expect(line);
            assert_eq!(meant(&line[..at], Some(&asked)), Some(Meant { kind, sure }), "{line}");
        }
        for line in ["sensor.read()", "x.clear()", "thing.explode()"] {
            let at = line.find('.').expect(line);
            let asked = Asked::of(&line[at..]).expect(line);
            assert_eq!(meant(&line[..at], Some(&asked)), None, "{line}");
        }
    }

    #[test]
    fn the_line_that_is_missing_goes_in_above_the_loop() {
        for (before, line, name, made, call) in [
            (
                "",
                "relay.high();",
                "relay",
                "let mut relay = board.output(PIN_A);",
                "relay.high();",
            ),
            (
                "",
                "my_servo.write(90);",
                "my_servo",
                "let mut my_servo = Servo::new(board.pin(PIN_A));",
                "my_servo.turn_to(90, 500);",
            ),
            (
                "const RELAY: u8 = 5;\n\n",
                "relay.on();",
                "relay",
                "let mut relay = board.output(RELAY);",
                "relay.high();",
            ),
            (
                "const FAN_PIN: i32 = 5;\n\n",
                "fan.high();",
                "fan",
                "let mut fan = board.output(FAN_PIN as u8);",
                "fan.high();",
            ),
            (
                "",
                "pin_5.toggle();",
                "pin_5",
                "let mut pin_5 = board.output(5);",
                "pin_5.toggle();",
            ),
            (
                "",
                "let level = pot.kilo();",
                "pot",
                "let mut pot = board.analog(ANALOG);",
                "let level = pot.kilo();",
            ),
            (
                "",
                "let open = door.is_high();",
                "door",
                "let door = board.input_pullup(PIN_A);",
                "let open = door.is_high();",
            ),
            (
                "const TRIG: u8 = 5;\nconst ECHO: u8 = 6;\n\n",
                "let far = sonar.distance_cm();",
                "sonar",
                "let mut sonar = Ultrasonic::new(board.pin(TRIG), board.pin(ECHO));",
                "let far = sonar.distance_cm();",
            ),
        ] {
            let text = after(&sketch(before, line), name).unwrap_or_else(|| panic!("{line}: nothing is offered"));
            let wanted = format!("    let mut board = Board::start();\n    {made}\n    loop {{\n        {call}\n");
            assert!(text.contains(&wanted), "{line}\n{text}");
        }
    }

    #[test]
    fn what_was_handed_to_a_function_stands_before_the_dot() {
        let alone = |line: &str| {
            let name = line.split(['«', '»']).nth(1).unwrap_or("");
            let message = format!("cannot find function `{name}` in this scope");
            error("E0425", &message, &in_the_loop(line))
        };
        lead_to(&[
            (alone("«toggle»(board.led);"), &["board.led.toggle();"]),
            (
                alone("«color»(&mut board.led, 40, 0, 0);"),
                &["board.led.color(40, 0, 0);"],
            ),
            (
                alone("let mut servo = Servo::new(5);\n«turn_to»(servo, 90, 500);"),
                &["servo.turn_to(90, 500);"],
            ),
        ]);
    }

    #[test]
    fn a_light_with_a_color_for_its_name_is_a_new_one() {
        let text = after(&sketch("", "green.off();"), "green").expect("a line is offered");
        assert!(
            text.contains("    let mut green = Light::at(board.pin(PIN_A));\n"),
            "{text}"
        );
        let others = sketch("", "green.off();").replace(
            "    loop {",
            "    let mut red = Light::at(board.pin(PIN_A));\n    loop {",
        );
        let text = after(&others, "green").expect("a line is offered");
        assert!(
            text.contains("    let mut green = Light::at(board.pin(PIN_B));\n"),
            "{text}"
        );
        // Beside a `lamp` it may be that one.
        let lamp = others.replace("red", "lamp");
        assert_eq!(after(&lamp, "green"), None);
    }

    #[test]
    fn a_pin_that_is_taken_is_not_proposed() {
        // `PIN_A` is GPIO5 on the ESP32-C3 SuperMini.
        let taken = sketch("", "relay.high();")
            .replace("    loop {", "    let mut lamp = Light::at(board.pin(5));\n    loop {");
        let text = after(&taken, "relay").expect("a line is offered");
        assert!(text.contains("let mut relay = board.output(PIN_B);"), "{text}");
        let named = sketch("", "relay.high();").replace(
            "    loop {",
            "    let mut lamp = Light::at(board.pin(PIN_A));\n    loop {",
        );
        let text = after(&named, "relay").expect("a line is offered");
        assert!(text.contains("let mut relay = board.output(PIN_B);"), "{text}");
    }

    #[test]
    fn the_light_on_the_board_is_the_boards() {
        let text = after(&sketch("", "led.turn_on();"), "led").expect("a line is offered");
        assert!(text.contains("        board.led.on();\n"), "{text}");
        let text = after(&sketch("", "button.is_pressed();"), "button").expect("a line is offered");
        assert!(text.contains("        board.button.is_pressed();\n"), "{text}");
        // Pin 8 is the light of the ESP32-C3 SuperMini: taking it a second time stops the program.
        assert_eq!(after(&sketch("const LED_PIN: u8 = 8;\n\n", "led.on();"), "led"), None);
        let own = after(&sketch("const LED_PIN: u8 = 5;\n\n", "led.on();"), "led").expect("a line is offered");
        assert!(
            own.contains("    let mut led = Light::at(board.pin(LED_PIN));\n"),
            "{own}"
        );
    }

    #[test]
    fn every_line_that_makes_something_can_be_read() {
        let text = sketch("", "thing.go();");
        let known = known(&text);
        let slip = slip(&known, "thing");
        for library in KIT_LIBRARIES {
            let Some((lines, _)) = lines_that_make(&slip, "thing", library.word, None) else {
                continue;
            };
            for line in lines {
                assert!(syn::parse_str::<syn::Stmt>(&line).is_ok(), "{line}");
                assert!(line.starts_with("let "), "{line}");
            }
        }
    }
}
