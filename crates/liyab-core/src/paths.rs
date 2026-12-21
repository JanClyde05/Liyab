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
        self.home.join("build").join(board).join(package_name(sketch))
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

/// A name that can be a file and a folder: small letters, figures and dashes, beginning
/// with a letter, and none of the names Windows keeps for itself.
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
        Some(_) if kept_by_windows(&out) => format!("sketch-{out}"),
        Some(first) if first.is_ascii_alphabetic() => out,
        Some(_) => format!("sketch-{out}"),
        None => "sketch".to_string(),
    }
}

/// Whether Windows keeps a name for one of its devices, so that no file and no folder
/// can have it, with any ending or with none: `con`, `NUL.rs`, `com3`. A sketch about a
/// serial port is easily called `com3`.
pub fn kept_by_windows(name: &str) -> bool {
    let bare = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ')
        .to_ascii_lowercase();
    let numbered = |device: &str| {
        bare.strip_prefix(device)
            .is_some_and(|rest| rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit())
    };
    matches!(bare.as_str(), "con" | "prn" | "aux" | "nul" | "conin$" | "conout$")
        || numbered("com")
        || numbered("lpt")
}

/// The longest name a hidden project is given, in letters: as long as the longest name
/// among the crates a sketch is built with, so that a sketch is never what makes a path
/// too long.
///
/// Microsoft's linker cannot write a program whose whole path is 260 letters or more
/// ("LNK1104: cannot open file"), and the program of a build script lies at the home,
/// then `target`, the board, `release\build`, the name of the project with sixteen
/// letters after it, and forty more. That linker links the build scripts for an ESP32,
/// an ESP32-S2 and an ESP32-S3, and for anyone who builds with their own Rust. Liyab
/// from the Store has a home of a hundred letters and more. Measured on 21 December
/// 2026: a sketch named with 78 letters built, one with 79 did not, and a lesson whose
/// project had 45 would not have built for an ESP32 on a computer whose user has a long
/// name.
pub const LONGEST_PACKAGE: usize = 24;

/// Names a hidden project cannot have: cargo keeps the first four for the folders it
/// builds in ("the binary target name `build` is forbidden"), and the last is the Liyab
/// kit, which lies inside every project ("two packages named `liyab`").
const TAKEN: [&str; 5] = ["build", "deps", "examples", "incremental", "liyab"];

