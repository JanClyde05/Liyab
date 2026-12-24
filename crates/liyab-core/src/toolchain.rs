//! What is installed, and what a board still needs.
//!
//! The Arduino IDE asks nothing of a beginner here: a board is picked and the compiler
//! comes with it. Embedded Rust asks a great deal: rustup, a toolchain of the right kind
//! and age, a target, sometimes the sources of the standard library, a C linker, a tool to
//! upload with. This module looks for all of it and says, for the chosen board, what is
//! there and what is missing, each in a sentence and each with the one command that mends
//! it.
//!
//! It looks in folders and does not ask rustup, which is quick and cannot hang. It also
//! looks where the Arduino IDE keeps its tools: a student who has that IDE already has the
//! AVR linker and `avrdude`.

use crate::boards::{Board, Family, Upload};
use crate::paths::Paths;
use std::path::{Path, PathBuf};

/// The oldest Rust the pinned crates of the ESP32 family build with.
pub const ESP_NEEDS_RUST: (u32, u32) = (1, 95);

#[derive(Clone, Debug)]
pub struct Toolchain {
    /// As rustup names it: `stable-x86_64-pc-windows-msvc`, `esp`.
    pub name: String,
    pub dir: PathBuf,
    /// What `rustc -V` says, or nothing if it would not run.
    pub version: String,
    /// The computer it runs on, as rustc names it: `x86_64-pc-windows-msvc`. The build
    /// scripts and proc macros of a sketch are made for it, so it decides which linker a
    /// build needs. Empty when rustc would not say.
    pub host: String,
    pub targets: Vec<String>,
    /// Whether the sources of the standard library are there, which `build-std` needs.
    pub has_src: bool,
    /// Whether Liyab installed it for itself.
    pub ours: bool,
}

impl Toolchain {
    /// `stable` for `stable-x86_64-pc-windows-msvc`.
    pub fn channel(&self) -> &str {
        match self
            .name
            .find("-x86_64")
            .or_else(|| self.name.find("-aarch64"))
            .or_else(|| self.name.find("-i686"))
        {
            Some(at) => &self.name[..at],
            None => &self.name,
        }
    }

    pub fn at_least(&self, major: u32, minor: u32) -> bool {
        match version_of(&self.version) {
            Some((have_major, have_minor)) => (have_major, have_minor) >= (major, minor),
            None => false,
        }
    }

    /// Whether its build scripts are linked by Microsoft's `link.exe`, which comes only
    /// with Microsoft's C++ build tools.
    pub fn links_with_microsoft(&self) -> bool {
        self.host.ends_with("-windows-msvc")
    }

    /// Whether it links build scripts with the `rust-lld` it brings, needing nothing else
    /// on the computer: the `gnullvm` host does, when told to (`project::write` tells it).
    pub fn links_by_itself(&self) -> bool {
        self.host.ends_with("-windows-gnullvm")
    }

    /// The number of the Rust it holds, alone: `1.95.0` of
    /// "rustc 1.95.0-nightly (95e5bda86 2026-04-15) (1.95.0.0)". That is what a person
    /// asks for; the rest is for a bug report.
    pub fn rust(&self) -> String {
        self.version
            .split_whitespace()
            .find(|word| {
                word.chars()
                    .next()
                    .is_some_and(|first| first.is_ascii_digit())
            })
            .map(|word| word.split('-').next().unwrap_or(word).to_string())
            .unwrap_or_default()
    }

