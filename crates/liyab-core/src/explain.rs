//! What an error means, said to somebody who is new to it.
//!
//! Rust's compiler explains itself better than most, in the words of a programmer:
//! "borrow", "moved", "trait bound", "lifetime". Research on beginners and error messages
//! says the same thing every time (`docs/RESEARCH.md`, section 9): a full sentence, no
//! jargon, short, and what to do next. So each error a student is likely to meet has, here,
//! what it means in plain words and what to try, in the order to try it. The compiler's own
//! message is always shown beside it: this adds to it and never replaces it.
//!
//! The same is done for what the linker, cargo and the upload tool say, which are harder
//! still: they are the walls a beginner hits before the first light blinks.

use crate::runner::Diagnostic;

mod more;
pub use more::{of_the_makers, Makers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Help {
    /// The error in a few words.
    pub title: &'static str,
    /// What it means.
    pub means: &'static str,
    /// What to try, first things first.
    pub try_this: &'static [&'static str],
    /// The lesson about it, by id, when one is written.
    pub lesson: Option<&'static str>,
}

pub(crate) const fn help(
    title: &'static str,
    means: &'static str,
    try_this: &'static [&'static str],
    lesson: Option<&'static str>,
) -> Help {
    Help {
        title,
        means,
        try_this,
        lesson,
    }
}

