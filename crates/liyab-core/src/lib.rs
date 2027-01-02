//! What Liyab knows and does without a window.
//!
//! Liyab is a place to write Rust for microcontrollers, made for students. The hard part of
//! that is not the Rust. It is everything around it: which compiler a chip needs, the five
//! files a project wants before it builds, what the linker means, which port the board is
//! on. This crate is that knowledge, written down once so that the application can do it
//! for the student and say what it did.
//!
//! Nothing here opens a window. The application is `liyab-app`; `liyab-check` (in
//! `src/bin`) does the same work from a terminal, which is how the tests build every
//! example and every program of every lesson.

pub mod answers;
pub mod boards;
pub mod chats;
pub mod data;
pub mod debug;
pub mod edit;
pub mod examples;
pub mod elsewhere;
pub mod explain;
pub mod flat;
pub mod kit_guide;
pub mod lessons;
pub mod locks;
pub mod note_lines;
pub mod paths;
pub mod peek;
pub mod placeholders;
pub mod plain;
pub mod ports;
pub mod project;
pub mod room;
pub mod runner;
pub mod sense;
pub mod setup;
pub mod slips;
pub mod suggest;
pub mod toolchain;
pub mod tutor;
pub mod uf2;
pub mod upload;

/// What the application is called, in a word. The mark, the top of the window and Lia
/// say this much.
pub const NAME: &str = "Liyab";
/// What kind of thing it is. It is said after the name.
pub const KIND: &str = "IDE";
/// The name in full, as the opening, the title of the window and the file of the program
/// say it.
pub const FULL_NAME: &str = "Liyab IDE";
/// The line that goes with the name where the application is announced:
/// "Liyab IDE: Embedded Rust, made simple". The owner chose it on 13 December 2026. The
/// opening types it under the name.
pub const TAGLINE: &str = "Embedded Rust, made simple";

/// The name with its line, as it is announced.
pub fn announced() -> String {
    format!("{FULL_NAME}: {TAGLINE}")
}
/// How it is said, for a voice: li-YAB, Tagalog for a blaze.
pub const SAID: &str = "li-YAB";

/// A folder for a test to write in: inside the project's own scratch folder, not in the
/// computer's temporary files, so that nothing a test does lands outside the project.
#[cfg(test)]
pub(crate) fn test_folder(name: &str) -> std::path::PathBuf {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scratch")
        .join("tests")
        .join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the scratch folder can be made");
    folder
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_in_full_is_the_name_and_the_kind() {
        assert_eq!(FULL_NAME, format!("{NAME} {KIND}"));
        assert_eq!(announced(), "Liyab IDE: Embedded Rust, made simple");
    }
}
