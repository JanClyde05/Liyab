//! Putting a finished program on a board.
//!
//! Each family has its own tool and its own words when it fails. This module knows the
//! command for a board; `explain` knows the words.

use crate::boards::{Board, Upload};
use crate::toolchain::Found;
use std::path::Path;
use std::process::Command;

/// The command that uploads a program, and how it reads when written out.
pub fn command(
    board: &Board,
    program: &Path,
    port: &str,
    found: &Found,
) -> Result<(Command, String), String> {
    match board.upload {
        Upload::Espflash => {
            let tool = found
                .tool("espflash")
                .ok_or("espflash is not installed, so the program cannot be put on the chip. Tools has the command that installs it.")?;
            if port.is_empty() {
                return Err(
                    "No port is chosen. Plug the board in and pick its port at the top."
                        .to_string(),
                );
            }
            let args = [
                "flash".to_string(),
                "--chip".to_string(),
                board.chip_name.to_string(),
                "--port".to_string(),
                port.to_string(),
                "--non-interactive".to_string(),
                "--skip-update-check".to_string(),
                program.display().to_string(),
            ];
            let mut command = Command::new(&tool.path);
            command.args(&args);
            Ok((command, format!("espflash {}", args.join(" "))))
        }
        Upload::Uf2 => {
            // No tool, and a port is not needed: the board shows up as a drive, and Liyab
            // itself makes the file and copies it. It runs as a program of its own so that
            // what it says arrives line by line, as the words of espflash do.
            let liyab = std::env::current_exe()
                .map_err(|error| format!("Liyab could not find its own program: {error}"))?;
            let mut args = vec![
                "--uf2".to_string(),
                program.display().to_string(),
                board.flash_bytes.to_string(),
            ];
            // A port that is chosen is named too: a board that is running a program can
            // then be asked to become a drive by itself, with no finger on its button.
            if !port.is_empty() {
                args.push(port.to_string());
            }
            let mut command = Command::new(liyab);
            command.args(&args);
            Ok((command, format!("liyab {}", args.join(" "))))
        }
        Upload::ProbeRs(_) => Err(format!(
            "Liyab cannot put a program on the {} yet: that wants an ST-Link, and a tool Liyab does not drive. The program that was built is {}. STM32CubeProgrammer, or probe-rs, puts that file on the board.",
            board.name,
            program.display()
        )),
        _ => Err(format!("Liyab cannot upload to the {} yet.", board.name)),
    }
}

/// A line of the tool that uploads, as a student should read it: without the moment it
/// was written, and without what the tool says to itself. `None` is a line that is not
/// shown at all.
///
/// espflash writes `[2026-12-14T01:15:38Z INFO ] Connecting...`. The date and the word INFO
/// say nothing to somebody who pressed Upload, so only `Connecting...` is kept. A warning
/// begins with `warning:`, so that the window gives it the colour of one.
pub fn tidy(line: &str) -> Option<String> {
    let text = line.trim_end();
    let Some((head, said)) = text
        .strip_prefix('[')
        .and_then(|rest| rest.split_once("] "))
    else {
        return Some(plain(text));
    };
    let mut words = head.split_whitespace();
    let (Some(moment), Some(level), None) = (words.next(), words.next(), words.next()) else {
        return Some(text.to_string());
    };
    // Only a line that begins with a date and a time is one of these.
    if !(moment.starts_with(|first: char| first.is_ascii_digit()) && moment.contains('T')) {
        return Some(text.to_string());
    }
    // espflash 4.4.0 says this on every upload, whatever it was asked: it was seen on a
    // real ESP32-C3 on 14 December 2026, with and without each word Liyab gives it. It is
    // about a monitor Liyab does not ask espflash for.
    if said.starts_with("Monitor options were provided") {
        return None;
    }
    // That a newer espflash exists is news for whoever looks after the computer.
    if said.contains("A new version of espflash is available") {
        return None;
    }
    Some(match level {
        "WARN" => format!("warning: {said}"),
        "ERROR" => format!("error: {said}"),
        _ => said.to_string(),
    })
}