/// The name of the hidden project of a sketch: its folder there, and the name cargo
/// builds it under. It is the name of the sketch as a file (`file_name`), with `sketch-`
/// before a name that is taken, and cut where it is long: the first seventeen letters,
/// and six that are worked out from the whole name, so that two long names that begin
/// alike stay two projects.
pub fn package_name(name: &str) -> String {
    let whole = file_name(name);
    let whole = if TAKEN.contains(&whole.as_str()) {
        format!("sketch-{whole}")
    } else {
        whole
    };
    if whole.len() <= LONGEST_PACKAGE {
        return whole;
    }
    // FNV-1a, which needs nothing but itself and gives the same on every computer.
    let mut mark: u32 = 0x811c_9dc5;
    for byte in whole.bytes() {
        mark ^= u32::from(byte);
        mark = mark.wrapping_mul(0x0100_0193);
    }
    // `file_name` gives letters of one byte each.
    let kept = whole[..LONGEST_PACKAGE - 7].trim_end_matches('-');
    format!("{kept}-{:06x}", mark & 0x00ff_ffff)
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
    fn a_name_windows_keeps_for_itself_is_not_given_to_a_file() {
        for kept in ["con", "CON", "nul", "aux", "prn", "com1", "COM9", "lpt1", "LPT9", "con.rs", "NUL.txt", "com3.old.rs", "com0"] {
            assert!(kept_by_windows(kept), "{kept}");
        }
        for free in ["cone", "console", "com", "com10", "comet", "lpt", "null", "auxiliary", "blink", "", "a.con"] {
            assert!(!kept_by_windows(free), "{free}");
        }
        assert_eq!(file_name("con"), "sketch-con");
        assert_eq!(file_name("COM3"), "sketch-com3");
        assert_eq!(file_name("Nul"), "sketch-nul");
        assert_eq!(file_name("com3 reader"), "com3-reader");
    }

    #[test]
    fn the_project_of_a_sketch_has_a_name_that_builds() {
        // What a sketch is usually called is its project as it stands.
        for plain in ["blink", "my-blink", "example-kit-blink", "test", "core", "main", "sketch-9lives"] {
            assert_eq!(package_name(plain), plain);
        }
        assert_eq!(package_name("My Blink"), "my-blink");
        // Names that are taken: by cargo, by the kit, by Windows.
        assert_eq!(package_name("build"), "sketch-build");
        assert_eq!(package_name("Liyab"), "sketch-liyab");
        assert_eq!(package_name("deps"), "sketch-deps");
        assert_eq!(package_name("examples"), "sketch-examples");
        assert_eq!(package_name("incremental"), "sketch-incremental");
        assert_eq!(package_name("aux"), "sketch-aux");
        assert_eq!(package_name("builder"), "builder");
        // A long name is cut, begins as it began, and is still its own. These are the
        // answers `tools/test_verify.py` holds the verifier to: it works the name out
        // for itself to find what was built, and the two must agree.
        for (name, made) in [
            ("lesson-your-first-light-blink", "lesson-your-first-7f00c6"),
            ("lesson-a-thermometer-that-does-not-touch-glow", "lesson-a-thermome-b0ef86"),
            ("lesson-a-register-is-a-row-of-switches-row", "lesson-a-register-f37aad"),
            ("time-and-printing/bases", "time-and-printing-bases"),
            ("9 lives", "sketch-9-lives"),
            ("My first LED!", "my-first-led"),
            ("xxxxxxxxxxxxxxxxxxxxxxxxx", "xxxxxxxxxxxxxxxxx-c1d267"),
        ] {
            assert_eq!(package_name(name), made);
        }
        let long = package_name("lesson-a-thermometer-that-does-not-touch-glow");
        assert_eq!(long.len(), LONGEST_PACKAGE);
        assert!(long.starts_with("lesson-a-thermome-"), "{long}");
        let other = package_name("lesson-a-thermometer-that-does-not-touch-main");
        assert_ne!(long, other);
        assert_eq!(long, package_name("Lesson a thermometer that does not touch: glow"));
        assert_eq!(package_name(&"x".repeat(24)), "x".repeat(24));
        assert_eq!(package_name(&"x".repeat(25)).len(), 24);
        // Whatever it is given, it gives a name cargo and Windows take.
        for odd in ["", " ", "***", "9", "-", "con.rs", "\u{f1}and\u{fa}", "a".repeat(300).as_str(), "liyab!", "---build---", "x-".repeat(40).as_str()] {
            let made = package_name(odd);
            assert!(!made.is_empty() && made.len() <= LONGEST_PACKAGE, "{odd:?} gave {made:?}");
            assert!(made.as_bytes()[0].is_ascii_lowercase(), "{odd:?} gave {made:?}");
            assert!(made.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'), "{odd:?} gave {made:?}");
            assert!(!made.ends_with('-') && !made.contains("--"), "{odd:?} gave {made:?}");
            assert!(!TAKEN.contains(&made.as_str()) && !kept_by_windows(&made), "{odd:?} gave {made:?}");
        }
    }

    #[test]
    fn the_folder_of_a_project_is_named_as_the_project_is() {
        let paths = Paths::at("somewhere");
        assert!(paths.build_dir("pico", "Liyab").ends_with("sketch-liyab"));
        assert!(paths.build_dir("pico", "blink").ends_with("blink"));
    }

    #[test]
    fn a_named_home_holds_the_sketches_too() {
        let paths = Paths::at("somewhere");
        assert!(paths.sketchbook().starts_with("somewhere"));
        assert!(paths.target_dir("esp").ends_with("esp"));
    }
}
