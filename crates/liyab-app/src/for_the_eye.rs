//! What Lia says, written for the eye.
//!
//! The steps of a lesson and some answers are spelled the way they are said, because her voice reads them: "the E S P thirty
//! two family", "press Alt with F twelve", "board dot led". A reader wants ESP32, Alt+F12 and board.led. The recording is made
//! of the words as they stand, so they stay as they are, and only what is drawn is changed here. A word of the program that is
//! written as in the program is also a word the panel can mark, where the editor marks it.

use std::borrow::Cow;

/// What is said, and what is written for it. Of two that begin alike, the longer one stands first.
const WRITTEN: &[(&str, &str)] = &[
    // Chips and boards.
    ("E S P thirty two C three", "ESP32-C3"),
    ("E S P thirty two", "ESP32"),
    ("R P twenty forty", "RP2040"),
    ("R P I, R P two", "RPI-RP2"),
    ("S T M thirty two", "STM32"),
    ("S T Link", "ST-Link"),
    ("P I C thirty two", "PIC32"),
    ("eight bit P I C", "8-bit PIC"),
    ("eighty fifty one", "8051"),
    ("U F two", "UF2"),
    ("marked boot on the Zero, and boot sel", "marked BOOT on the Zero, and BOOTSEL"),
    ("H C S R zero four", "HC-SR04"),
    // Pins, and what is on them.
    ("P A five, P B twelve, P C thirteen", "PA5, PB12, PC13"),
    ("A five, B twelve, C thirteen", "A5, B12, C13"),
    ("called C thirteen", "called C13"),
    ("pin A nine", "pin A9"),
    ("PIN A, PIN B, PIN C and PIN D", "PIN_A, PIN_B, PIN_C and PIN_D"),
    ("A G P S", "A GPS"),
    // Figures of another base, and notes.
    ("Forty two in decimal is two A in hex, one zero one zero one zero in binary, and five two", "42 in decimal is 2A in hex, 101010 in binary, and 52"),
    ("three F C", "3FC"),
    ("three C", "3C"),
    ("four two, the text", "42, the text"),
    ("its flash from one zero and its RAM from two zero", "its flash from 10 and its RAM from 20"),
    ("from C four to C six", "from C4 to C6"),
    // Words of the libraries, as a sketch writes them.
    ("Wait M S", "wait_ms"),
    ("Wait U S", "wait_us"),
    ("Is pressed says", "is_pressed says"),
    ("Was pressed is true", "was_pressed is true"),
    ("word, wait for press", "word, wait_for_press"),
    ("Button at, with a pin", "Button::at, with a pin"),
    ("Turn to takes", "turn_to takes"),
    ("print, and go to for the place", "print, and go_to for the place"),
    ("print big makes", "print_big makes"),
    ("Ramp to goes", "ramp_to goes"),
    ("Board led knows", "board.led knows"),
    ("board dot led dot brightness", "board.led.brightness"),
    ("board dot led dot off", "board.led.off"),
    ("board dot led", "board.led"),
    ("board dot button", "board.button"),
    ("Board dot pwm", "board.pwm"),
    ("Board dot serial", "board.serial"),
    ("lamp dot kilo", "lamp.kilo"),
    ("knob dot kilo", "knob.kilo"),
    ("bus dot speed", "bus.speed"),
    ("Module dot ask", "module.ask"),
    // Rust, and names of files and of addresses.
    ("dot await", ".await"),
    ("memory dot x", "memory.x"),
    ("docs dot rs", "docs.rs"),
    ("board dot local", "board.local"),
    ("dot C S V", ".csv"),
    ("Ampersand, square brackets, u16", "&[u16]"),
    ("Ampersand mut self", "&mut self"),
    ("ampersand mut self", "&mut self"),
    ("ampersand mut", "&mut"),
    ("ampersand self", "&self"),
    ("ampersand str", "&str"),
    ("blinks plus equals one", "blinks += 1"),
    ("The colon zero three pads", "The :03 pads"),
];

