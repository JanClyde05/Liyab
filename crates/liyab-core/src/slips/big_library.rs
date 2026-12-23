//! What a sketch brings from Rust's big library, which needs an operating system.
//!
//! Three things become of it on a chip. What asks no system for anything stands in the small
//! library `core` under the same name. Waiting and looking at the clock have words in the Liyab
//! libraries. The rest needs memory that grows, files or a network, and has no line that does
//! the same.

use super::sketch::{arguments, bracketed};
use super::*;
use crate::explain;

/// What becomes of a path of the big library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Here {
    /// The same path begins with `core`.
    InCore,
    /// `wait_ms` does it.
    Waits,
    /// `milsec()` does it.
    Clock,
    /// `heard()` does it.
    Typed,
    /// A map, which grows.
    Map,
    /// Anything else that grows.
    Grows,
    Nowhere,
}

/// What became of the path behind `std::`.
fn here(path: &[&str]) -> Here {
    const IN_CORE: [&str; 40] = [
        "any", "array", "ascii", "borrow", "cell", "char", "clone", "cmp", "convert", "default", "error", "f32", "f64",
        "fmt", "future", "hash", "hint", "i128", "i16", "i32", "i64", "i8", "isize", "iter", "marker", "mem", "num",
        "ops", "option", "panic", "pin", "ptr", "result", "slice", "str", "u128", "u16", "u32", "u64", "u8",
    ];
    let first = path.first().copied().unwrap_or("");
    let second = path.get(1).copied().unwrap_or("");
    match (first, second) {
        ("thread", _) => Here::Waits,
        ("time", "Duration" | "") => Here::InCore,
        ("time", "Instant") => Here::Clock,
        ("io", _) => Here::Typed,
        ("collections", "HashMap" | "BTreeMap") => Here::Map,
        ("collections" | "string" | "vec" | "boxed" | "rc" | "format", _) => Here::Grows,
        ("sync", "Arc" | "Weak") => Here::Grows,
        ("sync", "atomic") => Here::InCore,
        ("fmt", "format") => Here::Grows,
        ("borrow", "Cow" | "ToOwned") => Here::Grows,
        ("hash", "DefaultHasher" | "RandomState") => Here::Nowhere,
        ("net", "IpAddr" | "Ipv4Addr" | "Ipv6Addr" | "SocketAddr" | "SocketAddrV4" | "SocketAddrV6") => Here::InCore,
        ("usize", _) => Here::InCore,
        (first, _) if IN_CORE.contains(&first) => Here::InCore,
        _ => Here::Nowhere,
    }
}

/// The words for what is not in `core`.
fn words_for(home: Here) -> Option<Help> {
    match home {
        Here::InCore => Some(words::FROM_CORE),
        Here::Waits => Some(words::STD_WAIT),
        Here::Clock => Some(words::STD_CLOCK),
        Here::Typed => Some(elsewhere::SERIAL_READ),
        Here::Map => Some(words::NO_MAP),
        Here::Grows => heap(),
        // The words for `std` as a whole.
        Here::Nowhere => explain::of_code("E0433", "`std`"),
    }
}

/// The words for what needs memory that grows: `String`, `Vec`, `Box`.
pub(super) fn heap() -> Option<Help> {
    explain::of_code("E0425", "`Vec`")
}

/// An error about the big library: about `std` itself, or about a word that is only in it.
pub(super) fn found(slip: &Slip) -> Option<Found> {
    let name = slip.name(0).split("::").next().unwrap_or("");
    if !matches!(name, "std" | "thread" | "sleep" | "Instant" | "Duration" | "SystemTime") {
        return None;
    }
    // A thing or a function of that name that the sketch makes itself.
    if slip.sheet.known.makes(name) {
        return None;
    }
    let kit = project::uses_kit(slip.sheet.known.text());
    if slip.source.trim_start().starts_with("use ") {
        return (name == "std").then(|| in_a_use_line(slip, kit)).flatten();
    }
    if let Some(change) = wait(slip) {
        let mend = if kit {
            own(vec![change], "The same wait, counted by the chip.")
        } else {
            Mend::Drop
        };
        return say(words::STD_WAIT, mend);
    }
    if let Some(change) = clock(slip).filter(|_| kit) {
        return say(
            words::STD_CLOCK,
            own(vec![change], "The milliseconds since the chip started."),
        );
    }
    let path = path_at_the_mark(slip);
    let path: Vec<&str> = path.iter().map(String::as_str).collect();
    let home = match (name, path.split_first()) {
        ("std", Some((_, rest))) => here(rest),
        ("std", None) => Here::Nowhere,
        ("thread" | "sleep", _) => Here::Waits,
        ("Instant", _) => Here::Clock,
        // `Duration` alone: the compiler knows where it is.
        ("Duration", _) => return None,
        _ => Here::Nowhere,
    };
    let mend = if home == Here::InCore && name == "std" {
        own(vec![slip.at_mark("core")], "The same, from the small library.")
    } else {
        Mend::Drop
    };
    say(words_for(home)?, mend)
}