/// The two chips the tool named when it refused to send: the chip the program was built
/// for, and the chip it found on the port, each as the tool writes it: `esp32c6`,
/// `esp32c3`.
///
/// espflash 4.4.0 said this of a program for an ESP32-C6 that was sent to a real ESP32-C3
/// on 14 December 2026: "Chip provided with `-c/--chip` (esp32c6) does not match the
/// detected chip", and on the line after it "(esp32c3)". It looks before it writes: the
/// sum of the chip's whole flash was the same after as before.
pub fn chips_that_differ(said: &str) -> Option<(String, String)> {
    let at = said.find("does not match the detected chip")?;
    let wanted = said[..at].rsplit_once('(')?.1.split_once(')')?.0;
    let found = said[at..].split_once('(')?.1.split_once(')')?.0;
    let is_a_chip = |name: &str| {
        !name.is_empty()
            && name.len() <= 12
            && name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    };
    (is_a_chip(wanted) && is_a_chip(found) && wanted != found)
        .then(|| (wanted.to_string(), found.to_string()))
}

/// A chip as it is written on its box, from how the tools write it: `esp32c3` is the
/// ESP32-C3.
fn chip_in_words(name: &str) -> String {
    match name.strip_prefix("esp32") {
        Some("") => "ESP32".to_string(),
        Some(rest) => format!("ESP32-{}", rest.to_uppercase()),
        None => name.to_uppercase(),
    }
}

/// What to tell a student when the chip on the port is not the chip of the board that is
/// chosen: which chip it is, that nothing was written, and which boards have that chip.
/// `None` when what the tool said is about something else.
///
/// Two boards of the ESP32 family cannot be told apart before this: an ESP32-C3, an
/// ESP32-C6 and an ESP32-S3 show the computer the same two USB numbers. So choosing the
/// wrong one of them is the likeliest mistake there is, and the tool is the first to know.
pub fn the_chip_is_another(said: &str, board: &Board) -> Option<String> {
    let (_, found) = chips_that_differ(said)?;
    let with_it: Vec<&Board> = crate::boards::all()
        .iter()
        .filter(|other| other.chip_name == found && other.can_upload())
        .collect();
    let chip = with_it
        .first()
        .map(|other| other.chip.to_string())
        .unwrap_or_else(|| chip_in_words(&found));
    let mut words = format!(
        "The chip on this port is an {chip}. The program was built for the {}, which has an {}, so nothing was written to the board.",
        board.name, board.chip
    );
    match with_it.as_slice() {
        [] => words.push_str(&format!(" Liyab has no board with an {chip} yet.")),
        [one] => words.push_str(&format!(
            " The board with an {chip} is the {}: choose it at the top, and press Upload again.",
            one.name
        )),
        many => {
            let names: Vec<String> = many.iter().map(|other| format!("the {}", other.name)).collect();
            let (last, first) = names.split_last().expect("there are two or more");
            words.push_str(&format!(
                " Boards with an {chip}: {} and {last}. Choose yours at the top, and press Upload again.",
                first.join(", ")
            ));
        }
    }
    Some(words)
}