/// By the compiler's own number for the error.
pub fn of_code(code: &str, message: &str) -> Option<Help> {
    Some(match code {
        "E0382" => help(
            "This value was already given away",
            "In Rust a value has one owner. When you pass it to a function or assign it to another name, it moves there, and the old name is empty. Here the old name is used after the move.",
            &[
                "If the function only needs to use the value, lend it instead: write & (to look) or &mut (to change) in front of it, and in the function's parameter.",
                "If you need it in two places and it is small, like a number, it is copied by itself. A pin or a peripheral is never copied: there is only one of it on the chip.",
                "Look at the line the compiler marks as 'value moved here'. That is where it went.",
            ],
            Some("who-owns-the-pin"),
        ),
        "E0499" => help(
            "Two things want to change this at the same time",
            "Only one part of a program may hold the right to change a value at a time. Here a second &mut is taken while the first is still in use.",
            &[
                "Finish using the first one before taking the second: keep each in its own short block.",
                "If two parts really must share it, the lessons on sharing show the tools made for that.",
            ],
            Some("lending-the-light"),
        ),
        "E0502" => help(
            "Something is reading this while something else wants to change it",
            "While a value is lent out to be read (&), it cannot also be lent out to be changed (&mut). That keeps a reader from seeing it half changed.",
            &["Use the reading borrow for the last time before the line that changes the value."],
            Some("lending-the-light"),
        ),
        "E0505" | "E0507" => help(
            "This value is still lent out, so it cannot be given away",
            "Something still holds a reference to the value, and here it is moved away from under that reference.",
            &["Let the reference end first, or lend the value here too instead of moving it."],
            Some("who-owns-the-pin"),
        ),
        "E0596" => help(
            "This was not declared as something that changes",
            "Rust asks you to say so when a value will change: `let mut` instead of `let`. A light that is switched is changed.",
            &["Add `mut` after `let` where the name is first declared.", "If it is a parameter of a function, it wants `&mut` where it is `&`."],
            Some("when-it-goes-red"),
        ),
        "E0384" => help(
            "A second value is given to a name that was not made to change",
            "`let` makes a name for one value. To give it another later, declare it with `let mut`.",
            &["Add `mut` after `let` where the name is declared."],
            Some("names-for-values"),
        ),
        "E0308" => help(
            "A value of one kind is used where another kind is wanted",
            "Every value in Rust has a type, and they are not mixed by themselves: a u8 is not a u32, a number is not a level of a pin, and a function that never ends (`-> !`) must really never end.",
            &[
                "Read the two types the compiler names: 'expected' is what this place wants, 'found' is what you gave it.",
                "A number of another size is converted on purpose: `x as u32`, or `u32::from(x)`.",
                "If it says it expected `!`, the function must end in a `loop` that never stops.",
            ],
            Some("numbers-have-sizes"),
        ),
        "E0277" if message.contains("`?` operator") => help(
            "The question mark has nobody to hand the failure to",
            "`?` means: if this failed, stop here and hand the failure to whoever called this function. So the function it is in must itself return a `Result` or an `Option`.",
            &["Move the lines into a function that returns `Result`, and deal with the failure where that function is called, with `match` or `if let`."],
            Some("result"),
        ),
        "E0277" if message.contains(": From<") => help(
            "This conversion could lose part of the number, so it is not done quietly",
            "`into()` and `from()` exist only where every value fits: a u8 always fits in a u32. The other way round a large number would have to be cut, and Rust wants you to say what should happen then.",
            &[
                "`u8::try_from(x)` gives a Result: the number if it fits, an error if it does not.",
                "`x as u8` keeps the lowest bits and drops the rest without a word. Use it only when that is what you mean.",
            ],
            Some("converting"),
        ),
        "E0277" if message.contains("cannot be formatted") || message.contains("doesn't implement") => help(
            "This kind of value cannot be printed this way",
            "`{}` prints what is meant for people to read; `{:?}` prints what is meant for the programmer. Not every type has both.",
            &["Try `{:?}` in place of `{}`."],
            None,
        ),
        "E0277" => help(
            "This type cannot do what is asked of it here",
            "A function or an operator asks for a type that has some ability (a trait), and the type you gave does not have it. The compiler names the ability after 'the trait'.",
            &[
                "Read which trait is missing and for which type: often it is the wrong type, and a conversion mends it.",
                "With a pin or a bus, it often means the pin was set up in another mode than the driver wants.",
            ],
            None,
        ),
        "E0425" | "E0412"
            if message.contains("`String`")
                || message.contains("`Vec`")
                || message.contains("`Box`") =>
        {
            help(
                "This type needs memory that grows, and a chip has none to give",
                "`String`, `Vec` and `Box` ask an operating system for more memory as they grow. A small chip has no one to ask. Text that is fixed is a `&str`, and what grows up to a known size comes from the heapless library.",
                &[
                    "For fixed text, write `&str`.",
                    "For text or a list that grows, use `heapless::String<N>` or `heapless::Vec<T, N>`, where N is the most it may hold.",
                ],
                Some("text-on-a-chip"),
            )
        }
        "E0425" if message.contains("cannot find type") => help(
            "There is no type with this name here",
            "A type is named that the program has not brought in.",
            &["Add it to the `use` line of its crate. The compiler often says which line under 'help'."],
            None,
        ),
        "E0004" => help(
            "This match leaves a case out",
            "A `match` must say what happens for every value the thing can have. The compiler names the cases that have no arm.",
            &[
                "Add an arm for each case it names.",
                "Or end with `_ => ...` for everything else. Do that only when everything else really is alike: it also swallows cases that are added later.",
            ],
            Some("match"),
        ),
        "E0046" => help(
            "This impl leaves out part of what the trait asks for",
            "A trait is a list of what a type must be able to do. An `impl` of it has to write every function on that list which has no body of its own.",
            &["Add the functions the compiler names, with the same names and arguments as in the trait."],
            Some("traits"),
        ),
        "E0594" => help(
            "A value that was not made to change is being changed",
            "A `static`, and a name without `mut`, hold one value for good.",
            &[
                "For a name made with `let`, add `mut` after `let`.",
                "A `static` that changes needs a guard, because an interrupt could change it at the same moment: a `Mutex<Cell<u32>>`, or an atomic such as `AtomicU32`.",
            ],
            Some("const-and-static"),
        ),
        "E0070" | "E0067" => help(
            "A value is given to something that cannot hold one",
            "On the left of `=` there has to be a place that can change. A `const`, a number, and what a function hands back are not such places.",
            &["A `const` never changes. If the value has to change, make it a `let mut` inside the function."],
            Some("const-and-static"),
        ),
        "E0369" if message.contains("Option<") => help(
            "This value may not be there, so it cannot be used as if it were",
            "An `Option` is either `Some(value)` or `None`. Sums and comparisons work on the value inside, and Rust makes you say what happens when there is none.",
            &[
                "Take the value out with `if let Some(x) = ...` or with `match`.",
                "Or name a value to use when there is none: `.unwrap_or(0)`.",
            ],
            Some("option"),
        ),
        "E0369" if names_a_type_parameter(message) => help(
            "A type that could be anything cannot be assumed to do this",
            "A single capital letter such as `T` stands for any type at all, and not every type can be compared or added. Say which abilities it must have, and the function may use them.",
            &["Add the ability after the name of the type: `fn largest<T: PartialOrd>(...)`. The compiler says which one under 'help'."],
            Some("generics"),
        ),
        "E0425" => help(
            "There is no value with this name here",
            "The name is not declared in this place. It may be misspelled, declared further down, or declared inside another block.",
            &[
                "Check the spelling: Rust tells big letters from small ones.",
                "A name made inside { } ends at the closing brace. Declare it outside if it is needed outside.",
            ],
            Some("names-for-values"),
        ),
        "E0432" | "E0433" if message.contains("`std`") || message.contains("`std::") => help(
            "There is no `std` on a microcontroller",
            "`std` is the part of Rust that needs an operating system: files, threads, the clock of a PC. A chip has none of that. The part that needs nothing is called `core`, and most of what you want is there under the same name.",
            &["Write `core::` where it says `std::`.", "What grows, like `Vec` and `String`, needs a heap. Until then, use arrays, or the `heapless` crate."],
            None,
        ),
        "E0432" | "E0433" => help(
            "This path does not lead anywhere",
            "A `use` line or a `name::name` path names something that is not there: the crate is not part of the project, or the thing has another name in this version of the crate.",
            &[
                "Check the spelling against the example you took it from.",
                "Crates change their names for things between versions. The examples in Liyab are written for the versions it builds with.",
            ],
            None,
        ),
        "E0463" => help(
            "A crate the program names is not there",
            "If it is `std` or `test`: a microcontroller has no operating system. The program says so with `#![no_std]` as its first line, and tests are run on the computer instead, for the target of the computer. If it is `core`, the part of Rust for this chip is not installed yet. Any other crate is not part of this project.",
            &["Make sure the sketch begins with `#![no_std]` and `#![no_main]`."],
            None,
        ),
        "E0599" => help(
            "This type has no method of that name",
            "The thing in front of the dot cannot do what comes after the dot. Either the name is not quite right, or the thing is not what you think it is.",
            &[
                "Read which type the compiler says it is. A pin that is an input has no `set_high`, an output has no `is_low`.",
                "Some methods come from a trait that must be brought in with a `use` line. The compiler says which, under 'help'.",
            ],
            None,
        ),
        "E0412" => help(
            "There is no type with this name here",
            "A type is named that the program has not brought in.",
            &["Add it to the `use` line of its crate. The compiler often says which line under 'help'."],
            None,
        ),
        "E0423" | "E0424" => help(
            "A name is used as something it is not",
            "For example a type where a value is wanted, or `self` outside a method.",
            &["A struct is made with braces: `Name { field: value }`. A function is called with round brackets."],
            None,
        ),
        "E0061" => help(
            "This function is given the wrong number of things",
            "A function takes exactly the arguments it was written with.",
            &["Count them against the function's own line. Crates add arguments between versions: a pin set-up that took two now takes a configuration as a third."],
            Some("functions"),
        ),
        "E0369" | "E0368" => help(
            "These two cannot be put together with this sign",
            "`+`, `==` and the like work between values of the same number type, not between any two things.",
            &["Convert one side so that both are the same type."],
            Some("numbers-have-sizes"),
        ),
        "E0282" | "E0283" | "E0284" => help(
            "Rust cannot tell which type this is",
            "Usually Rust works a type out from how the value is used. Here it has too little to go on.",
            &["Say the type after the name: `let count: u32 = 0;`."],
            Some("numbers-have-sizes"),
        ),
        "E0106" => help(
            "A reference needs to be told how long it lives",
            "A reference kept in a struct, or handed back from a function, must say what it borrows from. That is written as a lifetime, such as `'a` or `'static`.",
            &["For a driver that lives as long as the program, `'static` is usually what is meant."],
            None,
        ),
        "E0597" | "E0515" | "E0716" => help(
            "This is borrowed for longer than it exists",
            "A reference points at a value that goes away at the end of its block, while the reference is still needed after that.",
            &["Make the value outside the block, so that it lives as long as what points to it.", "Or hand back the value itself, not a reference to it."],
            Some("lending-the-light"),
        ),
        "E0373" => help(
            "A task or closure borrows something that may be gone by then",
            "What runs later, or beside the rest, cannot borrow from a function that may have ended.",
            &["Write `move` in front of the closure, so that it owns what it uses."],
            None,
        ),
        "E0133" => help(
            "This is only allowed where you promise it is safe",
            "Some things the compiler cannot check: writing to a raw address, changing a `static mut`. Rust asks for an `unsafe` block around them, which says: I checked this myself.",
            &["Ask first whether a safe way exists: the HAL gives one for nearly everything.", "If not, put it in `unsafe { }` and write beside it why it is all right."],
            None,
        ),
        "E0015" => help(
            "This cannot be worked out before the program runs",
            "A `const` or a `static` is given its value by the compiler, so only what the compiler can compute is allowed there.",
            &["Make the value inside `main` instead, or use a function that is marked `const`."],
            None,
        ),
        "E0658" | "E0554" => help(
            "This part of Rust is not finished yet",
            "It only works with a nightly compiler. The chip family you chose is built with the stable one.",
            &["Look for the stable way to do the same thing: the examples in Liyab use only that."],
            None,
        ),
        "E0601" => help(
            "The program has no beginning",
            "On a chip nothing calls `main` by itself. The program says `#![no_main]` and marks its starting function for the chip.",
            &["Begin the sketch with `#![no_std]` and `#![no_main]`, and put `#[main]` above `fn main() -> !`."],
            Some("your-first-light"),
        ),
        "E0152" => help(
            "Two things want to be the panic handler",
            "A program has exactly one function that runs when something goes badly wrong. Here two crates each bring one.",
            &["Keep one: either `use esp_backtrace as _;` or a `#[panic_handler]` of your own, not both."],
            None,
        ),
        "E0728" => help(
            "`.await` is used outside an async function",
            "Waiting with `.await` is only possible inside a function declared `async fn`.",
            &["Mark the function `async fn`, and call it with `.await` from another async function or spawn it as a task."],
            None,
        ),
        "E0603" | "E0616" | "E0624" => help(
            "This is private to the crate it is in",
            "The crate has it but does not let programs use it directly.",
            &["Look in the crate's documentation for the public way to do the same."],
            None,
        ),
        "E0605" | "E0606" | "E0604" => help(
            "This cannot be converted with `as`",
            "`as` converts between number types. Other conversions have their own functions.",
            &["For numbers of another size: `u32::from(x)` or `x as u32`. For anything else, look for a `from` or `into`."],
            Some("numbers-have-sizes"),
        ),
        "E0608" => help(
            "This cannot be indexed with [ ]",
            "Square brackets work on arrays and slices.",
            &["Check that the value is an array, and that the index is a `usize`: `list[i as usize]`."],
            None,
        ),
        // Two functions marked as the start of the program are two places to start, and no slip of names.
        "E0428" if message.contains("rt_main") || message.contains("rt__main") => return of_text(message),
        _ => return more::of_code(code),
    })
}

/// Every number that has plain words, for the tests, for the recorder and for the list in the documents.
pub fn codes() -> impl Iterator<Item = &'static str> {
    CODES.iter().chain(more::CODES).copied()
}

/// What Windows and the compiler write when the compiler itself did not come to its end. Seen on
/// 22 December 2026 with an array of 900,000 bytes for a chip that has 400,000: no error, two
/// warnings, and after two minutes only this.
const CRASHES: [&str; 5] = [
    "STATUS_ACCESS_VIOLATION",
    "0xc0000005",
    "STATUS_STACK_BUFFER_OVERRUN",
    "0xc0000409",
    "STATUS_STACK_OVERFLOW",
];

