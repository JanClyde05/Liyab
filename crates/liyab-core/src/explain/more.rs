//! Round 22: the numbers of errors a student meets less often, what a program and a chip write by themselves, and for
//! every other number the words of those who make the compiler.
//!
//! Lia had plain words for 44 numbers. The compiler has 518, and a missing field, `break` outside of a loop or a name
//! that is defined twice were "Unknown diagnostic". Each example of the Rust error index was built with Rust 1.95 on
//! 26 December 2026: what the compiler writes for a number is taken from there (`docs/research/round22/codes.tsv`).
//!
//! What stands in `answers/codes.toml` is the first paragraph the Rust error index has for a number, and its example that
//! builds. It is copyright The Rust Project Developers, under the MIT License or the Apache License 2.0.

use super::{help, Help};
use serde::Deserialize;
use std::sync::OnceLock;

/// By the compiler's own number for the error.
pub(super) fn of_code(code: &str) -> Option<Help> {
    Some(match code {
        "E0063" => help(
            "A field of this struct has no value yet",
            "A struct is made whole or not at all: every field in it needs a value on the line that makes it. The compiler names the ones that are missing.",
            &[
                "Write the missing field with a value, as in `Motor { pin: 3, speed: 0 }`.",
                "If the type has a `Default`, `..Default::default()` at the end fills in the rest.",
            ],
            Some("structs"),
        ),
        "E0560" | "E0559" => help(
            "This struct has no field of that name",
            "A value is given to a field that the struct, or the case of the enum, does not have. Mostly the name is mistyped, or the field has another name in the struct.",
            &[
                "Compare the name with the place where the struct is written. The compiler lists the fields it has.",
                "If the field is really needed, add it to the struct first.",
            ],
            Some("structs"),
        ),
        "E0609" => help(
            "There is no field of that name on this value",
            "The name after the dot is not among the fields of this type. It may be mistyped, or it may be a function, and those need round brackets behind them.",
            &[
                "Look at the fields the compiler names as available.",
                "If it should be a function, write the brackets: `sensor.read()`.",
                "If the value is inside a `Result` or an `Option`, take it out first, with `if let` or `match`.",
            ],
            Some("structs"),
        ),
        "E0610" => help(
            "A plain number has no fields",
            "A dot and a name after it ask for a part of a struct. This value is a single number, a letter or a true or false, and has no parts.",
            &[
                "Check that you mean this name: often the struct has another one.",
                "Take the dot and the name away if the number itself is what you want.",
            ],
            Some("structs"),
        ),
        "E0615" => help(
            "This is a function, and its brackets are missing",
            "The name after the dot belongs to a function of this value and not to a field. Without the round brackets the function is not called.",
            &[
                "Write the brackets: `button.is_pressed()`.",
            ],
            Some("methods"),
        ),
        "E0062" | "E0124" | "E0025" => help(
            "A field is named twice",
            "Each field of a struct has its name once, and gets its value once.",
            &[
                "Remove one of the two, or give it the name it was meant to have.",
            ],
            Some("structs"),
        ),
        "E0026" | "E0027" => help(
            "The pattern and the struct do not have the same fields",
            "A pattern that takes a struct apart names its fields. Here it names one that is not there, or leaves one out.",
            &[
                "Correct the name of the field.",
                "To leave the others out on purpose, end the pattern with two dots: `Point { x, .. }`.",
            ],
            Some("structs"),
        ),
        "E0023" => help(
            "The pattern has the wrong number of places",
            "A case of an enum holds a fixed number of values, and the pattern has to have a place for each.",
            &[
                "Give every value a name, and write `_` for one you do not need.",
                "Two dots stand for all the rest: `Reading(first, ..)`.",
            ],
            Some("enums"),
        ),
        "E0451" => help(
            "This struct has a field you may not fill in yourself",
            "One of its fields is private to the crate or the module it is in. So a value of this type is made by a function of that crate, mostly one called `new`.",
            &[
                "Look for a function that makes one: `Type::new(...)`.",
                "If the struct is your own, put `pub` before the field.",
            ],
            Some("structs"),
        ),
        "E0797" => help(
            "After the two dots a whole value is wanted",
            "`..` at the end of a struct means: take the remaining fields from this other value. The other value is missing.",
            &[
                "Write it behind the dots: `..Default::default()`, or the name of a value of the same type.",
            ],
            Some("structs"),
        ),
        "E0428" | "E0592" | "E0201" => help(
            "Two things have the same name",
            "A function, a struct or a constant is written twice under one name, and nobody could know which of the two is meant.",
            &[
                "Give one of them another name, or remove the one that was left over from copying.",
            ],
            Some("names-for-values"),
        ),
        "E0252" | "E0254" | "E0255" | "E0259" | "E0260" => help(
            "Two `use` lines bring in the same name",
            "Two crates or modules each have something of this name, and here both are brought in under it.",
            &[
                "Remove the `use` line you do not need.",
                "Or give one of them another name: `use embedded_hal::digital::OutputPin as HalPin;`.",
            ],
            Some("one-line-at-the-top"),
        ),
        "E0404" => help(
            "A trait is wanted here, and this is something else",
            "After `impl` and before `for`, and after the colon in `T: ...`, stands the name of a trait. This name belongs to a struct, an enum or another type.",
            &[
                "For functions of the type itself, leave out the `for`: `impl Motor { ... }`.",
                "Otherwise write the name of the trait there.",
            ],
            Some("traits"),
        ),
        "E0405" => help(
            "There is no trait with this name here",
            "A trait is named that the program has not brought in, or the name is mistyped.",
            &[
                "Bring it in with a `use` line. The compiler often says which one under 'help'.",
            ],
            Some("traits"),
        ),
        "E0407" | "E0437" | "E0438" => help(
            "The trait does not have this",
            "An `impl` of a trait may hold only what the trait lists. This function, type or constant is not on that list.",
            &[
                "Check the spelling against the trait.",
                "A function of your own goes into a block without the trait: `impl Motor { ... }`.",
            ],
            Some("traits"),
        ),
        "E0403" | "E0415" | "E0416" => help(
            "One name is used twice in the same list",
            "In a list of parameters, or in a pattern, each name stands once. With two alike, one would hide the other.",
            &[
                "Give the second one another name.",
                "If you do not need its value, call it `_`.",
            ],
            Some("names-for-values"),
        ),
        "E0422" | "E0574" => help(
            "There is no struct with this name here",
            "Curly brackets after a name make a struct. This name is not known, or it belongs to something that is no struct: a module, a trait or a whole enum.",
            &[
                "Check the spelling, and whether its `use` line is there.",
                "For an enum, name the case as well: `Shape::Circle { ... }`.",
            ],
            Some("structs"),
        ),
        "E0429" | "E0430" | "E0431" => help(
            "`self` stands alone in this `use` line",
            "`self` in a `use` line means the module itself, and it can only stand in curly brackets beside other names from it.",
            &[
                "Write `use core::fmt;` for the module alone, or `use core::fmt::{self, Write};` for both.",
            ],
            Some("one-line-at-the-top"),
        ),
        "E0434" => help(
            "A function inside a function does not see the names around it",
            "A small `fn` written inside another one is on its own: it knows its parameters and nothing else. A closure does see the names around it.",
            &[
                "Hand the value over as a parameter.",
                "Or make it a closure: `let blink = |times| { ... };`.",
            ],
            Some("closures"),
        ),
        "E0435" => help(
            "This has to be known before the program runs",
            "The length of an array, and the value of a `const`, are worked out while the program is built. A name made with `let` gets its value later, when the program runs.",
            &[
                "Make that value a `const`: `const COUNT: usize = 8;`.",
                "If the number is only known while the program runs, take a list with a fixed room: `heapless::Vec<u16, 32>`.",
            ],
            Some("tuples-and-arrays"),
        ),
        "E0408" => help(
            "The two sides of `|` do not make the same names",
            "An arm with `|` between two patterns runs for either of them. So both sides have to make the same names, or the arm would use one that is not there.",
            &[
                "Use the same names on both sides, or write two arms.",
            ],
            Some("match"),
        ),
        "E0411" => help(
            "`Self` means nothing out here",
            "`Self`, with a capital letter, is a short name for the type an `impl` or a trait is about. Outside of those there is no such type.",
            &[
                "Write the name of the type in full.",
            ],
            Some("methods"),
        ),
        "E0426" => help(
            "This loop label was never made",
            "`break 'outer` leaves the loop that carries the label `'outer`. No loop around this line has that label.",
            &[
                "Put the label before the loop: `'outer: loop { ... }`.",
                "Check that both are written alike, with the mark in front.",
            ],
            Some("choosing-and-repeating"),
        ),
        "E0261" | "E0262" => help(
            "This lifetime was never introduced",
            "A name with a mark before it, such as `'a`, says how long a reference is good. It has to be introduced before it is used, right behind the name of the function or the type.",
            &[
                "Introduce it: `struct Line<'a> { text: &'a str }`, or `fn first<'a>(...)`.",
                "Often none is needed: try it without.",
            ],
            Some("lending-the-light"),
        ),
        "E0530" => help(
            "This pattern has the name of something that exists already",
            "In a `match`, a plain name makes a new variable. Here it is also the name of a constant, a static or a struct, and Rust does not let the one hide the other.",
            &[
                "Give the variable another name, in small letters.",
                "To compare with the constant, check that it is a `const` and not a `static`.",
            ],
            Some("match"),
        ),
        "E0170" => help(
            "This arm catches everything",
            "A plain name in a `match` makes a new variable that takes any value. It has the name of a case of the enum, but without the enum before it, it is only a name.",
            &[
                "Write the enum before it: `Mode::Auto => ...`.",
            ],
            Some("match"),
        ),
        "E0531" | "E0532" | "E0533" | "E0164" => help(
            "This cannot stand in a pattern",
            "A pattern holds cases of an enum, structs, constants and plain values. This is something else, or it is written in another form than it was declared.",
            &[
                "A case that holds values has round brackets in the pattern too: `State::Failed(reason)`.",
                "A function cannot be called in a pattern. Compare with an `if` behind it: `x if x == limit() => ...`.",
            ],
            Some("match"),
        ),
        "E0573" => help(
            "A type is wanted here, and this is a value or a case",
            "After a colon, and after `->`, stands a type. A single case of an enum is not a type of its own: the enum is.",
            &[
                "Write the name of the enum: `fn state() -> Mode` and not `-> Mode::Auto`.",
            ],
            Some("enums"),
        ),
        "E0583" => help(
            "The file for this module is not there",
            "`mod motor;` with a semicolon says: the module is in a file of its own, `motor.rs`. No such file was found. In Liyab a sketch is one file.",
            &[
                "Write the module in the sketch itself: `mod motor { ... }`, with curly brackets and no semicolon.",
            ],
            None,
        ),
        "E0659" => help(
            "This name could mean two things",
            "Two `use` lines that end in a star, or a star and a macro, both bring in this name.",
            &[
                "Name the one you want on a `use` line of its own, without the star.",
            ],
            Some("one-line-at-the-top"),
        ),
        "E0057" | "E0593" | "E0631" => help(
            "The closure and its caller do not agree on what goes in",
            "A closure takes its values between the two bars. Here it takes more, fewer or other ones than it is handed.",
            &[
                "Count the names between the bars: `|value| ...` takes one, `|| ...` takes none.",
                "If a kind does not fit, write it there: `|value: u16| ...`.",
            ],
            Some("closures"),
        ),
        "E0618" => help(
            "This is not a function, and it is called like one",
            "Round brackets behind a name call a function. This name holds a number or another value, or a case of an enum that takes none.",
            &[
                "If you meant to multiply, write the star: `2 * (a + b)`.",
                "Look for a variable that has the same name as the function, and rename one of them.",
            ],
            Some("functions"),
        ),
        "E0600" => help(
            "This sign does not work on this kind of value",
            "A minus turns a number round, and an exclamation mark turns true into false. This value has neither: a `u32`, for one, cannot be below zero.",
            &[
                "For a number that may be below zero take an `i32`.",
                "For the exclamation mark ask a question first: `!list.is_empty()`.",
            ],
            Some("numbers-have-sizes"),
        ),
        "E0614" => help(
            "The star is used on something that is no reference",
            "A star before a name goes from a reference to the value behind it. This is the value itself already.",
            &[
                "Take the star away.",
            ],
            Some("lending-the-light"),
        ),
        "E0054" => help(
            "A number does not become true or false by `as`",
            "Rust wants to hear which number means true.",
            &[
                "Write the comparison: `value != 0`.",
            ],
            Some("converting"),
        ),
        "E0620" | "E0607" => help(
            "This cast has no known size at the end",
            "`as` makes a value of a fixed size. A slice such as `[u8]` has none by itself: it is only ever reached through a reference.",
            &[
                "Lend it instead: `&list[..]`, or write the type of a reference, `&[u8]`.",
            ],
            Some("slices"),
        ),
        "E0689" => help(
            "Rust has to know which kind of number this is",
            "A bare number can be of several kinds, and a function behind a dot belongs to one of them.",
            &[
                "Name the kind: `2.0_f32.powi(2)`, or `let x: f32 = 2.0;` first.",
            ],
            Some("fractions"),
        ),
        "E0107" => help(
            "The pointed brackets hold too many types, or too few",
            "Some types want to be told what they hold, such as `Option<u8>`, or how much, such as `Vec<u8, 16>`. Here the number of things between the pointed brackets does not fit.",
            &[
                "Look at how the type is declared: the compiler shows the line.",
                "A `Vec` or a `String` of heapless takes its size as well: `heapless::Vec<u8, 16>`.",
            ],
            Some("generics"),
        ),
        "E0040" => help(
            "`drop` is not called on the value itself",
            "The function that tidies up runs by itself when the value ends. Called by hand it would run twice.",
            &[
                "To end a value now, hand it over: `drop(value);`.",
            ],
            Some("who-owns-the-pin"),
        ),
        "E0034" | "E0790" => help(
            "Several traits have a function of this name",
            "The type can do two things under one name, and Rust does not choose.",
            &[
                "Say which one: `TraitName::function(&value)`.",
            ],
            Some("traits"),
        ),
        "E0050" | "E0053" | "E0185" | "E0186" | "E0195" | "E0049" | "E0323" | "E0324" | "E0325" | "E0326" | "E0643" => help(
            "This function is not written as the trait asks for it",
            "An `impl` of a trait has to repeat each function with the same parameters, the same kinds and the same result as in the trait. Here something differs.",
            &[
                "Read the two lines the compiler shows, and make yours the same as the one of the trait.",
                "`&self`, `&mut self` and no `self` are three different things.",
            ],
            Some("traits"),
        ),
        "E0117" | "E0116" | "E0210" | "E0390" => help(
            "Neither the trait nor the type is your own",
            "To give a type an ability, one of the two has to be from your program: the trait or the type. Otherwise two crates could each do it, and in different ways.",
            &[
                "Put the foreign type into a struct of your own, and write the `impl` for that: `struct Celsius(f32);`.",
            ],
            Some("traits"),
        ),
        "E0119" | "E0751" => help(
            "This ability is given twice",
            "A type can have a trait once. Here two `impl` blocks, or an `impl` and a `derive`, both give it.",
            &[
                "Remove one of the two. A `derive` at the top of the type counts as well.",
            ],
            Some("traits"),
        ),
        "E0204" | "E0184" => help(
            "This type cannot be copied by itself",
            "`Copy` is for plain values such as numbers. A type can have it when all its fields have it, and when nothing is to be tidied up at its end.",
            &[
                "Take `Copy` out of the `derive`, and lend the value with `&` instead.",
                "Or keep `Clone`, and write `.clone()` where a second one is needed.",
            ],
            Some("who-owns-the-pin"),
        ),
        "E0038" => help(
            "This trait cannot be used behind `dyn`",
            "With `dyn` the program finds out which type it has while it runs. That works only when the functions of the trait say nothing about the type itself: none that gives back `Self`, none with a type to choose.",
            &[
                "Use a generic function: `fn show(sensor: &impl Sensor)`.",
                "Or an enum with one case for each type.",
            ],
            Some("traits"),
        ),
        "E0191" | "E0220" | "E0223" => help(
            "A type that belongs to the trait is not named, or not known",
            "Some traits have a type of their own that each `impl` fills in, such as `Item` of an iterator or `Error` of a pin.",
            &[
                "Say what it is: `dyn Iterator<Item = u8>`.",
                "Check the spelling: the compiler names the ones the trait has.",
            ],
            Some("traits"),
        ),
        "E0207" => help(
            "This type letter is used by nothing",
            "A letter in `impl<T>` has to appear in the trait or in the type the `impl` is for. Otherwise nobody could tell what it stands for.",
            &[
                "Take it out, or move it to the function that needs it: `fn read<T>(...)`.",
            ],
            Some("generics"),
        ),
        "E0392" | "E0091" => help(
            "This type letter is never used",
            "A letter in pointed brackets behind the name of a type has to be used by one of its fields.",
            &[
                "Take the letter out.",
                "If it is there on purpose, to tell two kinds apart, hold it in a field `PhantomData<T>`.",
            ],
            Some("generics"),
        ),
        "E0072" => help(
            "This type would hold itself, and never end",
            "A struct with a field of its own kind would need room for itself inside itself.",
            &[
                "On a chip, keep the values in an array and let each hold the place of the next: a `usize`.",
                "Where there is a heap, a `Box` around the field ends it.",
            ],
            Some("structs"),
        ),
        "E0309" | "E0310" | "E0311" | "E0621" => help(
            "Rust has to know how long this reference is good",
            "The value is kept somewhere, and what it points to might end earlier. The compiler asks you to say that it does not.",
            &[
                "Add what it writes under 'help', mostly `'static` or a lifetime such as `'a`.",
                "Often it is simpler to hand over the value itself in place of a reference.",
            ],
            Some("lending-the-light"),
        ),
        "E0521" => help(
            "A borrowed value would leave the place it was lent to",
            "A function or a closure was lent something for as long as it runs, and here it keeps it for longer: in a task, a static or a list outside.",
            &[
                "Hand the value over instead of lending it, or keep a copy of it.",
                "For a task, make what it uses `'static`: a `static` with a `Mutex`, or a `StaticCell`.",
            ],
            Some("two-things-at-once"),
        ),
        "E0665" => help(
            "The enum has no case to begin with",
            "`Default` on an enum has to know which case is the usual one.",
            &[
                "Mark it: `#[default]` on the line above that case. It may not hold any values.",
            ],
            Some("enums"),
        ),
        "E0391" => help(
            "Two things need each other to be worked out",
            "To know the first, the compiler has to know the second, and for that the first again. It mostly happens with constants or types that name each other.",
            &[
                "Follow the notes from one line to the next, and break the ring at one place: write a value or a type out.",
            ],
            None,
        ),
        "E0746" | "E0782" => help(
            "A trait is not a type by itself",
            "A trait only says what something can do. As the type of a parameter or a result it needs a word before it.",
            &[
                "Write `impl Trait` when it is always the same type, and `&dyn Trait` when it may be one of several.",
            ],
            Some("traits"),
        ),
        "E0401" => help(
            "A function inside a function has its own type letters",
            "The `T` of the outer function is not known in the inner one.",
            &[
                "Give the inner function a letter of its own, or write it outside.",
            ],
            Some("generics"),
        ),
        "E0005" => help(
            "This `let` would not fit every value",
            "A `let` has to work always. A pattern such as `Some(x)` fits only some of the values, and not a `None`.",
            &[
                "Use `if let Some(x) = value { ... }`.",
                "Or `let Some(x) = value else { ... };`, with a way out in the curly brackets.",
            ],
            Some("option"),
        ),
        "E0029" | "E0030" | "E0579" => help(
            "This range cannot stand in a pattern",
            "A range in a `match` goes from a lower number or letter to a higher one, and both are written out.",
            &[
                "Put the smaller one first: `0..=9`.",
                "For fractions or texts, compare with an `if` behind the pattern.",
            ],
            Some("match"),
        ),
        "E0069" => help(
            "This function has to give something back",
            "Its first line says so, behind the arrow `->`. A bare `return;` gives nothing.",
            &[
                "Write the value: `return 0;`.",
                "Or take the arrow and the type out of the first line, if the function has nothing to give.",
            ],
            Some("functions"),
        ),
        "E0267" | "E0268" => help(
            "There is no loop here to leave",
            "`break` and `continue` belong to the loop they stand in. This line is in none, or it is in a closure, and a closure is a small function of its own.",
            &[
                "To leave a function, write `return`.",
                "Check the curly brackets: the loop may end one line too early.",
            ],
            Some("choosing-and-repeating"),
        ),
        "E0571" => help(
            "Only `loop` can hand a value out",
            "`break` with a value behind it gives that value to whoever waits for the loop. A `while` or a `for` may end by itself, and then there would be none.",
            &[
                "Use `loop` and an `if` with the `break` in it.",
                "Or keep the value in a `let mut` before the loop.",
            ],
            Some("choosing-and-repeating"),
        ),
        "E0572" => help(
            "`return` stands outside of a function",
            "Only a function can give something back. A `const` simply has its value written behind the equals sign.",
            &[
                "Take the `return` away, or look for a curly bracket that closes the function too early.",
            ],
            Some("functions"),
        ),
        "E0317" => help(
            "This `if` gives a value and has no `else`",
            "When the result of an `if` is used, there must be one for both ways. Without an `else` there is nothing to give when the answer is no.",
            &[
                "Add an `else` with a value of the same kind.",
                "If you need no value, put a semicolon behind the last line in the brackets.",
            ],
            Some("choosing-and-repeating"),
        ),
        "E0381" => help(
            "This name is used before it has a value",
            "`let x;` makes the name alone. Before it is read, every way through the program must have given it a value, and one way here does not.",
            &[
                "Give it a value where it is made: `let mut x = 0;`.",
                "Or give it one in every branch, in the `else` too.",
            ],
            Some("names-for-values"),
        ),
        "E0586" => help(
            "`..=` needs a number behind it",
            "The two dots with an equals sign mean: up to and with this number. So a number has to follow.",
            &[
                "Write the last number: `0..=9`.",
                "To go on without an end, write the two dots alone: `0..`.",
            ],
            Some("choosing-and-repeating"),
        ),
        "E0506" | "E0503" => help(
            "This value is still lent out, so it cannot change now",
            "Something holds a reference to it and will use it again further down. Until then the value has to stay as it is.",
            &[
                "Use the reference for the last time before this line.",
                "Or keep a copy of the number in place of a reference.",
            ],
            Some("lending-the-light"),
        ),
        "E0500" | "E0501" | "E0524" => help(
            "A closure is using this value already",
            "A closure that changes a value holds on to it for as long as the closure itself is used.",
            &[
                "Call the closure for the last time before this line.",
                "Or give it the value as a parameter each time it is called.",
            ],
            Some("closures"),
        ),
        "E0525" => help(
            "This closure can run only once, and it is wanted more often",
            "It gives away something it took from outside, so after the first time that is gone.",
            &[
                "Lend the value inside the closure, or clone it there.",
            ],
            Some("closures"),
        ),
        "E0508" | "E0509" => help(
            "One piece cannot be taken out and leave a hole",
            "Taking a value out of an array, or out of a type that tidies up behind itself, would leave a place with nothing in it.",
            &[
                "Lend it: `&list[0]`.",
                "To take it for good, put something in its place: `core::mem::replace(&mut slot, other)`, or keep it in an `Option` and call `take()`.",
            ],
            Some("who-owns-the-pin"),
        ),
        "E0080" => help(
            "A sum that is worked out while building does not come out",
            "The value of a `const` or a `static` is worked out before the program is on the board. There a number that is too large, a place past the end or a division by zero is an error at once.",
            &[
                "Look at the numbers in the line: one is larger than its type can hold, or the place does not exist.",
                "A larger type such as `u64` may be all it needs.",
            ],
            Some("integer-overflow"),
        ),
        "E0493" | "E0492" | "E0764" => help(
            "This cannot be in a `const`",
            "A `const` is copied to every place that uses it. A value that changes inside, or that has to be tidied up, cannot be copied like that.",
            &[
                "Make it a `static`: that has one place for good.",
            ],
            Some("const-and-static"),
        ),
        "E0081" => help(
            "Two cases of this enum have the same number",
            "Each case has a number of its own, and one that is not written is the number before it plus one.",
            &[
                "Give one of the two another number.",
            ],
            Some("enums"),
        ),
        "E0765" | "E0766" | "E0748" => help(
            "A text is opened with a quotation mark and never closed",
            "A text in a program stands between two quotation marks. The second is missing, so everything after the first was read as text, to the end of the sketch.",
            &[
                "Put the quotation mark where the text ends, on the line that is marked.",
            ],
            None,
        ),
        "E0762" | "E0763" => help(
            "A letter in single quotation marks is not closed",
            "`'a'` is one letter, with a mark on each side. The second one is missing.",
            &[
                "Close it: `'a'`.",
                "A word or a sentence stands between double quotation marks.",
            ],
            Some("text-on-a-chip"),
        ),
        "E0758" => help(
            "A comment is opened and never closed",
            "What begins with a slash and a star goes on until a star and a slash. Those are missing, so the rest of the sketch is a comment.",
            &[
                "Write `*/` where the comment ends.",
                "For one line, two slashes are enough: `// like this`.",
            ],
            None,
        ),
        "E0768" => help(
            "There are no digits behind `0x`",
            "`0x` begins a hexadecimal number and `0b` a binary one. The digits have to follow at once.",
            &[
                "Write them: `0x3C`, `0b0101`.",
            ],
            Some("bits"),
        ),
        "E0752" => help(
            "`main` cannot be async by itself",
            "Somebody has to run an async function, and nothing runs before `main`. A macro from Embassy or from the crate of the chip does that work.",
            &[
                "Put the line of that macro above it, such as `#[esp_rtos::main]` for an ESP32 or `#[embassy_executor::main]`. The async examples have it.",
            ],
            Some("two-things-at-once"),
        ),
        "E0131" | "E0580" | "E0646" => help(
            "`main` has to be written in its plain form",
            "The chip starts it, and hands it nothing.",
            &[
                "Write `fn main() -> !` with nothing between the round brackets and nothing in pointed ones.",
            ],
            Some("your-first-light"),
        ),
        "E0514" | "E0460" | "E0461" | "E0462" | "E0786" => help(
            "A piece was built by another version of Rust",
            "The parts of a program have to come from the same compiler, for the same chip. After an update, old pieces may still lie in the folder of the build.",
            &[
                "Delete the folder `target` of the project, and verify again. Show the project, in the Sketch menu, opens the place.",
            ],
            Some("what-a-build-says"),
        ),
        "E0793" => help(
            "A field of a packed struct cannot be lent",
            "In a packed struct the fields stand without gaps, so a number may begin at an odd address. A reference to such a place is not allowed.",
            &[
                "Copy it first: `let value = packet.length;`, and use the copy.",
                "In `println!`, put curly brackets around it: `{ packet.length }`.",
            ],
            Some("structs"),
        ),
        "E0512" => help(
            "The two types do not have the same size",
            "`transmute` reads the same bytes as another type, so both have to have equally many.",
            &[
                "There is nearly always a better word: `to_le_bytes` and `from_le_bytes` for numbers, `from_bits` for an `f32`.",
            ],
            Some("converting"),
        ),
        "E0527" | "E0528" | "E0529" => help(
            "The pattern does not have the length of the array",
            "A pattern in square brackets names every value of an array, one by one.",
            &[
                "Give it as many names as the array has values, or let two dots stand for the rest: `[first, .., last]`.",
            ],
            Some("tuples-and-arrays"),
        ),
        "E0271" => help(
            "The type inside does not fit",
            "Something gives values of one kind, and here another kind is wanted: an iterator of `u8` where `u16` is asked for, or a pin with another kind of error.",
            &[
                "Read the two types behind 'expected' and 'found', and convert on the way: `.map(u16::from)`.",
            ],
            Some("iterators"),
        ),
        "E0275" => help(
            "The compiler goes round in circles",
            "To check whether a type can do something it had to check a larger one, and so on without end. Mostly an `impl` for all types refers to itself.",
            &[
                "Look at the `impl` the notes repeat, and make it narrower.",
            ],
            Some("generics"),
        ),
        "E0517" | "E0552" | "E0084" | "E0566" => help(
            "This `repr` does not go with this type",
            "`#[repr(...)]` says how a type lies in memory. `repr(u8)` is for enums, `repr(packed)` for structs, and `repr(C)` for both.",
            &[
                "Check the word between the brackets, and that it stands right above the type.",
            ],
            None,
        ),
        "E0364" | "E0365" => help(
            "This is private, so it cannot be handed on",
            "`pub use` hands something on to whoever uses this module. What is private itself cannot be handed on.",
            &[
                "Put `pub` before the thing where it is written, or take the `pub` off the `use` line.",
            ],
            None,
        ),
        "E0449" => help(
            "`pub` is not wanted here",
            "What a trait gives, everybody who has the trait may use. So the functions in an `impl` of a trait, and the cases of an enum, have no `pub`.",
            &[
                "Take the `pub` away.",
            ],
            Some("traits"),
        ),
        "E0774" | "E0777" => help(
            "`derive` stands above something that cannot have it",
            "`#[derive(...)]` goes above a struct or an enum and nothing else, and holds names of traits.",
            &[
                "Move it right above the type.",
                "The names stand there without quotation marks: `#[derive(Debug, Clone)]`.",
            ],
            Some("traits"),
        ),
        "E0584" | "E0585" | "E0753" => help(
            "A comment with three slashes has nothing below it",
            "Three slashes describe the thing that comes next. Here nothing follows, or it stands in the wrong place.",
            &[
                "Use two slashes for an ordinary comment.",
            ],
            None,
        ),
        "E0733" => help(
            "An async function cannot simply call itself",
            "While it waits, all its values are kept, and one that calls itself would have to keep itself inside itself.",
            &[
                "Write it as a loop.",
            ],
            Some("two-things-at-once"),
        ),
        "E0198" | "E0199" | "E0200" | "E0197" => help(
            "`unsafe` is missing before this `impl`, or it is one too many",
            "Some traits are a promise the compiler cannot check, such as `Sync`. Those are given with `unsafe impl`, and all others without.",
            &[
                "Add or remove the word `unsafe` before `impl`.",
            ],
            None,
        ),
        _ => return None,
    })
}

