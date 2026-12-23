//! The crates a sketch names, and what they were called in other versions.
//!
//! Most sketches on the web are written with a crate as it was two years ago, or for a chip of
//! another family. The compiler only says that a name is not there. Which of the two it is can
//! be told from the name.

use super::sketch::names_in;
use super::*;
use crate::elsewhere::{kept, kept_steps, maker_of};
use crate::project::KIT_LIBRARIES;
use crate::suggest;

/// Crates that go by another name now, and the lesson that shows how they are used.
const RENAMED: &[(&str, &str, &str)] = &[
    ("esp_wifi", "esp_radio", "joining-wifi"),
    ("esp_hal_embassy", "esp_rtos", "what-a-future-is"),
    ("esp_hal_common", "esp_hal", "your-first-light"),
    ("esp32_hal", "esp_hal", "your-first-light"),
    ("esp32c3_hal", "esp_hal", "your-first-light"),
    ("esp32c6_hal", "esp_hal", "your-first-light"),
    ("esp32s2_hal", "esp_hal", "your-first-light"),
    ("esp32s3_hal", "esp_hal", "your-first-light"),
    ("esp_alloc_hal", "esp_alloc", "heapless"),
];

/// The crates Liyab builds with, each for the chips of one family. One that is not there is
/// that of another family than the board that is chosen.
const OF_ONE_FAMILY: &[&str] = &[
    "esp_hal",
    "esp_println",
    "esp_backtrace",
    "esp_rtos",
    "esp_radio",
    "esp_alloc",
    "esp_bootloader_esp_idf",
    "embassy_rp",
    "embassy_stm32",
    "cortex_m",
    "cortex_m_rt",
];

/// The ways other crates for chips begin.
const OTHER_CRATES: &[&str] = &[
    "esp_idf",
    "rp_pico",
    "rp2040",
    "rp235",
    "avr_device",
    "atmega",
    "attiny",
    "ruduino",
    "microbit",
    "nrf",
    "embassy_nrf",
    "embassy_esp",
    "stm32",
    "stm32f",
    "esp32",
];

/// Whether a crate speaks to a chip and is none of those Liyab builds with.
fn is_of_another_set(name: &str) -> bool {
    !OF_ONE_FAMILY.contains(&name)
        && name != "embedded_hal"
        && (name.ends_with("_hal") || OTHER_CRATES.iter().any(|begins| name.starts_with(begins)))
}

/// An error about a crate that is not there, or about a part a crate does not have.
pub(super) fn found(slip: &Slip) -> Option<Found> {
    let path = slip.name(0);
    let name = path.split("::").next().unwrap_or(path);
    let is_no_crate = slip.has("cannot find module or crate")
        || slip.has("cannot find type") && slip.code == "E0433"
        || [
            "no external crate",
            "unlinked crate",
            "undeclared crate",
            "maybe a missing crate",
        ]
        .iter()
        .any(|part| slip.label.contains(part));
    if !is_no_crate {
        return a_part_of_a_crate(slip, name);
    }
    if let Some((_, now, lesson)) = RENAMED.iter().find(|(before, _, _)| *before == name) {
        let help = Help {
            title: kept(format!("`{name}` is called `{now}` now")),
            lesson: Some(lesson),
            ..words::RENAMED_CRATE
        };
        return say(help, Mend::Drop);
    }
    // The first line that fails is not always the one that tells: `use panic_halt as _;` stands
    // above `arduino_hal` in every sketch for an Uno.
    let named = || (1..=slip.sheet.count()).flat_map(|line| crates_on(slip.sheet.line(line)));
    if is_of_another_set(name) || name == "panic_halt" && named().any(|name| is_of_another_set(&name)) {
        return say(words::OTHER_HAL, Mend::Drop);
    }
    if name == "panic_halt" || name == "panic_probe" || name == "panic_semihosting" {
        return a_stop(slip);
    }
    if OF_ONE_FAMILY.contains(&name) {
        return say(words::OTHER_CHIP, Mend::Drop);
    }
    match name {
        "rand" | "rand_core" | "fastrand" => return say(elsewhere::RANDOM, Mend::Drop),
        "alloc" => return say(big_library::heap()?, Mend::Drop),
        _ => {}
    }
    let on_a_use_line = slip.source.trim_start().starts_with("use ");
    let is_a_path = on_a_use_line || slip.behind().starts_with("::");
    let looks_like_a_crate = name.chars().all(|letter| !letter.is_uppercase());
    if !is_a_path || !looks_like_a_crate {
        return None;
    }
    let mut steps = Vec::new();
    if let Some(part) = part_for(name) {
        steps.push(kept(format!(
            "Liyab has this part already: `{part}`. Its card in the Libraries list shows the lines."
        )));
    }
    steps.extend(words::UNKNOWN_CRATE.try_this);
    let help = Help {
        try_this: kept_steps(steps),
        ..words::UNKNOWN_CRATE
    };
    say(help, Mend::Drop)
}