/// Round 20: what the compiler writes for each number, as pieces that all have to stand in its line. A
/// student who asks about an error often copies the line and leaves the number out.
const WORDS_OF_CODES: &[(&[&str], &str)] = &[
    (&["use of moved value"], "E0382"),
    (&["borrow of moved value"], "E0382"),
    (&["borrow of partially moved value"], "E0382"),
    (&["as mutable more than once at a time"], "E0499"),
    (&["because it is also borrowed as"], "E0502"),
    (&["cannot move out of", "because it is borrowed"], "E0505"),
    (&["cannot move out of", "which is behind"], "E0507"),
    (&["cannot move out of", "of a borrowed"], "E0507"),
    (&["cannot borrow", "as mutable, as"], "E0596"),
    (&["cannot assign twice to immutable variable"], "E0384"),
    (&["cannot assign to immutable argument"], "E0384"),
    (&["cannot assign to `"], "E0594"),
    (&["mismatched types"], "E0308"),
    (&["the trait bound", "is not satisfied"], "E0277"),
    (&["doesn't implement `"], "E0277"),
    (&["is not an iterator"], "E0277"),
    (&["the `?` operator can only be used"], "E0277"),
    (&["cannot be indexed by `"], "E0277"),
    (&["cannot calculate the remainder of `"], "E0277"),
    (&["cannot subtract `"], "E0277"),
    (&["cannot add-assign `"], "E0277"),
    (&["can't compare `"], "E0277"),
    (&["cannot divide `"], "E0277"),
    (&["cannot multiply `"], "E0277"),
    (&["cannot find value"], "E0425"),
    (&["cannot find function"], "E0425"),
    (&["cannot find type"], "E0412"),
    (&["unresolved import"], "E0432"),
    (&["failed to resolve"], "E0433"),
    (&["cannot find module or crate"], "E0433"),
    (&["can't find crate for"], "E0463"),
    (&["no method named"], "E0599"),
    (&["no function or associated item named"], "E0599"),
    (&["no variant or associated item named"], "E0599"),
    (&["expected function, found macro"], "E0423"),
    (&["expected function, tuple struct or tuple variant, found"], "E0423"),
    (&["expected value, found struct"], "E0423"),
    (&["expected value, found macro"], "E0423"),
    (&["expected value, found enum"], "E0423"),
    (&["expected value, found module"], "E0424"),
    (&["argument", "supplied"], "E0061"),
    (&["binary operation", "cannot be applied to type"], "E0369"),
    (&["binary assignment operation", "cannot be applied to type"], "E0368"),
    (&["type annotations needed"], "E0282"),
    (&["missing lifetime specifier"], "E0106"),
    (&["does not live long enough"], "E0597"),
    (&["cannot return reference to"], "E0515"),
    (&["cannot return value referencing"], "E0515"),
    (&["temporary value dropped while borrowed"], "E0716"),
    (&["may outlive the current function"], "E0373"),
    (&["is unsafe and requires unsafe"], "E0133"),
    (&["cannot call non-const"], "E0015"),
    (&["use of unstable"], "E0658"),
    (&["may not be used on the stable release channel"], "E0554"),
    (&["`main` function not found"], "E0601"),
    (&["found duplicate lang item"], "E0152"),
    (&["is only allowed inside `async`"], "E0728"),
    (&["field `", "is private"], "E0616"),
    (&["is private"], "E0603"),
    (&["non-primitive cast"], "E0605"),
    (&["casting `", "is invalid"], "E0606"),
    (&["can be cast as `char`"], "E0604"),
    (&["cannot index into a value of type"], "E0608"),
    (&["non-exhaustive patterns"], "E0004"),
    (&["not all trait items implemented"], "E0046"),
    (&["invalid left-hand side of assignment"], "E0070"),
];

/// The number of an error by the words of the compiler alone: `E0499` for "cannot borrow `x` as mutable
/// more than once at a time".
pub fn code_of(text: &str) -> Option<&'static str> {
    more::WORDS_OF_CODES
        .iter()
        .chain(WORDS_OF_CODES)
        .find(|(pieces, _)| pieces.iter().all(|piece| text.contains(piece)))
        .map(|(_, code)| *code)
}

/// Whether this is a line that a program, a chip or a tool wrote, and nobody writes by hand.
pub fn is_a_line(text: &str) -> bool {
    const OF_TOOLS: [&str; 6] =
        ["undefined symbol: ", "undefined reference to ", "(os error 5)", "will not fit in region", "Failed to connect", "Error while connecting to device"];
    let is_of_a_tool = || !text.contains('?') && OF_TOOLS.iter().any(|piece| text.contains(piece)) && of_text(text).is_some();
    more::of_a_line(text).is_some() || kinds_that_differ(text) || is_of_a_tool()
}

/// "expected `u32`, found `i32`": the line under the mark, without the one above it that says mismatched types. "expected
/// `;`, found `}`" is about marks, and no kind of value.
fn kinds_that_differ(text: &str) -> bool {
    let text = text.trim().trim_start_matches("error: ");
    let is_a_kind = |rest: &str| rest.starts_with(|letter: char| letter.is_ascii_alphabetic() || "&[(!".contains(letter)) && !rest.starts_with("!`");
    text.strip_prefix("expected `").is_some_and(is_a_kind) && text.split_once("`, found `").is_some_and(|(_, rest)| is_a_kind(rest))
}