/// The numbers that have help here.
pub(super) const CODES: &[&str] = &[
    "E0063", "E0560", "E0559", "E0609", "E0610", "E0615", "E0062", "E0124", "E0025", "E0026", "E0027", "E0023",
    "E0451", "E0797", "E0428", "E0592", "E0201", "E0252", "E0254", "E0255", "E0259", "E0260", "E0404", "E0405",
    "E0407", "E0437", "E0438", "E0403", "E0415", "E0416", "E0422", "E0574", "E0429", "E0430", "E0431", "E0434",
    "E0435", "E0408", "E0411", "E0426", "E0261", "E0262", "E0530", "E0170", "E0531", "E0532", "E0533", "E0164",
    "E0573", "E0583", "E0659", "E0057", "E0593", "E0631", "E0618", "E0600", "E0614", "E0054", "E0620", "E0607",
    "E0689", "E0107", "E0040", "E0034", "E0790", "E0050", "E0053", "E0185", "E0186", "E0195", "E0049", "E0323",
    "E0324", "E0325", "E0326", "E0643", "E0117", "E0116", "E0210", "E0390", "E0119", "E0751", "E0204", "E0184",
    "E0038", "E0191", "E0220", "E0223", "E0207", "E0392", "E0091", "E0072", "E0309", "E0310", "E0311", "E0621",
    "E0521", "E0665", "E0391", "E0746", "E0782", "E0401", "E0005", "E0029", "E0030", "E0579", "E0069", "E0267",
    "E0268", "E0571", "E0572", "E0317", "E0381", "E0586", "E0506", "E0503", "E0500", "E0501", "E0524", "E0525",
    "E0508", "E0509", "E0080", "E0493", "E0492", "E0764", "E0081", "E0765", "E0766", "E0748", "E0762", "E0763",
    "E0758", "E0768", "E0752", "E0131", "E0580", "E0646", "E0514", "E0460", "E0461", "E0462", "E0786", "E0793",
    "E0512", "E0527", "E0528", "E0529", "E0271", "E0275", "E0517", "E0552", "E0084", "E0566", "E0364", "E0365",
    "E0449", "E0774", "E0777", "E0584", "E0585", "E0753", "E0733", "E0198", "E0199", "E0200", "E0197",
];