/// A line with no date on it, without the signs espflash draws around an error: a cross
/// before what went wrong, a bent arrow before its cause, and a bar before a line that
/// goes on from the one above. An error begins with `error:`, so that the window gives it
/// the colour of one.
fn plain(text: &str) -> String {
    let indent = text.len() - text.trim_start().len();
    let said = text.trim_start();
    let said = said
        .strip_prefix("\u{d7} ")
        .or_else(|| said.strip_prefix("\u{2570}\u{2500}\u{25b6} "))
        .or_else(|| said.strip_prefix("\u{2502} "))
        .unwrap_or(said);
    if let Some(rest) = said.strip_prefix("Error:") {
        let rest = rest.trim_start();
        let rest = rest.strip_prefix("\u{d7} ").unwrap_or(rest);
        return format!("error: {rest}");
    }
    format!("{}{said}", &text[..indent])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolchain::Tool;
    use std::path::PathBuf;

    #[test]
    fn an_error_of_the_uploading_tool_is_shown_in_plain_signs() {
        // What espflash 4.4.0 wrote when the port of a real ESP32-C3 was held by a monitor,
        // and when a port was not there.
        assert_eq!(
            tidy("Error:   \u{d7} Failed to open serial port COM9").as_deref(),
            Some("error: Failed to open serial port COM9")
        );
        assert_eq!(
            tidy("  \u{2570}\u{2500}\u{25b6} Error while connecting to device").as_deref(),
            Some("  Error while connecting to device")
        );
        assert_eq!(
            tidy("Error: espflash::serial_not_found").as_deref(),
            Some("error: espflash::serial_not_found")
        );
        assert_eq!(
            tidy("  \u{d7} The serial port 'COM77' could not be found").as_deref(),
            Some("  The serial port 'COM77' could not be found")
        );
        assert_eq!(
            tidy("  help: Make sure the correct device is connected to the host system").as_deref(),
            Some("  help: Make sure the correct device is connected to the host system")
        );
    }

    /// What espflash 4.4.0 wrote when a program for an ESP32-C6 was sent to the port of a
    /// real ESP32-C3, on 14 December 2026: every letter of it.
    const A_PROGRAM_FOR_ANOTHER_CHIP: &str = "[2026-12-14T03:39:54Z WARN ] Monitor options were provided, but `--monitor/-M` flag isn't set. These options will be ignored.\n[2026-12-14T03:39:54Z INFO ] Serial port: 'COM9'\n[2026-12-14T03:39:54Z INFO ] Connecting...\nError: espflash::chip_mismatch\n\n  \u{d7} Chip provided with `-c/--chip` (esp32c6) does not match the detected chip\n  \u{2502} (esp32c3)\n  help: Ensure that the correct chip is selected, or remove the `-c/--chip`\n        option to autodetect the chip\n\n";

    #[test]
    fn a_program_for_another_chip_is_answered_with_the_chip_that_is_there() {
        // As the window shows it: each line tidied, the empty ones left out.
        let shown: Vec<String> = A_PROGRAM_FOR_ANOTHER_CHIP
            .lines()
            .filter_map(tidy)
            .filter(|line| !line.trim().is_empty())
            .collect();
        assert_eq!(
            shown,
            [
                "Serial port: 'COM9'",
                "Connecting...",
                "error: espflash::chip_mismatch",
                "  Chip provided with `-c/--chip` (esp32c6) does not match the detected chip",
                "  (esp32c3)",
                "  help: Ensure that the correct chip is selected, or remove the `-c/--chip`",
                "        option to autodetect the chip",
            ]
        );
        let said = shown.join("\n");
        assert_eq!(
            chips_that_differ(&said),
            Some(("esp32c6".to_string(), "esp32c3".to_string()))
        );
        // The student is told which chip is there, and which boards have it.
        let chosen = crate::boards::find("esp32-c6-devkitc-1").unwrap();
        assert_eq!(
            the_chip_is_another(&said, chosen).unwrap(),
            "The chip on this port is an ESP32-C3. The program was built for the ESP32-C6-DevKitC-1, which has an ESP32-C6, so nothing was written to the board. Boards with an ESP32-C3: the ESP32-C3 Super Mini and the ESP32-C3-DevKitM-1. Choose yours at the top, and press Upload again."
        );
        // One board with the chip is named as the one. A chip of no board is said to be.
        let other = said.replace("(esp32c3)", "(esp32s3)");
        assert!(the_chip_is_another(&other, chosen)
            .unwrap()
            .contains("The board with an ESP32-S3 is the ESP32-S3-DevKitC-1: choose it at the top"));
        let unknown = said.replace("(esp32c3)", "(esp32h2)");
        assert!(the_chip_is_another(&unknown, chosen)
            .unwrap()
            .ends_with("Liyab has no board with an ESP32-H2 yet."));
        // And what is about something else is left alone.
        assert_eq!(chips_that_differ("error: Failed to open serial port COM9"), None);
        assert_eq!(chips_that_differ("Chip type:         esp32c3 (revision v0.4)"), None);
        assert_eq!(the_chip_is_another("Flashing has completed!", chosen), None);
    }

    #[test]
    fn what_the_uploading_tool_says_is_shown_without_its_date() {
        // These are the lines espflash 4.4.0 wrote for a real ESP32-C3 Super Mini.
        assert_eq!(
            tidy("[2026-12-14T01:15:38Z INFO ] Serial port: 'COM9'").as_deref(),
            Some("Serial port: 'COM9'")
        );
        assert_eq!(
            tidy("[2026-12-14T01:15:38Z INFO ] Connecting...").as_deref(),
            Some("Connecting...")
        );
        assert_eq!(
            tidy("[2026-12-14T01:15:41Z INFO ] Flashing has completed!").as_deref(),
            Some("Flashing has completed!")
        );
        // What it says to itself on every upload is not shown.
        assert_eq!(
            tidy("[2026-12-14T01:15:38Z WARN ] Monitor options were provided, but `--monitor/-M` flag isn't set. These options will be ignored."),
            None
        );
        assert_eq!(tidy("[2026-12-14T01:19:08Z INFO ] \u{1f680} A new version of espflash is available: v4.7.0"), None);
        // Another warning is one, and an error is one.
        assert_eq!(
            tidy("[2026-12-14T01:15:38Z WARN ] The flash is nearly full").as_deref(),
            Some("warning: The flash is nearly full")
        );
        assert_eq!(
            tidy("[2026-12-14T01:15:38Z ERROR] It went wrong").as_deref(),
            Some("error: It went wrong")
        );
        // Everything else is left as it is: what the chip is, and what Liyab says itself.
        for line in [
            "Chip type:         esp32c3 (revision v0.4)",
            "App/part. size:    109,184/4,128,768 bytes, 2.64%",
            "Asked the board on COM8 to restart as a drive.",
            "[3/7] not a date",
            "",
        ] {
            assert_eq!(tidy(line).as_deref(), Some(line), "{line}");
        }
    }

    #[test]
    fn an_upload_names_the_chip_and_the_port_and_asks_nobody_anything() {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        let found = Found {
            tools: vec![Tool {
                name: "espflash".to_string(),
                path: PathBuf::from("espflash"),
                from: "a test",
            }],
            ..Found::default()
        };
        let (_, shown) = command(board, Path::new("blink"), "COM6", &found).unwrap();
        assert_eq!(
            shown,
            "espflash flash --chip esp32c3 --port COM6 --non-interactive --skip-update-check blink"
        );
    }

    #[test]
    fn a_board_that_is_a_drive_needs_no_tool_and_no_port() {
        let board = crate::boards::find("rp2040-zero").unwrap();
        let (_, shown) = command(board, Path::new("blink"), "", &Found::default()).unwrap();
        assert_eq!(shown, "liyab --uf2 blink 2097152");
        let (_, shown) = command(board, Path::new("blink"), "COM7", &Found::default()).unwrap();
        assert_eq!(shown, "liyab --uf2 blink 2097152 COM7");
    }

    #[test]
    fn without_the_tool_or_a_port_it_says_what_is_missing() {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        assert!(
            command(board, Path::new("blink"), "COM6", &Found::default())
                .unwrap_err()
                .contains("espflash")
        );
        let found = Found {
            tools: vec![Tool {
                name: "espflash".to_string(),
                path: PathBuf::from("espflash"),
                from: "a test",
            }],
            ..Found::default()
        };
        assert!(command(board, Path::new("blink"), "", &found)
            .unwrap_err()
            .contains("port"));
    }
}