/// By what a tool wrote, when there is no number: warnings, the linker, cargo, the upload.
pub fn of_text(text: &str) -> Option<Help> {
    let has = |part: &str| text.contains(part);
    // What the compiler says first, with or without the word it puts before it.
    let begins = |part: &str| text.strip_prefix("error: ").unwrap_or(text).starts_with(part);
    if kinds_that_differ(text) {
        return of_code("E0308", "");
    }
    // A compiler that fell over says "process didn't exit successfully" as well, and that is the smaller news.
    let fell_over = CRASHES.iter().any(|part| has(part));
    if let Some(help) = more::of_a_line(text).filter(|_| !fell_over) {
        return Some(help);
    }
    Some(if has("still holds a placeholder") {
        // Liyab's own refusal (`placeholders.rs`): an upload was asked for, and the sketch
        // still says YOUR_WIFI_NAME where the name of a network goes.
        help(
            "The name and password of your network are not in yet",
            "A program that joins Wi-Fi has to be told which network and its password, and only you know them. Where they go, the sketch holds a placeholder in capitals. With a placeholder in it the board could never join, so the sketch was not sent.",
            &[
                "Where it says YOUR_WIFI_NAME, put the name of your network, which is also called its SSID. Write it exactly as your phone shows it in its list of networks: capitals and spaces count.",
                "Where it says YOUR_WIFI_PASSWORD, put the password of that network.",
                "The board joins 2.4 GHz networks only. If your router has two names, take the one that does not end in 5G.",
                "Verify works with the placeholders as they are, so the program can be checked before you fill them in.",
                "Your password is now in the sketch. Put the placeholders back before you give the sketch to somebody else.",
            ],
            Some("joining-wifi"),
        )
    } else if has("could not be opened") && has("No board is waiting for a program") {
        // A board that takes a file is asked through its port to become a drive. When the
        // port will not open, the board is never asked, and no drive comes. Seen on a real
        // RP2040-Zero on 14 December 2026, and what was said then was only the second half:
        // hold the button. The first half is the cause.
        help(
            "The board could not be asked to take a program",
            "Liyab asks a running board through its port to restart as a drive. The port would not open, which nearly always means another program has it open. So the board was never asked, and it runs what it ran.",
            &[
                "Close anything else that listens to the board: another serial monitor, the Arduino IDE, a second window of Liyab. Then upload again.",
                "Or do by hand what could not be asked: hold BOOT, press and let go of RESET (or plug the cable in), then let go of BOOT. The board appears as a drive. Then upload again.",
            ],
            Some("a-board-that-is-a-drive"),
        )
    } else if has("No board is waiting for a program") {
        help(
            "The board is not showing up as a drive",
            "A board of this kind takes a program as a file. For that it must be in its loader, where the computer sees it as a small drive called RPI-RP2.",
            &[
                "Hold the button marked BOOT or BOOTSEL, plug the USB cable in, then let go: the drive appears.",
                "On a board with a RESET button: hold BOOT, press and let go of RESET, then let go of BOOT.",
                "If no drive appears, the cable may be one that only charges. Try another.",
            ],
            Some("a-board-that-is-a-drive"),
        )
    } else if fell_over {
        crate::slips::words::CRASHED
    } else if has("duplicate lang item") && has("panic_impl") {
        help(
            "Two parts of the program both say what to do when it goes badly wrong",
            "A program has one panic handler. The Liyab kit brings one, which writes what happened to the serial monitor, and this sketch names another.",
            &["Remove the line `use panic_halt as _;` (or `use esp_backtrace as _;`) from a sketch that begins with `use liyab::prelude::*;`."],
            Some("what-the-kit-does-for-you"),
        )
    } else if has("esp_app_desc") && (has("duplicate symbol") || has("multiple definition") || has("defined multiple times")) {
        help(
            "The program says twice what it is",
            "The loader of the chip reads one small description of the program. The Liyab kit writes it, and this sketch writes it again.",
            &["Remove the line `esp_bootloader_esp_idf::esp_app_desc!();` from a sketch that begins with `use liyab::prelude::*;`."],
            Some("what-the-kit-does-for-you"),
        )
    } else if has("panic_handler") && has("required") {
        help(
            "The program does not say what to do when something goes badly wrong",
            "On a PC a program that fails prints a message and ends. A chip has nowhere to print and nothing to return to, so the program must bring its own answer: a panic handler.",
            &["Add `use esp_backtrace as _;` near the top: it prints what happened over the serial port and stops."],
            None,
        )
    } else if has("can't find crate for `std`") || has("can't find crate for `core`") {
        help(
            "The program is being built as if for a PC",
            "A chip has no operating system, so the big standard library `std` does not exist for it.",
            &["Begin the sketch with `#![no_std]` and `#![no_main]`.", "If `core` is missing, the part of Rust for this chip is not installed: see Tools."],
            None,
        )
    } else if begins("expected `;`") {
        // The slips of typing. The compiler has no number for most of them, and until 21
        // December 2026 Lia had no words: a sketch with a quotation mark left open, or a
        // bracket, got "I have no plain words for this one yet". They are the first
        // errors anyone makes.
        help(
            "A semicolon is missing",
            "In Rust a statement ends with a semicolon, as a sentence ends with a full stop. The compiler read on past the end and met something that cannot follow.",
            &["Put `;` at the end of the line before the mark. The mark is where the compiler noticed, and that is often one line late."],
            Some("when-it-goes-red"),
        )
    } else if has("unclosed delimiter") {
        help(
            "A bracket is opened and never closed",
            "Every `{`, `(` and `[` has a partner that closes it. One of them has none, so the compiler came to the end of the sketch while still inside it.",
            &[
                "Look at the line the compiler marks as unclosed. Its partner is missing somewhere below it.",
                "Count the brackets of the function the mark is in: each `{` needs a `}`.",
            ],
            Some("when-it-goes-red"),
        )
    } else if has("unexpected closing delimiter") || has("mismatched closing delimiter") {
        help(
            "A bracket closes something that was not opened",
            "There is one closing bracket too many, or it is of another kind than the one that was opened: a `)` where a `}` belongs.",
            &[
                "If the bracket that is marked is one too many, remove it.",
                "If it is of the wrong kind, find its partner above and make the two the same kind.",
            ],
            Some("when-it-goes-red"),
        )
    } else if has("unterminated double quote") {
        help(
            "A text is opened with a quotation mark and never closed",
            "A text in a program stands between two `\"`. The second is missing, so everything after the first was read as text, to the end of the sketch.",
            &["Put `\"` where the text ends, on the line that is marked."],
            None,
        )
    } else if has("character literal may only contain one codepoint") {
        help(
            "Single quotation marks hold one letter",
            "`'a'` is one letter. A word or a sentence is a text, and a text stands between double quotation marks.",
            &["Write the text with double quotation marks: `\"hello\"`."],
            None,
        )
    } else if has("unknown start of token") {
        help(
            "There is a letter here that Rust does not use",
            "Often it is a curly quotation mark or a long dash that came along when the line was copied from a document or a web page. They look like the plain ones and are other letters.",
            &[
                "Type the mark again on the keyboard, in the place of the one that is marked.",
                "Inside a text between quotation marks, and in a comment, any letter may stand.",
            ],
            None,
        )
    } else if has("defined multiple times") && (has("rt_main") || has("rt__main")) {
        help(
            "The sketch has two places to start",
            "`#[entry]` marks the one function a chip begins with. In this sketch two functions are marked.",
            &["Keep `#[entry]` on one function. Take it off the other, or remove that function."],
            None,
        )
    } else if has("is defined multiple times") {
        help(
            "Two things have the same name",
            "A function, a constant or a type is written twice under one name, and the compiler cannot know which of the two is meant.",
            &["Give one of the two another name, or remove the one that was left over from copying."],
            Some("names-for-values"),
        )
    } else if begins("cannot find macro") {
        help(
            "This word with `!` after it is not known",
            "A word that ends in `!` is a macro, as `println!` is. No macro of this name is in reach: it is mistyped, or the line that brings it in is missing.",
            &[
                "Check how it is spelt: `println!` has no gap and no line under it.",
                "With the Liyab kit, `println!` comes with `use liyab::prelude::*;` at the top of the sketch.",
            ],
            None,
        )
    } else if [
        "expected one of",
        "expected expression",
        "expected item",
        "expected identifier",
        "expected pattern",
        "expected `",
        "expected type, found `",
    ]
    .iter()
    .any(|start| begins(start))
    {
        // What the reader of the language says. "expected value, found struct" and its
        // like come later, from the part that knows what a name stands for, and have
        // numbers.
        help(
            "Rust could not read this line",
            "The words stand in an order the language does not have. The message names what the compiler expected at the mark, and what it found there.",
            &[
                "Look at the mark and at the line before it: a missing `;`, `)` or `}` is noticed one line late.",
                "Compare the line with one like it in an example, piece by piece.",
            ],
            Some("when-it-goes-red"),
        )
    } else if has("literal out of range") {
        help(
            "This number does not fit in the type",
            "Every number type has a largest value: 255 for a u8, 65535 for a u16. A number written in the program that is larger can never be stored there.",
            &["Use a type with more room, such as u16 or u32, or a smaller number."],
            Some("numbers-have-sizes"),
        )
    } else if has("this arithmetic operation will overflow") {
        help(
            "This sum can never fit in its type",
            "The compiler worked the sum out while building, and the answer is too large, or too small, for the type it would be stored in.",
            &["Do the sum in a type with more room, or say what should happen at the edge: `wrapping_add`, `saturating_add` or `checked_add`."],
            Some("integer-overflow"),
        )
    } else if has("this operation will panic at runtime") {
        help(
            "This line would stop the program every time it ran",
            "The compiler can see that it cannot work: a place in an array that is not there, or a division by zero. On a chip that would be a panic, so it refuses to build it.",
            &["Read what it says after 'panic at runtime', and mend the number: a place in an array of 3 is 0, 1 or 2."],
            Some("panic"),
        )
    } else if has("futures do nothing unless") {
        help(
            "This job is described and never done",
            "Not an error, but this future was dropped without being polled. For example, making a timer sets a deadline. Throwing it away does not pause your task.",
            &["To wait here inside an async function, put `.await` before the semicolon. Using `let _ =` only hides the warning."],
            Some("what-a-future-is"),
        )
    } else if has("unused variable") {
        help(
            "This name is never used",
            "Not an error. Rust tells you because it is often a slip.",
            &["Use it, remove it, or begin its name with _ to say it is on purpose."],
            None,
        )
    } else if has("unused import") {
        help(
            "This `use` line brings in something that is never used",
            "Not an error.",
            &["Remove it, or the part of it that is named."],
            None,
        )
    } else if has("does not need to be mutable") {
        help(
            "`mut` is not needed here",
            "Not an error. The value is never changed.",
            &["Remove `mut`."],
            None,
        )
    } else if has("unreachable") {
        help(
            "Nothing can ever get to this line",
            "Not an error. What comes after a `loop` that never ends is never run.",
            &["Move it before the loop, or remove it."],
            None,
        )
    } else if has("never read") || has("is never used") {
        help(
            "This is made and then never used",
            "Not an error. Rust tells you because it is often a slip.",
            &["Use it or remove it."],
            None,
        )
    } else if has("will not fit in region") || has("overflowed by") {
        help(
            "The program is too large for the chip",
            "The linker could not fit the program into the chip's memory.",
            &[
                "Remove what is not needed: a crate that is named but not used still takes room.",
                "On a small chip, printing numbers with fractions is costly. Print whole numbers.",
            ],
            None,
        )
    } else if has("undefined symbol: _stack_start") || has("linkall.x") {
        help(
            "The linker was not told how the chip's memory is laid out",
            "A file that describes the chip's memory is missing from the build. Liyab writes it into every project it makes.",
            &["Verify once more. If it stays, tell whoever looks after Liyab: this should not happen."],
            None,
        )
    } else if has("undefined symbol: esp_app_desc") || has("esp_app_desc") && has("undefined") {
        help(
            "The program does not introduce itself to the chip's start-up code",
            "Before your program, a small program called the bootloader runs. It wants to read a description of what it is about to start.",
            &["Add the line `esp_bootloader_esp_idf::esp_app_desc!();` above `main`."],
            Some("your-first-light"),
        )
    } else if has("undefined symbol") || has("undefined reference") {
        help(
            "A piece the program needs was never built in",
            "The program calls something by name, and nothing with that name is part of it. Often a crate is used with a feature switched off.",
            &["Read the name after 'undefined symbol': it usually says which crate it belongs to."],
            None,
        )
    } else if has("linking with") && has("failed") {
        help(
            "The last step, joining the pieces into one program, failed",
            "The compiler made every piece, and the linker could not put them together. The lines above this one say why.",
            &["Look at the first line above that begins with 'error' or 'undefined'."],
            None,
        )
    } else if has("is not installed") && has("toolchain") {
        help(
            "The Rust for this chip is not installed",
            "Each kind of processor needs its own part of Rust.",
            &["Press Get ready in the Tools list on the left. Liyab fetches what this board needs into its own folder and leaves any other Rust alone."],
            None,
        )
    } else if has("may not be installed") || has("can't find crate for") {
        help(
            "The part of Rust for this processor is not installed",
            "Rust is installed, but not the piece that makes code for this chip.",
            &["Press Get ready in the Tools list on the left: Liyab adds the piece for this chip."],
            None,
        )
    } else if has("failed to download")
        || has("failed to get")
        || has("Could not resolve host")
        || has("network") && has("error")
    {
        help(
            "The crates could not be fetched from the internet",
            "Each crate is downloaded once, the first time a sketch needs it, and kept. This sketch needs one that is not on this computer yet.",
            &["Check the connection and press Verify again. Sketches that need nothing new build without the internet."],
            None,
        )
    } else if has("Blocking waiting for file lock") {
        help(
            "Another build is using the same folder",
            "Cargo lets one build at a time work in a folder, and waits.",
            &["Wait. If nothing else is building, close other windows of Liyab."],
            None,
        )
    } else if has("Access is denied")
        || has("Permission denied")
        || has("in use")
        || has("being used by another")
        // What espflash 4.4.0 says on Windows when a monitor has the port open: seen on
        // a real ESP32-C3 on 14 December 2026. It goes on to say "Error while connecting
        // to device", which is also what it says of a chip that does not answer, so this
        // is asked first.
        || has("Failed to open serial port")
    {
        help(
            "Another program is holding the port",
            "A serial port can be open in one program at a time.",
            &[
                "Close anything else that talks to the board: another serial monitor, the Arduino IDE, a slicer or CAD program that grabs ports.",
                "Unplug the board, plug it in again, and try once more.",
            ],
            None,
        )
    } else if has("Error while connecting to device")
        || has("Timed out waiting for packet")
        || has("Failed to connect")
        || has("serial port") && has("timed out")
    {
        help(
            "The chip did not answer",
            "To take a new program the chip must be in download mode. Most boards switch to it by themselves; some need a hand.",
            &[
                "Hold the BOOT button, press Upload, and let go when the upload starts.",
                "Check that the cable carries data. Many USB cables only charge.",
                "Check that the port chosen at the top is this board's.",
            ],
            None,
        )
    } else if has("does not match detected chip")
        || has("Chip argument")
        || has("chip type mismatch")
        // What espflash 4.4.0 really says: seen on 14 December 2026, when a program for
        // an ESP32-C6 was sent to a real ESP32-C3. Until then Lia had nothing to say of
        // it, because the words above were written from memory.
        || has("chip_mismatch")
        || has("does not match the detected chip")
    {
        help(
            "The board is not the one chosen at the top",
            "The program was built for one chip, and the board on this port has another. The tool looked before it wrote, so the board still holds what it held.",
            &[
                "Choose the board you really have at the top, then press Upload again. The program is built again for it.",
                "The Output tab names both chips: the one the program is for, and in brackets on the next line the one that was found.",
            ],
            None,
        )
    } else if has("No serial ports could be detected")
        || has("serial_not_found")
        || has("serial port") && has("could not be found")
        // The compiler says the same of a file beside the sketch that is not there: "couldn't
        // read `src\\../data/page.html`: The system cannot find the file specified". Until 24
        // December 2026 a student with a slip in that name was sent to look at the cable.
        || has("cannot find the file specified") && !has("couldn't read")
        || has("No such file or directory") && has("COM")
    {
        help(
            "The port is gone",
            "No board is on that port now.",
            &[
                "Plug the board in. If it is plugged in: try another cable and another USB socket.",
                "A board with a CH340 or CP210x chip needs that chip's driver once.",
            ],
            None,
        )
    } else if has("brownout") || has("Brownout") {
        help(
            "The chip's supply voltage dropped and it restarted itself",
            "Radios and motors draw short, strong bursts of current. A long thin cable or a weak USB port cannot deliver them.",
            &["Use a short, good cable and a USB port of the computer itself, not a hub.", "Feed motors and servos from their own supply, with the grounds joined."],
            None,
        )
    } else if has("Guru Meditation") || has("panicked at") {
        help(
            "The program stopped itself while running",
            "This comes from the chip, not from the compiler: the program met something it could not go on from. The line after 'panicked at' says where in the sketch.",
            &["Look at that line. The usual causes: `unwrap()` on something that failed, an index past the end of an array, a number that overflowed."],
            None,
        )
    } else {
        return None;
    })
}

