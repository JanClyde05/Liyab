//! "Can I use my Arduino Uno?", "is the ESP8266 supported?", "pic16f877a": how far Liyab is with a board.
//!
//! Round 24, 27 December 2026. It is among the first things somebody asks who has a board on the desk. The list of boards
//! knows it, sentence by sentence, and she asked back which of three notes was meant, or had none. And whoever wishes
//! something of a board that Liyab builds nothing for has to hear that before anything else.

use super::facts::{self, Row};
use super::{Answer, Manner, answers, begun};
use crate::boards::{self, Board, Standing};

/// What people call boards and chips that `facts` has no table of.
const OTHERS: &[(&str, &str)] = &[
    ("pic16f877a", "pic16f877a"),
    ("pic16f877", "pic16f877a"),
    ("16f877a", "pic16f877a"),
    ("16f877", "pic16f877a"),
    ("pic16f84a", "pic16f84a"),
    ("pic16f84", "pic16f84a"),
    ("16f84a", "pic16f84a"),
    ("pic18f4550", "pic18f4550"),
    ("18f4550", "pic18f4550"),
    ("pic32mx", "pic32mx"),
    ("pic32", "pic32mx"),
    ("esp01", "esp8266-nodemcu"),
    ("wemos", "esp8266-nodemcu"),
];
/// "How to program a PIC" names a whole family. One of each kind stands for it.
const PICS: &str = "pic pics pickit pickit2 pickit3 pickit4 microchip";
const OF_THE_PICS: [&str; 3] = ["pic32mx", "pic16f877a", "pic18f4550"];
/// These have a note of their own, which says more and says this as well.
const WITH_A_NOTE: [&str; 4] = ["pico-w", "pico2", "attiny85", "digispark"];

/// What may stand beside the name of a board, when it is asked whether the board can be used.
const BESIDE: &str = "a an the my this that these those it its is are be i we you me have has had got own there here in on for with to into of and or also \
    please sir maam po ba liyab rust ide app embedded language board boards chip chips microcontroller microcontrollers mcu controller module kit just \
    already now today yet still will would should shall want";
const ASKS: &str = "can could may support supports supported supporting compatible compatibility work works working use used using usable program programs \
    programmed programming run runs running possible available list listed code coding upload uploading flash flashing build builds";
const WHETHER: &str = "can could may does do is are will would support supports supported supporting compatible compatibility possible available";
const QUESTIONS: &str = "how why not when what which";

fn is_in(word: &str, list: &str) -> bool {
    list.split_ascii_whitespace().any(|known| known == word)
}

/// The boards a question names, and the words that are left beside them. "Arduino" alone names no board: it is also a
/// program, its libraries and a way to write.
fn named(question: &str, chosen: &'static Board) -> (Vec<&'static Board>, Vec<String>) {
    let (mut found, loosely, mut rest) = facts::boards_in(question, chosen);
    let is_arduino = |word: &String| matches!(word.as_str(), "uno" | "nano" | "mega" | "atmega328" | "atmega2560");
    // "Does ESP32 support Rust" is asked of the family, and is a yes for each board of it.
    let of_a_family = loosely && rest.iter().any(|word| is_in(word, "rust liyab"));
    if loosely && !of_a_family || found.iter().any(|board| board.id == "arduino-uno") && !facts::words_in(question).iter().any(is_arduino) {
        found.clear();
    }
    for (name, id) in OTHERS {
        while let Some(at) = rest.iter().position(|word| word == name) {
            rest.remove(at);
            rest.retain(|word| !is_in(word, PICS));
            if let Some(board) = boards::find(id).filter(|board| !found.iter().any(|seen| seen.id == board.id)) {
                found.push(board);
            }
        }
    }
    if found.is_empty() && rest.iter().any(|word| is_in(word, PICS)) {
        rest.retain(|word| !is_in(word, PICS) && !matches!(word.as_str(), "8" | "16" | "32" | "bit" | "3"));
        found = OF_THE_PICS.iter().filter_map(|id| boards::find(id)).collect();
    }
    (found, rest)
}

/// How far Liyab is with a board, beginning with a yes or a no.
pub(super) fn today(board: &Board) -> String {
    match board.standing {
        Standing::Builds if board.has_run() => "Yes. Liyab builds for it and uploads to it, and a real one has run its programs.".to_string(),
        Standing::Builds if board.can_upload() => "Yes. Liyab builds for it, and has the upload ready. No real one has been tried yet.".to_string(),
        Standing::Builds | Standing::Written => format!("Yes, it builds. {}", board.lacks),
        Standing::Listed => "Not yet. Rust can program this chip, and Liyab cannot build for it so far.".to_string(),
        Standing::NoRust => "No. Rust cannot program this chip today.".to_string(),
    }
}