    /// What it can build for, in words.
    pub fn builds_for(&self) -> String {
        if self.channel() == "esp" {
            return "for the ESP32 chips with an Xtensa processor: ESP32, S2, S3".to_string();
        }
        match self
            .targets
            .iter()
            .filter(|target| target.contains("none"))
            .count()
        {
            0 => "for this computer only".to_string(),
            1 => "for this computer and one kind of chip".to_string(),
            more => format!("for this computer and {more} kinds of chip"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Tool {
    pub name: String,
    pub path: PathBuf,
    /// Where it was found, in words.
    pub from: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct Found {
    pub rustup: Option<PathBuf>,
    pub cargo: Option<PathBuf>,
    /// Liyab's own cargo, in its home, once Get ready has installed Rust there.
    pub own_cargo: Option<PathBuf>,
    pub toolchains: Vec<Toolchain>,
    pub tools: Vec<Tool>,
    /// The folder of the Xtensa C compiler, which links programs for the ESP32, S2 and S3.
    pub xtensa_bin: Option<PathBuf>,
    /// Whether Microsoft's C++ build tools, with their linker, are installed.
    pub microsoft_linker: bool,
}

impl Found {
    pub fn tool(&self, name: &str) -> Option<&Tool> {
        self.tools.iter().find(|tool| tool.name == name)
    }

    pub fn toolchain(&self, channel: &str) -> Option<&Toolchain> {
        self.toolchains
            .iter()
            .find(|toolchain| toolchain.channel() == channel)
    }

    /// Whether some cargo is there to build with: the person's own or Liyab's.
    pub fn has_cargo(&self) -> bool {
        (self.rustup.is_some() && self.cargo.is_some()) || self.own_cargo.is_some()
    }

    /// The Rust that builds for the board. Liyab's own when Get ready installed it, since
    /// it is the one every example was verified with; the person's own otherwise.
    pub fn toolchain_for(&self, board: &Board) -> Option<&Toolchain> {
        self.toolchains
            .iter()
            .find(|toolchain| toolchain.ours && crate::setup::serves(toolchain, board))
            .or_else(|| self.toolchain(board.channel))
    }
}

/// One thing a board needs, and whether it is there.
#[derive(Clone, Debug)]
pub struct Need {
    pub what: String,
    pub met: bool,
    /// What was found, or what is missing, in a sentence.
    pub detail: String,
    /// The command that mends it. A person can read it; the application runs it when asked.
    pub mend: Option<String>,
}

fn need(what: &str, met: bool, detail: String, mend: Option<&str>) -> Need {
    Need {
        what: what.to_string(),
        met,
        detail,
        mend: if met { None } else { mend.map(str::to_string) },
    }
}

/// The two figures of a version: `(1, 95)` of "rustc 1.95.0 (59807616e 2026-04-14)".
pub fn version_of(text: &str) -> Option<(u32, u32)> {
    let figures = text.split_whitespace().find(|word| {
        word.chars()
            .next()
            .is_some_and(|first| first.is_ascii_digit())
    })?;
    let mut parts = figures.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor: String = parts
        .next()?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    Some((major, minor.parse().ok()?))
}

fn home_of(variable: &str, folder: &str) -> Option<PathBuf> {
    if let Some(named) = std::env::var_os(variable) {
        if !named.is_empty() {
            return Some(PathBuf::from(named));
        }
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(folder))
}

pub fn user_rustup_home() -> Option<PathBuf> {
    home_of("RUSTUP_HOME", ".rustup")
}

pub fn cargo_home() -> Option<PathBuf> {
    home_of("CARGO_HOME", ".cargo")
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(exe(name)))
        .find(|candidate| candidate.is_file())
}

/// What one command says, or nothing if it will not run. No window is opened for it.
fn says(program: &Path, args: &[&str]) -> Option<String> {
    let mut command = std::process::Command::new(program);
    command.args(args);
    crate::runner::quiet(&mut command);
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn toolchains_in(rustup_home: &Path, ours: bool) -> Vec<Toolchain> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(rustup_home.join("toolchains")) else {
        return found;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        let rustc = dir.join("bin").join(exe("rustc"));
        if !rustc.is_file() {
            continue;
        }
        let rustlib = dir.join("lib").join("rustlib");
        let mut targets = Vec::new();
        if let Ok(inside) = std::fs::read_dir(&rustlib) {
            for target in inside.flatten() {
                if target.path().join("lib").is_dir() {
                    targets.push(target.file_name().to_string_lossy().to_string());
                }
            }
        }
        targets.sort();
        // The first line is the version; the others name the host among other things.
        let told = says(&rustc, &["-vV"]).unwrap_or_default();
        let host = told
            .lines()
            .find_map(|line| line.strip_prefix("host: "))
            .unwrap_or_default()
            .trim()
            .to_string();
        found.push(Toolchain {
            name: entry.file_name().to_string_lossy().to_string(),
            version: told.lines().next().unwrap_or_default().trim().to_string(),
            host,
            has_src: rustlib
                .join("src")
                .join("rust")
                .join("library")
                .join("core")
                .is_dir(),
            targets,
            dir,
            ours,
        });
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// The folder with `xtensa-esp32-elf-gcc` in it, somewhere under the `esp` toolchain.
fn xtensa_bin_under(dir: &Path, depth: u32) -> Option<PathBuf> {
    if dir.join(exe("xtensa-esp32-elf-gcc")).is_file() {
        return Some(dir.to_path_buf());
    }
    if depth == 0 {
        return None;
    }
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = xtensa_bin_under(&path, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

/// The newest version folder of a tool the Arduino IDE keeps.
fn arduino_tool(tool: &str, program: &str) -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("Arduino15")
        .join("packages")
        .join("arduino")
        .join("tools")
        .join(tool);
    let mut versions: Vec<PathBuf> = std::fs::read_dir(base)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .collect();
    versions.sort();
    versions
        .into_iter()
        .rev()
        .map(|version| version.join("bin").join(exe(program)))
        .find(|candidate| candidate.is_file())
}

/// The folder of tools that come with Liyab: `tools` beside its program, in the package
/// the Store installs. A build run from the sources has none.
fn tools_beside_liyab() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.join("tools");
    dir.is_dir().then_some(dir)
}

/// Whether Microsoft's C++ build tools, with their linker for this computer, are installed.
/// Asks the Visual Studio Installer's own `vswhere`, which knows every edition and year.
pub(crate) fn microsoft_linker_installed() -> bool {
    let Some(programs) = std::env::var_os("ProgramFiles(x86)") else {
        return false;
    };
    let vswhere = PathBuf::from(programs)
        .join("Microsoft Visual Studio")
        .join("Installer")
        .join("vswhere.exe");
    if !vswhere.is_file() {
        return false;
    }
    says(
        &vswhere,
        &[
            "-latest",
            "-products",
            "*",
            "-requires",
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
            "-property",
            "installationPath",
        ],
    )
    .is_some_and(|path| !path.is_empty())
}

/// Looks at what is installed. Takes a second or two: every toolchain is asked its version.
pub fn look(paths: &Paths) -> Found {
    let mut found = Found::default();
    let cargo_bin = cargo_home().map(|home| home.join("bin"));
    let in_cargo = |name: &str| {
        cargo_bin
            .as_ref()
            .map(|bin| bin.join(exe(name)))
            .filter(|path| path.is_file())
    };

    found.rustup = in_cargo("rustup").or_else(|| on_path("rustup"));
    found.cargo = in_cargo("cargo").or_else(|| on_path("cargo"));
    found.own_cargo = Some(paths.cargo_home().join("bin").join(exe("cargo")))
        .filter(|path| path.is_file());

    if let Some(home) = user_rustup_home() {
        // Someone who pointed RUSTUP_HOME at Liyab's own folder would see it twice.
        if home != paths.rustup_home() {
            found.toolchains.extend(toolchains_in(&home, false));
        }
    }
    found
        .toolchains
        .extend(toolchains_in(&paths.rustup_home(), true));

    // What comes with Liyab is what was tested with it, so it is taken first.
    if let Some(dir) = tools_beside_liyab() {
        for name in ["espflash"] {
            let path = dir.join(exe(name));
            if path.is_file() {
                found.tools.push(Tool {
                    name: name.to_string(),
                    path,
                    from: "comes with Liyab",
                });
            }
        }
    }
    for name in [
        "espflash",
        "espup",
        "probe-rs",
        "ravedude",
        "elf2uf2-rs",
        "cargo-binstall",
    ] {
        if found.tool(name).is_some() {
            continue;
        }
        if let Some(path) = in_cargo(name) {
            found.tools.push(Tool {
                name: name.to_string(),
                path,
                from: "installed with cargo",
            });
        } else if let Some(path) = on_path(name) {
            found.tools.push(Tool {
                name: name.to_string(),
                path,
                from: "on the path",
            });
        }
    }
    // The program that tidies a sketch: Edit, Auto format asks it. Liyab's own Rust has
    // one of its own, run as it is and not through rustup, which would look for the
    // person's Rust instead.
    let own_rustfmt = found
        .toolchains
        .iter()
        .filter(|toolchain| toolchain.ours)
        .map(|toolchain| toolchain.dir.join("bin").join(exe("rustfmt")))
        .find(|path| path.is_file());
    if let Some(path) = own_rustfmt {
        found.tools.push(Tool {
            name: "rustfmt".to_string(),
            path,
            from: "comes with Liyab's Rust",
        });
    } else if let Some(path) = in_cargo("rustfmt").or_else(|| on_path("rustfmt")) {
        found.tools.push(Tool {
            name: "rustfmt".to_string(),
            path,
            from: "comes with Rust",
        });
    }
    for (name, arduino) in [
        ("avr-gcc", "avr-gcc"),
        ("avrdude", "avrdude"),
        ("dfu-util", "dfu-util"),
    ] {
        if let Some(path) = on_path(name) {
            found.tools.push(Tool {
                name: name.to_string(),
                path,
                from: "on the path",
            });
        } else if let Some(path) = arduino_tool(arduino, name) {
            found.tools.push(Tool {
                name: name.to_string(),
                path,
                from: "the Arduino IDE's",
            });
        }
    }

    found.xtensa_bin = found
        .toolchains
        .iter()
        .find(|toolchain| toolchain.name == "esp")
        .and_then(|toolchain| xtensa_bin_under(&toolchain.dir, 4));
    found.microsoft_linker = microsoft_linker_installed();
    found
}

/// What the board needs before a program for it can be built and uploaded.
pub fn needs(board: &Board, found: &Found) -> Vec<Need> {
    let mut list = Vec::new();
    if !board.can_build() {
        return list;
    }

    list.push(need(
        "rustup, which installs Rust",
        found.has_cargo(),
        match (&found.cargo, &found.own_cargo) {
            (Some(path), _) => format!("Found at {}.", path.display()),
            (None, Some(_)) => "Liyab's own, in its folder.".to_string(),
            (None, None) => "Rust is not installed on this computer.".to_string(),
        },
        Some("Press Get ready. Liyab fetches Rust and sets it up in a folder of its own."),
    ));

    let (major, minor) = ESP_NEEDS_RUST;
    let toolchain = found.toolchain_for(board);
    match board.family {
        // The chips that the Rust rustup hands out can build for, once it has their target.
        Family::EspRiscv | Family::Rp | Family::Stm32 => {
            let fits = toolchain.is_some_and(|toolchain| toolchain.at_least(major, minor));
            list.push(need(
                &format!("Rust {major}.{minor} or newer"),
                fits,
                match toolchain {
                    Some(toolchain) if fits => {
                        if toolchain.ours {
                            format!("Rust {}, Liyab's own.", toolchain.rust())
                        } else {
                            format!("Rust {} ({}).", toolchain.rust(), toolchain.channel())
                        }
                    }
                    Some(toolchain) => format!(
                        "Rust {} is older than the crates for this chip want.",
                        toolchain.rust()
                    ),
                    None => format!("There is no '{}' toolchain.", board.channel),
                },
                Some("rustup update stable"),
            ));
            let has_target = toolchain.is_some_and(|toolchain| {
                toolchain
                    .targets
                    .iter()
                    .any(|target| target == board.target)
            });
            list.push(need(
                &format!("the part of Rust for this chip ({})", board.target),
                has_target,
                if has_target {
                    "Installed.".to_string()
                } else {
                    "Rust has not been told about this kind of processor yet.".to_string()
                },
                Some(&format!(
                    "rustup target add {} --toolchain {}",
                    board.target, board.channel
                )),
            ));
        }
        Family::EspXtensa => {
            let fits = toolchain.is_some_and(|toolchain| toolchain.at_least(major, minor));
            list.push(need(
                "the Rust for Xtensa chips (the 'esp' toolchain)",
                fits,
                match toolchain {
                    Some(toolchain) if fits => format!("Rust {}, from Espressif.", toolchain.rust()),
                    Some(toolchain) => format!("Rust {} is older than the crates for this chip want.", toolchain.rust()),
                    None => "The ESP32, S2 and S3 have a processor that ordinary Rust does not know. Espressif gives out a Rust that does.".to_string(),
                },
                Some("cargo install espup --locked  and then  espup install"),
            ));
            list.push(need(
                "the linker for Xtensa chips",
                found.xtensa_bin.is_some(),
                match &found.xtensa_bin {
                    Some(dir) => format!(
                        "Found in {}. Liyab puts it on the path by itself.",
                        dir.display()
                    ),
                    None => "It comes with the 'esp' toolchain.".to_string(),
                },
                Some("espup install"),
            ));
        }
        _ => {}
    }

    // A Rust made for Microsoft's linker cannot build without it. Said only when it is
    // missing: on a computer that has it, there is nothing to say.
    if let Some(toolchain) = toolchain {
        if toolchain.links_with_microsoft() && !found.microsoft_linker {
            list.push(need(
                "Microsoft's C++ linker, which this Rust links with",
                false,
                if board.channel == "stable" {
                    "The Rust on this computer was made to use Microsoft's linker, link.exe, and it is not installed. Get ready installs a Rust of Liyab's own that brings its own linker.".to_string()
                } else {
                    "Espressif's Rust for these chips links with Microsoft's linker, link.exe, and it is not installed. It comes with Microsoft's free C++ Build Tools.".to_string()
                },
                Some("https://visualstudio.microsoft.com/visual-cpp-build-tools/ (choose Desktop development with C++)"),
            ));
        }
    }

    if board.upload == Upload::Espflash {
        let tool = found.tool("espflash");
        list.push(need(
            "espflash, which puts the program on the chip",
            tool.is_some(),
            match tool {
                Some(tool) => format!("Found at {}.", tool.path.display()),
                None => {
                    "Without it a program can be built and checked, but not uploaded.".to_string()
                }
            },
            Some("cargo install espflash --locked"),
        ));
    }
    list
}

/// The first thing a board needs that is not there. The tool that uploads counts only
/// when an upload is wanted: a program can be checked without it.
pub fn first_missing(board: &Board, found: &Found, for_upload: bool) -> Option<Need> {
    needs(board, found)
        .into_iter()
        .find(|need| !need.met && (for_upload || !need.what.starts_with("espflash")))
}

/// Whether everything needed to build is there. Uploading may still lack its tool.
pub fn can_build(board: &Board, found: &Found) -> bool {
    board.can_build() && first_missing(board, found, false).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_read_from_what_rustc_says() {
        assert_eq!(
            version_of("rustc 1.95.0 (59807616e 2026-04-14)"),
            Some((1, 95))
        );
        assert_eq!(
            version_of("rustc 1.95.0-nightly (95e5bda86 2026-04-15) (1.95.0.0)"),
            Some((1, 95))
        );
        assert_eq!(version_of("rustc 1.100.1 (abc 2026-12-01)"), Some((1, 100)));
        assert_eq!(version_of(""), None);
    }

    #[test]
    fn a_channel_is_the_name_without_the_computer() {
        let toolchain = |name: &str| Toolchain {
            name: name.to_string(),
            dir: PathBuf::new(),
            version: "rustc 1.95.0 (x 2026-04-14)".to_string(),
            host: String::new(),
            targets: Vec::new(),
            has_src: false,
            ours: false,
        };
        assert_eq!(
            toolchain("stable-x86_64-pc-windows-msvc").channel(),
            "stable"
        );
        assert_eq!(
            toolchain("nightly-2026-10-31-x86_64-pc-windows-msvc").channel(),
            "nightly-2026-10-31"
        );
        assert_eq!(toolchain("esp").channel(), "esp");
        assert!(toolchain("esp").at_least(1, 95));
        assert!(!toolchain("esp").at_least(1, 100));
    }

    #[test]
    fn a_toolchain_says_which_rust_it_is_and_what_it_builds_for() {
        let toolchain = |name: &str, version: &str, targets: &[&str]| Toolchain {
            name: name.to_string(),
            dir: PathBuf::new(),
            version: version.to_string(),
            host: String::new(),
            targets: targets.iter().map(|target| target.to_string()).collect(),
            has_src: false,
            ours: false,
        };
        let stable = toolchain(
            "stable-x86_64-pc-windows-msvc",
            "rustc 1.95.0 (59807616e 2026-04-14)",
            &[
                "x86_64-pc-windows-msvc",
                "riscv32imc-unknown-none-elf",
                "riscv32imac-unknown-none-elf",
            ],
        );
        assert_eq!(stable.rust(), "1.95.0");
        assert_eq!(stable.builds_for(), "for this computer and 2 kinds of chip");
        let esp = toolchain(
            "esp",
            "rustc 1.95.0-nightly (95e5bda86 2026-04-15) (1.95.0.0)",
            &[],
        );
        assert_eq!(esp.rust(), "1.95.0");
        assert!(esp.builds_for().contains("Xtensa"));
        let old = toolchain(
            "1.76.0-x86_64-pc-windows-msvc",
            "rustc 1.76.0 (07dca489a 2024-02-04)",
            &["x86_64-pc-windows-msvc"],
        );
        assert_eq!(old.builds_for(), "for this computer only");
        assert_eq!(toolchain("broken", "", &[]).rust(), "");
    }

    #[test]
    fn an_empty_computer_is_told_what_to_get_first() {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        let list = needs(board, &Found::default());
        assert!(!list.is_empty());
        assert!(list.iter().all(|need| !need.met && need.mend.is_some()));
        assert!(!can_build(board, &Found::default()));
    }

    #[test]
    fn a_program_can_be_checked_without_the_tool_that_uploads() {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        let found = Found {
            rustup: Some(PathBuf::from("rustup")),
            cargo: Some(PathBuf::from("cargo")),
            toolchains: vec![Toolchain {
                name: "stable-x86_64-pc-windows-msvc".to_string(),
                dir: PathBuf::new(),
                version: "rustc 1.95.0 (59807616e 2026-04-14)".to_string(),
                host: String::new(),
                targets: vec![board.target.to_string()],
                has_src: false,
                ours: false,
            }],
            tools: Vec::new(),
            ..Found::default()
        };
        assert!(
            first_missing(board, &found, false).is_none(),
            "Verify needs no upload tool"
        );
        let missing = first_missing(board, &found, true).expect("Upload needs espflash");
        assert!(missing.what.starts_with("espflash"));
        assert!(can_build(board, &found));
    }

    #[test]
    fn an_rp2040_needs_rust_and_its_own_target_and_no_tool_to_upload() {
        let board = crate::boards::find("rp2040-zero").unwrap();
        let list = needs(board, &Found::default());
        let target = list
            .iter()
            .find(|need| need.what.contains("thumbv6m-none-eabi"))
            .expect("the target of the chip is not asked for");
        assert_eq!(
            target.mend.as_deref(),
            Some("rustup target add thumbv6m-none-eabi --toolchain stable")
        );
        assert!(list.iter().all(|need| !need.what.contains("espflash")));
    }

    #[test]
    fn a_board_that_is_only_planned_needs_nothing_yet() {
        let board = crate::boards::find("arduino-uno").unwrap();
        assert!(needs(board, &Found::default()).is_empty());
    }
}