/// The help for one thing the compiler said, if there is any.
///
/// What was found with the sketch at hand comes first: [`crate::slips`] knows which slip it was,
/// and the number of an error only knows the kind.
pub fn of(diagnostic: &Diagnostic) -> Option<Help> {
    diagnostic
        .said
        .or_else(|| of_code(diagnostic.code.as_deref()?, &diagnostic.message))
        .or_else(|| of_a_board_nobody_asks(diagnostic))
        .or_else(|| of_the_linker(diagnostic))
        .or_else(|| of_text(&diagnostic.message))
        .or_else(|| of_text(&diagnostic.rendered))
}

/// The help for `let mut board = Board::start();` in a sketch whose parts take their pins by
/// number. The name is not used, and the line is needed all the same: whoever takes it out has a
/// program that stops at its first part. So "remove it" is the wrong word here.
fn of_a_board_nobody_asks(diagnostic: &Diagnostic) -> Option<Help> {
    let name = diagnostic.message.strip_prefix("unused variable: `")?.strip_suffix('`')?;
    if !diagnostic.rendered.contains(&format!(" {name} = Board::start(")) {
        return None;
    }
    Some(help(
        "The board has a name here, and nothing asks for it",
        "Not an error. The line itself is needed, because `Board::start()` sets the chip up. Only the name is spare: a part takes the number of its pin by itself, so a sketch may well do without that name.",
        &[
            "Leave it as it is while you are still writing: the light and the button of the board are asked by that name.",
            "Or start the board without a name: `Board::start();`.",
        ],
        Some("the-board"),
    ))
}

