//! Room for reading a sketch as Rust.
//!
//! `syn` reads Rust the way its grammar is written: for a thing that is inside another it
//! calls itself, once for every level. What then walks the result does the same, and so
//! does Rust when it lets go of it. On the thread of the window that has one megabyte of
//! stack to happen in, and it was measured on 21 December 2026 how little of a sketch that
//! is: 122 types inside each other's angle brackets, 132 functions inside each other, 148
//! `if`, 300 `&` before a type, 704 `!` in a row. One more, and Liyab ended at once with
//! "has overflowed its stack", and what was not saved went with it. It was found by the
//! deep check before the release, on sketches made for the purpose, with Peek and with
//! Rename. Nobody writes such a sketch by hand. A program still must not end because of
//! what is in a file.
//!
//! So a sketch is read as Rust on a thread of its own that has a large stack, and only
//! when it is no longer and no deeper than that stack is enough for. A sketch beyond that
//! is treated as one that does not read as Rust at the moment, which every caller already
//! had an answer for. The numbers, and how they were measured, are in `docs/TESTS.md`
//! under 21 December 2026.
//!
//! The thread mends a second thing. With `span-locations`, `proc-macro2` keeps the text
//! of everything it reads for as long as the thread that read it lives, so that a place in
//! it can be given as a line. On the thread of the window that was every state of the
//! sketch that had ever been looked into, kept until Liyab closed. A thread that ends
//! gives it all back.

/// The stack of the thread that reads. Windows sets this aside as addresses only, and
/// gives memory as the stack is used: a sketch written by hand uses a few thousandths.
const STACK: usize = 512 * 1024 * 1024;

/// The longest text that is read as Rust, in bytes: some two thousand lines. A level is
/// at least one byte of text, and the dearest shape that was measured takes 4,300 bytes
/// of stack for each byte of text (types in angle brackets): at this length that is a
/// little over half the stack, for a shape that the counts below refuse long before.
pub const LONGEST: usize = 64 * 1024;

/// How deep brackets may be inside each other, and angle brackets within one statement.
/// A level costs up to nine thousand bytes of stack. Twenty is deep for a program
/// written by hand.
pub const DEEPEST: usize = 256;

/// How many of `!`, `-`, `*`, `&` and `|` may stand in a row with nothing between them.
/// Each is one more level for the reader when it stands before a value or a type. A line
/// of dashes in a comment is shorter than this.
pub const RUN: usize = 1024;

/// Whether a text is one that is read as Rust: not too long, its brackets not too deep
/// inside each other, and no endless row of signs in it.
///
/// The brackets are counted as they stand, those in a string or a comment with the
/// rest. That counts too many at worst, and a sketch that is refused wrongly is only
/// looked into by its lines, as a sketch that is half typed is. A bracket that closes
/// inside a string can hide a level from this count; what gets through by that is far
/// longer for each level, and is held by `LONGEST`.
///
/// `<` is a bracket only around types, and "less than" everywhere else, where nothing
/// closes it. So it is counted from the last `;` or brace: no statement holds two
/// hundred comparisons, and a type nested that deep is all in one.
pub fn fits(text: &str) -> bool {
    if text.len() > LONGEST {
        return false;
    }
    let mut depth = 0usize;
    let mut angles = 0usize;
    let mut run = 0usize;
    for byte in text.bytes() {
        match byte {
            b'(' | b'[' | b'{' => {
                depth += 1;
                if depth > DEEPEST {
                    return false;
                }
            }
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'<' => {
                angles += 1;
                if angles > DEEPEST {
                    return false;
                }
            }
            b'>' => angles = angles.saturating_sub(1),
            _ => {}
        }
        if matches!(byte, b';' | b'{' | b'}') {
            angles = 0;
        }
        if matches!(byte, b'!' | b'-' | b'*' | b'&' | b'|') {
            run += 1;
            if run > RUN {
                return false;
            }
        } else {
            run = 0;
        }
    }
    true
}