/// What the compiler writes for each number, as pieces that all have to stand in its line. These are looked for before the
/// others: `cannot find type `Self`` is more than `cannot find type`.
pub(super) const WORDS_OF_CODES: &[(&[&str], &str)] = &[
    (&["missing field", "in initializer of"], "E0063"),
    (&["struct `", "has no field named"], "E0560"),
    (&["variant `", "has no field named"], "E0559"),
    (&["no field `", "on type"], "E0609"),
    (&["is a primitive type and therefore doesn't have fields"], "E0610"),
    (&["attempted to take value of method"], "E0615"),
    (&["field `", "specified more than once"], "E0062"),
    (&["field `", "is already declared"], "E0124"),
    (&["bound multiple times in the pattern"], "E0025"),
    (&["does not have a field named"], "E0026"),
    (&["pattern does not mention field"], "E0027"),
    (&["this pattern has", "the corresponding tuple"], "E0023"),
    (&["base expression required after"], "E0797"),
    (&["the name `", "is defined multiple times", "redefined here"], "E0428"),
    (&["duplicate definitions with name"], "E0592"),
    (&["the name `", "is defined multiple times", "reimported here"], "E0252"),
    (&["expected trait, found"], "E0404"),
    (&["cannot find trait"], "E0405"),
    (&["method `", "is not a member of trait"], "E0407"),
    (&["type `", "is not a member of trait"], "E0437"),
    (&["const `", "is not a member of trait"], "E0438"),
    (&["is bound more than once in this parameter list"], "E0415"),
    (&["is bound more than once in the same pattern"], "E0416"),
    (&["is already used for a generic parameter"], "E0403"),
    (&["cannot find struct, variant or union type"], "E0422"),
    (&["expected struct, variant or union type, found"], "E0574"),
    (&["`self` imports are only allowed within"], "E0429"),
    (&["can't capture dynamic environment"], "E0434"),
    (&["attempt to use a non-constant value in a constant"], "E0435"),
    (&["is not bound in all patterns"], "E0408"),
    (&["cannot find type `Self` in this scope"], "E0411"),
    (&["use of undeclared label"], "E0426"),
    (&["use of undeclared lifetime name"], "E0261"),
    (&["bindings cannot shadow"], "E0530"),
    (&["is named the same as one of the variants of the type"], "E0170"),
    (&["cannot find tuple struct or tuple variant"], "E0531"),
    (&["expected unit struct, unit variant or constant, found tuple"], "E0532"),
    (&["expected type, found variant"], "E0573"),
    (&["expected type, found function"], "E0573"),
    (&["expected type, found constant"], "E0573"),
    (&["expected type, found static"], "E0573"),
    (&["expected type, found local variable"], "E0573"),
    (&["expected type, found module"], "E0573"),
    (&["file not found for module"], "E0583"),
    (&["is ambiguous"], "E0659"),
    (&["closure is expected to take"], "E0593"),
    (&["type mismatch in closure arguments"], "E0631"),
    (&["expected function, found `"], "E0618"),
    (&["cannot apply unary operator"], "E0600"),
    (&["cannot be dereferenced"], "E0614"),
    (&["cannot cast `", "as `bool`"], "E0054"),
    (&["cast to unsized type"], "E0620"),
    (&["on ambiguous numeric type"], "E0689"),
    (&["missing generics for"], "E0107"),
    (&["generic argument", "supplied"], "E0107"),
    (&["explicit use of destructor method"], "E0040"),
    (&["multiple applicable items in scope"], "E0034"),
    (&["but the declaration in trait"], "E0050"),
    (&["has an incompatible type for trait"], "E0053"),
    (&["only traits defined in the current crate can be implemented"], "E0117"),
    (&["cannot define inherent `impl` for a type outside of the crate"], "E0116"),
    (&["conflicting implementations of trait"], "E0119"),
    (&["the trait `Copy` cannot be implemented for this type"], "E0204"),
    (&["is not dyn compatible"], "E0038"),
    (&["the value of the associated type"], "E0191"),
    (&["associated type `", "not found for"], "E0220"),
    (&["is not constrained by the impl trait"], "E0207"),
    (&["type parameter `", "is never used"], "E0392"),
    (&["recursive type", "has infinite size"], "E0072"),
    (&["may not live long enough"], "E0310"),
    (&["explicit lifetime required in the type of"], "E0621"),
    (&["borrowed data escapes outside of"], "E0521"),
    (&["on enum with no `#[default]`"], "E0665"),
    (&["cycle detected when"], "E0391"),
    (&["return type cannot be a trait object"], "E0746"),
    (&["expected a type, found a trait"], "E0782"),
    (&["can't use generic parameters from outer item"], "E0401"),
    (&["refutable pattern in"], "E0005"),
    (&["lower bound for range pattern must be less than"], "E0030"),
    (&["are allowed in range patterns"], "E0029"),
    (&["`return;` in a function whose return type is not"], "E0069"),
    (&["`break` outside of a loop"], "E0268"),
    (&["`continue` outside of a loop"], "E0268"),
    (&["inside of a closure"], "E0267"),
    (&["`break` with value from a"], "E0571"),
    (&["return statement outside of function body"], "E0572"),
    (&["`if` may be missing an `else` clause"], "E0317"),
    (&["used binding `", "initialized"], "E0381"),
    (&["inclusive range with no end"], "E0586"),
    (&["cannot assign to `", "because it is borrowed"], "E0506"),
    (&["cannot use `", "because it was mutably borrowed"], "E0503"),
    (&["closure requires unique access to"], "E0500"),
    (&["because previous closure requires unique access"], "E0501"),
    (&["two closures require unique access"], "E0524"),
    (&["expected a closure that implements the"], "E0525"),
    (&["cannot move out of type `[", "a non-copy"], "E0508"),
    (&["cannot move out of type `", "which implements the `Drop` trait"], "E0509"),
    (&["evaluation of", "failed"], "E0080"),
    (&["attempt to compute `", "which would overflow"], "E0080"),
    (&["cannot be evaluated at compile-time"], "E0493"),
    (&["discriminant value `", "assigned more than once"], "E0081"),
    (&["unterminated double quote string"], "E0765"),
    (&["unterminated double quote byte string"], "E0766"),
    (&["unterminated raw string"], "E0748"),
    (&["unterminated character literal"], "E0762"),
    (&["unterminated byte constant"], "E0763"),
    (&["unterminated block comment"], "E0758"),
    (&["no valid digits found for number"], "E0768"),
    (&["`main` function is not allowed to be `async`"], "E0752"),
    (&["`main` function has wrong type"], "E0580"),
    (&["`main` function is not allowed to have generic parameters"], "E0131"),
    (&["compiled by an incompatible version of rustc"], "E0514"),
    (&["found possibly newer version of crate"], "E0460"),
    (&["reference to field of packed struct is unaligned"], "E0793"),
    (&["cannot transmute between types of different sizes"], "E0512"),
    (&["pattern requires", "elements but array has"], "E0527"),
    (&["expected an array or slice, found"], "E0529"),
    (&["type mismatch resolving"], "E0271"),
    (&["overflow evaluating the requirement"], "E0275"),
    (&["attribute should be applied to a"], "E0517"),
    (&["unrecognized representation hint"], "E0552"),
    (&["is private, and cannot be re-exported"], "E0364"),
    (&["visibility qualifiers are not permitted here"], "E0449"),
    (&["`derive` may only be applied to"], "E0774"),
    (&["found a documentation comment that doesn't document anything"], "E0585"),
    (&["recursion in an async fn requires boxing"], "E0733"),
    (&["requires an `unsafe impl` declaration"], "E0200"),
    (&["is not unsafe"], "E0199"),
];