/// The path the mark begins: `std`, `time`, `Instant` and `now` for `std::time::Instant::now()`.
fn path_at_the_mark(slip: &Slip) -> Vec<String> {
    let rest = cut(slip.source, slip.column, usize::MAX);
    let taken: String = rest
        .chars()
        .take_while(|letter| letter.is_alphanumeric() || matches!(letter, '_' | ':'))
        .collect();
    taken
        .split("::")
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

// ----------------------------------------------------------------------------- the use lines

/// `use std::time::Duration;`, and lines with several things in braces.
fn in_a_use_line(slip: &Slip, kit: bool) -> Option<Found> {
    let Ok(line) = syn::parse_str::<syn::ItemUse>(slip.source.trim()) else {
        // It goes over several lines: its words stand further down.
        return say(words_for(Here::Nowhere)?, Mend::Drop);
    };
    let mut paths = Vec::new();
    flatten(&line.tree, &mut Vec::new(), &mut paths);
    let homes: Vec<Here> = paths
        .iter()
        .map(|path| {
            let path: Vec<&str> = path.iter().skip(1).map(String::as_str).collect();
            let home = here(&path);
            // A span of time that is only made to wait for it goes with the wait.
            let of_the_wait = kit && path == ["time", "Duration"] && only_in_a_wait(slip, "Duration");
            // `use std::time;` is mostly there for the clock.
            let of_the_clock = path == ["time"] && slip.sheet.has("Instant");
            if of_the_wait {
                Here::Waits
            } else if of_the_clock {
                Here::Clock
            } else {
                home
            }
        })
        .collect();
    if homes.iter().all(|home| *home == Here::InCore) {
        return say(
            words::FROM_CORE,
            own(vec![slip.at_mark("core")], "The same, from the small library."),
        );
    }
    let goes = |home: &Here| kit && matches!(home, Here::Waits | Here::Clock);
    if let Some(other) = homes.iter().find(|home| **home != Here::InCore && !goes(home)) {
        return say(words_for(*other)?, Mend::Drop);
    }
    let why = homes.iter().find(|home| goes(home))?;
    let stay: Vec<String> = paths
        .iter()
        .zip(&homes)
        .filter(|(_, home)| **home == Here::InCore)
        .map(|(path, _)| path[1..].join("::"))
        .collect();
    let mend = match stay.as_slice() {
        [] => own(
            vec![slip.sheet.line_out(slip.line)],
            "The Liyab libraries have their own words for it.",
        ),
        [one] => own(
            vec![slip.sheet.line_anew(slip.line, &format!("use core::{one};"))],
            "What is left stands in the small library.",
        ),
        more => own(
            vec![slip
                .sheet
                .line_anew(slip.line, &format!("use core::{{{}}};", more.join(", ")))],
            "What is left stands in the small library.",
        ),
    };
    say(words_for(*why)?, mend)
}

/// Every path of a `use` line on its own: `std::fmt` and `std::time::Duration` for
/// `use std::{fmt, time::Duration};`. What it is renamed to stays with its last part.
pub(super) fn flatten(tree: &syn::UseTree, before: &mut Vec<String>, paths: &mut Vec<Vec<String>>) {
    let mut path = before.clone();
    match tree {
        syn::UseTree::Path(part) => {
            path.push(part.ident.to_string());
            flatten(&part.tree, &mut path, paths);
        }
        syn::UseTree::Name(name) => {
            if name.ident != "self" {
                path.push(name.ident.to_string());
            }
            paths.push(path);
        }
        syn::UseTree::Rename(renamed) => {
            path.push(format!("{} as {}", renamed.ident, renamed.rename));
            paths.push(path);
        }
        syn::UseTree::Glob(_) => {
            path.push("*".to_string());
            paths.push(path);
        }
        syn::UseTree::Group(group) => {
            for one in &group.items {
                flatten(one, before, paths);
            }
        }
    }
}

/// Whether a name stands only in `use` lines and in waits.
fn only_in_a_wait(slip: &Slip, name: &str) -> bool {
    let places = slip.sheet.places_of(name);
    let mut in_a_wait = false;
    for (line, _) in places {
        let bare = slip.sheet.bare(line);
        if bare.trim_start().starts_with("use ") {
            continue;
        }
        if !bare.contains("sleep(") {
            return false;
        }
        in_a_wait = true;
    }
    in_a_wait
}

// ------------------------------------------------------------------------ waits and the clock

/// The wait of the big library the mark stands in, written with the words used here:
/// `wait_ms(500)` for `std::thread::sleep(std::time::Duration::from_millis(500))`.
fn wait(slip: &Slip) -> Option<Change> {
    let (from, inside, to) = call_at_the_mark(slip, "sleep")?;
    Some(slip.sheet.change(slip.line, from, to, waited(&inside)?))
}

/// `std::time::Instant::now()`, which is `milsec()` here.
fn clock(slip: &Slip) -> Option<Change> {
    let (from, inside, to) = call_at_the_mark(slip, "Instant::now")?;
    inside
        .trim()
        .is_empty()
        .then(|| slip.sheet.change(slip.line, from, to, "milsec()"))
}

/// A call the mark stands in, whatever path stands before its name: the column it begins at,
/// what stands in its brackets, and the column behind it.
fn call_at_the_mark(slip: &Slip, name: &str) -> Option<(usize, String, usize)> {
    let bare: Vec<char> = slip.bare().chars().collect();
    let source: Vec<char> = slip.source.chars().collect();
    let wanted: Vec<char> = name.chars().chain(['(']).collect();
    let of_a_path = |letter: &char| letter.is_alphanumeric() || matches!(letter, '_' | ':');
    (0..bare.len())
        .filter(|at| bare[*at..].starts_with(&wanted))
        .find_map(|at| {
            let begins = bare[..at]
                .iter()
                .rposition(|letter| !of_a_path(letter))
                .map_or(0, |at| at + 1);
            // `my_sleep(...)` is another word.
            if begins < at && bare[at - 1] != ':' {
                return None;
            }
            let rest: String = source.get(at + wanted.len() - 1..)?.iter().collect();
            let (inside, taken) = bracketed(&rest)?;
            let ends = at + wanted.len() - 1 + taken;
            (begins + 1..=ends)
                .contains(&slip.column)
                .then_some((begins + 1, inside, ends + 1))
        })
}

/// How a wait is written here, by what stood in its brackets.
pub(super) fn waited(inside: &str) -> Option<String> {
    /// Below this a bare number may well be a count of seconds.
    const SURELY_THOUSANDTHS: u64 = 50;
    let inside = inside.trim();
    if let Some(number) = whole(inside) {
        return (number >= SURELY_THOUSANDTHS).then(|| format!("wait_ms({number})"));
    }
    let open = inside.find('(')?;
    let (handed, taken) = bracketed(&inside[open..])?;
    if open + taken < inside.len() {
        return None;
    }
    let mut path = inside[..open].rsplit("::");
    let (made, of) = (path.next()?.trim(), path.next()?.trim());
    if of != "Duration" {
        return None;
    }
    let handed = handed.trim();
    let is_a_name = sketch::is_a_name(handed);
    match made {
        "from_millis" => Some(format!(
            "wait_ms({})",
            whole(handed).map_or(handed.to_string(), |number| number.to_string())
        )),
        "from_micros" => Some(format!(
            "wait_us({})",
            whole(handed).map_or(handed.to_string(), |number| number.to_string())
        )),
        "from_secs" if is_a_name => Some(format!("wait_ms({handed} * 1000)")),
        "from_secs" => Some(format!("wait_ms({})", whole(handed)?.checked_mul(1000)?)),
        "from_secs_f32" | "from_secs_f64" => {
            let thousandths = handed.parse::<f64>().ok()? * 1000.0;
            let is_whole = (thousandths - thousandths.round()).abs() < 1e-6 && (1.0..=4e9).contains(&thousandths);
            is_whole.then(|| format!("wait_ms({})", thousandths.round() as u64))
        }
        "new" => {
            let both = arguments(handed);
            let [seconds, billionths] = both.as_slice() else {
                return None;
            };
            let thousandths = whole(seconds)?.checked_mul(1000)? + whole(billionths)? / 1_000_000;
            (thousandths > 0).then(|| format!("wait_ms({thousandths})"))
        }
        _ => None,
    }
}

/// A plain whole number, also with `_` between its digits or its kind behind it.
fn whole(text: &str) -> Option<u64> {
    let text = ["u64", "u32", "u16"]
        .iter()
        .find_map(|kind| text.strip_suffix(kind))
        .unwrap_or(text);
    let digits: String = text.chars().filter(|letter| *letter != '_').collect();
    (digits.starts_with(|letter: char| letter.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_is_written_with_the_word_used_here() {
        assert_eq!(waited("500").as_deref(), Some("wait_ms(500)"));
        assert_eq!(waited("Duration::from_millis(500)").as_deref(), Some("wait_ms(500)"));
        assert_eq!(
            waited("std::time::Duration::from_millis(1_000)").as_deref(),
            Some("wait_ms(1000)")
        );
        assert_eq!(
            waited("Duration::from_millis(PAUSE)").as_deref(),
            Some("wait_ms(PAUSE)")
        );
        assert_eq!(waited("Duration::from_micros(10)").as_deref(), Some("wait_us(10)"));
        assert_eq!(waited("Duration::from_secs(2)").as_deref(), Some("wait_ms(2000)"));
        assert_eq!(
            waited("Duration::from_secs(PAUSE)").as_deref(),
            Some("wait_ms(PAUSE * 1000)")
        );
        assert_eq!(waited("Duration::from_secs_f32(0.5)").as_deref(), Some("wait_ms(500)"));
        assert_eq!(
            waited("Duration::new(1, 500_000_000)").as_deref(),
            Some("wait_ms(1500)")
        );
        // One second or one thousandth: the line does not say.
        assert_eq!(waited("1"), None);
        assert_eq!(waited("pause"), None);
        assert_eq!(waited("Duration::from_millis(5) + rest"), None);
    }

    #[test]
    fn each_path_has_a_place() {
        assert_eq!(here(&["time", "Duration"]), Here::InCore);
        assert_eq!(here(&["fmt", "Write as _"]), Here::InCore);
        assert_eq!(here(&["sync", "atomic", "AtomicBool"]), Here::InCore);
        assert_eq!(here(&["sync", "Mutex"]), Here::Nowhere);
        assert_eq!(here(&["thread"]), Here::Waits);
        assert_eq!(here(&["time", "Instant"]), Here::Clock);
        assert_eq!(here(&["collections", "HashMap"]), Here::Map);
        assert_eq!(here(&["collections", "VecDeque"]), Here::Grows);
        assert_eq!(here(&["fs", "File"]), Here::Nowhere);
        for home in [
            Here::InCore,
            Here::Waits,
            Here::Clock,
            Here::Typed,
            Here::Map,
            Here::Grows,
            Here::Nowhere,
        ] {
            assert!(words_for(home).is_some(), "{home:?}");
        }
    }

    #[test]
    fn a_use_line_is_read_path_by_path() {
        let line: syn::ItemUse = syn::parse_str("use std::{fmt::{self, Write as _}, time::Duration, io::*};").unwrap();
        let mut paths = Vec::new();
        flatten(&line.tree, &mut Vec::new(), &mut paths);
        let paths: Vec<String> = paths.iter().map(|path| path.join("::")).collect();
        assert_eq!(
            paths,
            ["std::fmt", "std::fmt::Write as _", "std::time::Duration", "std::io::*"]
        );
    }
}
