//! The words for the slips of [`crate::slips`]: what each means and what to try.
//!
//! They stand apart from the rules that choose them, so that they can be read, and mended, as
//! texts. The tests hold each to what a beginner can take in at once: a short title, one
//! paragraph, and steps that are sentences.

use crate::explain::{help, Help};

// ------------------------------------------------------------------ the frame of a sketch

pub(super) const PRELUDE: Help = help(
    "The line that brings in Liyab's words is missing",
    "`Board`, `println!`, `wait_ms` and `#[entry]` come from the Liyab libraries. One line at the top of the sketch brings them all in, and this sketch does not have it.",
    &[
        "Put `use liyab::prelude::*;` near the top, under `#![no_main]`.",
        "A new sketch from the File menu has it already.",
    ],
    Some("one-line-at-the-top"),
);

pub(super) const KIT_WORD: Help = help(
    "This word belongs to the Liyab libraries",
    "This sketch talks to the chip's own crates, such as `esp_hal`, and the word comes from the Liyab libraries. The two ways do not mix in one sketch: each of them starts the chip in its own way.",
    &[
        "To go on with the chip's own crates, look for the same thing in the lessons about that chip.",
        "To use the Liyab libraries, begin a new sketch: `use liyab::prelude::*;` stands at its top.",
    ],
    Some("what-the-kit-does-for-you"),
);

pub(super) const FIRST_LINES: Help = help(
    "`#![no_std]` has to be the very first thing in the sketch",
    "Lines that begin with `#![` speak about the whole program, so nothing but remarks may stand above them.",
    &["Move `#![no_std]` and `#![no_main]` to the top, above every `use` line."],
    Some("first-light"),
);

pub(super) const FOR_A_PC: Help = help(
    "The program is being built as if for a PC",
    "Two lines at the top say that this program runs on a bare chip: `#![no_std]` leaves out the big library that needs an operating system, and `#![no_main]` says that the chip finds the beginning by itself.",
    &["Begin the sketch with `#![no_std]` and `#![no_main]`, each on a line of its own."],
    Some("first-light"),
);

pub(super) const EMPTY: Help = help(
    "The sketch is empty",
    "There is nothing to build yet. Every program has the same few lines around it, and a new sketch brings them.",
    &["Choose New in the File menu: the frame is there, with a place for what runs once and a place for what runs again and again."],
    Some("first-light"),
);

pub(super) const MAIN_NEVER_ENDS: Help = help(
    "`main` never ends on a chip, and its first line says so",
    "There is nothing to go back to when a chip's program is done. So the function it begins with is written `fn main() -> !`, and the `!` means: this never comes back.",
    &[
        "Write `fn main() -> ! {`.",
        "Let it end in a `loop { ... }`, which goes round for good.",
    ],
    Some("first-light"),
);

pub(super) const MAIN_ENDS: Help = help(
    "`main` comes to its end, and on a chip it may not",
    "There is nothing behind a chip's program that it could go back to. `fn main() -> !` promises that it never ends, and here the last line is reached.",
    &[
        "Put what is to happen again and again into a `loop { ... }` at the end of `main`.",
        "If everything is done, an empty `loop {}` lets the chip stay there.",
    ],
    Some("first-light"),
);

pub(super) const NO_BEGINNING: Help = help(
    "The chip does not know where to begin",
    "A chip begins with one function, and `#[entry]` on the line above it says which. In this sketch no function has it.",
    &[
        "Put `#[entry]` on the line above `fn main() -> ! {`.",
        "If there is no `main` yet, New in the File menu gives the frame.",
    ],
    Some("first-light"),
);

pub(super) const OUTSIDE: Help = help(
    "This line stands outside every function",
    "Outside the functions there are only things the chip knows before it starts: `use` lines, constants, functions, structs. What is to be done, step by step, stands inside one.",
    &[
        "Move the line into `main`, between its `{` and its `}`.",
        "If it was meant to be inside, a `}` above it ends `main` too early: count the braces.",
    ],
    Some("functions"),
);

/// The compiler itself fell over. Said by [`crate::explain::of_text`].
pub(crate) const CRASHED: Help = help(
    "The compiler itself stopped in the middle",
    "This is not a mistake it could name: the compiler ran out of room while it worked. What usually does this is a very large array, larger than the whole chip: an ESP32-C3 has 400 kB of memory.",
    &[
        "Look for an array with a very large number in its brackets, such as `[u8; 900_000]`, and make it smaller.",
        "Then press Verify again.",
    ],
    Some("the-memory-map"),
);

// ------------------------------------------------------------------ signs

pub(super) const SEMICOLON: Help = help(
    "A semicolon is missing",
    "In Rust a statement ends with a semicolon, as a sentence ends with a full stop. The compiler read on past the end and met something that cannot follow.",
    &["Put `;` at the end of the line before the mark. The mark is where the compiler noticed, and that is often one line late."],
    Some("when-it-goes-red"),
);

pub(super) const SEMICOLON_NOT_COLON: Help = help(
    "A semicolon ends the line, not a colon",
    "In Rust a statement ends with `;`. The two signs share one key on many keyboards.",
    &["Write `;` where the `:` stands."],
    Some("when-it-goes-red"),
);

pub(super) const DECIMAL_POINT: Help = help(
    "A fraction is written with a point",
    "A comma stands between two separate things in Rust. The places behind the point of a number are written as in English: `3.3`.",
    &["Write `3.3` instead of `3,3`."],
    Some("fractions"),
);

pub(super) const NO_COMMA: Help = help(
    "A number has no comma in it",
    "The comma stands between two values here, so `1,000` is read as the two values 1 and 000.",
    &["Write `1000`. To make a long number easy to read, Rust allows `1_000`."],
    Some("numbers-have-sizes"),
);

pub(super) const VALUE_MISSING: Help = help(
    "A value is missing here",
    "Something stands here that waits for a value: behind a `=`, a `+` or a comma there has to be something to count with.",
    &["Write the value at the mark, or take out the sign before it."],
    Some("when-it-goes-red"),
);

pub(super) const ELSE_ALONE: Help = help(
    "This `else` has lost its `if`",
    "An `else` belongs to the `if` right before it. A `;` between the two, or a brace too many, ends the `if` first, and then nothing is left that the `else` could belong to.",
    &["Write `} else {` on one line, with no `;` before it."],
    Some("choosing-and-repeating"),
);

pub(super) const MATCH_ARROW: Help = help(
    "An arrow stands between a case and what it does",
    "In a `match`, each case is written `value => what to do,` with the arrow `=>`. Nothing else can stand in its place.",
    &[
        "Write `1 => board.led.on(),`.",
        "The last case, `_ => {}`, stands for everything else.",
    ],
    Some("match"),
);

pub(super) const RANGE_OF_A_CASE: Help = help(
    "From one number to another is written `1..=5`",
    "The sign `-` takes one number away from another. A case that is to fit every number from the first to the last has two points and an equals sign between them.",
    &["Write `1..=5 => ...`. It takes the 5 too, and `1..5` stops before it."],
    Some("match"),
);

pub(super) const COMPARED_IN_A_CASE: Help = help(
    "A case says which values fit, as a range",
    "A `match` does the comparing, so a case has no `<` or `>` in front. All numbers below 500 are `..500`, and 500 and everything above it are `500..`.",
    &[
        "Write `..500 => ...` for all that is below 500.",
        "Where the limit is a name, a case can ask: `level if level < limit => ...`.",
    ],
    Some("match"),
);

pub(super) const NO_PLACE_BELOW_ZERO: Help = help(
    "A list has no place below zero",
    "In Python `list[-1]` is the last value. Here the first value has the number 0, the last one has one less than the length, and there is nothing below.",
    &[
        "Write `list[list.len() - 1]`.",
        "Or ask for it: `list.last()` gives `Some`, or `None` when the list is empty.",
    ],
    Some("tuples-and-arrays"),
);

pub(super) const FOR_IN: Help = help(
    "A `for` goes through something: the word `in` is missing",
    "It is written `for`, a name, `in`, and what to go through. The name holds one value after the other.",
    &["Write `for i in 0..10 {`: that is 0, 1, 2 up to 9."],
    Some("choosing-and-repeating"),
);

pub(super) const TWO_COMPARISONS: Help = help(
    "Two comparisons need `&&` between them",
    "`3 < count < 10` is how it is written on paper. Rust compares two things at a time and gives true or false, so the second sign would compare that answer with a number.",
    &["Write `3 < count && count < 10`."],
    Some("choosing-and-repeating"),
);

// ------------------------------------------------------------------ println!

pub(super) const TEXT_FIRST: Help = help(
    "`println!` wants a text first",
    "The first thing in the brackets is the text to write, between quotation marks. A `{}` in it marks the place where a value goes, and the values stand behind it.",
    &["Write `println!(\"{}\", count);`.", "With a word to it: `println!(\"count: {}\", count);`."],
    Some("time-and-printing"),
);

pub(super) const MORE_VALUES: Help = help(
    "There are more values than places for them",
    "Each value behind the text goes where a `{}` stands in the text. Here the text has fewer places than there are values, so one would never be shown.",
    &["Add a `{}` to the text for each value, or take out the value that is too many."],
    Some("time-and-printing"),
);

pub(super) const MORE_PLACES: Help = help(
    "The text has more places than there are values",
    "Each `{}` in the text is filled with one of the values behind it, in order. Here the text has more of them than there are values.",
    &[
        "Put the missing value behind the text: `println!(\"{} and {}\", first, second);`.",
        "Or take out the `{}` that is too many.",
    ],
    Some("time-and-printing"),
);

pub(super) const BRACE_IN_TEXT: Help = help(
    "A brace in a text marks a place for a value",
    "In the text of `println!`, `{` and `}` stand around the place of a value. One that stands alone, or has something strange between, cannot be filled.",
    &[
        "To write a brace itself, double it: `{{` and `}}`.",
        "To show a value, write `{}` and put the value behind the text.",
    ],
    Some("time-and-printing"),
);

pub(super) const FORMAT_MARK: Help = help(
    "This mark behind the colon is not known",
    "Behind the colon in `{:...}` stands how a value is to look. Rust knows a handful of such marks, and this is none of them.",
    &[
        "`{:.2}` shows two places behind the point, `{:5}` fills up to five places, `{:05}` fills up with zeros.",
        "`{:x}` is hexadecimal, `{:b}` binary, and `{:?}` shows a value as a programmer sees it.",
    ],
    Some("time-and-printing"),
);

pub(super) const JOINED_WITH_PLUS: Help = help(
    "`println!` joins with `{}`, not with `+`",
    "The text holds a `{}` for each value, and the values stand behind it, after a comma.",
    &["Write `println!(\"count {}\", count);`."],
    Some("time-and-printing"),
);

pub(super) const PRINTLN_ONLY: Help = help(
    "There is one way out for text here: `println!`",
    "A program on a PC has two places to write to, one for what it says and one for what went wrong. A board has one, the serial port, and `println!` writes to it.",
    &["Write `println!(...)`. What it says stands in the Serial tab."],
    Some("time-and-printing"),
);

pub(super) const VEC_MACRO: Help = help(
    "`vec!` makes a list that grows, and a chip has no room to hand out",
    "`vec!` and `Vec` ask an operating system for more memory as the list grows. A small chip has no one to ask. A list whose length you know is an array, and it needs nothing.",
    &[
        "For a list of a known length, write it without the word: `let list = [1, 2, 3];`.",
        "For one that grows up to a most, use `heapless::Vec<u32, 16>`, where 16 is the most it may hold.",
    ],
    Some("heapless"),
);

// ------------------------------------------------------------------ names

pub(super) const RESERVED: Help = help(
    "This word belongs to Rust itself",
    "`match`, `loop`, `type`, `move` and a few dozen more are words of the language, so nothing else can have them as its name.",
    &["Choose another name, such as `matched` or `kind`, and write it everywhere the old one stood."],
    Some("names-for-values"),
);

pub(super) const DIGIT_FIRST: Help = help(
    "A name cannot begin with a digit",
    "A name begins with a letter or with `_`. After that digits are welcome: Rust takes what begins with a digit for a number.",
    &["Put the digit behind: `light_2` instead of `2nd_light`."],
    Some("names-for-values"),
);

pub(super) const DASH_IN_NAME: Help = help(
    "A name has no dash in it: Rust reads it as minus",
    "`my-count` is `my` minus `count`. The words of a name are joined with `_`.",
    &["Write `my_count`, everywhere the name stands."],
    Some("names-for-values"),
);

pub(super) const SPACE_IN_NAME: Help = help(
    "A name is one word",
    "Where a gap stands, the name ends. The words of a name are joined with `_`.",
    &["Write `my_count`, everywhere the name stands."],
    Some("names-for-values"),
);

pub(super) const SPELLED: Help = help(
    "The name is there, spelled a little differently",
    "There is no thing of this name, and one that looks nearly like it. Rust tells big letters from small ones, and a gap is written `_`.",
    &[
        "Compare the two letter by letter. If the one the compiler found is what you meant, take it.",
        "Names of values are written small, with `_` between the words. Names of types begin with a big letter.",
    ],
    Some("names-for-values"),
);

pub(super) const COLONS_NOT_DOT: Help = help(
    "Two colons, not a dot, between a type and its word",
    "`Board` is a type, the plan of a thing. What the type itself can do is asked with `::`, as in `Board::start()`. A dot comes after a thing that is already made, as in `board.led`.",
    &["Write `::` after a name that begins with a big letter."],
    Some("methods"),
);

pub(super) const MACRO_MARK: Help = help(
    "`println!` is a macro, and its `!` belongs to the name",
    "A few words of Rust write code for you while the program is built. They are called macros, and each carries a `!` so that you see it.",
    &["Write `println!(\"hello\");`."],
    Some("time-and-printing"),
);

pub(super) const ANY_MACRO_MARK: Help = help(
    "This is a macro, and its `!` belongs to the name",
    "A few words of Rust write code for you while the program is built. They are called macros, and each carries a `!` so that you see it.",
    &["Put a `!` between the word and its bracket."],
    Some("time-and-printing"),
);

pub(super) const UNKNOWN_CRATE: Help = help(
    "Liyab does not know this crate",
    "The sketch names a crate that is not on Liyab's shelf, so it is not part of the program. On a PC you would add it to a file by hand; here the crates that work on a chip are ready to use.",
    &[
        "Look in the Libraries list: under Crates stands what a sketch may name, and under Liyab libraries the parts that need no crate at all.",
        "Check the spelling: a crate is written small, with `_` between its words.",
    ],
    Some("the-libraries-list"),
);

pub(super) const NOT_BROUGHT_IN: Help = help(
    "The sketch has not brought this in",
    "The word exists, in a part of a crate that the sketch has not named yet. A `use` line at the top brings it in, and from then on the short name is enough.",
    &["Put the `use` line the compiler proposes at the top of the sketch."],
    Some("one-line-at-the-top"),
);

pub(super) const SEVERAL_HOMES: Help = help(
    "The sketch has not brought this in, and there are several of them",
    "The word exists in more than one crate or part of a crate, and each means a thing of its own. A `use` line at the top says which of them this sketch wants.",
    &[
        "The compiler lists the places under the error. Choose the one that belongs to your chip.",
        "The example the line comes from has the right `use` line at its top.",
    ],
    Some("one-line-at-the-top"),
);

pub(super) const OTHER_SCOPE: Help = help(
    "This name ended at a closing brace",
    "A name lives from its `let` to the closing brace of the block it was made in. Here it is used after that brace, where it no longer exists.",
    &[
        "Make it further out: put the `let` line above the block, and give it its value inside.",
        "Or move the line that uses it into the block.",
    ],
    Some("shadowing-and-scope"),
);

pub(super) const LET: Help = help(
    "A new name begins with `let`",
    "Rust wants to know where a name begins, so that a slip in spelling does not quietly make a second one. The first time it is `let count = 5;`, later `count = 6;` is enough.",
    &[
        "Put `let` before it. If the value changes later, write `let mut count = 5;`.",
        "To keep it from one round to the next, make it above the `loop`, not inside it.",
    ],
    Some("names-for-values"),
);

/// Its title is made with the names: "`tone` is asked of `buzzer`, not of `board`".
pub(super) const WORD_OF_ANOTHER: Help = help(
    "This word belongs to another part",
    "Each part has its own words, and only that part understands them. The Libraries list shows on every card what a part can do.",
    &["Ask the part that has the word: `buzzer.tone(440, 200);`."],
    Some("methods"),
);

pub(super) const MARK_MISSING: Help = help(
    "A quotation mark is missing",
    "A text begins and ends with `\"`. Where one of the two is missing, Rust takes the text for code and the code for text, from there to the next mark. So it stumbles over a word further on.",
    &["Look for the line that has only one mark, and put in the other one."],
    Some("text-on-a-chip"),
);

pub(super) const LETTER_IN_NUMBER: Help = help(
    "A letter stands where a digit belongs",
    "The letter `O` and the digit `0` look almost alike. Rust reads letters behind a number as the name of a type, and no type is called so.",
    &["Write the number with digits alone: `500`."],
    Some("numbers-have-sizes"),
);

pub(super) const NO_QUESTION_MARK: Help = help(
    "This line looks at both cases itself, so it needs no `?`",
    "`?` hands a failure on to whoever called the function, and nobody called `main`. A `match`, an `if let` and a `let ... else` deal with the missing value right where they stand.",
    &["Take the `?` out."],
    Some("option"),
);

pub(super) const GIVEN_BUT_NOT_MADE: Help = help(
    "This name gets a value further down, but was never made",
    "A name begins with `let`. In this sketch it is asked for and given a new value, and no line makes it. It has to be there before the first round, and it has to keep what it holds from one round to the next.",
    &["Make it once, above the `loop`: `let mut was_on = false;`. The word `mut` says that it will change."],
    Some("names-for-values"),
);

pub(super) const LOOP_IS_ONE_WORD: Help = help(
    "Inside `main`, `loop` is one word and no function",
    "Arduino calls a function named `loop` over and over. Rust has the word `loop` for that: what stands between its braces is done again and again, right where it stands.",
    &["Write `loop {`."],
    Some("choosing-and-repeating"),
);

pub(super) const BRACE_OPENS: Help = help(
    "The brace that opens this block is missing",
    "What belongs together stands between `{` and `}`. The one that closes is there, further down. Because nothing opened it, the compiler only sees one too many.",
    &["Write `{` at the end of the line that begins the block."],
    Some("choosing-and-repeating"),
);

pub(super) const LET_BEFORE_COUNTING: Help = help(
    "This name has no value yet that could change",
    "The line takes the old value and makes a new one of it. Nothing in the sketch gave the name its first value, so there is no old one to begin from.",
    &[
        "Make it once, above the `loop`: `let mut count = 0;`. The word `mut` says that it will change.",
        "Inside the `loop` it would begin at 0 again in each round.",
    ],
    Some("names-for-values"),
);

pub(super) const BOARD_MISSING: Help = help(
    "The board has not been started yet",
    "`board` is a name this sketch has to make itself. `Board::start()` sets the chip up and hands you the board: its light, its button and its pins.",
    &["Write `let mut board = Board::start();` as the first line of `main`, above the `loop`."],
    Some("the-board"),
);

pub(super) const BOARD_WITHOUT_A_NAME: Help = help(
    "The board was started, but has no name yet",
    "`Board::start()` sets the chip up and hands you the board. Nothing keeps it here, so later lines have no word by which to ask it for its light, its button or its pins.",
    &["Give it one where it is started: `let mut board = Board::start();`."],
    Some("the-board"),
);

pub(super) const LIGHT_ON_THE_BOARD: Help = help(
    "The light belongs to the board: `board.led`",
    "The light and the button that sit on the board are parts of it, and are asked for through it. By themselves they have no name in this sketch.",
    &[
        "Write `board.led.toggle();`.",
        "A light of your own on a pin gets its name where you make it: `let mut lamp = Light::at(board.pin(5));`.",
    ],
    Some("the-light"),
);

pub(super) const BUTTON_ON_THE_BOARD: Help = help(
    "The button belongs to the board: `board.button`",
    "The light and the button that sit on the board are parts of it, and are asked for through it. By themselves they have no name in this sketch.",
    &[
        "Write `board.button.is_pressed()`.",
        "A button of your own gets its name where you make it: `let mut button = Button::at(board.pin(5));`.",
    ],
    Some("the-button"),
);