/// The numbers of the keys with an F before them.
const NUMBERS: &[&str] =
    &["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];

/// The words as they are drawn.
pub fn for_the_eye(said: &str) -> Cow<'_, str> {
    let mut drawn: Option<String> = None;
    let mut kept = 0;
    let mut at = 0;
    while at < said.len() {
        let rest = &said[at..];
        if begins_a_word(said, at) {
            if let Some((length, written)) = written_for(rest) {
                let into = drawn.get_or_insert_with(|| String::with_capacity(said.len()));
                into.push_str(&said[kept..at]);
                into.push_str(&written);
                at += length;
                kept = at;
                continue;
            }
        }
        at += rest.chars().next().map_or(1, char::len_utf8);
    }
    match drawn {
        Some(mut drawn) => {
            drawn.push_str(&said[kept..]);
            Cow::Owned(drawn)
        }
        None => Cow::Borrowed(said),
    }
}

/// How many bytes of the beginning are written otherwise, and how.
fn written_for(rest: &str) -> Option<(usize, String)> {
    for (said, written) in WRITTEN {
        if rest.starts_with(said) && ends_a_word(rest, said.len()) {
            return Some((said.len(), written.to_string()));
        }
    }
    keys_together(rest).or_else(|| key_with_a_number(rest)).or_else(|| letters_apart(rest))
}

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

fn begins_a_word(text: &str, at: usize) -> bool {
    text[at..].starts_with(is_of_a_word) && !text[..at].ends_with(is_of_a_word)
}

fn ends_a_word(text: &str, at: usize) -> bool {
    !text[at..].starts_with(is_of_a_word)
}

/// The word at the beginning, if there is one.
fn first_word(text: &str) -> Option<&str> {
    let end = text.find(|letter| !is_of_a_word(letter)).unwrap_or(text.len());
    (end > 0).then(|| &text[..end])
}

/// "F twelve" is F12.
fn key_with_a_number(rest: &str) -> Option<(usize, String)> {
    let number = first_word(rest.strip_prefix("F ")?)?;
    let place = NUMBERS.iter().position(|word| *word == number)?;
    Some((2 + number.len(), format!("F{}", place + 1)))
}

/// "U S B" is USB: two single capital letters or more, one blank between each.
fn letters_apart(rest: &str) -> Option<(usize, String)> {
    let mut joined = String::new();
    let mut at = 0;
    while let Some(word) = first_word(&rest[at..]) {
        if word.len() != 1 || !word.starts_with(|letter: char| letter.is_ascii_uppercase()) {
            break;
        }
        joined.push_str(word);
        at += 1;
        if !rest[at..].starts_with(' ') {
            at += 1;
            break;
        }
        at += 1;
    }
    // The last blank, or what stands in its place, belongs to what follows.
    (joined.len() > 1).then(|| (at - 1, joined))
}

/// "Control with Shift and S" is Ctrl+Shift+S, as the menus write it.
fn keys_together(rest: &str) -> Option<(usize, String)> {
    let mut written = String::new();
    let mut at = 0;
    while let Some(held) = first_word(&rest[at..]).and_then(held_down) {
        at += held.0;
        written.push_str(held.1);
        written.push('+');
        at += [", ", " and ", " with ", " "].iter().find(|between| rest[at..].starts_with(**between))?.len();
    }
    if at == 0 {
        return None;
    }
    let (length, key) = pressed(&rest[at..], rest[..at].ends_with("and ") || rest[..at].ends_with("with "))?;
    written.push_str(&key);
    Some((at + length, written))
}

/// A key that is held while another is pressed: how long its name is, and how the menus write it.
fn held_down(word: &str) -> Option<(usize, &'static str)> {
    match word {
        "Control" => Some((7, "Ctrl")),
        "Shift" => Some((5, "Shift")),
        "Alt" => Some((3, "Alt")),
        "Windows" => Some((7, "Windows")),
        _ => None,
    }
}