/// What a program writes when it stops, what a chip writes as it starts, and what cargo writes beside the numbers. Each
/// has one or more sets of pieces, in small letters. All pieces of one set have to stand in the text, and they are pieces
/// that nobody writes by hand: "how do I avoid a stack overflow" is a question, and there is a note on it.
const LINES: &[(&[&[&str]], Help)] = &[
    (
        &[&["called `option::unwrap()` on a `none` value"]],
        help(
            "There was nothing inside, and the program insisted",
            "`unwrap` takes the value out of an `Option`, and stops the program when there is none.",
            &[
                "Ask first: `if let Some(value) = ... { ... }`, and decide what happens otherwise.",
                "The number in the message is the line of that `unwrap`.",
            ],
            Some("option"),
        ),
    ),
    (
        &[&["called `result::unwrap()` on an `err` value"], &["called `result::expect()` on an `err` value"]],
        help(
            "Something failed, and the program had no answer to it",
            "`unwrap` takes the good result, and stops the program when there was a failure instead. What failed stands at the end of the message.",
            &[
                "Deal with both ways: `match sensor.read() { Ok(value) => ..., Err(error) => println!(\"{:?}\", error) }`.",
                "On I2C, a failure with Acknowledge in its name means that no part answered: check its power, its two wires and its address.",
            ],
            Some("result"),
        ),
    ),
    (
        &[&["index out of bounds: the len is"], &["out of range for slice of length"]],
        help(
            "A place past the end of the list was asked for",
            "The message names the length and the place. Counting begins at 0, so a list of five has the places 0 to 4 and no place 5.",
            &[
                "Go over the list itself, and you need no number: `for reading in readings`.",
                "For one place use `get`: it gives `None` when there is no such place.",
            ],
            Some("tuples-and-arrays"),
        ),
    ),
    (
        &[&["attempt to", "with overflow"]],
        help(
            "A sum went past the end of its type",
            "While the program ran, a number became too large for its type, or one that cannot be below zero would have gone there.",
            &[
                "For a difference that may be below zero take an `i32`, or `saturating_sub`, which stops at zero.",
                "A larger type such as `u32` gives more room.",
            ],
            Some("integer-overflow"),
        ),
    ),
    (
        &[&["attempt to divide by zero"], &["with a divisor of zero"]],
        help(
            "Something was divided by zero",
            "That has no result, so the program stopped. At that moment the lower number was 0: a count that has not begun, or a reading that gave nothing.",
            &[
                "Ask first: `if count > 0 { ... }`.",
                "`checked_div` gives `None` in place of a stop.",
            ],
            Some("integer-overflow"),
        ),
    ),
    (
        &[&["already borrowed: "], &["already mutably borrowed: "], &["borrowmuterror"]],
        help(
            "Two parts of the program held the same value at once",
            "A `RefCell` checks while the program runs what the compiler checks otherwise. One part still had the value when another asked for it.",
            &[
                "Let the first one go before the second asks: keep `borrow_mut()` in a short block of its own.",
            ],
            Some("lending-the-light"),
        ),
    ),
    (
        &[&["not yet implemented"]],
        help(
            "The program came to a place that was left open",
            "`todo!()` builds, and stops the program when it is reached.",
            &[
                "Write there what should happen.",
            ],
            None,
        ),
    ),
    (
        &[&["assertion `", "failed"], &["assertion failed: "]],
        help(
            "Something that had to be true was not",
            "`assert` checks a promise you made. With two values it shows both, the left one and the right one.",
            &[
                "Look at the two values: one is what came out, the other what you expected.",
            ],
            Some("panic"),
        ),
    ),
    (
        &[&["stack smashing"], &["has overflowed its stack"], &["a stack overflow in task"]],
        help(
            "The stack ran out",
            "The stack holds the values of every function that is running. A large array in a function uses it up, and so does a function that calls itself again and again.",
            &[
                "Make a large array `static`, so that it has a place of its own.",
                "Or make it smaller.",
            ],
            Some("the-memory-map"),
        ),
    ),
    (
        &[&["memory allocation of", "failed"]],
        help(
            "The heap is full",
            "Something asked for more memory than was left: a list that only grows, or a page that is read in one piece.",
            &[
                "Ask for less at once, and let old values go.",
                "Print how much of the heap is free, once in a while: a number that only falls shows the leak.",
            ],
            Some("text-on-a-chip"),
        ),
    ),
    (
        &[&["wdt_sys_reset"], &["wdt_rtc_reset"], &["wdt_cpu_reset"], &["wdt_reset"], &["task watchdog got triggered"], &["watchdog triggered"]],
        help(
            "The watchdog has restarted the chip",
            "A timer in the chip restarts it when the program has not answered for a while. Something held it up: a loop that never waits, or a wait that never ends.",
            &[
                "Put a short `wait_ms` into each loop that asks again and again.",
                "Print a line before and after each step: the last one that comes shows where it hangs.",
            ],
            Some("timeouts"),
        ),
    ),
    (
        &[&["wrong boot mode detected"]],
        help(
            "The chip runs its program and does not listen",
            "To take a new program an ESP32 has to start in its loader. The computer asks for that over the cable, and this time it did not work.",
            &[
                "Hold BOOT, press RESET and let it go, then let go of BOOT. Then upload again.",
                "On a board without RESET, hold BOOT while you plug the cable in.",
            ],
            Some("getting-a-program-onto-a-board"),
        ),
    ),
    (
        &[&["waiting for download"]],
        help(
            "The board waits for a program and runs none",
            "It has started in its loader. BOOT was held at the start, or something pulls the pin of that button low.",
            &[
                "Press RESET, or take the cable out and put it back, without touching BOOT.",
                "Take off what is wired to that pin: GPIO0 on most ESP32, GPIO9 on a C3 and a C6.",
            ],
            Some("getting-a-program-onto-a-board"),
        ),
    ),
    (
        &[&["invalid header: 0x"], &["flash read err"], &["csum err"]],
        help(
            "There is no whole program in the chip",
            "The loader looked where a program begins and found something else. The flash is empty, or an upload broke off in the middle.",
            &[
                "Upload once more, Blink is enough, and let it come to its end.",
                "If it goes on, try another cable and another USB socket.",
            ],
            Some("getting-a-program-onto-a-board"),
        ),
    ),
    (
        &[&["rst:0x"]],
        help(
            "The chip has just started, and says why",
            "An ESP32 writes this line at every start. The word in the brackets is the reason: POWERON when power came, SW when the program asked for it, WDT for a watchdog, BROWNOUT when the power dipped.",
            &[
                "Once is as it should be. Again and again means that the program falls over: read the lines right before it.",
            ],
            Some("panic"),
        ),
    ),
    (
        &[&["espflash::connection_failed"], &["failed to connect to esp"], &["no serial data received"]],
        help(
            "The chip did not answer",
            "The port is open, and nobody at the other end speaks.",
            &[
                "Hold BOOT, press RESET and let it go, then let go of BOOT. Then upload again.",
                "Try another cable: many carry power and no data.",
            ],
            Some("getting-a-program-onto-a-board"),
        ),
    ),
    (
        &[&["linker `", "not found"], &["linker `", "could not be found"]],
        help(
            "The tool that joins the pieces is not there",
            "The last step of a build is done by a program called the linker, and this computer does not have it.",
            &[
                "Open Tools at the left and press Get ready: it fetches what this board needs.",
                "`link.exe` is the linker for programs of Windows itself. A library may need it while it is built.",
            ],
            Some("tools-and-keys"),
        ),
    ),
    (
        &[&["failed to select a version for"]],
        help(
            "Two libraries do not agree on a third",
            "Each wants another version of the same crate, and no version suits both.",
            &[
                "Take out the one you added last, and verify again.",
                "Look on crates.io for versions of the two that came out at about the same time.",
            ],
            Some("the-libraries-list"),
        ),
    ),
    (
        &[&["no matching package named"], &["no matching package found"]],
        help(
            "There is no library of that name",
            "Cargo asked crates.io for it and got no such name back.",
            &[
                "Check the spelling: `embedded-hal` has a line in the middle and `embedded_hal` a low one, and Cargo.toml wants it as crates.io shows it.",
            ],
            Some("the-libraries-list"),
        ),
    ),
    (
        &[&["cannot be built because it requires rustc"], &["requires rustc", "or newer"]],
        help(
            "This library wants a newer Rust",
            "It uses something that the Rust on this computer does not know yet.",
            &[
                "Bring Rust up to date: `rustup update` in a terminal.",
                "Or take a version of the library that is a little older.",
            ],
            Some("the-libraries-list"),
        ),
    ),
    (
        &[&["could not find `cargo.toml`"]],
        help(
            "Cargo was started in the wrong folder",
            "It looks for the file `Cargo.toml` where it is started, and in the folders above.",
            &[
                "In a terminal, go into the folder of the project first: `cd my-project`.",
                "In Liyab there is no need: Verify knows where the project is.",
            ],
            Some("what-a-build-says"),
        ),
    ),
    (
        &[&["no global memory allocator found"]],
        help(
            "The program wants a heap, and there is none",
            "Something in it, often a library, uses lists and texts that grow. For that the program has to set some memory aside at its start.",
            &[
                "On an ESP32 a line at the top of `main` does it: `esp_alloc::heap_allocator!(size: 64 * 1024);`. The examples with Wi-Fi have it.",
                "Or take a list with a fixed room, from the crate heapless.",
            ],
            Some("heapless"),
        ),
    ),
    (
        &[&["eh_personality"], &["unwinding panics are not supported"]],
        help(
            "The program is built as if somebody could catch a panic",
            "On a PC that is possible. On a chip nobody is there, and a project has to say so.",
            &[
                "In a project of your own, write `panic = \"abort\"` under `[profile.dev]` and under `[profile.release]` in `Cargo.toml`.",
                "In Liyab, choose your board at the top: the project is then built for the chip.",
            ],
            Some("what-a-build-says"),
        ),
    ),
    (
        &[&["process didn't exit successfully"]],
        help(
            "This line only says that a tool has stopped",
            "Cargo repeats what it had started, and that it ended badly. What went wrong stands above.",
            &[
                "Go up to the first line that begins with the word error.",
            ],
            Some("what-a-build-says"),
        ),
    ),
];