pub(super) const NO_NAME: Help = help(
    "This name has not been made anywhere",
    "Rust knows a name only after the line that makes it, and nothing in the sketch makes this one. A slip in spelling looks the same: to Rust, `count` and `conut` have nothing to do with each other.",
    &[
        "Check the spelling, letter by letter. The editor offers the names it knows as you type.",
        "If it is new, make it first: `let count = 5;`.",
    ],
    Some("names-for-values"),
);

pub(super) const NO_FUNCTION: Help = help(
    "There is no function with this name",
    "Neither this sketch nor the Liyab libraries have a function called so. When a line is copied from an example, the function it calls has to come along.",
    &[
        "Check the spelling. The editor offers the words it knows as you type.",
        "If it stands in the example you copied from, copy the lines from its `fn` to its closing brace too.",
        "To write it yourself: `fn blink() { ... }`, below `main`.",
    ],
    Some("functions"),
);

pub(super) const NOT_A_FUNCTION: Help = help(
    "This is no function, so it has no brackets behind it",
    "Round brackets behind a name mean: do this. What stands here is a value.",
    &["Take the brackets away, or put a sign between: `2 * (a + b)`."],
    Some("functions"),
);

pub(super) const MADE_WITH_NEW: Help = help(
    "A part is made with `new`",
    "`Servo` is the name of a kind of thing. To make one of it, ask the kind itself: `Servo::new(...)`, with the pin it hangs on in the brackets.",
    &[
        "Write `let mut servo = Servo::new(board.pin(5));`.",
        "The Libraries list shows for each part how it is made.",
    ],
    Some("a-sensor-in-three-lines"),
);

pub(super) const STD_WAIT: Help = help(
    "Waiting is called `wait_ms` here",
    "`std::thread::sleep` asks an operating system to wake the program again. A chip has none, so the Liyab libraries count the time themselves.",
    &[
        "`wait_ms(500);` waits half a second.",
        "To do something now and then without standing still, use `Every::ms(500)` and ask `is_due()`.",
    ],
    Some("every-so-often"),
);

pub(super) const STD_CLOCK: Help = help(
    "The time since the start is called `milsec()` here",
    "`std::time::Instant` reads the clock of an operating system. A chip counts from the moment it started, and `milsec()` says how many milliseconds have passed since then.",
    &[
        "`let before = milsec();`, and later `milsec() - before` is how long it took.",
        "`microsec()` counts in millionths of a second.",
    ],
    Some("time-and-printing"),
);

pub(super) const FROM_CORE: Help = help(
    "This part of the big library is in `core` too",
    "`std` needs an operating system, and a chip has none. What needs no system, such as numbers, texts and spans of time, stands in the small library `core` under the same name.",
    &["Write `core` where `std` stands."],
    Some("text-on-a-chip"),
);

pub(super) const BROUGHT_IN_ALREADY: Help = help(
    "The first line has brought this in already",
    "`use liyab::prelude::*;` brings in every part of the Liyab libraries at once, so none of them needs a line of its own.",
    &["Take this line out."],
    Some("one-line-at-the-top"),
);

pub(super) const DOT_NOT_COLONS: Help = help(
    "A dot, not two colons, behind a thing that is made",
    "What a thing can do is asked with a dot, once the thing is made. The two colons belong to a type, the plan of a thing, whose name begins with a big letter: `Servo::new(...)`.",
    &["Write a dot behind the name: `servo.turn_to(90, 500);`."],
    Some("methods"),
);

/// Its title is made with the two names: "`Servo` is the plan, `servo` is the thing made from it".
pub(super) const TYPE_NOT_THING: Help = help(
    "This is the plan of a thing, not the thing itself",
    "A name with a big letter is a type, the plan of a thing. What the sketch works with is the thing that was made from it, and that has the name behind the `let`.",
    &["Write the name from the `let` line here."],
    Some("methods"),
);

pub(super) const MADE_BELOW: Help = help(
    "This name is made further down",
    "Rust reads a function from top to bottom, as you do. A name begins at its `let`, and above that line it does not exist yet.",
    &[
        "Move the `let` line above this one.",
        "What is to be used in every round is made above the `loop`.",
    ],
    Some("names-for-values"),
);

pub(super) const OTHER_FUNCTION: Help = help(
    "This name belongs to another function",
    "What a function makes with `let` is its own, and ends with it. Another function sees only what it is handed, and the constants that stand outside.",
    &[
        "Hand it over: `fn blink(lamp: &mut Light) {`, called with `blink(&mut board.led);`.",
        "For a number that never changes, a `const` above all functions is seen by each of them.",
    ],
    Some("functions"),
);

pub(super) const SELF_NEEDED: Help = help(
    "Inside a function of a struct, its parts are asked through `self`",
    "A function in an `impl` block gets the thing it works on as `self`. What belongs to that thing is named with `self.` in front of it.",
    &[
        "Write `self.count` for a part of the struct, and `self.step()` for another of its functions.",
        "The function needs `&self` in its brackets, or `&mut self` when it changes something.",
    ],
    Some("methods"),
);

/// Its title is made with the name: "`servo` has not been made yet".
pub(super) const NOT_MADE_YET: Help = help(
    "This has not been made yet",
    "Each thing that hangs on the board is made once, above the `loop`, and gets a name there. After that the name is all you need. In this sketch nothing of this name is made.",
    &["Make it above the `loop`. Its card in the Libraries list shows the line."],
    Some("pins-by-number"),
);

/// Its title is made with the name: "In this sketch it is called `relay_pin`".
pub(super) const CALLED_HERE: Help = help(
    "In this sketch it has another name",
    "A thing is asked for by the name it was given behind its `let`, and by no other. This sketch makes one like it, under a name that is written differently.",
    &["Use the name from the `let` line."],
    Some("names-for-values"),
);

/// Its title is made with the name: "The board is called `b` in this sketch".
pub(super) const BOARD_NAME: Help = help(
    "The board has another name in this sketch",
    "The board is asked for by the name it got behind its `let`. In this sketch that is not `board`.",
    &["Write the name from the `let` line."],
    Some("the-board"),
);

/// Its title is made with the word: "`toggle` is asked of a thing: `board.led.toggle()`".
pub(super) const ASKED_OF_A_THING: Help = help(
    "This word is asked of a thing: a light, a pin, a sensor",
    "Some words stand alone, such as `wait_ms(500)`. This one belongs to something: Rust has to know which light, which pin or which sensor is meant.",
    &["Write the name of the thing and a dot before it."],
    Some("methods"),
);

/// Its title is made with the two names: "`Led` is called `Light` here".
pub(super) const OTHER_NAME_HERE: Help = help(
    "In the Liyab libraries this has another name",
    "Each part has one name here, the one on its card in the Libraries list, and it is the same for every board.",
    &["Look for the part in the Libraries list: its card shows the name and the lines."],
    Some("the-libraries-list"),
);

pub(super) const STRUCT_IN_BRACES: Help = help(
    "A struct is made with braces, not round brackets",
    "Each part of a struct gets its value by name, so that nobody has to remember their order.",
    &["Write `Spot { x: 1, y: 2 }`, with a value for every part."],
    Some("structs"),
);

/// Its title is made with the two names: "A case is named with its enum: `State::On`".
pub(super) const CASE_OF_ENUM: Help = help(
    "A case is named together with its enum",
    "The cases of an `enum` do not stand alone, because two enums may each have a case of the same name. The name of the enum goes in front, with two colons.",
    &["Write `State::On`, with the name of your enum."],
    Some("enums"),
);

// ------------------------------------------------------------------ crates and versions

pub(super) const CHIP_WORD: Help = help(
    "This word belongs to the chip's own crate",
    "The sketch uses the Liyab libraries, and this word comes from the crate underneath them, which speaks to the chip itself. Both start the chip in their own way, so lines of the one rarely fit into a sketch of the other.",
    &[
        "Look in the Libraries list for the part that does the same.",
        "To work with the chip's own crate, begin from one of its sketches in the Examples list.",
    ],
    Some("what-the-kit-does-for-you"),
);

pub(super) const OTHER_CHIP: Help = help(
    "This sketch is written for another chip",
    "It names the crate of one family of chips, and the board chosen at the top is of another. A crate for one chip does not work on the other.",
    &[
        "If the wrong board is chosen at the top, choose yours.",
        "If the board is right, look in the Examples list for a sketch that does the same on it.",
        "With the Liyab libraries, one sketch runs on every board Liyab builds for.",
    ],
    Some("one-sketch-two-boards"),
);

pub(super) const OTHER_HAL: Help = help(
    "This sketch is written with another set of crates",
    "For most chips there is more than one crate that speaks to them, and their words differ. The one this sketch names is not the one Liyab builds with.",
    &[
        "Look in the Examples list for a sketch that does the same: it builds as it is.",
        "With the Liyab libraries it is often a few lines. A new sketch from the File menu has the frame.",
    ],
    Some("what-liyab-is"),
);

pub(super) const OLD_ESP_HAL: Help = help(
    "This line comes from an older `esp_hal`",
    "The chip's crate has changed much from one version to the next, and most pages on the web show an older one. What this line names has moved or is gone.",
    &[
        "The chip is started with one line now: `let peripherals = esp_hal::init(esp_hal::Config::default());`.",
        "The Examples list has sketches that build with the version Liyab uses.",
    ],
    Some("your-first-light"),
);

/// Its title is made with the two names: "`esp_wifi` is called `esp_radio` now".
pub(super) const RENAMED_CRATE: Help = help(
    "This crate has another name now",
    "The crate got a new name, and with it many of its words changed. Sketches on the web mostly show the old one.",
    &["Begin from one of the sketches in the Examples list: they build with the crates Liyab uses."],
    Some("joining-wifi"),
);

pub(super) const PANIC_SETTLED: Help = help(
    "What happens on a stop is settled already",
    "A crate such as `panic_halt` says what the chip does when the program has to stop. The Liyab libraries bring their own answer: the chip prints the reason to the Serial tab and stays there. A second answer has no place beside it.",
    &["Take the line out."],
    Some("panic"),
);

pub(super) const NO_MAP: Help = help(
    "A map that grows needs memory a chip does not have",
    "`HashMap` asks an operating system for more memory as it fills up. The crate `heapless` has maps with a fixed room instead: you say how many pairs there are at most.",
    &[
        "Write `use heapless::LinearMap;` at the top, and `let mut ages: LinearMap<&str, u32, 8> = LinearMap::new();` for up to 8 pairs.",
        "For a few fixed pairs, an array of tuples or a `match` is enough.",
    ],
    Some("heapless"),
);

pub(super) const STOP_ON_AN_ESP32: Help = help(
    "On an ESP32 this is done by `esp_backtrace`",
    "When the program has to stop, a crate decides what happens then. `panic_halt` is for other chips. On an ESP32 it is `esp_backtrace`: it prints the reason and the place to the Serial tab.",
    &["Write `use esp_backtrace as _;`."],
    Some("panic"),
);

pub(super) const OTHER_VERSION: Help = help(
    "This version of the crate has no such name",
    "What the line names has moved, or is gone, in the version Liyab uses. Most pages on the web show an older one.",
    &["The Examples list has sketches that build with the version Liyab uses."],
    Some("the-rp2040-without-the-kit"),
);

pub(super) const NOT_IN_THE_LIBRARIES: Help = help(
    "The Liyab libraries have no part of this name",
    "What they have stands in the Libraries list, each with its name and its lines.",
    &[
        "Look for it there by what it does: the list finds `temperature` and `display` too.",
        "`use liyab::prelude::*;` brings all of them in, so no part needs a line of its own.",
    ],
    Some("the-libraries-list"),
);

// ------------------------------------------------------------------ functions

pub(super) const NEEDS_TYPE: Help = help(
    "Each value a function takes needs its type",
    "The line of a function is a promise to everybody who calls it, so it says what kind of value goes in: the name, a colon, the type.",
    &[
        "Write `fn add(a: u32, b: u32) -> u32 {`.",
        "`u32` is a whole number from zero up, `i32` one that may be below zero, `f32` one with a fraction, `bool` true or false.",
    ],
    Some("functions"),
);

pub(super) const NEEDS_BRACKETS: Help = help(
    "A function has round brackets behind its name",
    "The brackets hold what the function takes. A function that takes nothing has them too, with nothing between.",
    &["Write `fn blink() {`."],
    Some("functions"),
);

pub(super) const LEND: Help = help(
    "The function wants this lent, not given away",
    "An `&` in the function's own line means: I only borrow this, and you keep it. `&mut` means: I borrow it and change it. The line that calls it has to say the same.",
    &["Write `&mut board.led` where the function says `&mut Light`, and `&count` where it says `&u32`."],
    Some("lending-the-light"),
);

pub(super) const NO_RETURN_TYPE: Help = help(
    "This function hands something back and does not say what",
    "What a function hands back stands in its first line, behind an arrow. Without the arrow it hands back nothing, and then its last line may not be a value.",
    &[
        "Write `fn add(a: u32, b: u32) -> u32 {`.",
        "If it is not meant to hand anything back, end the last line with `;`.",
    ],
    Some("functions"),
);

pub(super) const LAST_SEMICOLON: Help = help(
    "The last line ends in `;`, so nothing is handed back",
    "A function hands back the value of its last line, when that line has no `;`. With the `;` it is a step like any other and its value is dropped.",
    &[
        "Take the `;` off the last line.",
        "Or write `return sum;`, which does the same and is easier to see.",
    ],
    Some("functions"),
);

pub(super) const NOTHING_HANDED_BACK: Help = help(
    "This function promised a value and hands none back",
    "The arrow in its first line says what it gives. A function gives the value of its last line, when that line has no `;`, or what stands behind `return`.",
    &[
        "Let the last line be the value itself, without a `;`.",
        "If it is not meant to give anything, take out the `->` and the type behind it.",
    ],
    Some("functions"),
);

// ------------------------------------------------------------------ numbers and kinds

pub(super) const NUMBER_IN_QUOTES: Help = help(
    "A number stands without quotation marks",
    "What stands between quotation marks is a text, even if it is made of digits. To count with it, it has to be a number.",
    &["Write `wait_ms(500);`, not `wait_ms(\"500\");`."],
    Some("numbers-have-sizes"),
);

pub(super) const WHOLE_WANTED: Help = help(
    "A whole number is wanted here, and this one has a fraction",
    "`wait_ms` and most of what counts on a chip take whole numbers. Rust does not cut the rest off without being told.",
    &[
        "Count in a smaller unit: half a second is `wait_ms(500)`.",
        "To cut the fraction off on purpose: `value as u32`.",
    ],
    Some("fractions"),
);

pub(super) const SHARE_IS_WHOLE: Help = help(
    "How much is a whole number here, from 0 to 100",
    "Some libraries count from 0.0 to 1.0. Here all of it is 100 and half of it is 50, because a chip counts fastest in whole numbers.",
    &[
        "Write half as `50`.",
        "For finer steps, a pin made with `board.pwm` has `kilo`, from 0 to 1000.",
    ],
    Some("part-of-the-time"),
);

pub(super) const LETTER_THAT_CAME: Help = help(
    "What comes over a wire is a number, if anything came",
    "Each letter travels as its number: `b'A'` is the one of the letter A. And when nothing has come yet there is no number, so it is wrapped in `Some`.",
    &[
        "Compare it with `Some(b'A')`.",
        "For a whole line there is `heard()`, which gives it as text.",
    ],
    Some("a-part-that-talks"),
);

pub(super) const BYTES_WANTED: Help = help(
    "`write` sends bytes, and this is a text",
    "Bytes are plain numbers from 0 to 255, as the data sheet of a part gives them. For a text there is `print`, and `println` ends the line as well.",
    &[
        "Write `module.print(\"AT\");`.",
        "A `b` before a text makes bytes of it: `b\"AT\"`.",
    ],
    Some("a-part-that-talks"),
);

pub(super) const PORT_TAKES_ONE: Help = help(
    "A serial port takes one thing at a time",
    "`print` and `println` of a port send what they are given, and fill no braces. `write!` fills the braces of a text and sends the result.",
    &[
        "Write `write!(module, \"count {}\\r\\n\", count);`.",
        "`\\r\\n` ends the line, as most modules want it.",
        "Or send the pieces one after the other: `module.print(\"count \");` and `module.println(count);`.",
    ],
    Some("a-part-that-talks"),
);

pub(super) const NO_MARK_BEHIND_DOT: Help = help(
    "No `!` stands behind a word that is asked with a dot",
    "The `!` belongs to a few words that stand alone, such as `println!`. What a thing can do is asked with a dot and brackets, and needs no mark.",
    &["Take the `!` out: `board.led.toggle();`."],
    Some("methods"),
);

pub(super) const MOTOR_HAS_NO_ANGLE: Help = help(
    "A DC motor knows how fast, and not how far",
    "It turns until it is told to stop. Nothing in it says where it stands. A servo turns to an angle, and a stepper by so many degrees.",
    &[
        "Let it run for a while: `motor.speed(60);`, `wait_ms(500);` and `motor.stop();`.",
        "For an angle take a servo or a stepper.",
    ],
    Some("a-dc-motor"),
);

pub(super) const FRACTION_WANTED: Help = help(
    "A number with a fraction is wanted here",
    "`5` is a whole number and `5.0` is one with a fraction. To Rust they are two types, and it does not turn one into the other by itself.",
    &[
        "Write `5.0` for a number in the program.",
        "For a whole number that has a name: `count as f32`.",
    ],
    Some("fractions"),
);

pub(super) const TWO_SIZES: Help = help(
    "Two whole numbers of different kinds",
    "Rust has whole numbers of several sizes, with and without a minus sign, and does not mix them by itself: `u8` goes to 255, `u32` to four billion, `i32` goes below zero too.",
    &[
        "Give both the same type where they are made, if you can.",
        "Or turn one into the other at this place: `value as u32`. What does not fit is cut off without a word, so be sure that it fits.",
    ],
    Some("numbers-have-sizes"),
);

pub(super) const MIXED: Help = help(
    "A number with a fraction and a whole number do not mix",
    "`3.3` and `2` are two types to Rust, and a sum wants both sides to be the same. It does not turn one into the other by itself.",
    &[
        "Write the whole number with a point: `3.3 * 2.0`.",
        "For one that has a name: `3.3 * count as f32`.",
    ],
    Some("fractions"),
);