/// Does a piece of work where there is room for it, and gives what it gave. Nothing when
/// the thread could not be started: the caller then goes on as with a text that does not
/// read. A panic in the work is a panic here.
pub fn with_room<R: Send>(work: impl FnOnce() -> R + Send) -> Option<R> {
    std::thread::scope(|scope| {
        let reader = std::thread::Builder::new()
            .name("liyab reads a sketch".to_string())
            .stack_size(STACK)
            .spawn_scoped(scope, work)
            .ok()?;
        match reader.join() {
            Ok(given) => Some(given),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}

/// Reads a text as a file of Rust and does a piece of work on what was read, both where
/// there is room. Nothing when the text is not one that is read (`fits`), or is not Rust
/// as it stands. What was read never leaves the thread: letting go of it needs the room
/// too.
pub fn read<R: Send>(text: &str, work: impl FnOnce(&syn::File) -> R + Send) -> Option<R> {
    if !fits(text) {
        return None;
    }
    with_room(|| syn::parse_file(text).ok().map(|file| work(&file)))?
}

/// Reads a file of Liyab's own as Rust, however long it is. The limits above are for what
/// somebody else may have written. A file of the libraries is what it was when Liyab was built:
/// long, and nowhere deep. On 24 December 2026 `parts.rs` grew past `LONGEST` by 262 bytes, and
/// Peek and the list of suggestions knew no part any more, without a word.
pub fn read_our_own<R: Send>(text: &str, work: impl FnOnce(&syn::File) -> R + Send) -> Option<R> {
    with_room(|| syn::parse_file(text).ok().map(|file| work(&file)))?
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sketch with something in its `main`, and something before it.
    fn sketch(before: &str, inside: &str) -> String {
        format!(
            "#![no_std]\n#![no_main]\nuse liyab::prelude::*;\n{before}\n#[entry]\nfn main() -> ! {{\n    let mut board = Board::start();\n    {inside}\n    loop {{\n        board.led.toggle();\n        wait_ms(500);\n    }}\n}}\n"
        )
    }

    /// One thing inside itself so many times.
    fn nest(open: &str, middle: &str, close: &str, times: usize) -> String {
        format!("{}{middle}{}", open.repeat(times), close.repeat(times))
    }

    #[test]
    fn a_sketch_written_by_hand_is_read() {
        let text = sketch("const PAUSE: u32 = 500;", "if board.led.is_on() { wait_ms(PAUSE); }");
        assert!(fits(&text));
        assert_eq!(read(&text, |file| file.items.len()), Some(3));
        // A line of dashes in a comment, as people draw them, changes nothing.
        let ruled = format!("// {}\n{text}", "-".repeat(400));
        assert!(fits(&ruled));
        assert_eq!(read(&ruled, |file| file.items.len()), Some(3));
        // And a sketch that is being typed is simply not read.
        assert_eq!(read("fn main() {", |file| file.items.len()), None);
    }

    #[test]
    fn what_is_too_long_or_too_deep_is_not_read_at_all() {
        let deep = sketch("", &nest("{", "", "}", DEEPEST));
        assert!(!fits(&deep), "one bracket deeper than is read");
        assert_eq!(read(&deep, |file| file.items.len()), None);
        let shallower = sketch("", &nest("{", "", "}", DEEPEST - 3));
        assert!(fits(&shallower));
        let signs = sketch("", &format!("let _x = {}true;", "!".repeat(RUN + 1)));
        assert!(!fits(&signs));
        let long = sketch("", &"board.led.toggle();\n".repeat(LONGEST / 20 + 1));
        assert!(!fits(&long));
        // Brackets that only open are counted too: nothing is read to find that out.
        assert!(!fits(&"(".repeat(1_000)));
        // Types inside each other's angle brackets, one deeper than is read.
        let types = sketch("", &format!("let _x:{} =y;", nest("A<", "u8", ">", DEEPEST + 1)));
        assert!(!fits(&types));
        // "Less than" is no bracket: a sketch may compare as often as it likes.
        let compares = sketch("", &"if board.led.is_on() && 1 < 2 { wait_ms(1); }\n".repeat(600));
        assert!(fits(&compares));
        assert_eq!(read(&compares, |file| file.items.len()), Some(2));
        // And a page of a web server kept in a string is full of them, each closed.
        let page = sketch("const PAGE: &str = \"<html><body><div><p>on</p></div></body></html>\";", "");
        assert!(fits(&page));
    }

    /// Every shape that ended Liyab on 21 December 2026, far deeper than it ended at, or as
    /// deep as is read at all where that is less. Each is read, and let go of, without a word.
    #[test]
    fn the_shapes_that_ended_liyab_are_read_with_room_to_spare() {
        // `main` is one bracket itself.
        let most = DEEPEST - 2;
        let shapes: Vec<(&str, String)> = vec![
            ("if", sketch("", &nest("if true{", "board.led.toggle();", "}", most))),
            ("fn in fn", sketch("", &nest("fn a(){", "", "}", most))),
            ("match", sketch("", &format!("{};", nest("match 1{_=>", "1", "}", most)))),
            ("brackets", sketch("", &format!("let _x={};", nest("(", "1", ")", most)))),
            ("calls", sketch("", &format!("let _x={};", nest("f(", "1", ")", most)))),
            ("not", sketch("", &format!("let _x={}true;", "!".repeat(RUN)))),
            ("minus", sketch("", &format!("let _x={}1;", "-".repeat(RUN)))),
            ("type", sketch("", &format!("let _x:{}u8=y;", "&".repeat(RUN)))),
            ("closures", sketch("", &format!("let _f={}1;", "||".repeat(RUN / 2)))),
            ("else if", sketch("", &format!("if false{{}}{}else{{}}", "else if false{}".repeat(4_000)))),
            ("sum", sketch("", &format!("let _x=1{};", "+1".repeat(9_000)))),
            ("methods", sketch("", &format!("let _x=a{};", ".a()".repeat(15_000)))),
            ("assign", sketch("", &format!("a{}=1;", "=a".repeat(2_500)))),
            ("returns", sketch("", &format!("{}1;", "return ".repeat(1_800)))),
            ("generics", sketch("", &format!("let _x:{} =y;", nest("A<", "u8", ">", most)))),
            ("pointers", sketch("", &format!("let _x:{}u8=y;", "*const ".repeat(1_500)))),
            ("spaced types", sketch("", &format!("let _x:{}u8=y;", "& ".repeat(10_000)))),
            ("spaced closures", sketch("", &format!("let _f={}1;", "|a| ".repeat(5_000)))),
            ("fn types", sketch("", &format!("let _x:{}u8=y;", "fn()->".repeat(3_000)))),
        ];
        for (name, text) in &shapes {
            assert!(fits(text), "{name} is not read at all, and so proves nothing");
            assert_eq!(read(text, |file| file.items.len()), Some(2), "{name}");
        }
    }

    #[test]
    fn a_panic_in_the_work_is_a_panic_of_the_caller() {
        let caught = std::panic::catch_unwind(|| with_room(|| -> u8 { panic!("as it was") }));
        let said = caught.expect_err("the panic comes through");
        assert_eq!(said.downcast_ref::<&str>(), Some(&"as it was"));
    }
}
