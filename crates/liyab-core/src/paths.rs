//! Where Liyab keeps what it makes.
//!
//! Everything is under one folder, its home: the hidden projects it builds, what the
//! compiler leaves behind, the toolchains it installs for itself, what it remembers. A
//! person's sketches are theirs and are kept where they choose, in `Documents\Liyab`
//! until they say otherwise.
//!
//! `LIYAB_HOME` names another home. The tests set it, so that nothing they do lands in a
//! person's own folders.
//!
//! Installed from the Microsoft Store, Liyab runs from a package, and Windows keeps what a
//! packaged program writes into AppData in a private copy that the programs Liyab starts
//! (curl, rustup, cargo) do not see. In Windows Sandbox on 19 December, curl could not
//! write the first file Get ready fetched: "curl: (23) client returned ERROR on write". So a
//! packaged Liyab keeps its home in the package's own LocalCache folder: one real folder
//! that every program sees, and that Windows removes with the package.

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Paths {
    pub home: PathBuf,
    /// Whether the home was named from outside. Then the sketches are kept inside it too.
    pub named: bool,
}

/// The LocalCache folder of the package Liyab runs from, when it runs from one:
/// `%LOCALAPPDATA%\Packages\<package family name>\LocalCache`.
#[cfg(windows)]
pub fn package_cache() -> Option<PathBuf> {
    #[link(name = "kernel32")]
    extern "system" {
        // Windows 8 and later. 15700 (APPMODEL_ERROR_NO_PACKAGE) for a program that is not
        // in a package; 122 (ERROR_INSUFFICIENT_BUFFER) with the length needed when asked
        // with no room.
        fn GetCurrentPackageFamilyName(length: *mut u32, name: *mut u16) -> i32;
    }
    let mut length: u32 = 0;
    // SAFETY: asked with no room, Windows only writes the length.
    let first = unsafe { GetCurrentPackageFamilyName(&mut length, std::ptr::null_mut()) };
    if first != 122 || length == 0 {
        return None;
    }
    let mut name = vec![0u16; length as usize];
    // SAFETY: `name` has room for `length` UTF-16 units, the terminating zero included.
    let second = unsafe { GetCurrentPackageFamilyName(&mut length, name.as_mut_ptr()) };
    if second != 0 {
        return None;
    }
    let family = String::from_utf16_lossy(&name[..(length as usize).saturating_sub(1)]);
    if family.is_empty() {
        return None;
    }
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("Packages").join(family).join("LocalCache"))
}

#[cfg(not(windows))]
pub fn package_cache() -> Option<PathBuf> {
    None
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
        if let Some(cache) = package_cache() {
            return Paths {
                home: cache.join("Liyab"),
                named: false,
            };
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

    /// Where Liyab's own rustup keeps `cargo`, `rustc` and `rustup`, and where cargo keeps
    /// the crates it fetched. Beside `rustup_home`, and as much Liyab's own.
    pub fn cargo_home(&self) -> PathBuf {
        self.home.join("cargo")
    }

    /// What Get ready fetched from the internet, kept until it is checked and used.
    pub fn downloads(&self) -> PathBuf {
        self.home.join("downloads")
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
    fn a_program_that_is_not_in_a_package_has_no_package_folder() {
        // The tests run as a plain program; a packaged Liyab is checked in Windows Sandbox
        // (packaging/sandbox-test.ps1).
        assert_eq!(package_cache(), None);
    }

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
