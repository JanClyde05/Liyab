//! Where Liyab keeps what it makes.
//!
//! Everything is under one folder, its home: the hidden projects it builds, what the
//! compiler leaves behind, the toolchains it installs for itself, what it remembers. A
//! person's sketches are theirs and are kept where they choose, in `Documents\Liyab`
//! until they say otherwise.
//!
//! `LIYAB_HOME` names another home. The tests set it, so that nothing they do lands in a
//! person's own folders.

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Paths {
    pub home: PathBuf,
    /// Whether the home was named from outside. Then the sketches are kept inside it too.
    pub named: bool,
}

impl Paths {
    pub fn find() -> Paths {
        if let Some(dir) = std::env::var_os("LIYAB_HOME") {
            if !dir.is_empty() {
                return Paths {
                    home: PathBuf::from(dir),
                    named: true,
                };
            }
        }
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local").join("share"))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        Paths {
            home: base.join("Liyab"),
            named: false,
        }
    }

    pub fn at(home: impl Into<PathBuf>) -> Paths {
        Paths {
            home: home.into(),
            named: true,
        }
    }

    /// The hidden project of one sketch for one board.
    pub fn build_dir(&self, board: &str, sketch: &str) -> PathBuf {
        self.home.join("build").join(board).join(file_name(sketch))
    }

    /// What the compiler keeps. One folder for a board, shared by every sketch for that
    /// board, so that its crates are compiled once and not once a sketch.
    ///
    /// Two boards never share one, not even two boards with the same chip. Cargo knows a
    /// crate by its name and by where it lies in its project, and both are the same for the
    /// same sketch on two boards. In a shared folder it took what it had compiled for one
    /// board as good for the other whenever the files of the other were older: on 14
    /// December 2026 a blink built for the Raspberry Pi Pico had the light of the
    /// RP2040-Zero in it. `project::write` names the folder by the board.
    pub fn target_dir(&self, pack: &str) -> PathBuf {
        self.home.join("target").join(pack)
    }

    /// The toolchains Liyab installs for itself. It never changes the Rust a person has.
    pub fn rustup_home(&self) -> PathBuf {
        self.home.join("rustup")
    }

    pub fn settings(&self) -> PathBuf {
        self.home.join("settings.json")
    }

    pub fn sketchbook(&self) -> PathBuf {
        if self.named {
            return self.home.join("sketches");
        }
        let documents = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(|home| PathBuf::from(home).join("Documents"))
            .unwrap_or_else(|| self.home.clone());
        documents.join("Liyab")
    }
}

/// A name that can be a folder and a package: small letters, figures and dashes, beginning
/// with a letter.
pub fn file_name(name: &str) -> String {
    let mut out = String::new();
    for letter in name.chars() {
        if letter.is_ascii_alphanumeric() {
            out.push(letter.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    match out.chars().next() {
        Some(first) if first.is_ascii_alphabetic() => out,
        Some(_) => format!("sketch-{out}"),
        None => "sketch".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_becomes_a_folder() {
        assert_eq!(file_name("Blink"), "blink");
        assert_eq!(file_name("My first LED!"), "my-first-led");
        assert_eq!(file_name("3 lights"), "sketch-3-lights");
        assert_eq!(file_name("***"), "sketch");
    }

    #[test]
    fn a_named_home_holds_the_sketches_too() {
        let paths = Paths::at("somewhere");
        assert!(paths.sketchbook().starts_with("somewhere"));
        assert!(paths.target_dir("esp").ends_with("esp"));
    }
}