/// The help for what a linker said, when the last step of a build failed.
///
/// The compiler's message is then only "linking with `rust-lld` failed", and what went
/// wrong stands in the notes under it, in the linker's own words. The message was
/// looked at first, and it is known: the last step failed. So the notes were never read,
/// and a program too large for its chip was told that the lines above say why (seen on
/// 21 December 2026, with a blink for the Blue Pill that held 90 kB of numbers).
///
/// Only what a linker writes is looked for, since the notes begin with every word the
/// linker was handed: `linkall.x` is among them in each build for an ESP32.
fn of_the_linker(diagnostic: &Diagnostic) -> Option<Help> {
    if !diagnostic.message.starts_with("linking with") {
        return None;
    }
    let said = diagnostic.rendered.as_str();
    let has = |part: &str| said.contains(part);
    let not_found = has("cannot open linker script file") || has("No such file or directory");
    // A letter that is not one of the plain 26, in the path of a folder.
    let other_letters = said.chars().any(|letter| !letter.is_ascii() && letter.is_alphabetic());
    if not_found && other_letters {
        // Tried on 21 December 2026 with Liyab's home in a folder named `Niño Peña`: a blink
        // for the ESP32-C3 and one for the RP2040 built, one for the ESP32 did not. The
        // compiler hands this linker its list in a file, and the linker reads the `ñ` in
        // it as two other letters.
        Some(help(
            "The linker of this chip cannot read the name of a folder",
            "The pieces of the program lie in a folder whose path has a letter in it that is not one of the plain 26, such as ñ, é or ü: often it is in the name of the person the computer belongs to. The linker of the ESP32, the ESP32-S2 and the ESP32-S3 does not read such a letter, so it did not find what it was handed.",
            &[
                "A board with an ESP32-C3, an ESP32-C6, an RP2040 or an STM32 is built with another linker, which reads such letters. A program for one of those builds as things are.",
                "For this chip, Liyab needs a folder with plain letters in its whole path. Make one, such as C:\\Liyab. Then, in the Start menu, type environment, open Edit environment variables for your account, press New, and give the name LIYAB_HOME the value C:\\Liyab. Close Liyab and open it again.",
                "Liyab then keeps everything in that folder. Press Get ready once more, and copy your sketches from the folder Liyab in your Documents into C:\\Liyab\\sketches.",
            ],
            None,
        ))
    } else if has("will not fit in region") || has("overflowed by") {
        of_text("will not fit in region")
    } else if has("esp_app_desc") && (has("duplicate symbol") || has("multiple definition")) {
        of_text("esp_app_desc: duplicate symbol")
    } else if has("undefined symbol: _stack_start") || has("cannot open linker script file") {
        of_text("undefined symbol: _stack_start")
    } else if has("undefined symbol: esp_app_desc") || has("undefined reference to `esp_app_desc") {
        of_text("undefined symbol: esp_app_desc")
    } else if has("undefined symbol: ") || has("undefined reference to ") {
        of_text("undefined symbol")
    } else {
        None
    }
}

/// Whether a message speaks of a type that is one capital letter, as the types of a generic
/// function are by custom.
fn names_a_type_parameter(message: &str) -> bool {
    message.split('`').any(|part| {
        let mut letters = part.chars();
        matches!(
            (letters.next(), letters.next()),
            (Some(letter), None) if letter.is_ascii_uppercase()
        )
    })
}