/// The help for a line that nobody writes by hand, whether it was copied with its marks and capitals or not.
pub(super) fn of_a_line(text: &str) -> Option<Help> {
    let said = text.to_lowercase();
    LINES.iter().find(|(sets, _)| sets.iter().any(|set| set.iter().all(|piece| said.contains(piece)))).map(|(_, help)| *help)
}

/// What the makers of the compiler say of a number.
#[derive(Deserialize)]
pub struct Makers {
    code: String,
    /// The first paragraph of the Rust error index, as it is written.
    pub says: String,
    /// The first of its examples that builds.
    #[serde(default)]
    pub builds: String,
    /// The compiler of today does not write this number any more.
    #[serde(default)]
    pub is_old: bool,
}

/// The words of the makers of Rust for a number that has no plain ones here. Nothing for one that does not exist.
pub fn of_the_makers(code: &str) -> Option<&'static Makers> {
    #[derive(Deserialize)]
    struct File {
        code: Vec<Makers>,
    }
    static READ: OnceLock<Vec<Makers>> = OnceLock::new();
    let all = READ.get_or_init(|| {
        let file: File = toml::from_str(include_str!("../../answers/codes.toml")).unwrap_or_else(|problem| panic!("answers/codes.toml: {problem}"));
        file.code
    });
    all.iter().find(|makers| makers.code == code)
}