/// The key that is pressed meanwhile. Without a word between, "Control A" may be the beginning of a sentence: then only the
/// letters that are no words of their own count.
fn pressed(rest: &str, joined: bool) -> Option<(usize, String)> {
    if let Some(key) = key_with_a_number(rest) {
        return Some(key);
    }
    let word = first_word(rest)?;
    match word {
        "slash" => Some((word.len(), "/".to_string())),
        "Tab" | "Space" => Some((word.len(), word.to_string())),
        "A" | "I" if !joined => None,
        _ if word.len() == 1 && word.starts_with(|letter: char| letter.is_ascii_uppercase()) => Some((1, word.to_string())),
        _ if word.len() > 1 && word.starts_with('F') && word[1..].bytes().all(|digit| digit.is_ascii_digit()) => {
            Some((word.len(), word.to_string()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liyab_core::{answers, lessons};

    #[test]
    fn what_is_spelled_for_the_voice_is_written_for_the_eye() {
        for (said, drawn) in [
            ("The E S P thirty two family is fully at home.", "The ESP32 family is fully at home."),
            ("I build for the Pico and for the R P twenty forty Zero.", "I build for the Pico and for the RP2040 Zero."),
            ("Now you. Press Play, or the key F five.", "Now you. Press Play, or the key F5."),
            ("F five plays and pauses, F ten steps on, and Shift with F ten steps back.", "F5 plays and pauses, F10 steps on, and Shift+F10 steps back."),
            ("Control with Shift and S saves it under another name.", "Ctrl+Shift+S saves it under another name."),
            ("Press Control, Shift and O.", "Press Ctrl+Shift+O."),
            ("Control and slash makes a comment of a line.", "Ctrl+/ makes a comment of a line."),
            ("Control with A and Control with C, and paste.", "Ctrl+A and Ctrl+C, and paste."),
            ("Control Z takes it back, and Shift F8 runs on.", "Ctrl+Z takes it back, and Shift+F8 runs on."),
            ("So T X of the module goes to R X of the board.", "So TX of the module goes to RX of the board."),
            ("A G P S says where it is.", "A GPS says where it is."),
            ("A modem that is asked A T answers O K.", "A modem that is asked AT answers OK."),
            ("The light on the board is board dot led.", "The light on the board is board.led."),
            ("Give the file a name that ends in dot C S V, and", "Give the file a name that ends in .csv, and"),
        ] {
            assert_eq!(for_the_eye(said), drawn);
        }
    }

    #[test]
    fn what_reads_well_stays_as_it_is() {
        for said in [
            "",
            "Hold Control and click a word.",
            "Control with the wheel does the same.",
            "Control with plus makes the text of the editor larger.",
            "Shift a one to the place you mean, and join it.",
            "Control A motor with a driver.",
            "Take a slice of T, and what comes back is one T.",
            "I am here. A pin is high or low, as é and ü are letters.",
            "The key F is a letter.",
        ] {
            assert!(matches!(for_the_eye(said), Cow::Borrowed(same) if same == said), "{said} -> {}", for_the_eye(said));
        }
    }

    /// Everything she says in a caption: the steps of the lessons and the notes.
    fn all_she_says() -> Vec<(String, &'static str)> {
        let steps = lessons::all().iter().flat_map(|lesson| {
            lesson.steps.iter().enumerate().map(move |(number, step)| (format!("{}/{number}", lesson.id), step.say.as_str()))
        });
        let notes = answers::all().iter().map(|note| (format!("note {}", note.id), note.say.as_str()));
        steps.chain(notes).collect()
    }

    #[test]
    fn nothing_that_is_drawn_is_spelled_for_the_voice() {
        for (name, said) in all_she_says() {
            let drawn = for_the_eye(said);
            assert!(!drawn.trim().is_empty(), "{name}");
            let words: Vec<&str> = drawn.split(|letter: char| !is_of_a_word(letter)).collect();
            for pair in drawn.split(' ').collect::<Vec<_>>().windows(2) {
                let single = |word: &str| word.len() == 1 && word.starts_with(|letter: char| letter.is_ascii_uppercase());
                assert!(!(single(pair[0]) && single(pair[1].trim_end_matches(['.', ',', ':', ';']))), "{name}: {drawn}");
            }
            assert!(!drawn.contains(" dot led") && !drawn.to_lowercase().contains("ampersand mut"), "{name}: {drawn}");
            assert!(!words.windows(2).any(|pair| pair[0] == "F" && NUMBERS.contains(&pair[1])), "{name}: {drawn}");
        }
    }

    #[test]
    fn every_row_of_the_table_is_said_somewhere() {
        let all = all_she_says();
        let idle: Vec<&str> = WRITTEN
            .iter()
            .map(|(said, _)| *said)
            .filter(|said| {
                !all.iter().any(|(_, text)| {
                    text.match_indices(said).any(|(at, _)| begins_a_word(text, at) && ends_a_word(text, at + said.len()))
                })
            })
            .collect();
        assert!(idle.is_empty(), "nobody says: {idle:?}");
    }
}