/// The numbers that have help here. Those a student meets less often are in [`more`].
const CODES: &[&str] = &[
    "E0382", "E0499", "E0502", "E0505", "E0507", "E0596", "E0384", "E0308", "E0277", "E0425",
    "E0432", "E0433", "E0463", "E0599", "E0412", "E0423", "E0424", "E0061", "E0369", "E0368",
    "E0282", "E0283", "E0106", "E0597", "E0515", "E0716", "E0373", "E0133", "E0015", "E0658",
    "E0554", "E0601", "E0152", "E0728", "E0603", "E0616", "E0605", "E0606", "E0604", "E0608",
    "E0004", "E0046", "E0594", "E0070", "E0067", "E0284", "E0624",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_number_has_help_written_as_sentences() {
        for code in codes() {
            let help =
                of_code(code, "").unwrap_or_else(|| panic!("{code} is listed and has no help"));
            assert!(
                !help.title.ends_with('.'),
                "{code}: a title is not a sentence with a full stop"
            );
            assert!(
                help.means.ends_with('.'),
                "{code}: what it means should be a sentence"
            );
            assert!(!help.try_this.is_empty(), "{code}: nothing to try");
            for step in help.try_this {
                assert!(step.ends_with('.'), "{code}: '{step}' is not a sentence");
            }
        }
    }

    #[test]
    fn round20_an_error_is_known_by_its_words_without_its_number() {
        assert_eq!(code_of("cannot borrow `x` as mutable more than once at a time"), Some("E0499"));
        assert_eq!(code_of("error: mismatched types"), Some("E0308"));
        assert_eq!(code_of("expected `;`, found `}`"), None);
        assert_eq!(code_of("how do I borrow a value"), None);
        for (_, code) in WORDS_OF_CODES.iter().chain(more::WORDS_OF_CODES) {
            assert!(codes().any(|known| known == *code), "{code} has no help");
        }
        // Held against what the compiler wrote for every wrong sketch that was tried. Some numbers are
        // the sisters of one that has help, and say the same.
        let sisters = [("E0425", "E0412"), ("E0433", "E0412"), ("E0283", "E0282"), ("E0284", "E0282"), ("E0067", "E0070"), ("E0624", "E0603"), ("E0369", "E0277")];
        let mut known = 0;
        for row in include_str!("../slips/tried.jsonl").lines() {
            let row: serde_json::Value = serde_json::from_str(row).unwrap();
            let message = &row["says"]["message"];
            let code = message["code"].as_str().or_else(|| message["code"]["code"].as_str());
            let Some(found) = code_of(message["message"].as_str().unwrap()) else { continue };
            known += 1;
            assert!(
                code == Some(found) || code.is_some_and(|code| sisters.contains(&(code, found))),
                "{}: {found}, and it is {code:?}",
                message["message"]
            );
        }
        assert!(known > 1000, "only {known}");
    }

    #[test]
    fn help_is_written_without_the_words_it_is_there_to_explain() {
        for code in codes() {
            let help = of_code(code, "").unwrap();
            for word in [
                "trait bound",
                "lifetime elision",
                "borrow checker",
                "monomorph",
            ] {
                assert!(!help.means.contains(word), "{code} explains with '{word}'");
            }
        }
    }

    #[test]
    fn std_on_a_chip_gets_its_own_answer() {
        let help = of_code(
            "E0433",
            "failed to resolve: use of unresolved module or unlinked crate `std`",
        )
        .unwrap();
        assert!(help.title.contains("std"));
        let other = of_code("E0433", "failed to resolve: use of undeclared type `Foo`").unwrap();
        assert!(!other.title.contains("std"));
    }

    #[test]
    fn a_crate_that_cannot_be_fetched_is_said_plainly() {
        // What cargo wrote on 19 December 2026 for a sketch that needed a crate not yet on
        // the computer, with every request it made refused, as when there is no network.
        let help = of_text("     Downloading crates ...\n    error: failed to download from `https://static.crates.io/crates/byteorder/1.5.0/download`\n    Caused by:\n      [7] Could not connect to server (Failed to connect to 127.0.0.1 port 9 after 2070 ms: Could not connect to server)")
            .unwrap();
        assert_eq!(help.title, "The crates could not be fetched from the internet");
        assert!(help.means.contains("not on this computer yet"), "{}", help.means);
    }

    #[test]
    fn what_the_upload_tool_says_is_known_by_its_words() {
        assert_eq!(
            of_text("Error while connecting to device").unwrap().title,
            "The chip did not answer"
        );
        assert_eq!(
            of_text("Failed to open serial port COM6: Access is denied.")
                .unwrap()
                .title,
            "Another program is holding the port"
        );
        assert!(
            of_text("Chip argument (esp32c3) does not match detected chip (esp32s3)").is_some()
        );
        // What espflash 4.4.0 wrote when a program for an ESP32-C6 was sent to a real
        // ESP32-C3, as the window shows it.
        assert_eq!(
            of_text("Connecting...\nerror: espflash::chip_mismatch\n  Chip provided with `-c/--chip` (esp32c6) does not match the detected chip\n  (esp32c3)\n  help: Ensure that the correct chip is selected, or remove the `-c/--chip`\n        option to autodetect the chip")
                .unwrap()
                .title,
            "The board is not the one chosen at the top"
        );
        // What espflash 4.4.0 wrote for a real ESP32-C3 whose port a monitor had open. It
        // names the chip not answering as well, and that is not what happened.
        assert_eq!(
            of_text("Serial port: 'COM9'\nConnecting...\nerror: Failed to open serial port COM9\n  Error while connecting to device")
                .unwrap()
                .title,
            "Another program is holding the port"
        );
        // And for a port that is not there.
        assert_eq!(
            of_text("error: espflash::serial_not_found\n  The serial port 'COM77' could not be found")
                .unwrap()
                .title,
            "The port is gone"
        );
        assert_eq!(of_text("all is well"), None);
    }

    #[test]
    fn a_port_that_would_not_open_is_named_before_the_button() {
        // What the window showed for a real RP2040-Zero whose port was still held.
        let said = "COM8 could not be opened: Access is denied.\nLooking for a board that is waiting for a program. Hold its BOOT button and plug it in now, if it is not in yet.\nNo board is waiting for a program. Hold the button marked BOOT, press and let go of RESET (or plug the cable in), then let go of BOOT: the board appears as a drive. Then upload again.";
        let help = of_text(said).unwrap();
        assert_eq!(help.title, "The board could not be asked to take a program");
        assert!(help.try_this[0].contains("Close anything else"));
        assert!(help.try_this[1].contains("hold BOOT"));
        // Without that first line it is the plain case: no board is a drive.
        let plain = of_text("No board is waiting for a program. Hold the button marked BOOT").unwrap();
        assert_eq!(plain.title, "The board is not showing up as a drive");
    }

    #[test]
    fn a_warning_is_said_not_to_be_an_error() {
        for text in [
            "unused variable: `x`",
            "unused import: `Level`",
            "variable does not need to be mutable",
            "unused `Timer` that must be used\nnote: futures do nothing unless you `.await` or poll them",
        ] {
            assert!(
                of_text(text).unwrap().means.starts_with("Not an error"),
                "{text}"
            );
        }
    }

    /// `Servo::new(5)` asks no board, and "remove it" would take away the line that starts it.
    #[test]
    fn a_board_that_nothing_asks_for_is_not_to_be_removed() {
        let warned = |name: &str, line: &str| {
            let message = format!("unused variable: `{name}`");
            let rendered = format!("warning: {message}\n --> src/main.rs:8:13\n  |\n8 |     {line}\n  |         ^^^^^\n");
            of(&diagnostic(Some("unused_variables"), &message, &rendered)).expect("words for a warning")
        };
        for (name, line) in [
            ("board", "let mut board = Board::start();"),
            ("b", "let b = Board::start();"),
        ] {
            let help = warned(name, line);
            assert_eq!(help.lesson, Some("the-board"), "{line}");
            assert!(help.means.starts_with("Not an error."), "{line}");
            assert!(help.try_this.iter().any(|step| step.contains("`Board::start();`")), "{line}");
        }
        // Any other name is one that may go.
        let other = warned("count", "let count = 0;");
        assert_eq!(other.title, "This name is never used");
        assert_eq!(warned("oard", "let mut board = Board::start();").title, other.title);
    }

    #[test]
    fn what_the_message_says_chooses_between_answers_to_one_number() {
        let cases = [
            ("E0425", "cannot find type `String` in this scope", "text-on-a-chip"),
            ("E0412", "cannot find type `Vec` in this scope", "text-on-a-chip"),
            (
                "E0369",
                "cannot add `{integer}` to `Option<u16>`",
                "option",
            ),
            (
                "E0369",
                "binary operation `>` cannot be applied to type `T`",
                "generics",
            ),
            (
                "E0277",
                "the `?` operator can only be used in a function that returns `Result` or `Option`",
                "result",
            ),
            (
                "E0277",
                "the trait bound `u8: From<u32>` is not satisfied",
                "converting",
            ),
        ];
        let written: Vec<&str> = crate::lessons::all()
            .iter()
            .map(|lesson| lesson.id.as_str())
            .collect();
        for (code, message, lesson) in cases {
            let help = of_code(code, message).unwrap();
            assert_eq!(help.lesson, Some(lesson), "{code}: {message}");
            assert!(written.contains(&lesson), "the lesson '{lesson}' is not written");
        }
        // The plain answers are still given when the message says nothing special.
        assert_eq!(
            of_code("E0369", "cannot add `u8` to `u32`").unwrap().lesson,
            Some("numbers-have-sizes")
        );
        assert_eq!(
            of_code("E0425", "cannot find value `x` in this scope")
                .unwrap()
                .lesson,
            Some("names-for-values")
        );
        assert_eq!(
            of_code("E0425", "cannot find type `Foo` in this scope")
                .unwrap()
                .lesson,
            None
        );
    }

    #[test]
    fn what_the_compiler_refuses_without_a_number_is_explained_too() {
        let written: Vec<&str> = crate::lessons::all()
            .iter()
            .map(|lesson| lesson.id.as_str())
            .collect();
        for text in [
            "literal out of range for `u8`",
            "this arithmetic operation will overflow",
            "this operation will panic at runtime",
        ] {
            let help = of_text(text).unwrap_or_else(|| panic!("no help for '{text}'"));
            assert!(!help.means.starts_with("Not an error"), "{text}");
            let lesson = help.lesson.unwrap();
            assert!(written.contains(&lesson), "the lesson '{lesson}' is not written");
        }
    }

    #[test]
    fn the_slips_of_typing_have_plain_words() {
        let written: Vec<&str> = crate::lessons::all()
            .iter()
            .map(|lesson| lesson.id.as_str())
            .collect();
        // What rustc 1.95 says, as the Problems tab gave it on 21 December 2026.
        for (said, title) in [
            ("expected `;`, found `board`", "A semicolon is missing"),
            ("error: expected `;`, found keyword `let`\n --> src/main.rs:12:38", "A semicolon is missing"),
            ("this file contains an unclosed delimiter", "A bracket is opened and never closed"),
            ("unexpected closing delimiter: `}`", "A bracket closes something that was not opened"),
            ("mismatched closing delimiter: `)`", "A bracket closes something that was not opened"),
            ("unterminated double quote string", "A text is opened with a quotation mark and never closed"),
            ("unterminated double quote byte string", "A text is opened with a quotation mark and never closed"),
            ("character literal may only contain one codepoint", "Single quotation marks hold one letter"),
            ("unknown start of token: \u{201c}", "There is a letter here that Rust does not use"),
            ("the name `__risc_v_rt__main` is defined multiple times", "The sketch has two places to start"),
            ("the name `__cortex_m_rt_main` is defined multiple times", "The sketch has two places to start"),
            ("the name `blink` is defined multiple times", "Two things have the same name"),
            ("cannot find macro `printn` in this scope", "This word with `!` after it is not known"),
            ("expected one of `!`, `.`, `::`, `;`, `?`, `{`, `}`, or an operator, found `led`", "Rust could not read this line"),
            ("expected expression, found `)`", "Rust could not read this line"),
            ("expected item, found `{`", "Rust could not read this line"),
            ("expected identifier, found keyword `loop`", "Rust could not read this line"),
        ] {
            let help = of_text(said).unwrap_or_else(|| panic!("no help for '{said}'"));
            assert_eq!(help.title, title, "{said}");
            assert!(!help.title.ends_with('.') && help.means.ends_with('.'), "{said}");
            assert!(!help.means.starts_with("Not an error"), "{said}");
            assert!(!help.try_this.is_empty(), "{said}");
            for step in help.try_this {
                assert!(step.ends_with('.'), "{said}: '{step}' is not a sentence");
            }
            if let Some(lesson) = help.lesson {
                assert!(written.contains(&lesson), "the lesson '{lesson}' is not written");
            }
            // Through a diagnostic it is the same, with the number of the compiler or without.
            let number = said.contains("unterminated").then_some("E0765");
            let through = of(&diagnostic(number, said, ""));
            assert_eq!(through.map(|help| help.title), Some(title), "{said}");
        }
        // What only has the word in it somewhere is not taken for a slip of typing.
        assert_eq!(of_text("mismatched types: this was expected to be `u32`"), None);
        assert_eq!(of_text("note: expected due to this"), None);
        assert_eq!(of_text("expected unit struct, unit variant or constant, found tuple variant `Some`"), None);
        // The firmware description of an ESP keeps its own answer.
        let twice = of_text("the name `esp_app_desc` is defined multiple times").unwrap();
        assert_ne!(twice.title, "Two things have the same name");
        // And a number that has help of its own keeps it.
        let kinds = diagnostic(
            Some("E0308"),
            "mismatched types",
            "error[E0308]: mismatched types\n  expected `u32`, found `&str`",
        );
        assert_eq!(of(&kinds), of_code("E0308", "mismatched types"));
        // What has no words yet still has none: the card says so, and shows the compiler's.
        assert_eq!(of(&diagnostic(Some("E0999"), "something nobody has put plainly", "error[E0999]: something")), None);
    }

    #[test]
    fn what_a_linker_said_is_read_under_the_message() {
        // What the compiler said of a blink for the Blue Pill with 90 kB of numbers in it,
        // on 21 December 2026, with the list of what the linker was handed cut short.
        let too_large = diagnostic(
            None,
            "linking with `rust-lld` failed: exit code: 1",
            "error: linking with `rust-lld` failed: exit code: 1\n  |\n  = note: \"rust-lld\" \"-flavor\" \"gnu\" \"-L\" \"D:\\\\home\\\\target\\\\out\" \"--gc-sections\" \"-Tlink.x\"\n  = note: some arguments are omitted. use `--verbose` to show all linker arguments\n  = note: rust-lld: error: section '.rodata' will not fit in region 'FLASH': overflowed by 31524 bytes\n          rust-lld: error: section '.data' will not fit in region 'FLASH': overflowed by 31532 bytes\n",
        );
        assert_eq!(of(&too_large).unwrap().title, "The program is too large for the chip");
        // A name nothing has: the linker's words for it, not "the last step failed".
        let no_such_name = diagnostic(
            None,
            "linking with `rust-lld` failed: exit code: 1",
            "error: linking with `rust-lld` failed: exit code: 1\n  = note: \"rust-lld\" \"-Tlink.x\"\n  = note: rust-lld: error: undefined symbol: read_the_sensor\n",
        );
        assert_eq!(of(&no_such_name).unwrap().title, "A piece the program needs was never built in");
        // A blink for the ESP32 with Liyab's home in a folder named with an `ñ`: what the
        // linker of that chip wrote, with the list cut short.
        let other_letters = diagnostic(
            None,
            "linking with `xtensa-esp32-elf-gcc` failed: exit code: 1",
            "error: linking with `xtensa-esp32-elf-gcc` failed: exit code: 1\n  |\n  = note: \"xtensa-esp32-elf-gcc\" \"-L\" \"C:\\\\Users\\\\Niño Peña\\\\AppData\\\\Local\\\\Liyab\\\\target\\\\out\" \"-nostartfiles\" \"-Tlinkall.x\"\n  = note: some arguments are omitted. use `--verbose` to show all linker arguments\n  = note: C:/Users/x/.rustup/toolchains/esp/xtensa-esp-elf/bin/ld.exe: cannot open linker script file linkall.x: No such file or directory\n          collect2.exe: error: ld returned 1 exit status\n",
        );
        let help = of(&other_letters).unwrap();
        assert_eq!(help.title, "The linker of this chip cannot read the name of a folder");
        assert!(help.try_this.iter().any(|step| step.contains("LIYAB_HOME")));
        // The same words with plain letters in every folder: the file is missing, and that
        // is said.
        let plain_letters = diagnostic(
            None,
            "linking with `xtensa-esp32-elf-gcc` failed: exit code: 1",
            "error: linking with `xtensa-esp32-elf-gcc` failed: exit code: 1\n  = note: \"xtensa-esp32-elf-gcc\" \"-L\" \"C:\\\\Liyab\\\\target\\\\out\" \"-Tlinkall.x\"\n  = note: ld.exe: cannot open linker script file linkall.x: No such file or directory\n",
        );
        assert_eq!(
            of(&plain_letters).unwrap().title,
            "The linker was not told how the chip's memory is laid out"
        );
        // The description of the program, written twice: the linker is the one to say so.
        let twice = diagnostic(
            None,
            "linking with `rust-lld` failed: exit code: 1",
            "error: linking with `rust-lld` failed: exit code: 1\n  = note: \"rust-lld\" \"-Tlinkall.x\"\n  = note: rust-lld: error: duplicate symbol: esp_app_desc\n          >>> defined at main.rs\n",
        );
        assert_eq!(of(&twice), of_text("esp_app_desc: duplicate symbol"));
        assert!(of(&twice).is_some());
        // A linker that says something nobody has put plainly: the last step failed, as
        // before, although every build for an ESP32 names `linkall.x` in what it hands over.
        let unknown = diagnostic(
            None,
            "linking with `xtensa-esp32-elf-gcc` failed: exit code: 1",
            "error: linking with `xtensa-esp32-elf-gcc` failed: exit code: 1\n  = note: \"xtensa-esp32-elf-gcc\" \"-Tlinkall.x\"\n  = note: ld.exe: something went wrong\n",
        );
        assert_eq!(
            of(&unknown).unwrap().title,
            "The last step, joining the pieces into one program, failed"
        );
    }

    /// One thing the compiler said, with nothing else known of it.
    fn diagnostic(code: Option<&str>, message: &str, rendered: &str) -> Diagnostic {
        Diagnostic {
            level: crate::runner::Level::Error,
            code: code.map(str::to_string),
            message: message.to_string(),
            line: 0,
            column: 0,
            end_line: 0,
            end_column: 0,
            label: String::new(),
            help: Vec::new(),
            rendered: rendered.to_string(),
            in_sketch: true,
            one_primary: true,
            fix: None,
            said: None,
        }
    }

    #[test]
    fn a_lesson_that_help_points_to_exists() {
        let written: Vec<&str> = crate::lessons::all()
            .iter()
            .map(|lesson| lesson.id.as_str())
            .collect();
        for code in CODES {
            if let Some(lesson) = of_code(code, "").unwrap().lesson {
                assert!(
                    written.contains(&lesson),
                    "{code} points to the lesson '{lesson}', which is not written"
                );
            }
        }
    }

    #[test]
    fn a_compiler_that_stopped_itself_is_not_taken_for_a_mistake_of_the_sketch() {
        for ended in [
            "error: could not compile `sketch` (exit code: 0xc0000005, STATUS_ACCESS_VIOLATION)",
            "process didn't exit successfully: `rustc.exe` (exit code: 0xc0000409, STATUS_STACK_BUFFER_OVERRUN)",
        ] {
            let help = of_text(ended).expect("it has words");
            assert_eq!(help.title, crate::slips::words::CRASHED.title);
        }
    }
}