/// The answer to a question whether a board can be used here.
pub(super) fn answer(question: &str, chosen: &Board) -> Option<Answer> {
    if question.len() > 110 {
        return None;
    }
    let (found, rest) = named(question, boards::find(chosen.id)?);
    let first = found.first()?;
    if found.len() > 3 || found.iter().all(|board| WITH_A_NOTE.contains(&board.id)) {
        return None;
    }
    let says = |list: &str| rest.iter().any(|word| is_in(word, list));
    let is_known = rest.iter().all(|word| [BESIDE, ASKS, WHETHER, QUESTIONS].iter().any(|list| is_in(word, list)));
    // How a board that Liyab builds for is used stands in the notes, and so does whose a program is: "is this code for a
    // Pico". Of another board everything is asked in vain but this.
    let is_asked = if found.iter().any(|board| board.can_build()) {
        says(WHETHER) && says("support supports supported supporting compatible compatibility use used using usable work works working possible available") && !says(QUESTIONS)
    } else {
        rest.is_empty() || says(ASKS) || says(WHETHER)
    };
    if !is_known || !is_asked {
        return None;
    }
    let mut answer = begun(String::new(), "board-standing").in_the_manner(Manner::Chip);
    if let [board] = found.as_slice() {
        answer.title = format!("{} in Liyab", facts::called(board));
        answer.rows.push(Row::that_says("Today", today(board)));
        answer.rows.push(Row::plain("What it is", board.about));
        if !board.can_build() {
            answer.rows.push(Row::plain(if board.standing == Standing::NoRust { "Why" } else { "What is missing" }, board.lacks));
        }
        answer.show_board = board.id == chosen.id;
    } else {
        answer.title = "These boards in Liyab".to_string();
        answer.rows = found.iter().map(|board| Row::that_says(facts::called(board), today(board))).collect();
    }
    if !first.can_build() {
        answer.also = "To begin today, take an ESP32-C3 Super Mini or an RP2040-Zero: both cost little, and both have run programs that Liyab built.".to_string();
    }
    let notes = ["boards-supported", "board-for-project"].iter().filter_map(|id| answers::find(id));
    answer.related = notes.map(|note| (note.title.clone(), note.title.clone())).collect();
    Some(answer)
}

/// What has to be said first, where a wish names a board that Liyab builds nothing for.
pub(super) fn not_built(question: &str, chosen: &Board) -> Option<String> {
    let (found, _) = named(question, boards::find(chosen.id)?);
    let board = found.into_iter().find(|board| !board.can_build())?;
    let why = match board.standing {
        Standing::NoRust => "Rust cannot program that chip today",
        _ => "Liyab cannot build for it yet",
    };
    Some(format!(
        "You named the {}, and {why}. These lines are for the {}, and they are the same on every board that Liyab builds for.",
        facts::called(board),
        chosen.name
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const C3: &str = "esp32-c3-supermini";

    fn on(question: &str) -> Option<Answer> {
        answer(question, boards::find(C3).unwrap())
    }

    #[test]
    fn whether_a_board_can_be_used_is_said_with_a_yes_or_a_no() {
        for (question, title, begins) in [
            ("can i program arduino uno", "Arduino Uno in Liyab", "Not yet."),
            ("does liyab support arduino uno", "Arduino Uno in Liyab", "Not yet."),
            ("why is arduino uno not in the list", "Arduino Uno in Liyab", "Not yet."),
            ("i have an arduino uno can i use it", "Arduino Uno in Liyab", "Not yet."),
            ("arduino nano support", "Arduino Nano in Liyab", "Not yet."),
            ("is esp8266 supported", "ESP8266 NodeMCU in Liyab", "No."),
            ("nodemcu support", "ESP8266 NodeMCU in Liyab", "No."),
            ("can i use a micro bit", "BBC micro:bit v2 in Liyab", "Not yet."),
            ("can i use pic16f877a", "PIC16F877A in Liyab", "No."),
            ("PIC 16F877A", "PIC16F877A in Liyab", "No."),
            ("how to program pic32", "PIC32MX in Liyab", "Not yet."),
            ("can i use my blue pill", "STM32 Blue Pill in Liyab", "Yes, it builds."),
            ("is the rp2040 zero supported", "Waveshare RP2040-Zero in Liyab", "Yes. Liyab builds for it and uploads to it"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}"));
            assert_eq!(told.title, title, "{question}");
            assert!(told.rows[0].value.starts_with(begins), "{question}: {:?}", told.rows);
            assert_eq!(told.also.is_empty(), begins.starts_with("Yes"), "{question}");
        }
        for question in ["does esp32 support rust", "is rust supported on stm32"] {
            let told = on(question).unwrap_or_else(|| panic!("{question}"));
            assert!(told.rows.len() == 2 && told.rows.iter().all(|row| row.value.starts_with("Yes")), "{question}: {:?}", told.rows);
        }
        let pics = on("how to program pic microcontroller").unwrap();
        assert_eq!(pics.rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(), ["PIC32MX", "PIC16F877A", "PIC18F4550"]);
    }

    #[test]
    fn what_is_asked_of_something_else_is_left_to_the_notes() {
        for question in [
            "can i use arduino libraries",
            "can i use arduino code",
            "does it work with my esp32",
            "how do i program my pico",
            "is this code for a pico",
            "how to upload to the blue pill",
            "can i use the arduino uno shield",
            "is my board supported",
            "which boards can i use",
            "can i use an attiny85",
            "does it support pico w",
            "pico",
            "can the pico run two programs",
        ] {
            assert!(on(question).is_none(), "{question}: {:?}", on(question));
        }
    }

    #[test]
    fn a_wish_for_such_a_board_is_told_so_first() {
        let first = |question: &str| not_built(question, boards::find(C3).unwrap());
        assert!(first("blink led on arduino uno").unwrap().starts_with("You named the Arduino Uno, and Liyab cannot build for it yet."));
        assert!(first("blink led on esp8266").unwrap().starts_with("You named the ESP8266 NodeMCU, and Rust cannot program that chip today."));
        for question in ["blink led on my pico", "blink the led like arduino does", "blink the led"] {
            assert!(first(question).is_none(), "{question}");
        }
    }
}