pub(super) const NOT_TRUE_OR_FALSE: Help = help(
    "A number is not true or false in Rust",
    "C and Python take 0 for false and everything else for true. Rust wants the question written out, so that nobody has to guess what was meant.",
    &[
        "Write `if count != 0 {`, or whatever you want to know about it: `if count > 3 {`.",
        "What is already true or false needs no comparison: `if board.button.is_pressed() {`.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const ONE_EQUALS: Help = help(
    "One `=` gives a value, two compare",
    "`count = 5` puts 5 into `count`. The question whether it is 5 has two signs: `count == 5`.",
    &["Write `==` in the `if` line."],
    Some("choosing-and-repeating"),
);

pub(super) const TWO_KINDS: Help = help(
    "Each branch has to give the same kind of value",
    "A `match`, and an `if` with an `else`, can hand a value on. Then all of their branches have to hand on the same kind, because the name in front has only one type.",
    &[
        "Make them alike: all numbers, or all texts.",
        "If nothing is to be handed on, end each branch with `;` and write them in braces.",
    ],
    Some("match"),
);

pub(super) const TEXT_WANTED: Help = help(
    "A text is wanted here, and this is a number",
    "A text stands between quotation marks. A number is not turned into one by itself: `println!` does it, and everything else wants to be told.",
    &[
        "For a text that never changes, write it with marks: `\"5\"`.",
        "For a number on a display, build the text first: `let mut line = heapless::String::<32>::new();`, then `write!(line, \"{}\", count).ok();`.",
    ],
    Some("text-on-a-chip"),
);

pub(super) const NO_MINUS: Help = help(
    "This type has no numbers below zero",
    "The `u` in `u32` stands for unsigned: from zero up. A number that can go below zero has an `i` type, such as `i32`.",
    &["Write `let offset: i32 = -5;`."],
    Some("numbers-have-sizes"),
);

pub(super) const TRUTH_CAST: Help = help(
    "A number does not become true or false with `as`",
    "`as` turns one kind of number into another. For true or false Rust wants a question that can be answered with yes or no.",
    &["Write `count != 0`."],
    Some("converting"),
);

pub(super) const TRUTH_COUNTED: Help = help(
    "True or false is not a number in Rust",
    "C and Python count true as 1 and false as 0. Rust keeps the two apart, and turns one into the other only when it is told to.",
    &["Write `on as u32`: 1 for true, 0 for false."],
    Some("converting"),
);

pub(super) const WHICH_TYPE_PARSED: Help = help(
    "Rust cannot tell what the text should become",
    "`parse` can make many kinds of numbers out of a text, and nothing here says which one you want.",
    &[
        "Say the type behind the name: `let count: i32 = \"42\".parse().unwrap();`.",
        "`unwrap` stops the chip when the text is no number. `.unwrap_or(0)` goes on with 0 instead.",
    ],
    Some("converting"),
);

pub(super) const NO_VALUE_YET: Help = help(
    "This name has no value yet",
    "`let count: u32;` makes the name and leaves it empty. Rust does not read an empty place: in C you would get whatever lay there before.",
    &["Give it its first value where it is made: `let count: u32 = 0;`."],
    Some("names-for-values"),
);

pub(super) const NUMBER_WANTED: Help = help(
    "A number is wanted here, and this is a text",
    "What stands between quotation marks is a text, and Rust does not read a number out of it by itself.",
    &[
        "Write the number without quotation marks.",
        "A text that comes in while the program runs becomes a number with `parse`: `word.parse::<i32>().unwrap_or(0)`.",
    ],
    Some("converting"),
);

pub(super) const TRUTH_WANTED: Help = help(
    "True or false is wanted here, and this is something else",
    "An `if` and a `while` ask a question that is answered with yes or no. What stands here is a thing or a text, and that is neither.",
    &["Ask it something: `if board.button.is_pressed() {`, `if count > 3 {`."],
    Some("choosing-and-repeating"),
);

pub(super) const LETTER_AS_NUMBER: Help = help(
    "A letter as a number is written `b'a'`",
    "Each plain letter has a number, the one that goes over a wire. `'a'` is the letter, `b'a'` is its number, a `u8`.",
    &["Put a `b` before the first mark: `b'a'`."],
    Some("text-on-a-chip"),
);

pub(super) const ITSELF_WANTED: Help = help(
    "This wants the value itself, and `&` only lends it",
    "An `&` means: have a look at it, and leave it where it is. A plain number is handed over as it is.",
    &["Take the `&` out: `wait_ms(pause);`."],
    Some("lending-the-light"),
);

pub(super) const IF_GIVES: Help = help(
    "An `if` that gives a value needs an `else`",
    "When the question is answered with no, there would be no value for the name in front.",
    &["Write both: `let pause = if fast { 100 } else { 500 };`."],
    Some("choosing-and-repeating"),
);

pub(super) const NEEDS_ITS_KIND: Help = help(
    "Rust cannot tell what kind of value goes in here",
    "The type of a name comes from its first value. An empty list or a `None` says nothing about what it will hold later.",
    &["Say it behind the name: `let mut found: Option<u32> = None;`."],
    Some("names-for-values"),
);

pub(super) const DIVIDE_BY_ZERO: Help = help(
    "This divides by zero",
    "There is no number that this gives. The compiler sees it here already. With a number that is only known when the chip runs, the program would stop at this line.",
    &["Look at the number behind the `/`. If it can become zero, ask first: `if parts != 0 { ... }`."],
    Some("panic"),
);

pub(super) const SUM_TOO_BIG: Help = help(
    "The result does not fit into this type",
    "Every number type has an end: a `u8` goes to 255, a `u32` to about four billion, and no `u` type goes below zero. The result of this line lies beyond it.",
    &[
        "Make the numbers bigger before counting with them: `small as u32 * 200`.",
        "For a result below zero take an `i` type: `let left: i32 = 3 - 5;`.",
    ],
    Some("integer-overflow"),
);

pub(super) const NO_MINUS_NEEDED: Help = help(
    "This number is never below zero, so it needs no `abs`",
    "The `u` in `u32` stands for unsigned: always zero or more. A difference that should go below zero goes round to a huge number instead, and `abs` could not undo that.",
    &["For the distance between two of them: `one.abs_diff(two)`."],
    Some("numbers-have-sizes"),
);

pub(super) const ONLY_NUMBERS: Help = help(
    "`as` turns numbers into other numbers, and nothing else",
    "It works between `u8`, `u32`, `i32`, `f32` and their like. A text, an `Option` or a part of the board has to be asked for its number.",
    &["For a text: `word.parse::<i32>()`. For an `Option`: `.unwrap_or(0)`. For a measured value: `.whole()`."],
    Some("converting"),
);

// ------------------------------------------------------------------ lists and texts

pub(super) const INDEX_USIZE: Help = help(
    "A place in a list is counted with `usize`",
    "`usize` is the type of a number that counts places. A `u32` is not turned into one by itself, though it looks the same.",
    &["Write `pauses[which as usize]`, or make the name a `usize` from the start: `let mut which: usize = 0;`."],
    Some("tuples-and-arrays"),
);

pub(super) const LETTER_OF_TEXT: Help = help(
    "The letters of a text are not reached with [ ]",
    "A letter can take one to four bytes, so the place of the third letter is not known without reading the text from its beginning.",
    &[
        "`word.chars().nth(0)` gives the first letter, inside an `Option`.",
        "When the text has plain letters only, `word.as_bytes()[0]` gives the byte.",
    ],
    Some("text-on-a-chip"),
);

pub(super) const ARRAY_SIZE: Help = help(
    "The length of an array must be known before the program runs",
    "An array gets its room when the program is built, so its length has to be a constant. A name made with `let` gets its value only when the chip runs.",
    &[
        "Write `const SIZE: usize = 3;` instead of the `let`, and `[0; SIZE]`.",
        "For a list that grows up to a most, use `heapless::Vec`.",
    ],
    Some("tuples-and-arrays"),
);

pub(super) const LIST_NOT_SHOWN: Help = help(
    "A list is shown with `{:?}`",
    "`{}` is for single values. A list, a slice or a pair of values is shown with `{:?}`, which writes all of it.",
    &["Write `println!(\"{:?}\", list);`."],
    Some("tuples-and-arrays"),
);

pub(super) const NOT_A_RANGE: Help = help(
    "`for` goes through a row of values, and this is one number",
    "`for i in 10` would have nothing to go through. `0..10` is the row 0, 1, 2 up to 9.",
    &["Write `for i in 0..10 {`. With `0..=10` the 10 comes too."],
    Some("choosing-and-repeating"),
);

pub(super) const LIST_OF_ONE_KIND: Help = help(
    "All values in a list are of one kind",
    "An array is a row of equal places, so each of them holds the same type. The first value says which one.",
    &[
        "Make them all numbers, or all texts.",
        "For values of different kinds that belong together, make a `struct` with a name for each.",
    ],
    Some("tuples-and-arrays"),
);

pub(super) const OTHER_LENGTH: Help = help(
    "The number of values is another than the type says",
    "The length of an array is a part of its type: `[u32; 3]` has three values, no more and no less. The same holds for the values of a pair.",
    &["Count the values, and write that number into the type: `[u32; 4]`."],
    Some("tuples-and-arrays"),
);

pub(super) const ARRAY_STAYS: Help = help(
    "An array keeps its length: nothing is added to it",
    "An array has its room from the start, and no more is given out while the program runs. A list that grows up to a most comes from the crate `heapless`.",
    &[
        "Make one with room for 16 numbers: `let mut list: heapless::Vec<u32, 16> = heapless::Vec::new();`.",
        "Then `list.push(5).ok();` adds to it. When it is full, `push` gives the value back.",
    ],
    Some("heapless"),
);

pub(super) const FROM_ZERO: Help = help(
    "The first value of a pair has the number 0",
    "The values of a tuple are counted from zero: `.0` is the first, `.1` the second. So a pair has no `.2`.",
    &["Take one less than the place you count: the second value is `.1`."],
    Some("tuples-and-arrays"),
);

pub(super) const WHOLE_STEPS: Help = help(
    "`for` counts in whole numbers only",
    "A row such as `0..10` goes from one whole number to the next. Between 0.0 and 1.0 there is no next one.",
    &["Count whole steps and work the fraction out: `for step in 0..10 { let share = step as f32 / 10.0; }`."],
    Some("choosing-and-repeating"),
);

pub(super) const TWO_MARKS: Help = help(
    "A text has double quotation marks, one letter has single ones",
    "`\"a\"` is a text that happens to have one letter, `'a'` is the letter itself. To Rust they are two types.",
    &["Write `\"on\"` for a text and `'a'` for one letter."],
    Some("text-on-a-chip"),
);

pub(super) const TEXT_FOR_GOOD: Help = help(
    "A text that stands in the program is a `&'static str`",
    "An `&` says that the text is only lent, and Rust wants to know for how long. A text between quotation marks stays there as long as the program does, and `'static` says just that.",
    &["Write `fn name() -> &'static str {`, and the same in a `struct`: `name: &'static str,`."],
    Some("text-on-a-chip"),
);

pub(super) const OTHER_WORD: Help = help(
    "Rust has another word for this",
    "It can do what you want, under a name of its own.",
    &["For the length of a text or a list: `word.len()`."],
    Some("text-on-a-chip"),
);

// ------------------------------------------------------------------ Option, struct, enum

pub(super) const SOME_WANTED: Help = help(
    "This wants a `Some( )` around it",
    "An `Option` is either `Some(value)` or `None`. A value on its own is neither, so it has to be wrapped.",
    &["Write `Some(5)`. Where there is nothing, write `None`."],
    Some("option"),
);

pub(super) const OPTION_NOT_SHOWN: Help = help(
    "There may be no value here, so `{}` cannot show it",
    "This is an `Option`: `Some(value)` or `None`. `{}` shows only what is surely there.",
    &[
        "For a quick look, `{:?}` shows `Some(21)` or `None`.",
        "To show the value itself: `if let Some(value) = reading { println!(\"{}\", value); }`.",
    ],
    Some("option"),
);

pub(super) const NOTHING_TO_UNWRAP: Help = help(
    "There is nothing to unwrap: this is the value itself",
    "`unwrap` takes a value out of an `Option` or a `Result`. Here it is not in one, so it can be used as it is.",
    &["Take `.unwrap()` out."],
    Some("option"),
);

pub(super) const NO_DISPLAY: Help = help(
    "Rust does not know how to show this struct",
    "`{}` is for values that have one obvious look, such as numbers and texts. How your own struct should look, only you know. For a quick look there is `{:?}`, once the struct has the line for it.",
    &[
        "Put `#[derive(Debug)]` above the struct and write `{:?}` in the text.",
        "Or print its parts: `println!(\"{} {}\", spot.x, spot.y);`.",
    ],
    Some("structs"),
);

pub(super) const NO_DEBUG: Help = help(
    "`{:?}` needs a line above the struct",
    "`{:?}` shows a struct with all its parts. Rust writes that for you as soon as `#[derive(Debug)]` stands above it.",
    &["Put `#[derive(Debug)]` on the line above `struct` or `enum`."],
    Some("structs"),
);

pub(super) const NOT_PRINTED: Help = help(
    "`{}` does not know how this looks",
    "`{}` is for single values with one obvious look, such as numbers and texts. What stands here is made of parts, or is a thing that does something.",
    &[
        "Print its parts one by one, or what it measures.",
        "`{:?}` shows many things as a programmer sees them. Try it for a quick look.",
    ],
    Some("time-and-printing"),
);

pub(super) const NOT_A_METHOD: Help = help(
    "This is a part of it, not something it does: no brackets",
    "Round brackets mean: do this. The light is a part of the board, so it is named without them. What the light does has them: `board.led.on()`.",
    &["Take the brackets away: `board.led`."],
    Some("methods"),
);

pub(super) const BRACKETS_MISSING: Help = help(
    "What a thing does is asked with brackets",
    "`on` is something the light does, and round brackets say: do it now. They stand there even when there is nothing to put between them.",
    &["Write `board.led.on();`."],
    Some("methods"),
);

pub(super) const EVERY_FIELD: Help = help(
    "Every part of the struct wants its value",
    "A struct is made whole: each name between its braces gets a value. The compiler names the one that is missing.",
    &["Add it: `Spot { x: 1, y: 0 }`."],
    Some("structs"),
);

pub(super) const NUMBER_HAS_NO_PARTS: Help = help(
    "A plain number has nothing behind a dot",
    "A number such as a `u32` is one value and has no parts inside. The dot asks for a part.",
    &[
        "If you meant a fraction, write the number with its digits: `3.5`.",
        "If you meant something it does, it has brackets: `count.min(5)`.",
    ],
    Some("structs"),
);

pub(super) const NUMBER_NEEDS_KIND: Help = help(
    "This number needs its type before it can do something",
    "`2.0` could be an `f32` or an `f64`, and what stands behind the dot is not the same in both. A name with a type settles it.",
    &["Say the type: `2.0_f32`, or `let side: f32 = 2.0;` first."],
    Some("fractions"),
);

pub(super) const OWN_TYPE_COMPARED: Help = help(
    "Rust does not know when two of these are the same",
    "For a type of your own you say whether two of them may be compared. The line `#[derive(PartialEq)]` above it means: they are the same when all their parts are.",
    &[
        "Put `#[derive(PartialEq)]` on the line above the `enum` or the `struct`.",
        "Or ask with `match`, which needs no such line.",
    ],
    Some("enums"),
);

pub(super) const STILL_INSIDE: Help = help(
    "The value is still inside its `Option`",
    "Sometimes there is no value: a sensor does not answer, a line holds no number. So what comes back is `Some(value)` or `None`, and Rust wants to hear what happens in both cases before it lets you at the value.",
    &[
        "Take it out where it is there: `if let Some(value) = reading { ... }`.",
        "Or say what counts when there is none: `reading.unwrap_or(0)`.",
    ],
    Some("option"),
);

pub(super) const STILL_IN_RESULT: Help = help(
    "The value is still inside its `Result`",
    "What was asked can go wrong, so what comes back is `Ok(value)` or `Err(reason)`. Rust wants to hear what happens in both cases before it lets you at the value.",
    &[
        "Take it out where it went well: `if let Ok(value) = answer { ... }`.",
        "Or say what counts when it did not: `answer.unwrap_or(0)`.",
    ],
    Some("result"),
);

pub(super) const NO_SUCH_CASE: Help = help(
    "This `enum` has no case of that name",
    "An `enum` is a list of all the cases there are. A case that is not on the list does not exist.",
    &[
        "Check the spelling against the list in the `enum`.",
        "Or add the case there. Every `match` on it then wants a line for it.",
    ],
    Some("enums"),
);

pub(super) const CASE_LEFT_OUT: Help = help(
    "This `match` leaves a case out",
    "A `match` says what happens for every value there can be, so that nothing is forgotten. Here some values have no case yet.",
    &[
        "End it with `_ => {}`: `_` stands for everything else, and what happens then stands between the braces.",
        "With an `enum`, name every case instead. Then Rust tells you here when a new one is added.",
    ],
    Some("match"),
);

pub(super) const NO_SUCH_FIELD: Help = help(
    "This `struct` has no part of that name",
    "The parts of a `struct` are the names between its braces, and this is not one of them.",
    &[
        "Check the spelling against the list in the `struct`.",
        "Or add it there, with its type: `z: i32,`.",
    ],
    Some("structs"),
);

pub(super) const OWN_HAS_NOT: Help = help(
    "Nothing of that name was written for this type",
    "What a type of your own can do, you write yourself, in an `impl` block.",
    &["Write it there: `impl Spot { fn show(&self) { ... } }`."],
    Some("methods"),
);

pub(super) const HOW_MANY: Help = help(
    "This function takes another number of values",
    "The first line of the function says what goes in, each with its type. The call has to bring exactly that, in the same order.",
    &["Look at the first line of the function, and bring what it asks for."],
    Some("functions"),
);

pub(super) const LET_IN_IF: Help = help(
    "`if Some(...) =` needs a `let` behind the `if`",
    "With `let` the line asks two things at once: is there a value, and if so, what shall it be called. Without it Rust takes the name in the brackets for one that exists already.",
    &["Write `if let Some(line) = heard() {`."],
    Some("option"),
);

pub(super) const LET_MAY_FAIL: Help = help(
    "This `let` has no answer for the case that nothing is there",
    "`Some(line)` fits only when there is a value. A plain `let` has to fit always, so Rust asks what shall happen when there is none.",
    &[
        "Do something only when it is there: `if let Some(line) = heard() { ... }`.",
        "Or leave this round when it is not: `let Some(line) = heard() else { continue };`.",
    ],
    Some("option"),
);

pub(super) const KEEPS_NOTHING: Help = help(
    "This name holds nothing: the last word gave nothing back",
    "A line such as `let relay = board.output(5).high();` keeps what its last word gives. `high()` switches the pin and gives nothing, so the pin itself is lost.",
    &["Make it first, and switch it on the next line: `let mut relay = board.output(PIN_A);`, then `relay.high();`."],
    Some("pins-by-number"),
);

pub(super) const ONE_AFTER_THE_OTHER: Help = help(
    "Each of these words wants a line of its own",
    "`on()` switches the light and gives nothing back. So there is nothing that a second dot behind it could ask.",
    &["Write `board.led.on();`, and on the next line `board.led.off();`."],
    Some("the-light"),
);

pub(super) const POINTS_TO: Help = help(
    "This name borrows the number: `*` reaches it",
    "An `&` in front of a type means: the value is lent, and the name only points to where it lies. A star in front of the name goes there: `*count` is the number itself.",
    &["Write `*count` where the number is meant: `*count += 1;`."],
    Some("lending-the-light"),
);

pub(super) const LIST_USED_UP: Help = help(
    "This `for` uses the list up: the second round finds none",
    "`for lamp in lamps` hands each thing over to the loop, and after that the list is gone. `iter_mut()` only lends them, one after the other.",
    &["Write `for lamp in lamps.iter_mut() {`."],
    Some("iterators"),
);

// ------------------------------------------------------------------ what a place asks of a value

pub(super) const NOTHING_CAN_FAIL: Help = help(
    "`?` hands a failure on, and nothing can fail here",
    "`?` stands behind a `Result` or an `Option`: it takes the value out, or leaves the function when there is none. What stands here is neither of the two.",
    &["Take the `?` out."],
    Some("result"),
);

pub(super) const RESULT_NOT_SHOWN: Help = help(
    "This may have gone wrong, so `{}` cannot show it",
    "This is a `Result`: `Ok(value)` when it worked, `Err(reason)` when it did not. `{}` shows only what is surely there.",
    &[
        "For a quick look, `{:?}` shows `Ok(5)` or the reason in `Err(...)`.",
        "To use the value: `match` has a line for each of the two.",
    ],
    Some("result"),
);

pub(super) const ROW_NOT_SHOWN: Help = help(
    "This hands out its values one by one",
    "What stands here is no list. It gives one value each time it is asked, so there is nothing yet that could be shown whole.",
    &[
        "Print each value as it comes: `for letter in word.chars() { println!(\"{}\", letter); }`.",
        "A list is shown whole with `{:?}`: `println!(\"{:?}\", list);`.",
    ],
    Some("iterators"),
);

pub(super) const SHOWN_PLAINLY: Help = help(
    "This is shown with `{}`, without the `:?`",
    "`{:?}` shows a value as a programmer sees it, with its marks and names. What stands here is a text to be read, and a text has `{}`.",
    &["Write `{}` in its place."],
    Some("time-and-printing"),
);

pub(super) const ENUM_NOT_SHOWN: Help = help(
    "Rust does not know how to show this enum",
    "`{}` is for values with one obvious look, such as numbers and texts. Which words belong to `State::On`, only you know. For a quick look there is `{:?}`, which shows the name of the case.",
    &[
        "Put `#[derive(Debug)]` above the enum and write `{:?}` in the text.",
        "Or choose the words yourself: `match state { State::On => \"on\", State::Off => \"off\" }` gives a text that `{}` shows.",
    ],
    Some("enums"),
);

pub(super) const PART_SHOWN: Help = help(
    "This is the part itself, not its state",
    "A part is a thing on the board, and a thing cannot be printed. What can be printed is its answer to a question, such as whether it is on or pressed.",
    &["Ask it: `board.led.is_on()`, `button.is_pressed()`."],
    Some("time-and-printing"),
);

pub(super) const BITS_OF_A_WHOLE: Help = help(
    "Only whole numbers are shown in hexadecimal or binary",
    "`{:x}` and `{:b}` write the bits of a number as digits. A number with a point keeps its bits in another way, so there is nothing sensible to show.",
    &[
        "Show it with its digits: `{:.1}` writes one digit behind the point.",
        "Or take the whole number first: `value as u32`.",
    ],
    Some("bits"),
);

pub(super) const FROM_AND_TO: Help = help(
    "A row of numbers is written `0..10`",
    "`for` takes the first number, two points and the number where it stops. The last number does not come: `0..10` goes from 0 to 9.",
    &["Write `for i in 0..10 {`. With `0..=10` the 10 comes too."],
    Some("choosing-and-repeating"),
);

pub(super) const ONE_THING: Help = help(
    "`for` goes through a row of things, and this is one",
    "`for` takes the values out of a list or a range, one after the other. What stands here is a single thing, so there is nothing to go through.",
    &[
        "To do something again and again: `loop { ... }`, or `for _ in 0..10 { ... }` for ten times.",
        "Several things are put into a list first: `[first, second]`.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const PART_REPEATED: Help = help(
    "A part is there once, so `[...; 3]` cannot repeat it",
    "`[value; 3]` writes the same value three times. That works for numbers. A part such as a light has its own pin, and no two parts can have the same one.",
    &["Make each one: `[Light::at(board.pin(PIN_A)), Light::at(board.pin(PIN_B)), Light::at(board.pin(PIN_C))]`."],
    Some("who-owns-the-pin"),
);

pub(super) const FRACTIONS_IN_ORDER: Help = help(
    "Numbers with a point have no order that always holds",
    "Among them is one that stands for no number, `NaN`, the result of 0.0 / 0.0. It is neither larger nor smaller than the others, so you say how to compare.",
    &[
        "To sort: `list.sort_unstable_by(f32::total_cmp)`.",
        "The largest of a list: `list.iter().copied().fold(f32::MIN, f32::max)`.",
        "The larger of two: `a.max(b)`.",
    ],
    Some("fractions"),
);

pub(super) const COLLECT_ARRAY: Help = help(
    "`collect()` does not fill an array",
    "An array has a fixed length, and a row of values that comes one by one may have any. So nobody knows whether it fits.",
    &[
        "Fill it by its places: `let list: [u32; 5] = core::array::from_fn(|place| place as u32);`.",
        "Or begin with `let mut list = [0; 5];` and fill it in a `for`.",
    ],
    Some("tuples-and-arrays"),
);

pub(super) const SUM_KIND: Help = help(
    "A sum has the kind of the values it adds up",
    "`sum()` adds whole numbers to a whole number and fractions to a fraction. It does not turn one into the other on the way.",
    &["Turn each value first: `list.iter().map(|one| *one as f32).sum()`."],
    Some("converting"),
);

pub(super) const LENT_TEXT: Help = help(
    "A text is always held with an `&`: `&str`",
    "`str` is the letters themselves, and a text can have any length. What a name or a function holds is the place where they stand and how many there are: `&str`.",
    &["Write `&str` where the type stands, and `&word[0..2]` for a part of a text."],
    Some("text-on-a-chip"),
);

pub(super) const LENT_LIST: Help = help(
    "A list of any length is held with an `&`: `&[u32]`",
    "`[u32]` says nothing about how many there are, so Rust cannot set room aside for it. `&[u32]` is the place where the list stands and its length.",
    &[
        "Write `&[u32]` where the type stands, and `&list[0..2]` for a part of a list.",
        "An array with its length needs no `&`: `[u32; 3]`.",
    ],
    Some("slices"),
);

pub(super) const NOT_AWAITED: Help = help(
    "This is done at once, so it needs no `.await`",
    "`.await` waits for something that takes its time and was written for it, such as a timer of Embassy. What stands here is finished when the line is.",
    &["Take `.await` out."],
    Some("what-a-future-is"),
);

pub(super) const OWN_SKILL: Help = help(
    "A type of your own gets this skill by a line above it",
    "What may be done with a type, you say when you write it. `#[derive(...)]` above it lets Rust write the usual way by itself, as long as every part of it can do the same.",
    &["Put the line above the `struct` or the `enum`: `#[derive(Clone, Copy)]` lets it be copied, `#[derive(PartialEq)]` compared, `#[derive(Default)]` begun with its usual values."],
    Some("traits"),
);

pub(super) const PIN_OF_THE_CHIP: Help = help(
    "The chip's own crate takes the pin itself, not its number",
    "`esp_hal::init` hands out every pin of the chip once, as `peripherals.GPIO8` and so on. So no two parts of a program can pull at the same one.",
    &["Write `peripherals.GPIO8` in place of the 8."],
    Some("your-first-light"),
);

// ------------------------------------------------------------------ how a line is written

pub(super) const SMALL_LETTERS: Help = help(
    "Rust's own words are written small",
    "For Rust a capital letter makes another word: `If` is a name nobody has made, `if` is the word that asks. The same goes for `let`, `for`, `while` and the rest.",
    &["Write `if`, `let` and `for` in small letters throughout."],
    Some("names-for-values"),
);

pub(super) const NO_THEN: Help = help(
    "The brace stands in for `then` and `do`",
    "Other languages have a word between the question and what is to be done. In Rust the `{` says it, and the `}` says where it ends.",
    &["Write `if count > 5 {`, the lines that belong to it, and `}` below them."],
    Some("choosing-and-repeating"),
);

pub(super) const ELSE_IF: Help = help(
    "An `else` with a question is `else if`",
    "`else` alone takes everything that is left over, so nothing can be asked behind it. To ask once more, the word `if` comes between.",
    &[
        "Write `} else if count > 5 {`.",
        "The last part, for all the rest, is `} else {` with nothing between.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const IF_WITHOUT_QUESTION: Help = help(
    "This `if` asks nothing",
    "Behind `if` stands what has to be true: a comparison, or a call that answers with yes or no. Here the brace comes at once.",
    &[
        "For all that is left over, write `} else {`.",
        "To ask something, write it between: `} else if count > 5 {`.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const SEMICOLON_BEFORE_BRACE: Help = help(
    "No semicolon between the question and its brace",
    "A semicolon ends a thought. Between `if count > 5` and the `{` the thought goes on: the lines in the braces belong to it.",
    &["Write `if count > 5 {`. The semicolons stand behind the lines inside."],
    Some("choosing-and-repeating"),
);

pub(super) const COUNTED_UP: Help = help(
    "From here to there is written with two dots",
    "The two dots stand for the whole row of numbers in between. `0..5` stops before the 5, which makes five rounds: 0, 1, 2, 3, 4. With `0..=5` the 5 comes too.",
    &[
        "Write `for i in 0..=5 {`.",
        "Every second one: `(0..10).step_by(2)`. Backwards: `(0..10).rev()`.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const FOR_MAKES_ITS_NAME: Help = help(
    "A `for` makes its name itself",
    "The name right behind `for` is new and holds one value after the other. No `let`, no type and no `each` stands before it.",
    &["Write `for value in list {`."],
    Some("choosing-and-repeating"),
);

pub(super) const NO_ROUND_BRACKETS: Help = help(
    "What a `for` goes through has no round brackets around it",
    "`for` takes what stands between it and the brace as it is. A bracket around all of it makes Rust look for one single value, and `i in 0..5` is none.",
    &["Write `for i in 0..5 {`."],
    Some("choosing-and-repeating"),
);

pub(super) const NEVER_ENDS: Help = help(
    "What never ends is written `loop { }`",
    "Rust has a word of its own for it, so there is nothing to ask. What is repeated stands between the two braces.",
    &[
        "Write `loop {` in the place of the whole line, and `}` below the last line that belongs to it.",
        "`break;` leaves it, as it does elsewhere.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const SO_MANY_TIMES: Help = help(
    "So many times is a `for` over a range",
    "Rust has no word for it by itself. A `for` goes through `0..3`, and that has three values. The `_` says that nobody needs to know which round it is.",
    &[
        "Write `for _ in 0..3 {`.",
        "To know the round, give it a name: `for round in 0..3 {`.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const UNTIL: Help = help(
    "`until` is a `while` that asks the other way round",
    "Rust only has `while`: it goes on as long as the answer is yes. What should end it is turned round: until it is above 5 means while it is 5 or less.",
    &[
        "Write `while count <= 5 {`.",
        "With `!` in front any question is turned round: `while !button.is_pressed() {`. In the same way `unless` is `if !`.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const COMPARED_WITH_SIGNS: Help = help(
    "A comparison is written with a sign",
    "The words are clear to people. Rust wants the sign: `==` is equal, `!=` is not equal, `>` is more than, `<` is less than.",
    &[
        "Write `if count == 5 {`.",
        "`>=` is at least, `<=` is at most.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const SIGN_IN_ONE_PIECE: Help = help(
    "A sign of two letters has one order and no gap",
    "`<=`, `>=`, `==` and `!=` are written in one piece, and the `=` always comes last.",
    &["Write `<=` for at most, `>=` for at least, `!=` for not equal."],
    Some("choosing-and-repeating"),
);

pub(super) const TWO_ANDS: Help = help(
    "`&&` joins two questions, one `&` joins bits",
    "With a single `&` Rust takes the numbers apart bit by bit, and does it before it compares.",
    &["Write `count > 5 && count < 9`, and `||` for or."],
    Some("choosing-and-repeating"),
);

pub(super) const BOTH_SIDES: Help = help(
    "Each comparison needs both its sides",
    "`&&` and `||` join two whole questions. Rust does not carry the name over from the first to the second.",
    &["Write the name again: `if count < 5 || count > 9 {`."],
    Some("choosing-and-repeating"),
);

pub(super) const REST_OF_A_DIVISION: Help = help(
    "The rest of a division is `%`",
    "Other languages have the word `mod` for it. `7 % 2` is 1: what is left over when 7 is divided by 2.",
    &["Write `if count % 2 == 0 {`, which is true for every even number."],
    Some("choosing-and-repeating"),
);

pub(super) const SUMS_WITH_SIGNS: Help = help(
    "A sum is written with signs",
    "`+` adds, `-` takes away, `*` is times and `/` divides. `%` gives what is left over after dividing.",
    &["Write `count + 1`, `count * 2`."],
    Some("names-for-values"),
);

pub(super) const ASKED_OF_THE_THING: Help = help(
    "A question to a thing is written behind it",
    "First the thing, then a dot, then the question with its brackets. What comes back is true or false, and an `if` wants just that.",
    &[
        "Write `if board.button.is_pressed() {`.",
        "With `!` in front it asks for the opposite: `if !board.button.is_pressed() {`.",
    ],
    Some("the-button"),
);

pub(super) const EQUALS_ALONE: Help = help(
    "A name gets its value with `=` alone",
    "Rust has one sign for it, the same for a new name and for one that is there. `:=`, `<-` and `is` come from other languages, and `==` asks whether two things are equal.",
    &["Write `let count = 5;` for a new name, `count = 5;` for one that was made before."],
    Some("names-for-values"),
);

pub(super) const LET_BEFORE_MUT: Help = help(
    "`let` makes the name, and `mut` comes behind it",
    "`mut` alone makes nothing: it says of a new name that its value may change. So `let` comes first.",
    &["Write `let mut count = 5;`."],
    Some("names-for-values"),
);

pub(super) const TYPE_BEHIND: Help = help(
    "The type stands behind the name",
    "First the name, then a colon, then the type. With `let` the type may be left out, because Rust works it out from the value. In the line of a function it always stands there.",
    &[
        "Write `let count: i32 = 5;`, or only `let count = 5;`.",
        "In a function: `fn add(a: i32, b: i32) -> i32 {`.",
    ],
    Some("numbers-have-sizes"),
);

pub(super) const TWICE: Help = help(
    "A word stands here twice",
    "The compiler read the first one and did not expect the same again.",
    &["Take one of the two out."],
    Some("when-it-goes-red"),
);

pub(super) const COMMA_BETWEEN: Help = help(
    "Values in brackets stand apart by commas",
    "A space is not enough, and a semicolon means something else: in `[0; 10]` it says ten zeros.",
    &["Write a comma between one value and the next: `board.led.color(255, 0, 0);`."],
    Some("functions"),
);

pub(super) const COMMA_AFTER_EACH: Help = help(
    "Each line in these braces ends with a comma",
    "The parts of a `struct` and the cases of a `match` are a list, and a list has commas. Semicolons are for lines that do something, one after the other.",
    &["End every part and every case with `,`. The last one may have it too."],
    Some("structs"),
);

pub(super) const PRINT_COMMA: Help = help(
    "What is printed stands behind the text, after a comma",
    "First the text with a `{}` for each value, then the values, each behind a comma. `%` and `.format()` do this in Python.",
    &["Write `println!(\"Count: {}\", count);`."],
    Some("time-and-printing"),
);

pub(super) const FIELD_WITH_COLON: Help = help(
    "A part of a struct gets its value with a colon",
    "Inside the braces the name of the part stands first, then `:`, then its value. The `=` belongs to `let`.",
    &["Write `Spot { x: 1, y: 2 }`."],
    Some("structs"),
);

pub(super) const CALL_BRACKETS: Help = help(
    "What is handed over stands in round brackets",
    "A call is the name, then `(`, the values with commas between them, and `)`. The brackets stand there even when nothing is handed over.",
    &["Write `wait_ms(500);`."],
    Some("functions"),
);

pub(super) const CALL_BY_NAME: Help = help(
    "A function is called by its name alone",
    "`fn` makes a function, once. To use it, its name and the brackets are enough, with no word before them.",
    &["Write `blink();`."],
    Some("functions"),
);

pub(super) const ONE_DOT: Help = help(
    "One dot stands between a thing and what it does",
    "`board.led.on()` is read from left to right: the board, its light, what it should do. A dot goes between two names, and none before the brackets.",
    &["Write `board.led.on();`."],
    Some("methods"),
);

pub(super) const SEMICOLON_OUTSIDE: Help = help(
    "The semicolon comes after the bracket",
    "The brackets hold what is handed over, and the semicolon ends the line. So the `)` closes first.",
    &["Write `wait_ms(500);`."],
    Some("when-it-goes-red"),
);

pub(super) const ENDS_WITH_SEMICOLON: Help = help(
    "A line that does something ends with a semicolon",
    "A comma says that another value follows, a dot that something is asked of the thing before it. At the end of a line in a function stands `;`.",
    &["Put `;` at the end of the line."],
    Some("when-it-goes-red"),
);

pub(super) const UNIT_BEHIND: Help = help(
    "A number stands alone, without its unit",
    "Rust does not know milliseconds, degrees or percent. The name of the call says what it counts in: `wait_ms` in milliseconds, `distance_cm` in centimeters.",
    &["Write the number alone: `wait_ms(500);`."],
    Some("time-and-printing"),
);

pub(super) const ARROW_TO_THE_TYPE: Help = help(
    "What a function gives back stands behind `->`",
    "The arrow comes after the round brackets, then the type. A function that gives nothing back has neither.",
    &["Write `fn add(a: i32, b: i32) -> i32 {`, or `fn blink() {` when nothing comes back."],
    Some("functions"),
);

pub(super) const OTHER_SIGN: Help = help(
    "This sign is written with the letters on the keys",
    "On paper it looks like this, and a text program likes to put it in. Rust knows the signs of the keyboard: `<=`, `>=`, `!=`, `*`, `/` and `-`.",
    &["Write the sign with the keys."],
    Some("when-it-goes-red"),
);

pub(super) const TWO_WORDS: Help = help(
    "`else if` is two words in Rust",
    "Other languages write it in one: `elif`, `elseif`, `elsif`. Rust has only the two words it is made of, `else` and `if`.",
    &["Write `} else if count > 5 {`."],
    Some("choosing-and-repeating"),
);

pub(super) const PAIR_OF_NAMES: Help = help(
    "Two names at once stand in round brackets",
    "`enumerate` counts along while it goes through a list, and gives a pair each time: the number of the round, from 0, and the value.",
    &["Write `for (i, value) in list.iter().enumerate() {`."],
    Some("tuples-and-arrays"),
);

pub(super) const EQUAL_IS_TWO: Help = help(
    "Two signs ask whether things are equal",
    "`===` and `!==` come from JavaScript. Rust has `==` for equal and `!=` for not equal, and it always compares the type too.",
    &["Write `if count == 5 {`."],
    Some("choosing-and-repeating"),
);

pub(super) const INVISIBLE_LETTER: Help = help(
    "A letter nobody can see came along with the text",
    "Text copied from a web page or a chat can hold a space that is none. It looks right and Rust cannot read it.",
    &["Take out the space at the mark and type it again."],
    Some("when-it-goes-red"),
);

// ------------------------------------------------------------------ the kit and the chip

pub(super) const ASKS_WITH_IS: Help = help(
    "This switches something and answers nothing",
    "`on()` turns the light on. Whether it is on, another word tells: the words that ask begin with `is_`, and they change nothing.",
    &["Write `if board.led.is_on() {`."],
    Some("the-light"),
);

pub(super) const GIVES_NOTHING: Help = help(
    "This does something and gives nothing back",
    "Some words hand you a value, and some only do a thing: they turn a servo or wait. A name in front of one of these would stay empty, and nothing could be counted with it.",
    &["Write it on a line of its own: `servo.turn_to(90, 500);`."],
    Some("functions"),
);

pub(super) const STANDS_ALONE: Help = help(
    "This word stands by itself, without a thing in front",
    "`wait_ms`, `milsec` and `println!` belong to no part of the board. Everything you may call without naming a thing stands alone.",
    &["Write `wait_ms(500);`."],
    Some("time-and-printing"),
);

pub(super) const FLIPPED: Help = help(
    "A yes or no is turned around with `!`",
    "A `bool` is a plain value and has no word for it. `!` in front of it means: the opposite.",
    &["Write `lit = !lit;`."],
    Some("choosing-and-repeating"),
);

pub(super) const LETTERS_ONE_BY_ONE: Help = help(
    "The letters of a text come with `chars()`",
    "A letter can take one to four bytes, so a text does not hand out its letters by itself. `chars()` goes through them one by one.",
    &["Write `for letter in word.chars() {`."],
    Some("text-on-a-chip"),
);

pub(super) const ATOMIC_CHANGED: Help = help(
    "This value is changed with `store`, not with a sign",
    "An interrupt may come between any two steps and use the same value. So a value of this kind is read and written by name: `load` reads it, `store` writes it.",
    &[
        "Write `COUNT.store(COUNT.load(Ordering::Relaxed) + 1, Ordering::Relaxed);`.",
        "The line `use core::sync::atomic::Ordering;` stands at the top.",
    ],
    Some("a-button-by-interrupt"),
);

pub(super) const BOARD_NOT_WHOLE: Help = help(
    "A part was taken out of the board, so it is not whole any more",
    "`let mut led = board.led;` takes the light out of the board and hands it to `led`. Whatever needs the whole board, such as `board.output(5)`, cannot be asked for after that.",
    &[
        "Use the light where it is: `board.led.on();`.",
        "Or make the other parts first, and take the light last.",
    ],
    Some("who-owns-the-pin"),
);

pub(super) const LINE_IS: Help = help(
    "A line from the computer is asked with `is`",
    "What `heard()` gives is a line with words and numbers in it, more than a plain text. `is` compares it with a text.",
    &[
        "Write `if line.is(\"on\") {`.",
        "`line.number()` gives the number it holds, and `line.text()` the text itself.",
    ],
    Some("the-board-listens"),
);

pub(super) const CALLED_OTHERWISE: Help = help(
    "This part has another word for that",
    "Every library gives its own names to what a part can do. The word is another one here, and it does the same.",
    &["Write `board.led.on();`."],
    Some("the-libraries-list"),
);

pub(super) const LINE_HAS_TEXT: Help = help(
    "The letters of a line are in its `text()`",
    "A line from the computer has a few words of its own: `is`, `number` and `text`. Everything a text can do is asked of `text()`.",
    &["Write `line.text().trim()`."],
    Some("the-board-listens"),
);

pub(super) const WALK_ALONG: Help = help(
    "A list is gone through with `iter()`",
    "Words such as `sum` and `rev` are not asked of the list itself, but of the one who walks along it. `iter()` sends somebody along, from the first value to the last.",
    &["Write `list.iter().sum::<i32>()`."],
    Some("iterators"),
);

pub(super) const BLINK_IS_TWO: Help = help(
    "A blink is two steps: `toggle` and a wait",
    "The light has no word for blinking. `toggle` turns it over, and the wait lets you see it. In a loop the two make it blink.",
    &["Write `board.led.toggle();`, and on the next line `wait_ms(500);`."],
    Some("the-light"),
);

pub(super) const KNOB_IS_A_NUMBER: Help = help(
    "A measured voltage is a number, not only high or low",
    "This part measures how much there is, from 0 to 1000. What counts as high is for you to say.",
    &["Write `knob.kilo() > 500`, with the number that suits you."],
    Some("analog-input"),
);

pub(super) const SERVO_IS_TOLD: Help = help(
    "A servo cannot say where it stands",
    "It is told an angle and turns there, and nothing comes back. Whoever wants to know the angle later keeps it.",
    &["Keep it in a name: `let mut angle = 90;`, then `servo.turn_to(angle, 500);`."],
    Some("a-servo"),
);

pub(super) const ENDS_BY_ITSELF: Help = help(
    "A tone ends by itself here",
    "`tone` is told how long it sounds, so there is nothing to switch off afterwards.",
    &["Take the line out."],
    Some("a-buzzer"),
);

pub(super) const SHOWN_AT_ONCE: Help = help(
    "What is printed is shown at once",
    "This display has no second step: `print` puts the letters where they are seen.",
    &["Take the line out."],
    Some("displays-sound-and-motion"),
);

pub(super) const READ_GIVES_BOTH: Help = help(
    "`read` gives both: the temperature and the humidity",
    "The sensor sends its two values together, and sometimes nothing at all. So `read()` hands out both, or nothing.",
    &["Write `if let Some(climate) = sensor.read() { ... }`, and between the braces `climate.temperature`."],
    Some("a-dht22"),
);

pub(super) const SET_BACK: Help = help(
    "An `Every` is set back by making it anew",
    "It counts from the moment it is made, so a new one begins to count now.",
    &["Write `blink = Every::ms(500);`."],
    Some("every-so-often"),
);

pub(super) const STARTED_ALREADY: Help = help(
    "The board is started already",
    "There is one board, and `Board::start()` is called once, in the first line of `main`. A second time would stop the program.",
    &["Take the line out, and ask the board you have."],
    Some("the-board"),
);

pub(super) const PIN_PRESSED: Help = help(
    "A pin knows high and low, not pressed",
    "With `input_pullup` the pin is high by itself, and the button pulls it low. So pressed is `is_low()`.",
    &["Write `door.is_low()`."],
    Some("pins-by-number"),
);

pub(super) const TEXT_STAYS: Help = help(
    "A text stays as it is on a chip",
    "A text in the program cannot grow or change, and a new one would need a heap, which is not set up here. What is printed can be put together with `{}`.",
    &[
        "To put a value into what is printed: `println!(\"{} cm\", count);`.",
        "To build a text: `heapless::String<32>` has room for 32 letters.",
    ],
    Some("text-on-a-chip"),
);

pub(super) const PIECE_OF_TEXT: Help = help(
    "A piece of a text is cut out with `[0..2]`",
    "The two numbers say where it begins and before which letter it ends. The `&` in front lends the piece out.",
    &["Write `&word[0..2]`."],
    Some("slices"),
);

pub(super) const UNWRAPPED_NOTHING: Help = help(
    "This gives nothing back, so there is nothing to unwrap",
    "It does its work and cannot fail. `unwrap` takes a value out of an `Option` or a `Result`, and here is neither of the two.",
    &["Take `.unwrap()` out."],
    Some("result"),
);
pub(super) const EVEN_OR_ODD: Help = help(
    "Even or odd is asked with `%`",
    "`%` gives what is left over after dividing. An even number divided by 2 leaves nothing.",
    &["Write `if count % 2 == 0 {`."],
    Some("choosing-and-repeating"),
);
pub(crate) const SQUARE: Help = help(
    "A square is the value times itself",
    "Rust has no sign for a power, and on a chip the powers of numbers with a fraction come from a small library. A square needs neither.",
    &[
        "Write `side * side`.",
        "For other powers there is `count.pow(3)` for whole numbers, and `side.powi(3)` with `use micromath::F32Ext;` at the top for fractions.",
    ],
    Some("fractions"),
);
pub(super) const ONE_MORE: Help = help(
    "A number is changed with a sign: `count += 1`",
    "A number has no word that makes it bigger. `+=` adds to it and keeps the sum under the same name, which must have been made with `let mut`.",
    &["Write `count += 1;`."],
    Some("names-for-values"),
);
pub(super) const NUMBER_TO_TEXT: Help = help(
    "A number becomes a text where it is printed",
    "A text made while the program runs needs a heap, and none is set up here. `println!` and `write!` turn the number into its digits by themselves.",
    &[
        "To print it: `println!(\"{}\", count);`.",
        "To build a text: `heapless::String<32>` has room for 32 letters, and `write!` writes into it.",
    ],
    Some("text-on-a-chip"),
);
pub(super) const NO_WORD_HERE: Help = help(
    "This value has no word of that name",
    "What can be asked of a number, a text or a list is fixed in Rust, and this is not one of its words.",
    &["Ask Lia for what you want to do with it, such as \"how do I round a number\"."],
    Some("methods"),
);
pub(super) const SCALE_IN_PAIRS: Help = help(
    "`scale` takes its two ranges in pairs",
    "The first pair is the range the number comes from, the second the range it should go to. Each pair stands in brackets of its own, so that the two cannot be mixed up.",
    &["Write `scale(500, (0, 1000), (0, 180))`."],
    Some("analog-input"),
);
pub(super) const TAKES_NOTHING: Help = help(
    "This word takes nothing between its brackets",
    "The brackets belong to it all the same: they say that it shall be done now. What stands between them would be handed over, and this word asks for nothing.",
    &[
        "Leave the brackets empty: `board.led.on();`.",
        "To keep something going for a while, wait on the next line: `wait_ms(500);`.",
    ],
    Some("functions"),
);
pub(super) const SOME_HOLDS_ONE: Help = help(
    "`Some` holds one value, and two names stand here",
    "A sensor gives its reading as one thing, with a name for each part inside it. One name stands between the brackets, and a dot asks it for each part.",
    &["Write `if let Some(climate) = dht.read() {`, then `climate.temperature` and `climate.humidity`."],
    Some("option"),
);
pub(super) const CONSTANT_STAYS: Help = help(
    "A constant keeps its value for good",
    "`const` gives a name to a value that is fixed when the program is built. For a value that changes while the program runs there is `let mut`.",
    &["Make it in `main`, above the `loop`: `let mut count = 0;`. Then use that name, in small letters."],
    Some("const-and-static"),
);
pub(super) const SUM_NEEDS_KIND: Help = help(
    "Rust cannot tell what kind of number the sum should be",
    "`sum()` can add up into several kinds of numbers, and nothing here says which one you want.",
    &["Say it behind the name: `let all: i32 = list.iter().sum();`."],
    Some("iterators"),
);
pub(super) const ONE_CASE_EMPTY: Help = help(
    "This name gets a value in one case only",
    "When the question of the `if` is answered with no, nothing has been put into it yet. Rust does not read a place that may be empty.",
    &[
        "Give it a value in the other case too: `else { pause = 500; }`.",
        "Or let the `if` give the value: `let pause = if fast { 100 } else { 500 };`.",
    ],
    Some("choosing-and-repeating"),
);
pub(super) const LETTER_FROM_NUMBER: Help = help(
    "Only a `u8` becomes a letter with `as`",
    "Each plain letter has a number from 0 to 127, and a `u8` holds just that. A bigger number may stand for no letter at all.",
    &[
        "For the letter with that number, so that 65 becomes `A`: `count as u8 as char`.",
        "For the digit itself, so that 5 becomes `5`: `(b'0' + count as u8) as char`.",
    ],
    Some("text-on-a-chip"),
);
pub(super) const SHIFT_TOO_FAR: Help = help(
    "This shifts further than the number is wide",
    "An `i32` and a `u32` have 32 places, numbered from 0 to 31. A one that is shifted further falls out at the end.",
    &["Take a number with 64 places: `1_u64 << 40`."],
    Some("bits"),
);
pub(super) const LENGTH_HANDED_IN: Help = help(
    "The length of an array cannot be handed to a function",
    "An array gets its room when the program is built, and what is handed to a function is only known when the chip runs.",
    &[
        "Let the function take a list that was made outside: `fn show(list: &[u32]) {`. It has its length with it: `list.len()`.",
        "Or fix the length with a constant: `const SIZE: usize = 3;`.",
    ],
    Some("slices"),
);
pub(super) const OWN_PANIC: Help = help(
    "The Liyab libraries have a panic handler already",
    "When a program runs into something it cannot go on from, one function takes over, and there may be only one. The one in the libraries writes to the serial monitor what happened, and where.",
    &["Take your function with `#[panic_handler]` above it out, with both of its braces."],
    Some("panic"),
);
pub(super) const PIN_NOT_NUMBER: Help = help(
    "This wants the pin itself, not its number",
    "`Pin` is a pin that the board has handed out. It is given to one place only, so that two parts never pull at the same pin. `board.pin(5)` is how you ask for it.",
    &[
        "Write `make_lamp(board.pin(5))`.",
        "Or let the function take the number: `fn make_lamp(pin: u8) -> Light {`. Every part goes on a number too.",
    ],
    Some("pins-by-number"),
);

pub(super) const PIN_WANTED: Help = help(
    "A part goes on a pin: its name, or its number",
    "A part of the libraries has to know which pin of the board it is connected to. `PIN_A` to `PIN_D` are names for free pins on every board, and each pin has a number, a whole one.",
    &[
        "Write the name: `Servo::new(PIN_A)`. Or the number: `Servo::new(5)`.",
        "The Board tab shows which pins your board has, and what each can do.",
    ],
    Some("pins-by-number"),
);

pub(super) const PIN_IN_CAPITALS: Help = help(
    "The name of a pin is written in capitals",
    "`PIN_A` is a fixed name for a number. Rust programmers write fixed names in capital letters, with `_` between the words, and for Rust `pin_a` and `PIN_A` are two different names.",
    &["Write `Servo::new(PIN_A)`."],
    Some("pins-by-number"),
);

pub(super) const PIN_IS_U8: Help = help(
    "The number of a pin is a `u8`",
    "A chip has fewer than 256 pins, so the libraries take their numbers as `u8`, the smallest of the whole numbers. Rust does not turn a `u32` or a `usize` into one by itself.",
    &[
        "Give the number that type where it gets its name: `const SERVO: u8 = 5;`.",
        "Or turn it at this place: `pin as u8`.",
    ],
    Some("numbers-have-sizes"),
);

pub(super) const PIN_FOR_GOOD: Help = help(
    "A part keeps its pin, so the pin is given, not lent",
    "With `&` a pin is only lent for a moment. A part needs it for as long as it exists, so that nothing else can pull at the same pin.",
    &[
        "Hand over the pin itself, without `&`: `Servo::new(pin)`.",
        "Let a function that makes a part take the pin itself too: `fn make_lamp(pin: Pin) -> Light {`.",
    ],
    Some("who-owns-the-pin"),
);

pub(super) const WHOLE_BOARD: Help = help(
    "A part goes on one pin, not on the whole board",
    "`board` stands for everything on it: the light, the button and all the pins. A part has to know which of the pins it is connected to.",
    &[
        "Write the name of a pin: `Servo::new(PIN_A)`. Or its number: `Servo::new(5)`.",
        "The Board tab shows which pins your board has.",
    ],
    Some("pins-by-number"),
);

pub(super) const PART_OF_THE_BOARD: Help = help(
    "The board has made this one already",
    "`Board::start()` sets up the light and the button that sit on the board. `board.led` and `board.button` are those parts themselves, ready to use, not the pins they sit on.",
    &[
        "Give it a name of its own: `let mut lamp = board.led;`.",
        "Or use it as it is: `board.led.toggle();` and `board.button.is_pressed()`.",
    ],
    Some("the-board"),
);

pub(super) const PART_IS_NO_PIN: Help = help(
    "This is a part itself, and a pin is wanted here",
    "Each part sits on pins of its own and keeps them. It cannot be handed on in place of a pin.",
    &["Write the pin the new part is connected to, by its name or its number: `Servo::new(PIN_B)`."],
    Some("who-owns-the-pin"),
);

pub(super) const CHIPS_PIN: Help = help(
    "The Liyab libraries take a pin by its number",
    "`peripherals.GPIO5` is a pin as the chip's own crate hands it out. The Liyab libraries start the chip themselves and hold its pins, so a part is only told which one it goes on.",
    &[
        "Write the number: `Servo::new(5)`.",
        "Take the line with `esp_hal::init` out: `Board::start()` has started the chip, and a second start stops the program.",
    ],
    Some("pins-by-number"),
);

pub(super) const PINS_ONE_BY_ONE: Help = help(
    "The pins are handed over one by one",
    "This part has a place of its own for each of its pins, so that none is mixed up with another. A list or a pair in brackets counts as one value.",
    &["Write them with commas between them: `Ultrasonic::new(PIN_A, PIN_B)`."],
    Some("functions"),
);

pub(super) const PIN_IN_QUOTES: Help = help(
    "A pin stands without quotation marks",
    "What stands between quotation marks is a text. A part has to know which pin it goes on: `PIN_A` is the name of one, and `5` is the number of one.",
    &["Write `Servo::new(PIN_A)`, or `Servo::new(5)`."],
    Some("pins-by-number"),
);

pub(super) const LIST_IN_SQUARE_BRACKETS: Help = help(
    "A list stands in square brackets",
    "`[a, b, c, d]` is a list: values of one kind, one behind the other. A motor with four coils takes its pins as such a list, and a keypad takes two: its rows and its columns.",
    &[
        "Write `Stepper::new([PIN_A, PIN_B, PIN_C, PIN_D])`.",
        "A keypad: `Keypad::new([5, 6, 7, 8], [9, 10, 11, 12])`, first its rows, then its columns.",
    ],
    Some("tuples-and-arrays"),
);

pub(super) const LIST_OF_FOUR: Help = help(
    "Four pins belong in this list",
    "A stepper motor has four coils, and a keypad has four rows and four columns. Each of them hangs on a pin of its own, and the list names all four.",
    &[
        "Write all four, with commas between them: `[PIN_A, PIN_B, PIN_C, PIN_D]`.",
        "A keypad with three columns gets a free pin as the fourth. Nothing is connected to it, so nothing is ever pressed there.",
    ],
    Some("tuples-and-arrays"),
);

pub(super) const FOUR_LETTERS: Help = help(
    "The pins with a letter go from `PIN_A` to `PIN_D`",
    "Every board has these four names for free pins, so that a sketch runs on each of them. Further pins are taken by their number, which differs from board to board.",
    &["Look up a free pin in the Board tab and write its number: `Servo::new(5)`."],
    Some("pins-by-number"),
);

/// Its title is made with the names: "`TRIG` and `ECHO` have no numbers yet".
pub(super) const PIN_WITHOUT_NUMBER: Help = help(
    "This pin has no number yet",
    "A name stands for a pin once a line of the sketch says which one. No line does so here, and from the word alone Rust cannot tell where your wire is.",
    &[
        "Write `const SERVO: u8 = 5;` above `main`, with the number of your pin.",
        "The number can also stand in the brackets by itself: `Servo::new(5)`.",
    ],
    Some("pins-by-number"),
);

pub(super) const I2C_PINS: Help = help(
    "The pins of the I2C bus are called `SDA` and `SCL`",
    "Every board has two pins set aside for the parts that share their wires. The libraries name them in capital letters, so that one line works on all boards.",
    &[
        "Write `let bus = board.i2c(SDA, SCL);`.",
        "If your parts hang on two other pins, write their numbers: `board.i2c(8, 9)`.",
    ],
    Some("many-parts-one-bus"),
);

/// Its title is made with the part: "This pin belongs to the `Light` that was made on it".
pub(super) const PIN_IS_GONE: Help = help(
    "This pin belongs to the part that was made on it",
    "A part keeps its pin for as long as it exists, so that nothing else can pull at it. After the line that hands the pin over, the name of the pin holds nothing any more.",
    &["Give each part a pin of its own: `Light::at(PIN_B)`."],
    Some("who-owns-the-pin"),
);

pub(super) const ONE_PIN_FOR_EACH: Help = help(
    "Each wire of a part needs a pin of its own",
    "A pin is handed over for good. The first place in the brackets has it, so nothing is left for the second. And two wires on one pin would talk at the same time.",
    &["One for each wire: `Ultrasonic::new(PIN_A, PIN_B)`."],
    Some("pins-by-number"),
);

pub(super) const NUMBERS_IN_THE_LIST: Help = help(
    "A pin cannot be taken out of a list, but its number can",
    "The list would have a hole where the pin was, and Rust allows no holes. A number is copied when it is used, so a list of numbers stays whole, and a part takes the number as well.",
    &["Keep the numbers in the list: `let pins = [5, 6, 7];`."],
    Some("tuples-and-arrays"),
);

pub(super) const PART_MADE_EACH_ROUND: Help = help(
    "The part is made anew in every round, and has its pin already",
    "The first round hands the pin over for good, so for the second there is none left. A part is made once, and then used in every round.",
    &["Move the line that makes it above the `loop`. Inside the loop its name is all you need."],
    Some("who-owns-the-pin"),
);

/// Its title is made with the part: "`Oled` hangs on the I2C bus: `Oled::new(&bus)`".
pub(super) const ON_THE_BUS: Help = help(
    "This part hangs on the I2C bus: `Oled::new(&bus)`",
    "A part on the bus has no pins of its own. It shares the two wires of the bus with others, so it only borrows the bus, and that is what the `&` says. What kind of part it is, the libraries know.",
    &[
        "Make the bus once: `let bus = board.i2c(SDA, SCL);`.",
        "Then every part on it takes `&bus`: `Oled::new(&bus)`.",
    ],
    Some("many-parts-one-bus"),
);

pub(super) const BUS_IS_LENT: Help = help(
    "The bus is lent to every part on it: `&bus`",
    "Several parts share the two wires, so none of them may keep the bus for itself. With the `&` each one only borrows it. Without it the first part takes the bus along, and for the next one nothing is left.",
    &["Write `&bus` wherever a part takes the bus: `Oled::new(&bus)`, `Bh1750::new(&bus)`."],
    Some("many-parts-one-bus"),
);

pub(super) const BUS_WITHOUT_A_NAME: Help = help(
    "The bus needs a name, or it is gone at the end of the line",
    "What is made inside the brackets of a call lives only as long as that line. The part would borrow something that is no longer there. With a name of its own the bus stays, and other parts can share it.",
    &[
        "Make it above this line: `let bus = board.i2c(SDA, SCL);`.",
        "Then lend it by its name: `Oled::new(&bus)`.",
    ],
    Some("many-parts-one-bus"),
);

pub(super) const SAME_WAY_IN_A_LIST: Help = help(
    "The pins of a list are all written the same way",
    "A list holds values of one kind. `board.pin(5)` is a pin that the board has handed out, and `5` is only the number of one. Both work, but not in one list.",
    &["Write the names or the numbers alone: `[PIN_A, PIN_B, PIN_C, PIN_D]`."],
    Some("tuples-and-arrays"),
);

pub(super) const NO_PIN_WITH_NUMBER: Help = help(
    "No board has a pin with this number",
    "Every pin of a chip has a number, from 0 up to 48 on the biggest one here. Which of them a board leads out to its edge differs from board to board.",
    &["Look up yours in the Board tab and write its number: `Servo::new(5)`."],
    Some("pins-by-number"),
);

pub(super) const NUMBER_IN_A_FUNCTION: Help = help(
    "A function of your own takes the number: `pin: u8`",
    "`PinOrNumber` is how the libraries themselves say that a part goes on a pin or on its number. Your own function needs only one of the two, and the number is the simpler one.",
    &[
        "Write `fn make_lamp(pin: u8) -> Light {`.",
        "Or let it take the pin itself, `pin: Pin`, and call it with `make_lamp(board.pin(5))`.",
    ],
    Some("functions"),
);

pub(super) const PIN_BY_NUMBER: Help = help(
    "A pin is asked for by its number: `board.output(5)`",
    "The board has many pins and does not carry each as a part of its own. You ask for the one you want, and say what it is for.",
    &[
        "`let mut lamp = board.output(5);` for something you switch.",
        "`let button = board.input_pullup(5);` for a button between the pin and ground.",
        "`let mut knob = board.analog(ANALOG);` for a voltage.",
    ],
    Some("pins-by-number"),
);

pub(super) const NUMBER_FOR_THE_BOARD: Help = help(
    "The board takes the number of the pin, not the pin",
    "`board.pin(5)` hands a pin out for good. Where the board sets a pin up itself, as with `board.output(5)` or `board.i2c(8, 9)`, it only wants to know which one, and a pin that was handed out before cannot be taken again.",
    &["Write the number alone: `board.output(5)`, `board.i2c(8, 9)`."],
    Some("pins-by-number"),
);

pub(super) const NO_SUCH_PIN: Help = help(
    "This chip has no pin of that number",
    "The chip's crate knows every pin the chip has, and this one is not among them. The compiler's proposal is only the name that looks most alike: it is another pin.",
    &[
        "Look at the Board tab: it shows which pins your board has and what each can do.",
        "Check that the board chosen at the top is the one in front of you.",
    ],
    Some("the-board-tab"),
);

pub(super) const READY_ONCE_MADE: Help = help(
    "This part is ready as soon as it is made",
    "In Arduino a part is first made and then begun, with `attach` or `begin`. Here `new` does both, so this line is not needed.",
    &["Take the line out."],
    Some("a-sensor-in-three-lines"),
);

pub(super) const BOARD_START: Help = help(
    "The board is started with `Board::start()`",
    "There is one board, and it is not made but started: the clock is set up, the light and the button get ready.",
    &["Write `let mut board = Board::start();`."],
    Some("the-board"),
);

pub(super) const ONE_GO: Help = help(
    "This chip cannot read and change a value in one go",
    "`swap` and `fetch_add` need an instruction that the ESP32-C3 and the RP2040 do not have. `load` and `store` work on every chip.",
    &[
        "If only one place changes the value: `let old = SEEN.load(Ordering::Relaxed);` and then `SEEN.store(false, Ordering::Relaxed);`.",
        "If an interrupt changes it too, do both inside `critical_section::with(|_| { ... })`.",
        "Or take the types of the crate `portable_atomic`: they have `swap` on every chip.",
    ],
    Some("a-button-by-interrupt"),
);

pub(super) const STATIC_MUT: Help = help(
    "Changing a `static mut` is not safe, and there is a safe way",
    "An interrupt could change the value at the very moment this line reads it. Rust does not let that happen quietly: it has types that are made for sharing.",
    &[
        "For a number: `static COUNT: AtomicU32 = AtomicU32::new(0);`, then `COUNT.load(Ordering::Relaxed)` and `COUNT.store(1, Ordering::Relaxed)`.",
        "If only `main` uses it, make it a `let mut` above the `loop`: that is simpler still.",
    ],
    Some("const-and-static"),
);

pub(super) const AWAIT_NOT_NEEDED: Help = help(
    "This waits by itself, so it needs no `.await`",
    "`wait_ms` stays on its line until the time is over. `.await` belongs to programs with tasks, where others go on meanwhile.",
    &[
        "Take `.await` out.",
        "Programs with tasks begin in the lesson about futures.",
    ],
    Some("what-a-future-is"),
);

pub(super) const KIT_CALL: Help = help(
    "These are not the values this word takes",
    "Each word takes exactly what stands in its brackets, in that order, no more and no less.",
    &["The Libraries list shows each word with what it takes."],
    Some("functions"),
);

pub(super) const NO_SUCH_WORD: Help = help(
    "This part has no word of that name",
    "What a part can do has fixed names, and this is not one of them.",
    &["The Libraries list shows for each part what it can do. The editor offers the words when you type the dot."],
    Some("the-libraries-list"),
);

pub(super) const TENTHS: Help = help(
    "A measured value is asked for whole or with its fraction",
    "The sensors give `23.4` as a value of its own kind, `Tenths`, so that no digit is lost on the way. To compare it or to count with it, say which number you want.",
    &[
        "`climate.temperature.dec()` is `23.4`, compared like this: `climate.temperature.dec() > 25.0`.",
        "`climate.temperature.whole()` is `23`, for whole degrees.",
    ],
    Some("the-sensors"),
);

pub(super) const READING: Help = help(
    "This is the part itself, not what it measures",
    "A part is a thing on the board. What it measures is asked of it with a dot, each time anew.",
    &["Ask for the reading: `knob.kilo()`."],
    Some("analog-input"),
);

pub(super) const SET_NOT_GIVEN: Help = help(
    "A part is told what to do with a dot, not with `=`",
    "`=` would put the new value in the place of the part itself. What a part shall do is asked of it by name.",
    &["Write `board.led.set(true);`, or simply `board.led.on();`."],
    Some("the-light"),
);

pub(super) const ELAPSED: Help = help(
    "A time is a number here: take the earlier one away from now",
    "`milsec()` gives the thousandths of a second since the start as a plain number. How long something took is the difference of two of them.",
    &["Write `if milsec() - start > 1000 {`."],
    Some("time-and-printing"),
);

pub(super) const HEARD_ALONE: Help = help(
    "`heard()` stands by itself",
    "It gives the line that came in over the serial monitor, if there is one, and belongs to no type.",
    &["Write `if let Some(line) = heard() {`."],
    Some("the-board-listens"),
);

pub(super) const NOTHING_TO_SHOW: Help = help(
    "This does something and gives nothing to show",
    "`println!` wants a value. What stands here switches something or waits, and hands nothing back.",
    &["Write it on a line of its own: `board.led.on();`, and then `println!(\"on\");`."],
    Some("time-and-printing"),
);

pub(super) const NAME_IS_TAKEN: Help = help(
    "This name is taken already: it stands for a constant",
    "The Liyab libraries bring in names for the pins, such as `LED` and `ANALOG`. A `let` with one of these does not make a new name: it compares.",
    &["Take another name, in small letters as `let` wants it: `let lamp = ...`."],
    Some("names-for-values"),
);

pub(super) const TWO_PANICS: Help = help(
    "Two crates say what a stop does, and there may be only one",
    "When a program runs into something it cannot go on from, one function takes over. The Liyab libraries have it already: it writes to the serial monitor what happened, and where.",
    &["Take the line `use panic_halt as _;` out."],
    Some("panic"),
);

pub(super) const CONST_MADE: Help = help(
    "This cannot be worked out before the chip runs",
    "What stands in a `const` or a `static` is worked out while the program is built. This line calls something that only works on the running chip: only there is a board to start, and a clock that goes.",
    &["Make it in `main`, above the `loop`: `let mut blink = Every::ms(500);`."],
    Some("const-and-static"),
);
pub(super) const CONST_FN: Help = help(
    "A constant is worked out on the PC, while the program is built",
    "Only a function that says `const fn` can be asked there. It may count and compare, and it may not ask a pin or the clock, because the chip does not run yet.",
    &[
        "Write `const fn` where the function begins.",
        "If the function reads a pin or the clock, make the value with `let` inside `main`.",
    ],
    Some("const-and-static"),
);

pub(super) const SHARED_STATIC: Help = help(
    "A `static` is seen by interrupts too, so its type must allow sharing",
    "An interrupt can come between any two steps and use the same value. `Cell` and `RefCell` are not made for that, and Rust does not let them into a `static`.",
    &[
        "For a number or a yes and no: `AtomicU32` and `AtomicBool`.",
        "For anything else: `critical_section::Mutex<RefCell<...>>` around it.",
        "If only `main` uses it, make it a `let mut` there.",
    ],
    Some("const-and-static"),
);

// -------------------------------------------------------------------- how a sketch begins and ends

pub(super) const MARKED_TWICE: Help = help(
    "`#[entry]` stands here twice",
    "`#[entry]` marks the one function the chip begins with, and once is enough. The compiler takes the second one for a part of the function.",
    &[
        "Take one of the two lines out.",
    ],
    Some("first-light"),
);

pub(super) const MARK_WRITTEN: Help = help(
    "A mark is written `#[ ... ]`",
    "A mark such as `#[entry]` says something about what stands right below it. The `#` belongs to it. With a `!` behind the `#`, as in `#![no_std]`, it is about the whole sketch and stands at the very top.",
    &[
        "Write `#[entry]` in the line above `fn main`.",
    ],
    Some("first-light"),
);

pub(super) const MAIN_ASYNC: Help = help(
    "`main` waits by itself here, without `async`",
    "An `async` function needs somebody who runs it and wakes it up again. In a sketch with the Liyab libraries nobody does, and nobody has to: `wait_ms(500)` simply waits.",
    &[
        "Write `fn main() -> ! {`.",
    ],
    Some("what-a-future-is"),
);

pub(super) const MAIN_TAKES_NOTHING: Help = help(
    "Nobody hands anything to `main`",
    "The chip begins with `main`. Nothing runs before it that could hand it the board, so the board is started inside, on the first line.",
    &[
        "Write `fn main() -> ! {`, and below it `let mut board = Board::start();`.",
    ],
    Some("the-board"),
);

pub(super) const RETURN_IN_MAIN: Help = help(
    "`main` has nowhere to return to",
    "`return` goes back to whoever called the function, and nobody called `main`: the chip began there. What leaves Arduino's `loop()` early is called `continue` in Rust: go on with the next round.",
    &[
        "Inside the `loop` write `continue;`.",
        "To stop for good write `loop {}`.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const STAYS_HERE: Help = help(
    "A chip's program has nowhere to exit to",
    "On a computer a program hands back to the system when it is done. On a chip there is nothing behind it: a program that is done stays in a loop that does nothing.",
    &[
        "Write `loop {}` where the program is to stop.",
    ],
    Some("first-light"),
);

pub(super) const REMARK_OPEN: Help = help(
    "A remark that begins with `/*` has to be closed",
    "Everything behind the `/*` counts as the remark until a `*/` closes it. Here none does, so the rest of the sketch is a remark too.",
    &[
        "Write `//` for a remark up to the end of the line.",
        "Or close it with `*/`.",
    ],
    None,
);

pub(super) const BLOCK_ENDS: Help = help(
    "A block ends with `}` in Rust",
    "Other languages write `end`, `fi` or `endif` where a block is over. In Rust the brace that opens it has its partner there.",
    &[
        "Write `}` in the place of the word.",
    ],
    Some("choosing-and-repeating"),
);

// ----------------------------------------------------------------------- handed over, copied, lent

pub(super) const NOT_COPIED: Help = help(
    "This value was given away the first time",
    "A type of your own is handed over, not copied. After the call its name is empty, and the next round of the loop finds nothing in it. A small type can say that it may be copied, as a number is.",
    &[
        "Write `#[derive(Clone, Copy)]` in the line above your type.",
        "Or lend it: `&spot` in the call and `&Spot` in the function's own line.",
    ],
    Some("lending-the-light"),
);

pub(super) const CHANGES_A_COPY: Help = help(
    "The function changes only its own copy",
    "A number handed to a function is copied, and what happens to the copy nobody outside sees. To change the number itself, the function borrows it with `&mut`.",
    &[
        "Write `&mut u32` in the function's own line, `*count += 1;` inside, and `add_one(&mut count);` in the call.",
        "Or hand the new number back: `count = add_one(count);`.",
    ],
    Some("lending-the-light"),
);

pub(super) const CHANGED_IN_A_LIST: Help = help(
    "This changes a copy, and the list stays as it was",
    "`for value in list` hands out the values one by one, each as a copy. To change the list itself, borrow it with `&mut` and reach the value with a star.",
    &[
        "Write `for value in &mut list {`, and inside `*value += 1;`.",
    ],
    Some("tuples-and-arrays"),
);

pub(super) const COUNTED_BY_FOR: Help = help(
    "The `for` counts by itself",
    "A `for` gives its name a new value in every round. What is changed inside is gone with the round.",
    &[
        "For bigger steps write `for i in (0..10).step_by(2) {`.",
        "To decide each step yourself, count in a `while`.",
    ],
    Some("choosing-and-repeating"),
);

pub(super) const ADDS_UP: Help = help(
    "`=` keeps only the last value, `+=` adds it up",
    "`sum = value` puts the new value in place of the old one, so in the end only the last value of the list is left. `+=` adds the new one to what is there already.",
    &[
        "Write `sum += value;` inside the `for`.",
    ],
    Some("iterators"),
);

pub(super) const PAIR_TURNED: Help = help(
    "`enumerate` hands out the place first, then the value",
    "Every round gives two things: the number of the place, counted from zero, and what stands there. The names in the brackets are given in that order.",
    &[
        "Write `for (place, value) in list.iter().enumerate() {`.",
    ],
    Some("iterators"),
);

// ----------------------------------------------------------------- a struct and what belongs to it

pub(super) const FUNCTION_IN_IMPL: Help = help(
    "A function with `self` belongs into an `impl` block",
    "`self` is the thing the function is asked of: in `rect.area()` it is `rect`. Which kind of thing that may be, the `impl` block around the function says.",
    &[
        "Write `impl Rect {` in the line above the function, and a closing brace below it.",
    ],
    Some("methods"),
);

pub(super) const FUNCTION_IN_STRUCT: Help = help(
    "A struct lists its parts, and its functions stand in an `impl` block",
    "Rust writes the two apart: `struct Rect` says what it is made of, and `impl Rect` says what it can do.",
    &[
        "Close the struct behind its last part.",
        "Write `impl Rect {` in the line above the function.",
    ],
    Some("methods"),
);

pub(super) const STRUCT_NAMES_KINDS: Help = help(
    "A struct says which kind each part is, not its value",
    "`struct` is only the plan: every `Rect` has a `width`, and it is a whole number. The values come when one is made.",
    &[
        "Write `width: i32,` in the struct.",
        "Give the values where you make one: `Rect { width: 3, height: 4 }`.",
    ],
    Some("structs"),
);

pub(super) const PARTS_BY_NAME: Help = help(
    "Each part of a struct gets its value by name",
    "The order says nothing to Rust here. Every value stands behind the name of its part and a colon, so nobody has to remember which one comes first.",
    &[
        "Write `Spot { x: 3, y: 4 }`.",
    ],
    Some("structs"),
);

pub(super) const TEXT_REPEATED: Help = help(
    "A text cannot be multiplied in Rust",
    "Python makes a longer text out of it. On a chip there is no room set aside for texts that grow, so the piece is printed again and again.",
    &[
        "Print it in a loop: `for _ in 0..10 { print!(\"-\"); }`, and `println!();` behind it ends the line.",
    ],
    Some("text-on-a-chip"),
);

// ---- The edges of a line: a case, a text, a list, a sign. ------------------------------------

pub(super) const SEVERAL_IN_A_CASE: Help = help(
    "Several values in one case stand with `|` between them",
    "One case of a `match` can answer for several values. A single bar stands between them and means or. A comma, `||` or the word `or` is not read there.",
    &[
        "`1 | 2 | 3 => board.led.on(),` does the same for all three.",
    ],
    Some("match"),
);

pub(super) const REST_OF_A_MATCH: Help = help(
    "In a `match`, `_` stands for everything else",
    "`else` belongs to `if`. The last case of a `match` is written with the low line `_`: it takes every value that no case above it named.",
    &[
        "Write `_ =>` where `else` stands, as the last case.",
    ],
    Some("match"),
);

pub(super) const MATCH_OPENS: Help = help(
    "Behind `match` and its value comes the brace",
    "The arrow `=>` belongs to each case inside the braces, not to the `match` itself.",
    &["Take the arrow out: `match count {`. Each case below keeps its own."],
    Some("match"),
);

pub(super) const LET_ONE_NAME: Help = help(
    "One `let` makes one name",
    "C can make several names in one line with commas. In Rust each name gets its own `let` and its own value.",
    &["Write one line for each: `let a = 5;` and below it `let b = 5;`."],
    Some("names-for-values"),
);

pub(super) const QUOTE_IN_TEXT: Help = help(
    "A quotation mark ends the text",
    "A text begins with a quotation mark and ends with the next one. The word behind it is read as code then. A backslash before a mark keeps it in the text.",
    &[
        "Write `\\\"on\\\"` where the marks shall be seen.",
    ],
    Some("text-on-a-chip"),
);

pub(super) const BACKSLASH_IN_TEXT: Help = help(
    "A backslash begins a special letter",
    "In a text `\\n` is a new line and `\\t` a gap. With the letter that stands behind this one, the backslash means nothing.",
    &[
        "Write it twice, `\\\\`, to show one backslash.",
    ],
    Some("text-on-a-chip"),
);

pub(super) const FILE_NOT_THERE: Help = help(
    "This file is not beside the sketch",
    "The files of a sketch lie in the folder beside it. The compiler looks there for this name, letter for letter, and finds none.",
    &[
        "Look at the tabs over the sketch: every file that is there has one.",
        "The plus beside them makes a new file. One from somewhere else goes into the folder: File, Show the data folder.",
        "The name in the line is the whole name, with its end: `index.html`.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const NO_FILES_YET: Help = help(
    "This sketch has no file beside it yet",
    "The files of a sketch lie in the folder beside it. The compiler looks there for this name, and there is none.",
    &[
        "The small plus beside the name of the sketch makes one. Its button \"Put it into the sketch\" writes this line.",
        "One from somewhere else goes into the folder: File, Show the data folder.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const FILE_AS_A_CONSTANT: Help = help(
    "A file gets its name with `const`, and says its type",
    "It is there before the program starts, and the whole sketch can use it. A text is a `&str`, and bytes are a `&[u8]`.",
    &[
        "Write `const INDEX_HTML: &str = include_str!(\"../data/index.html\");`.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const FILE_HAS_ANOTHER_NAME: Help = help(
    "The file has another name",
    "The compiler looks for the name in the line, letter for letter and with its end. The folder beside the sketch has one that is nearly the same.",
    &[
        "Write the name the tab over the sketch shows.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const FILE_BY_ITS_PATH: Help = help(
    "The path of a file begins with `../data/`",
    "Liyab builds the program in a folder of its own. The files beside the sketch are copied there, into a folder called `data`, whatever the sketch is called.",
    &[
        "Write `include_str!(\"../data/index.html\")`.",
        "The button \"Put it into the sketch\", over a file, writes the whole line.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const FILE_NO_TEXT: Help = help(
    "This file is no text",
    "`include_str!` takes in a text: a page, a style, a table. A picture or a sound comes in as its bytes, one number after the other.",
    &[
        "Write `const LOGO_PNG: &[u8] = include_bytes!(\"../data/logo.png\");`.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const FILE_AS_TEXT: Help = help(
    "`include_bytes!` gives bytes, and a text is wanted",
    "It takes a file in as it is, one number after the other. For a page, a style or a table there is `include_str!`, which gives the text.",
    &[
        "Write `include_str!` where the file is a text.",
        "For a picture the type is `&[u8]`.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const FILE_AS_BYTES: Help = help(
    "`include_str!` gives a text, and bytes are wanted",
    "A text says `&str` as its type. `&[u8]` is a row of bytes, as a picture has them, and `include_bytes!` gives those.",
    &[
        "Write `&str` for a text.",
        "For a picture take it in with `include_bytes!`.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const FILE_IS_LENT: Help = help(
    "A file comes in as `&str`",
    "The text goes into the flash of the chip together with the program, and stays there. `&str` lends it to whoever reads it, so no memory has to be found for it.",
    &[
        "Write `const INDEX_HTML: &str = include_str!(\"../data/index.html\");`.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const PATH_WITH_SLASHES: Help = help(
    "A path is written with `/`",
    "Windows shows `\\` between two folders. In a text of Rust that sign begins a special letter. `/` works on every computer.",
    &[
        "Write `\"../data/index.html\"`.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const PATH_IN_MARKS: Help = help(
    "The path stands between quotation marks",
    "It is a text for the compiler to read. Without the marks its letters are taken for names and signs of the program.",
    &[
        "Write `include_str!(\"../data/index.html\")`.",
    ],
    Some("files-beside-the-sketch"),
);

pub(super) const FILE_WITH_A_NAME: Help = help(
    "A file is taken in with `include_str!`",
    "In C, `#include` pastes a file into the program as if it were code. A page or a table comes in as a text here, and gets a name.",
    &[
        "Write `const INDEX_HTML: &str = include_str!(\"../data/index.html\");`.",
    ],
    Some("files-beside-the-sketch"),
);

// What builds, and still goes wrong: `tips.rs`. Each is said before the program is on the board.

pub(super) const PIN_NOT_FREE: Help = help(
    "This board has no such pin for a program",
    "Some numbers belong to the flash memory or to the USB, and some lead nowhere. The program builds, and stops at this line when it runs.",
    &[
        "The Board tab shows every pin and which ones are free.",
        "`PIN_A`, `PIN_B`, `PIN_C` and `PIN_D` are free pins on every board.",
    ],
    Some("pins-by-number"),
);

pub(super) const CANNOT_MEASURE: Help = help(
    "This pin cannot measure a voltage",
    "Only a few pins of a chip lead to the part that measures. The program builds, and stops at this line when it runs.",
    &[
        "Write `ANALOG`: on every board it is a pin that can.",
        "The Board tab shows which others can.",
    ],
    Some("analog-input"),
);

pub(super) const ONLY_LISTENS: Help = help(
    "This pin can only listen",
    "A few pins of this chip have nothing in them that drives a wire. The program builds, and the part on this pin never does anything.",
    &[
        "Take another pin: `PIN_A`, `PIN_B`, `PIN_C` and `PIN_D` can drive a wire on every board.",
        "This one is good for a knob or a sensor that is only read.",
    ],
    Some("pins-by-number"),
);

pub(super) const NOT_HELD_HIGH: Help = help(
    "This pin has no pull-up resistor inside",
    "Other pins of the chip hold a button high by themselves. This one cannot: with nothing pressed its wire hangs in the air, and the button seems to press itself.",
    &[
        "Take another pin: `PIN_A`, `PIN_B`, `PIN_C` and `PIN_D` have the resistor on every board.",
        "Or put a resistor of 10 kΩ from this pin to 3V3.",
    ],
    Some("pins-by-number"),
);

pub(super) const NO_SERIAL_PORT: Help = help(
    "These two pins are no serial port of this chip",
    "Here a serial port has pins of its own, and no others will do. The program builds, and stops at this line when it runs.",
    &[
        "Write `board.serial(RX, TX, 9600)`: on every board these two are a port.",
        "The pin that listens comes first. The wire from TX of the part ends there.",
    ],
    Some("a-part-that-talks"),
);

pub(super) const NO_PORT_LEFT: Help = help(
    "This chip has no serial port left",
    "One of its ports goes to the computer, and the rest are for parts: one on an ESP32-C3, a C6 and an S2, two on an ESP32, an S3 and an RP2040. The program builds, and stops at this line when it runs.",
    &[
        "Look for the second part with I2C: many parts share the two wires of an I2C bus.",
        "Or take a board whose chip has two ports for parts.",
    ],
    Some("a-part-that-talks"),
);

pub(super) const ALL_IS_A_HUNDRED: Help = help(
    "This is more than all of it",
    "Arduino counts from 0 to 255 how much of the time a pin is on, and MicroPython to 1023 or 65535. The Liyab libraries count in percent. A larger number is taken as 100, and then the pin is simply on.",
    &[
        "Half is `percent(50)`, where Arduino writes 128.",
        "For finer steps `kilo` counts from 0 to 1000.",
    ],
    Some("part-of-the-time"),
);

pub(super) const TWO_SCALES: Help = help(
    "Two scales that do not fit: 0 to 1000, and 0 to 100",
    "A knob gives 0 to 1000, and this word takes 0 to 100. Everything above 100 is taken as 100, so a small turn of the knob is all of it already.",
    &[
        "Divide by ten: `lamp.percent(knob.kilo() / 10);`.",
        "Or use the same scale on both sides: `lamp.kilo(knob.kilo());`.",
    ],
    Some("part-of-the-time"),
);

pub(super) const NO_SUCH_BEAT: Help = help(
    "A pin cannot beat at this pace",
    "The part of the chip that switches the pin has a slowest and a fastest beat. What lies outside is moved to the nearer end.",
    &[
        "To see a light blink, switch it in the loop: `board.led.toggle();` and `wait_ms(500);`.",
        "A light wants 200 beats a second or more, a small motor about 1000, a servo 50.",
    ],
    Some("part-of-the-time"),
);

pub(super) const MADE_IN_EVERY_ROUND: Help = help(
    "This part is made anew in every round of the loop",
    "In the second round its pin is taken already, by the part of the first. The program stops there, and says so in the serial monitor.",
    &[
        "Make it once, above the `loop`, and use it inside.",
    ],
    Some("the-board"),
);

pub(super) const PIN_TAKEN_TWICE: Help = help(
    "One pin cannot be given to two parts",
    "The program builds, and stops when it comes to the second one.",
    &[
        "Give the second part a pin of its own, on the board and in the sketch.",
        "Where one part is meant, make it once and use the same name again.",
    ],
    Some("pins-by-number"),
);

pub(super) const PIN_OF_THE_LIGHT: Help = help(
    "The light on the board has this pin already",
    "`Board::start()` takes the pin of its own light. The program builds, and stops at this line when it runs.",
    &[
        "Use the light by its name: `board.led.on();`.",
        "For an LED of your own take another pin, such as `PIN_A`.",
    ],
    Some("the-light"),
);

pub(super) const PIN_OF_THE_BUTTON: Help = help(
    "The button on the board has this pin already",
    "`Board::start()` takes the pin of its own button. The program builds, and stops at this line when it runs.",
    &[
        "Ask the button by its name: `board.button.is_pressed()`.",
        "For a button of your own take another pin, such as `PIN_A`.",
    ],
    Some("the-button"),
);

pub(super) const STARTED_AGAIN: Help = help(
    "The board is started a second time",
    "`Board::start()` hands out the board once. The program builds, and stops when it comes to this line.",
    &[
        "Keep the first `let mut board = Board::start();` and take this one out.",
    ],
    Some("the-board"),
);

pub(super) const SIGN_BEFORE_EQUALS: Help = help(
    "The sign stands before the `=`",
    "`count =- 1` makes count minus one, whatever it was before. `count -= 1` takes one away from it.",
    &[
        "Write `count -= 1;` to take one away, and `count += 1;` to add one.",
    ],
    Some("names-for-values"),
);

pub(super) const NEVER_SHOWN: Help = help(
    "The lights wait for `show`",
    "What a strip is told is kept on the board first, so that all of its lights change at once. `show` sends it down the wire. Without it the strip stays dark.",
    &[
        "Write `strip.show();` behind the last color. Where the colors change in a loop, it belongs into the loop.",
    ],
    Some("a-strip-of-lights"),
);

pub(super) const TOO_FAST_TO_SEE: Help = help(
    "This goes too fast for an eye",
    "A chip runs through these lines in a few millionths of a second. Without a wait the light looks as if it were always on, or always off.",
    &[
        "Put `wait_ms(500);` behind each change of the light.",
    ],
    Some("time-and-printing"),
);

pub(super) const LETTER_BEFORE_TEXT: Help = help(
    "No letter stands before the text",
    "Python writes `f\"...\"` to put values into a text. `println!` looks into the braces of every text by itself.",
    &["Take the letter out: `println!(\"{count}\");`."],
    Some("the-chip-talks-back"),
);

pub(super) const CODE_IN_BRACES: Help = help(
    "Only a name can stand in the braces of a text",
    "A sum or a question is not worked out inside a text. An empty pair of braces holds the place, and the value comes behind the text, after a comma.",
    &[
        "Write `println!(\"{}\", count + 1);`.",
    ],
    Some("the-chip-talks-back"),
);

pub(super) const BRACES_SHOWN: Help = help(
    "Braces in a text hold a place for a value",
    "What stands between them is looked for as a name. To show a brace itself, it is written twice.",
    &["Write `{{` and `}}` where one brace each shall be seen."],
    Some("the-chip-talks-back"),
);

pub(super) const PLUS_THEN_EQUALS: Help = help(
    "The plus comes first: `+=`",
    "`count =+ 1` is read as: count becomes plus one. It would be 1 every time and never count on.",
    &["Write `count += 1;`."],
    Some("names-for-values"),
);

pub(super) const PLACE_BY_PLACE: Help = help(
    "A list of lists is asked twice",
    "The first pair of brackets picks one of the lists, the second the place in it.",
    &["Write `list[0][1]`."],
    Some("tuples-and-arrays"),
);

pub(super) const EQUALS_BEFORE_THE_VALUE: Help = help(
    "The value stands behind a `=`",
    "Behind the colon stands the kind, and behind the `=` the value the name begins with.",
    &["Write `let count: u32 = 5;`."],
    Some("names-for-values"),
);

// ---- What a thing takes, and which thing it is. ----------------------------------------------

pub(super) const SETTINGS_TOO: Help = help(
    "A pin of `esp-hal` takes its settings too",
    "`Output::new` and `Input::new` take the pin, for an output the level it begins with, and last its settings. `default()` is right for most.",
    &[
        "Put `OutputConfig::default()` behind the last value.",
    ],
    Some("your-first-light"),
);

pub(super) const LIST_BY_PLACE: Help = help(
    "A list is asked with square brackets",
    "Round brackets call a function. A value of a list is reached by its place, counted from 0, in square brackets.",
    &["Write `list[0]` for the first one."],
    Some("tuples-and-arrays"),
);

pub(super) const DELAY_ASKED: Help = help(
    "A delay is a thing that is asked to wait",
    "`Delay` is the plan of it. `Delay::new()` makes one, and that one can wait.",
    &["Write `let delay = Delay::new();` once, and then `delay.delay_millis(500);`."],
    Some("your-first-light"),
);

pub(super) const BUTTON_KNOWS: Help = help(
    "A button answers with pressed or not",
    "The part `Button` looks at its pin by itself, and it knows that low means pressed. There is no level to compare with.",
    &[
        "Write `if board.button.is_pressed() {`.",
    ],
    Some("the-button"),
);

pub(super) const PIN_OF_PERIPHERALS: Help = help(
    "The pins hang on `peripherals`",
    "`esp_hal::init` hands out everything the chip has. Each pin is a part of that.",
    &["Write `peripherals.GPIO8`, with the name your sketch has for it."],
    Some("your-first-light"),
);

pub(super) const LEVEL_OF_A_PIN: Help = help(
    "A level is written `Level::High`",
    "`esp-hal` has its own kind for high and low. It is called `Level`, and its two cases are `High` and `Low`.",
    &["Write `Level::Low` where the pin shall begin low."],
    Some("your-first-light"),
);

// ---- what is there already -------------------------------------------------------------------

pub(super) const HAS_IT_ALREADY: Help = help(
    "This name holds it already",
    "The line further up gave it to this name. There is only one of it, so nothing is left to take a second time, and nothing has to be.",
    &[
        "Take this line out.",
    ],
    Some("who-owns-the-pin"),
);

pub(super) const BUTTON_IS_THERE: Help = help(
    "The button is there already: `board.button`",
    "`Board::start()` sets up the light and the button that sit on the board, and holds their pins. A pin is given out once, so the button is asked for by its name and not by its pin.",
    &[
        "Write `board.button.is_pressed()`.",
        "Take out the line that asks for its pin.",
    ],
    Some("the-button"),
);

pub(super) const PIN_AS_BUTTON: Help = help(
    "A `Pin` knows high and low, a `Button` knows pressed",
    "A pin only says whether it is high or low. A `Button` is made from a pin and holds it high by itself, and pressed means that the button pulls it low. So the button sits between the pin and GND.",
    &[
        "Write `let mut button = Button::at(board.pin(5));`.",
        "The button on the board itself is there already: `board.button.is_pressed()`.",
    ],
    Some("the-button"),
);

pub(super) const LINE_COMES: Help = help(
    "A line comes from `heard()`",
    "Nobody makes a `Line` in a sketch. The board hears one when somebody types in the serial monitor and presses Enter, and `heard()` hands it over, if there is one.",
    &[
        "Write `if let Some(line) = heard() { ... }` in the loop, and ask it between the braces: `line.text()`.",
    ],
    Some("the-board-listens"),
);

/// What is said by the compiler's number alone, where [`crate::explain`] has nothing and no
/// rule of [`crate::slips`] had more to go by.
pub(super) static BY_NUMBER: &[(&str, Help)] = &[
    (
        "E0023",
        help(
            "This case holds another number of values",
            "The brackets behind the name of a case name the values inside it, one name for each. Here there are too few of them, or too many.",
            &["Write one name for each value: `Move::To(x, y) => ...`.", "Put `_` for one you do not need: `Move::To(x, _) => ...`."],
            Some("enums"),
        ),
    ),
    (
        "E0026",
        help(
            "This `struct` has no part of that name",
            "The names between the braces of a pattern are those of the parts of the `struct`, and this is not one of them.",
            &["Check the spelling against the `struct`.", "To give a part another name here: `Spot { x: across, y } => ...`."],
            Some("structs"),
        ),
    ),
    (
        "E0027",
        help(
            "The pattern leaves out a part of the `struct`",
            "A pattern names every part, so that nothing is forgotten when the `struct` gets a new one.",
            &["Name the part that is missing.", "Or say that the rest does not matter: `Spot { x, .. } => ...`."],
            Some("structs"),
        ),
    ),
    (
        "E0040",
        help(
            "`drop` is called with the thing in its brackets",
            "Giving a thing up is not something it does by itself. The function `drop` takes it, and then it is gone.",
            &["Write `drop(lamp);`, not `lamp.drop();`."],
            Some("who-owns-the-pin"),
        ),
    ),
    (
        "E0050",
        help(
            "The trait writes this function another way",
            "A trait gives the first line of each function: what goes in and what comes back. An `impl` has to keep to it word for word.",
            &["Copy the line from the trait, and write only what stands between the braces."],
            Some("traits"),
        ),
    ),
    (
        "E0053",
        help(
            "The trait writes this function another way",
            "A trait gives the first line of each function: what goes in and what comes back. An `impl` has to keep to it word for word.",
            &["Copy the line from the trait, and write only what stands between the braces."],
            Some("traits"),
        ),
    ),
    ("E0054", TRUTH_CAST),
    (
        "E0062",
        help(
            "One part gets its value twice",
            "Between the braces each part of the `struct` stands once. Here one of the names comes a second time, so there would be two values for it.",
            &["Take one of the two out."],
            Some("structs"),
        ),
    ),
    ("E0063", EVERY_FIELD),
    (
        "E0067",
        help(
            "Only a name that can change is counted up",
            "`+=` takes the old value, adds to it and puts the result back. A plain number, or the result of a sum, has no place to put it.",
            &["Write the name in front: `count += 1;`."],
            Some("names-for-values"),
        ),
    ),
    (
        "E0069",
        help(
            "`return` hands nothing back, and this function promised a value",
            "The arrow in the first line of the function says what it gives. A `return` with nothing behind it gives nothing.",
            &["Write the value behind it: `return 0;`.", "Or take the `->` and its type out of the first line."],
            Some("functions"),
        ),
    ),
    (
        "E0072",
        help(
            "This type holds itself, so it would never end",
            "Rust wants to know how much room a value takes. One that has another of its own kind inside, and that one again, has no end.",
            &["On a chip, keep the values in an array, and let each say the place of the next: `next: Option<usize>`."],
            Some("structs"),
        ),
    ),
    (
        "E0080",
        help(
            "This constant cannot be worked out",
            "The compiler works a `const` out while it builds, and ran into something it cannot go on from: a result that does not fit, a division by zero, or a place behind the end of a list.",
            &["Look at the numbers in the line it names."],
            Some("const-and-static"),
        ),
    ),
    (
        "E0107",
        help(
            "The angle brackets hold the wrong number of types",
            "A type such as `heapless::Vec` is told what it holds and how much, between `<` and `>`. Here there are too few of these, or too many.",
            &["For a list of at most 16 bytes: `heapless::Vec<u8, 16>`."],
            Some("generics"),
        ),
    ),
    (
        "E0116",
        help(
            "New words for a type are written where the type was made",
            "`impl Light { ... }` would add to a type from the Liyab libraries. A sketch can do that only for types of its own.",
            &["Write a function that borrows it: `fn blink(lamp: &mut Light) { ... }`.", "Or make a type of your own that holds it: `struct Lamp { light: Light }`."],
            Some("a-part-of-your-own"),
        ),
    ),
    (
        "E0117",
        help(
            "Neither the trait nor the type was made here",
            "`impl ... for ...` needs that one of the two belongs to this sketch. Otherwise two programs could write the same thing in two ways.",
            &["Put the thing into a type of your own, `struct Lamp(Light);`, and write the `impl` for that."],
            Some("traits"),
        ),
    ),
    (
        "E0119",
        help(
            "This is written twice for the same type",
            "A type can do a trait in one way only. Here two places say how: two `impl` blocks, or the `#[derive(...)]` line and an `impl` below it.",
            &["Take one of the two out."],
            Some("traits"),
        ),
    ),
    (
        "E0121",
        help(
            "The type has to be written out here",
            "The first line of a function, a `const` and a `static` say their types in full, because others rely on them.",
            &["Write the type in the place of the `_`. The compiler names it in its message."],
            Some("functions"),
        ),
    ),
    (
        "E0124",
        help(
            "Two parts of this `struct` have the same name",
            "A part is asked for by its name, as in `spot.x`, and that could mean either of the two.",
            &["Give one of them another name."],
            Some("structs"),
        ),
    ),
    (
        "E0204",
        help(
            "Not every part of this can be copied",
            "`Copy` means: the value may be doubled just like that, as a number is. Something inside this type is not of that kind, such as a pin, of which there is only one.",
            &["Take `Copy` out of the `#[derive(...)]` line. Such a value is handed on, or lent with `&`."],
            Some("who-owns-the-pin"),
        ),
    ),
    (
        "E0252",
        help(
            "This name is brought in twice",
            "Two `use` lines bring in the same short name, so the sketch could not say which of the two it means.",
            &["Remove one of the two lines.", "If you need both, give one another name: `use a::Error as BusError;`."],
            Some("one-line-at-the-top"),
        ),
    ),
    (
        "E0255",
        help(
            "This name is brought in, and made here too",
            "A `use` line brings the name in, and the sketch makes something with the same name. Which of the two is meant cannot be told.",
            &["Give your own another name.", "Or bring the other one in under another name: `use a::Error as BusError;`."],
            Some("one-line-at-the-top"),
        ),
    ),
    (
        "E0261",
        help(
            "The mark `'a` is used and nowhere made",
            "A mark such as `'a` says how long something that was lent may be used. Like any other name it has to be made first, in angle brackets behind the name of the function or the struct.",
            &["For a function: `fn longest<'a>(...)`.", "For a struct: `struct Reader<'a> { ... }`."],
            Some("generics"),
        ),
    ),
    (
        "E0267",
        help(
            "`break` and `continue` only work inside a loop",
            "They end a round of the `loop`, `while` or `for` they stand in. A closure, written with `| |`, counts as a function of its own: a loop around it does not help.",
            &["To leave a function or a closure early, write `return`."],
            Some("choosing-and-repeating"),
        ),
    ),
    (
        "E0268",
        help(
            "`break` and `continue` only work inside a loop",
            "They end a round of the `loop`, `while` or `for` they stand in, and here there is none around them.",
            &["To leave a function early, write `return`.", "If there should be a loop, a `}` above may have ended it too early."],
            Some("choosing-and-repeating"),
        ),
    ),
    (
        "E0392",
        help(
            "This letter is promised and never used",
            "The angle brackets say that the type works with a type `T`, and no part of it uses that `T`.",
            &["Take it out of the angle brackets, or give a part this type: `bus: T,`."],
            Some("generics"),
        ),
    ),
    (
        "E0403",
        help(
            "Two names in the angle brackets are the same",
            "Each name between `<` and `>` stands for a type of its own, so each of them needs its own name.",
            &["Give one of them another letter: `fn swap<A, B>(...)`."],
            Some("generics"),
        ),
    ),
    (
        "E0404",
        help(
            "Behind `impl` and before `for` stands a trait, and this is none",
            "`impl Blink for Lamp` means: Lamp can do what the trait Blink asks for. What a struct can do by itself is written without `for`.",
            &["Write `impl Lamp { ... }` for what the struct does by itself."],
            Some("traits"),
        ),
    ),
    (
        "E0405",
        help(
            "There is no trait with this name here",
            "A trait is a list of things a type can do. The one named here is made nowhere in the sketch, and no `use` line brings it in.",
            &["Check the spelling: the names of traits begin with a big letter.", "If it comes from a crate, a `use` line at the top brings it in."],
            Some("traits"),
        ),
    ),
    (
        "E0407",
        help(
            "The trait does not ask for this function",
            "In an `impl ... for` block only the functions of the trait may stand, and this one is not on its list.",
            &["Put it into a second block of its own: `impl Lamp { ... }`."],
            Some("traits"),
        ),
    ),
    (
        "E0408",
        help(
            "Each side of the `|` has to give the same names",
            "`One(x) | Two(y)` is one case. What stands behind the arrow could not know whether there is an `x` or a `y`.",
            &["Use the same name on both sides: `One(x) | Two(x) => ...`.", "Or write two cases."],
            Some("match"),
        ),
    ),
    (
        "E0411",
        help(
            "`Self` only has a meaning inside an `impl`",
            "It is short for the type the `impl` block is about. Out here there is no such block.",
            &["Write the name of the type itself."],
            Some("methods"),
        ),
    ),
    (
        "E0415",
        help(
            "Two values the function takes have the same name",
            "Inside the function the name could mean either of them.",
            &["Give one of the two another name in the first line of the function."],
            Some("functions"),
        ),
    ),
    (
        "E0416",
        help(
            "One name stands twice in this pattern",
            "Each name in a pattern gets the value from its place. With the same name twice it would have to hold two of them.",
            &["Give one of the two another name.", "To ask whether both are the same: `(a, b) if a == b => ...`."],
            Some("match"),
        ),
    ),
    (
        "E0426",
        help(
            "There is no loop with this mark",
            "`'outer` names a loop, so that `break 'outer` can leave it from inside another one. No loop around this line has that name.",
            &["Write the mark in front of the loop: `'outer: loop {`."],
            Some("choosing-and-repeating"),
        ),
    ),
    (
        "E0434",
        help(
            "A function cannot see the names of the function around it",
            "What `main` made with `let` belongs to `main`. Another function sees only what it is handed, and the constants outside.",
            &[
                "Hand it over: `fn blink(lamp: &mut Light) {`, called with `blink(&mut board.led);`.",
                "For a number that never changes, a `const` above all functions is seen by each of them.",
            ],
            Some("functions"),
        ),
    ),
    (
        "E0449",
        help(
            "`pub` is not needed here",
            "What a trait asks for can be used wherever the trait can. So its functions are written without `pub`.",
            &["Take the `pub` out."],
            Some("traits"),
        ),
    ),
    (
        "E0451",
        help(
            "A part of this `struct` is private",
            "Whoever wrote the `struct` did not mark this part with `pub`, so it is not filled in from outside. The type has a function that makes one.",
            &["Look for `new` or a similar word of the type, in the documentation of its crate."],
            Some("structs"),
        ),
    ),
    (
        "E0503",
        help(
            "This is still lent out, so it cannot be used here",
            "Something else holds the right to change it, and uses it again further down. Until then nobody else may touch it.",
            &["Finish with the one that borrowed it first, in a block of its own.", "Or do this line before it is lent."],
            Some("lending-the-light"),
        ),
    ),
    (
        "E0506",
        help(
            "This is still lent out, so it cannot be changed here",
            "Something else is looking at it, and looks again further down. If it changed in between, that look would find something else.",
            &["Move this line behind the last use of what borrowed it.", "For a small value, look at a copy: `let before = count;`."],
            Some("lending-the-light"),
        ),
    ),
    (
        "E0508",
        help(
            "A thing cannot be taken out of a list",
            "The list owns what is in it. A number is simply copied. A light or a pin exists once, and its place in the list would stay empty.",
            &["Use it in its place: `lamps[0].on();`.", "Or borrow it: `let lamp = &mut lamps[0];`."],
            Some("who-owns-the-pin"),
        ),
    ),
    (
        "E0521",
        help(
            "What was only lent is kept for longer",
            "The function borrows this for one call, and hands it on to something that may use it later, when it is long gone.",
            &["Hand the thing itself over instead of lending it: take the `&` away, or write `move` before the closure.", "What must live as long as the program goes into a `static`."],
            Some("who-owns-the-pin"),
        ),
    ),
    (
        "E0527",
        help(
            "The pattern names another number of values than the array has",
            "An array has a fixed length, and the pattern has to say something about each of its values.",
            &["Name all of them, or write `..` for the rest: `let [first, ..] = list;`."],
            Some("tuples-and-arrays"),
        ),
    ),
    (
        "E0528",
        help(
            "The pattern names another number of values than the array has",
            "An array has a fixed length, and the pattern has to say something about each of its values.",
            &["Name all of them, or write `..` for the rest: `let [first, ..] = list;`."],
            Some("tuples-and-arrays"),
        ),
    ),
    (
        "E0530",
        help(
            "This name is taken by something outside",
            "A `static` or a type outside the function has this name already, and a `let` cannot take it over.",
            &["Take another name, in small letters."],
            Some("names-for-values"),
        ),
    ),
    (
        "E0532",
        help(
            "This cannot stand as a case of a `match`",
            "A case is a value that is known when the program is built: a number, a text, a `const`, a case of an `enum`. A name made with `let` is none of these.",
            &["Compare inside the case: `x if x == limit => ...`.", "Or make the name a `const`."],
            Some("match"),
        ),
    ),
    (
        "E0559",
        help(
            "This case has no part of that name",
            "A case of an `enum` can hold parts with names between its braces, and this is not one of them.",
            &["Check the spelling against the list in the `enum`."],
            Some("enums"),
        ),
    ),
    (
        "E0571",
        help(
            "Only `loop` can hand a value out with `break`",
            "A `while` or a `for` can also end by itself, and then there would be no value.",
            &["Keep the value in a name made before the loop, and write `break;` alone."],
            Some("choosing-and-repeating"),
        ),
    ),
    (
        "E0572",
        help(
            "`return` only works inside a function",
            "It leaves the function it stands in, and here there is none around it.",
            &["A `}` above may have ended the function too early: count the braces."],
            Some("functions"),
        ),
    ),
    (
        "E0573",
        help(
            "The name of a type is wanted here, and this is something else",
            "Behind a colon and behind an arrow stands a type, such as `u32` or `State`. A case such as `State::On`, a function or a constant is none.",
            &["Write the type: `fn show(state: State) {`."],
            Some("enums"),
        ),
    ),
    (
        "E0574",
        help(
            "Braces with values make a `struct`, and this name is none",
            "`Name { ... }` makes a value of a `struct`, with a value for each part. What stands here is something else.",
            &["For one case of an `enum` write both names: `State::Moving { speed: 5 }`.", "If the brace should begin a block, something is missing before it."],
            Some("structs"),
        ),
    ),
    (
        "E0583",
        help(
            "The file of this `mod` is not there",
            "`mod motor;` says: the rest stands in a file named `motor.rs`. A sketch in Liyab is one file, so there is none to find.",
            &["Write it in the sketch itself: `mod motor { ... }`, with the code between the braces."],
            None,
        ),
    ),
    (
        "E0585",
        help(
            "A remark with three strokes belongs above something",
            "`///` is a text about what stands right below it, and here nothing does.",
            &["Take one stroke away: `//` is a plain remark."],
            None,
        ),
    ),
    (
        "E0586",
        help(
            "`..=` needs a last number",
            "`0..=10` goes up to 10, and the 10 comes too. Without a number behind it there is no last one.",
            &["Write the last number: `0..=10`.", "Or take `0..`, which goes on without an end."],
            Some("choosing-and-repeating"),
        ),
    ),
    (
        "E0592",
        help(
            "Two functions of this type have the same name",
            "A type has each of its words once. Rust does not choose between two by what they take, as C++ does.",
            &["Give one of the two another name.", "Or take out the one that was left over from copying."],
            Some("methods"),
        ),
    ),
    (
        "E0593",
        help(
            "The closure takes another number of values",
            "Whoever calls a closure hands it something, and the bars `| |` name it, even when it is not used. `critical_section::with` hands over the key to what is locked.",
            &["Write a name between the bars: `critical_section::with(|cs| { ... })`, or `|_|` when you do not need it."],
            Some("closures"),
        ),
    ),
    ("E0610", NUMBER_HAS_NO_PARTS),
    (
        "E0614",
        help(
            "The star follows a reference, and this is the value itself",
            "`*` in front of a name means: go to what was lent. Here nothing was lent, so there is nowhere to go.",
            &["Take the `*` away."],
            Some("lending-the-light"),
        ),
    ),
    ("E0618", NOT_A_FUNCTION),
    (
        "E0624",
        help(
            "This function is kept private by its type",
            "Without `pub` in front, a function can be called only where the type was written.",
            &["In code of your own, write `pub fn` there.", "In a crate, look in its documentation for the public way to do the same."],
            Some("methods"),
        ),
    ),
    ("E0689", NUMBER_NEEDS_KIND),
    (
        "E0733",
        help(
            "An `async` function cannot call itself",
            "It keeps in one place all it needs while it waits. Calling itself, it would have to hold that place inside itself, without an end.",
            &["Use a `loop` instead."],
            Some("what-a-future-is"),
        ),
    ),
    (
        "E0752",
        help(
            "`main` cannot be `async` by itself",
            "An `async` function needs somebody who asks it again and again whether it can go on. That somebody is an executor, and a line above `main` starts it.",
            &["On an ESP32: `#[esp_rtos::main]` above `async fn main(...)`.", "The lesson about futures begins with such a sketch."],
            Some("what-a-future-is"),
        ),
    ),
];

/// Every text that is always the same, for the tests.
#[cfg(test)]
pub(super) const EVERY: &[Help] = &[
    PRELUDE,
    KIT_WORD,
    FIRST_LINES,
    FOR_A_PC,
    EMPTY,
    MAIN_NEVER_ENDS,
    MAIN_ENDS,
    NO_BEGINNING,
    OUTSIDE,
    CRASHED,
    SEMICOLON,
    SEMICOLON_NOT_COLON,
    DECIMAL_POINT,
    NO_COMMA,
    VALUE_MISSING,
    ELSE_ALONE,
    MATCH_ARROW,
    FOR_IN,
    TWO_COMPARISONS,
    TEXT_FIRST,
    MORE_VALUES,
    MORE_PLACES,
    BRACE_IN_TEXT,
    FORMAT_MARK,
    JOINED_WITH_PLUS,
    PRINTLN_ONLY,
    VEC_MACRO,
    RESERVED,
    DIGIT_FIRST,
    DASH_IN_NAME,
    SPACE_IN_NAME,
    SPELLED,
    COLONS_NOT_DOT,
    MACRO_MARK,
    ANY_MACRO_MARK,
    UNKNOWN_CRATE,
    NOT_BROUGHT_IN,
    SEVERAL_HOMES,
    OTHER_SCOPE,
    LET,
    WORD_OF_ANOTHER,
    MARK_MISSING,
    LETTER_IN_NUMBER,
    NO_QUESTION_MARK,
    GIVEN_BUT_NOT_MADE,
    LOOP_IS_ONE_WORD,
    BRACE_OPENS,
    LET_BEFORE_COUNTING,
    BOARD_MISSING,
    BOARD_WITHOUT_A_NAME,
    LIGHT_ON_THE_BOARD,
    BUTTON_ON_THE_BOARD,
    NO_NAME,
    NO_FUNCTION,
    NOT_A_FUNCTION,
    MADE_WITH_NEW,
    STD_WAIT,
    STD_CLOCK,
    FROM_CORE,
    NEEDS_TYPE,
    NEEDS_BRACKETS,
    LEND,
    NO_RETURN_TYPE,
    LAST_SEMICOLON,
    NOTHING_HANDED_BACK,
    NUMBER_IN_QUOTES,
    WHOLE_WANTED,
    FRACTION_WANTED,
    TWO_SIZES,
    MIXED,
    NOT_TRUE_OR_FALSE,
    ONE_EQUALS,
    TWO_KINDS,
    TEXT_WANTED,
    NO_MINUS,
    TRUTH_CAST,
    TRUTH_COUNTED,
    WHICH_TYPE_PARSED,
    NO_VALUE_YET,
    INDEX_USIZE,
    LETTER_OF_TEXT,
    ARRAY_SIZE,
    LIST_NOT_SHOWN,
    NOT_A_RANGE,
    SOME_WANTED,
    OPTION_NOT_SHOWN,
    NOTHING_TO_UNWRAP,
    NO_DISPLAY,
    NO_DEBUG,
    NOT_PRINTED,
    NOT_A_METHOD,
    BRACKETS_MISSING,
    EVERY_FIELD,
    NUMBER_HAS_NO_PARTS,
    NUMBER_NEEDS_KIND,
    OWN_TYPE_COMPARED,
    LINE_IS,
    PIN_NOT_NUMBER,
    PIN_WANTED,
    PIN_IN_CAPITALS,
    PIN_IS_U8,
    PIN_FOR_GOOD,
    WHOLE_BOARD,
    PART_OF_THE_BOARD,
    PART_IS_NO_PIN,
    CHIPS_PIN,
    PINS_ONE_BY_ONE,
    PIN_IN_QUOTES,
    LIST_IN_SQUARE_BRACKETS,
    LIST_OF_FOUR,
    FOUR_LETTERS,
    PIN_WITHOUT_NUMBER,
    I2C_PINS,
    PIN_IS_GONE,
    ONE_PIN_FOR_EACH,
    NUMBERS_IN_THE_LIST,
    PART_MADE_EACH_ROUND,
    ON_THE_BUS,
    BUS_IS_LENT,
    BUS_WITHOUT_A_NAME,
    SAME_WAY_IN_A_LIST,
    NO_PIN_WITH_NUMBER,
    NUMBER_IN_A_FUNCTION,
    PIN_BY_NUMBER,
    NUMBER_FOR_THE_BOARD,
    NO_SUCH_PIN,
    READY_ONCE_MADE,
    BOARD_START,
    ONE_GO,
    STATIC_MUT,
    AWAIT_NOT_NEEDED,
    RANGE_OF_A_CASE,
    BROUGHT_IN_ALREADY,
    DOT_NOT_COLONS,
    TYPE_NOT_THING,
    MADE_BELOW,
    OTHER_FUNCTION,
    SELF_NEEDED,
    NOT_MADE_YET,
    CALLED_HERE,
    BOARD_NAME,
    ASKED_OF_A_THING,
    OTHER_NAME_HERE,
    STRUCT_IN_BRACES,
    CASE_OF_ENUM,
    CHIP_WORD,
    OTHER_CHIP,
    OTHER_HAL,
    OLD_ESP_HAL,
    RENAMED_CRATE,
    PANIC_SETTLED,
    NO_MAP,
    STOP_ON_AN_ESP32,
    OTHER_VERSION,
    NOT_IN_THE_LIBRARIES,
    NUMBER_WANTED,
    TRUTH_WANTED,
    LETTER_AS_NUMBER,
    ITSELF_WANTED,
    IF_GIVES,
    NEEDS_ITS_KIND,
    DIVIDE_BY_ZERO,
    SUM_TOO_BIG,
    NO_MINUS_NEEDED,
    ONLY_NUMBERS,
    LIST_OF_ONE_KIND,
    OTHER_LENGTH,
    ARRAY_STAYS,
    FROM_ZERO,
    WHOLE_STEPS,
    TWO_MARKS,
    TEXT_FOR_GOOD,
    OTHER_WORD,
    STILL_INSIDE,
    STILL_IN_RESULT,
    NO_SUCH_CASE,
    CASE_LEFT_OUT,
    NO_SUCH_FIELD,
    OWN_HAS_NOT,
    HOW_MANY,
    KIT_CALL,
    NO_SUCH_WORD,
    TENTHS,
    READING,
    SET_NOT_GIVEN,
    ELAPSED,
    HEARD_ALONE,
    NOTHING_TO_SHOW,
    NAME_IS_TAKEN,
    TWO_PANICS,
    CONST_MADE,
    SHARED_STATIC,
    LET_IN_IF,
    LET_MAY_FAIL,
    KEEPS_NOTHING,
    ONE_AFTER_THE_OTHER,
    POINTS_TO,
    LIST_USED_UP,
    ASKS_WITH_IS,
    GIVES_NOTHING,
    STANDS_ALONE,
    FLIPPED,
    LETTERS_ONE_BY_ONE,
    ATOMIC_CHANGED,
    BOARD_NOT_WHOLE,
    NOTHING_CAN_FAIL,
    RESULT_NOT_SHOWN,
    ROW_NOT_SHOWN,
    SHOWN_PLAINLY,
    ENUM_NOT_SHOWN,
    PART_SHOWN,
    BITS_OF_A_WHOLE,
    FROM_AND_TO,
    ONE_THING,
    PART_REPEATED,
    FRACTIONS_IN_ORDER,
    COLLECT_ARRAY,
    SUM_KIND,
    LENT_TEXT,
    LENT_LIST,
    NOT_AWAITED,
    OWN_SKILL,
    PIN_OF_THE_CHIP,
    CALLED_OTHERWISE,
    LINE_HAS_TEXT,
    WALK_ALONG,
    BLINK_IS_TWO,
    KNOB_IS_A_NUMBER,
    SERVO_IS_TOLD,
    ENDS_BY_ITSELF,
    SHOWN_AT_ONCE,
    READ_GIVES_BOTH,
    SET_BACK,
    STARTED_ALREADY,
    PIN_PRESSED,
    TEXT_STAYS,
    PIECE_OF_TEXT,
    UNWRAPPED_NOTHING,
    EVEN_OR_ODD,
    ONE_MORE,
    NUMBER_TO_TEXT,
    NO_WORD_HERE,
    SCALE_IN_PAIRS,
    TAKES_NOTHING,
    SOME_HOLDS_ONE,
    CONSTANT_STAYS,
    SUM_NEEDS_KIND,
    ONE_CASE_EMPTY,
    LETTER_FROM_NUMBER,
    SHIFT_TOO_FAR,
    LENGTH_HANDED_IN,
    OWN_PANIC,
    COMPARED_IN_A_CASE,
    NO_PLACE_BELOW_ZERO,
    SMALL_LETTERS,
    NO_THEN,
    ELSE_IF,
    IF_WITHOUT_QUESTION,
    SEMICOLON_BEFORE_BRACE,
    COUNTED_UP,
    FOR_MAKES_ITS_NAME,
    NO_ROUND_BRACKETS,
    NEVER_ENDS,
    SO_MANY_TIMES,
    UNTIL,
    COMPARED_WITH_SIGNS,
    SIGN_IN_ONE_PIECE,
    TWO_ANDS,
    BOTH_SIDES,
    REST_OF_A_DIVISION,
    SUMS_WITH_SIGNS,
    ASKED_OF_THE_THING,
    EQUALS_ALONE,
    LET_BEFORE_MUT,
    TYPE_BEHIND,
    TWICE,
    COMMA_BETWEEN,
    COMMA_AFTER_EACH,
    PRINT_COMMA,
    FIELD_WITH_COLON,
    CALL_BRACKETS,
    CALL_BY_NAME,
    ONE_DOT,
    SEMICOLON_OUTSIDE,
    ENDS_WITH_SEMICOLON,
    UNIT_BEHIND,
    ARROW_TO_THE_TYPE,
    OTHER_SIGN,
    INVISIBLE_LETTER,
    TWO_WORDS,
    PAIR_OF_NAMES,
    EQUAL_IS_TWO,
    CONST_FN,
    SQUARE,
    MARKED_TWICE,
    MARK_WRITTEN,
    MAIN_ASYNC,
    MAIN_TAKES_NOTHING,
    RETURN_IN_MAIN,
    STAYS_HERE,
    REMARK_OPEN,
    BLOCK_ENDS,
    NOT_COPIED,
    CHANGES_A_COPY,
    CHANGED_IN_A_LIST,
    COUNTED_BY_FOR,
    ADDS_UP,
    PAIR_TURNED,
    FUNCTION_IN_IMPL,
    FUNCTION_IN_STRUCT,
    STRUCT_NAMES_KINDS,
    PARTS_BY_NAME,
    TEXT_REPEATED,
    SEVERAL_IN_A_CASE,
    REST_OF_A_MATCH,
    MATCH_OPENS,
    LET_ONE_NAME,
    QUOTE_IN_TEXT,
    BACKSLASH_IN_TEXT,
    PIN_NOT_FREE,
    CANNOT_MEASURE,
    ONLY_LISTENS,
    NOT_HELD_HIGH,
    NO_SERIAL_PORT,
    NO_PORT_LEFT,
    ALL_IS_A_HUNDRED,
    TWO_SCALES,
    NO_SUCH_BEAT,
    SHARE_IS_WHOLE,
    LETTER_THAT_CAME,
    BYTES_WANTED,
    PORT_TAKES_ONE,
    NO_MARK_BEHIND_DOT,
    MOTOR_HAS_NO_ANGLE,
    MADE_IN_EVERY_ROUND,
    PIN_TAKEN_TWICE,
    PIN_OF_THE_LIGHT,
    PIN_OF_THE_BUTTON,
    STARTED_AGAIN,
    SIGN_BEFORE_EQUALS,
    TOO_FAST_TO_SEE,
    NEVER_SHOWN,
    FILE_NOT_THERE,
    NO_FILES_YET,
    FILE_AS_A_CONSTANT,
    FILE_HAS_ANOTHER_NAME,
    FILE_BY_ITS_PATH,
    FILE_NO_TEXT,
    FILE_AS_TEXT,
    FILE_AS_BYTES,
    FILE_IS_LENT,
    PATH_WITH_SLASHES,
    PATH_IN_MARKS,
    FILE_WITH_A_NAME,
    LETTER_BEFORE_TEXT,
    CODE_IN_BRACES,
    BRACES_SHOWN,
    PLUS_THEN_EQUALS,
    PLACE_BY_PLACE,
    EQUALS_BEFORE_THE_VALUE,
    SETTINGS_TOO,
    LIST_BY_PLACE,
    DELAY_ASKED,
    BUTTON_KNOWS,
    PIN_OF_PERIPHERALS,
    LEVEL_OF_A_PIN,
    HAS_IT_ALREADY,
    BUTTON_IS_THERE,
    PIN_AS_BUTTON,
    LINE_COMES,
];
