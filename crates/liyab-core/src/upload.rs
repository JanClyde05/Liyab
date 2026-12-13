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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolchain::Tool;
    use std::path::PathBuf;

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