#[cfg(test)]
mod tests {
    use super::super::{code_of, codes, of_text};
    use super::*;

    /// Each number with what Rust 1.95 wrote for the example of its own error index.
    const WRITTEN: &str = include_str!("../../../../docs/research/round22/codes.tsv");

    #[test]
    fn every_number_of_the_compiler_has_an_answer() {
        let mut numbers = 0;
        for row in WRITTEN.lines().skip(1) {
            let code = row.split('\t').next().unwrap();
            let plain = super::super::of_code(code, "").is_some();
            assert!(plain != of_the_makers(code).is_some(), "{code} has both, or neither");
            assert_eq!(plain, codes().any(|known| known == code), "{code}");
            numbers += 1;
        }
        assert!(numbers > 500, "{numbers}");
        assert!(of_the_makers("E0999").is_none() && super::super::of_code("E0999", "").is_none());
    }

    /// What the compiler wrote leads to help for that very number, or to that of one that says the same.
    #[test]
    fn a_line_of_the_compiler_is_known_without_its_number() {
        let mut known = 0;
        let mut wrong = Vec::new();
        for row in WRITTEN.lines().skip(1) {
            let (code, message) = row.split_once('\t').unwrap();
            let Some(found) = code_of(message).filter(|_| !message.is_empty()) else { continue };
            let title = |code: &str| super::super::of_code(code, "").map(|help| help.title);
            if title(code).is_some() && title(code) == title(found) {
                known += 1;
            } else {
                wrong.push(format!("{code}, and not {found}: {message}"));
            }
        }
        assert!(known > 130, "only {known}");
        // Those are numbers that share a message with another, as E0451 and E0616 do for a private field.
        assert!(wrong.len() <= 12, "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
    }

    #[test]
    fn what_a_board_writes_is_known() {
        for (line, title) in [
            ("panicked at src/main.rs:20:9: index out of bounds: the len is 5 but the index is 5", "A place past the end of the list was asked for"),
            ("panicked at 'called `Option::unwrap()` on a `None` value'", "There was nothing inside, and the program insisted"),
            ("called `Result::unwrap()` on an `Err` value: AcknowledgeCheckFailed(Address)", "Something failed, and the program had no answer to it"),
            ("attempt to subtract with overflow", "A sum went past the end of its type"),
            ("rst:0x10 (RTCWDT_RTC_RESET),boot:0x8", "The watchdog has restarted the chip"),
            ("rst:0x1 (POWERON),boot:0xc (SPI_FAST_FLASH_BOOT)", "The chip has just started, and says why"),
            ("Wrong boot mode detected (0x13)! The chip needs to be in download mode.", "The chip runs its program and does not listen"),
            ("error: linker `rust-lld` not found", "The tool that joins the pieces is not there"),
            ("error: no global memory allocator found but one is required", "The program wants a heap, and there is none"),
            ("expected `u32`, found `i32`", "A value of one kind is used where another kind is wanted"),
            ("expected `;`, found `}`", "A semicolon is missing"),
        ] {
            assert_eq!(of_text(line).map(|help| help.title), Some(title), "{line}");
        }
        for question in [
            "how do i avoid an overflow",
            "what is a watchdog",
            "how do i borrow a value",
            "the board resets",
            "what is a stack overflow",
            "why does it say index out of bounds",
            "the pin is already borrowed",
        ] {
            assert!(of_a_line(question).is_none(), "{question}");
        }
    }

    #[test]
    fn the_help_here_is_written_as_sentences() {
        for help in CODES.iter().map(|code| of_code(code).unwrap()).chain(LINES.iter().map(|(_, help)| *help)) {
            let title = help.title;
            assert!(!title.ends_with('.') && help.means.ends_with('.') && !help.try_this.is_empty(), "{title}");
            assert!(help.try_this.iter().all(|step| step.ends_with('.')), "{title}");
            assert!(!help.means.contains('\u{2014}') && help.means.len() < 330, "{title}");
            assert!(help.lesson.is_none_or(|id| crate::lessons::find(id).is_some()), "{title}: {:?}", help.lesson);
        }
    }
}