/// The crates a line names: the first word of a path.
fn crates_on(line: &str) -> Vec<String> {
    names_in(line)
        .into_iter()
        .filter(|name| line.contains(&format!("{name}::")) || line.contains(&format!("use {name}")))
        .collect()
}

/// A line about what the chip does when the program has to stop.
fn a_stop(slip: &Slip) -> Option<Found> {
    let sketch = slip.sheet.known.text();
    let alone = slip.source.trim_start().starts_with("use ") && slip.source.trim_end().ends_with(';');
    let line_out = || {
        own(
            vec![slip.sheet.line_out(slip.line)],
            "The sketch builds without this line.",
        )
    };
    if project::uses_kit(sketch) {
        return say(words::PANIC_SETTLED, if alone { line_out() } else { Mend::Drop });
    }
    let mend = if !alone {
        Mend::Drop
    } else if project::names(sketch, "esp_backtrace") {
        line_out()
    } else {
        own(
            vec![slip.sheet.line_anew(slip.line, "use esp_backtrace as _;")],
            "This is the crate for it on an ESP32.",
        )
    };
    say(words::STOP_ON_AN_ESP32, mend)
}

/// A name the crate is there for, but does not have: written wrongly, or from another version.
fn a_part_of_a_crate(slip: &Slip, name: &str) -> Option<Found> {
    if !slip.has("unresolved import") {
        return None;
    }
    let of_the_chip = OF_ONE_FAMILY.contains(&name) || name.starts_with("embassy_");
    if !of_the_chip {
        return None;
    }
    let near = slip.fix.is_some_and(|fix| {
        fix.changes.iter().any(|change| {
            let gone = suggest::slips(&slip.marked().to_lowercase(), &change.put.to_lowercase());
            sketch::is_a_name(&change.put) && gone <= 2
        })
    });
    if near && slip.names.len() == 1 {
        return say(words::SPELLED, Mend::Keep);
    }
    if name != "esp_hal" {
        return say(words::OTHER_VERSION, Mend::Drop);
    }
    // `use esp_hal::prelude::*;` stood at the top of every sketch once, and brought in what
    // needs no line any more.
    let only_the_old_beginning = slip.names == ["esp_hal::prelude"] && slip.source.trim_end().ends_with("prelude::*;");
    let mend = if only_the_old_beginning {
        own(vec![slip.sheet.line_out(slip.line)], "There is no such line any more.")
    } else {
        Mend::Drop
    };
    say(words::OLD_ESP_HAL, mend)
}

/// The part of the Liyab libraries a crate was meant for: `Servo` for `servo_easy`.
pub(super) fn part_for(name: &str) -> Option<&'static str> {
    let pieces: Vec<String> = name.split(['_', '-']).map(str::to_lowercase).collect();
    KIT_LIBRARIES
        .iter()
        .filter(|library| !matches!(library.word, "Board" | "println!" | "Line" | "Pin" | "I2c" | "Every"))
        .find(|library| {
            pieces
                .iter()
                .any(|piece| library.word.eq_ignore_ascii_case(piece) || library.known_as(piece))
        })
        .map(|library| library.word)
}

/// The words for a name of the libraries themselves that is not in them: `use liyab::Neopixel;`.
pub(super) fn not_in_the_libraries(name: &str) -> Help {
    if let Some(part) = elsewhere::part_of(name) {
        return elsewhere::help_of_part(name, part);
    }
    let mut steps = Vec::new();
    if let Some(maker) = part_for(name).and_then(maker_of) {
        steps.push(kept(format!("The part for it is made with `{maker}`.")));
    }
    steps.extend(words::NOT_IN_THE_LIBRARIES.try_this);
    Help {
        try_this: kept_steps(steps),
        ..words::NOT_IN_THE_LIBRARIES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crate_leads_to_the_part_that_does_the_same() {
        assert_eq!(part_for("servo_easy"), Some("Servo"));
        assert_eq!(part_for("dht_sensor"), Some("Dht"));
        assert_eq!(part_for("hx711"), Some("Hx711"));
        assert_eq!(part_for("bme280_rs"), Some("Bme280"));
        assert_eq!(part_for("tokio"), None);
    }

    #[test]
    fn crates_of_other_sets_are_told_from_ours() {
        for name in [
            "arduino_hal",
            "rp2040_hal",
            "stm32f1xx_hal",
            "esp_idf_svc",
            "rp_pico",
            "atmega_hal",
        ] {
            assert!(is_of_another_set(name), "{name}");
        }
        for name in ["esp_hal", "embassy_rp", "embedded_hal", "heapless", "servo_easy"] {
            assert!(!is_of_another_set(name), "{name}");
        }
        for (_, _, lesson) in RENAMED {
            assert!(crate::lessons::find(lesson).is_some(), "{lesson}");
        }
        assert!(crate::explain::of_code("E0433", "`std`").is_some());
    }
}
