//! Getting this computer ready for a board, when the student says yes, inside Liyab's own
//! folder.
//!
//! A student who installs Liyab from the Store has no Rust, and the Arduino IDE asks
//! nothing of anyone at this point: the compiler comes with the board. Get ready does the
//! same for Rust. It lists what the chosen board still needs, with how much it fetches and
//! how much room it takes, and on a yes it fetches and installs that into Liyab's home. The
//! student's own Rust, if there is one, is never changed, and nothing outside Liyab's home
//! is written.
//!
//! What it installs, and why so:
//! - rustup at a fixed version ([`RUSTUP`]), checked against the SHA-256 that rust-lang.org
//!   publishes beside it, and with it `cargo`, `rustc` and `rustfmt` of the Rust every
//!   example and lesson was verified with ([`RUST`]).
//! - That Rust for the `x86_64-pc-windows-gnullvm` host ([`HOST`]). A sketch's build
//!   scripts and proc macros run on the computer, so they are linked for it, and this host
//!   links them with the `rust-lld` that comes with rustc: no Visual Studio, no MinGW, no C
//!   compiler, no administrator. The two other hosts were tried on 19 December 2026. The
//!   `-msvc` host needs Microsoft's C++ build tools; the `-gnu` host brings a `dlltool` that
//!   needs an assembler it does not bring, and today's `windows-sys` cannot be built
//!   without one. With `gnullvm` the blink of the RP2040-Zero and of the ESP32-C3 built with
//!   no Microsoft tool on the computer (`scratch/gate1`).
//! - The part of Rust for the board's chip.
//! - The board's crates, fetched from crates.io and built once with a blink, so that the
//!   first Verify takes seconds and later ones need no internet.
//!
//! The ESP32, S2 and S3 need Espressif's own Rust, which exists for Windows only with
//! Microsoft's linker. For them Get ready first opens Microsoft's own installer of its C++
//! Build Tools when they are missing (the student says yes there, under Microsoft's licence),
//! then puts Espressif's Rust 1.95.0.0, its library sources and the Xtensa GCC 15.2.0 into
//! Liyab's home itself: three files at pinned addresses, each checked against its published
//! SHA-256. Espressif's own installer, espup, is not used, because on Windows it writes the
//! user's PATH and LIBCLANG_PATH, and Liyab changes nothing outside its home.
//!
//! Every step can be stopped, and Get ready can be pressed again after a dropped
//! connection: what is there already is kept, a half-fetched file is continued, and rustup
//! and cargo do the same with theirs.

use crate::boards::Board;
use crate::examples;
use crate::paths::Paths;
use crate::project;
use crate::runner;
use crate::toolchain::{self, Found, Toolchain};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The Rust Liyab installs for itself: the one every example and lesson was verified with.
pub const RUST: &str = "1.95.0";
/// The computer that Rust runs on. It links what runs on the computer by itself.
pub const HOST: &str = "x86_64-pc-windows-gnullvm";
/// The rustup that installs it. Fetched from the archive rust-lang.org keeps of every
/// release, so that the file and its SHA-256 do not change under Liyab.
pub const RUSTUP: &str = "1.29.4";
const RUSTUP_INIT_URL: &str =
    "https://static.rust-lang.org/rustup/archive/1.29.4/x86_64-pc-windows-msvc/rustup-init.exe";
/// As rust-lang.org publishes it beside the file, read on 19 December 2026.
const RUSTUP_INIT_SHA256: &str =
    "0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b";
const RUSTUP_INIT_BYTES: u64 = 12_873_728;

/// A file Get ready fetches, known in advance by its size and its SHA-256, both as its
/// publisher shows them on GitHub (read on 19 December 2026).
pub struct Archive {
    pub url: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
}

impl Archive {
    pub fn file_name(&self) -> &'static str {
        self.url.rsplit('/').next().unwrap_or(self.url)
    }
}

/// Espressif's Rust for the Xtensa chips, the build every ESP32, S2 and S3 example was
/// verified with: `rustc 1.95.0-nightly (95e5bda86 2026-04-15) (1.95.0.0)`. Its zip holds
/// the folder `esp`, which goes among rustup's toolchains.
pub const ESP_RUST: Archive = Archive {
    url: "https://github.com/esp-rs/rust-build/releases/download/v1.95.0.0/rust-1.95.0.0-x86_64-pc-windows-msvc.zip",
    sha256: "5bf965ddad24478128994e79cf6de3fcb27cbf0dc477f5d226ddd164ae8bd3e3",
    bytes: 159_533_332,
};
/// The sources of its standard library: the Xtensa chips have no prebuilt one, and
/// `build-std` compiles it from these.
pub const ESP_RUST_SRC: Archive = Archive {
    url: "https://github.com/esp-rs/rust-build/releases/download/v1.95.0.0/rust-src-1.95.0.0.tar.xz",
    sha256: "708bee337ac2d41c0e861af93047bffec91a052fbcb4957925d840a41f327717",
    bytes: 4_151_808,
};
/// The GCC that links programs for the Xtensa chips: LLD does not know them.
pub const XTENSA_GCC: Archive = Archive {
    url: "https://github.com/espressif/crosstool-NG/releases/download/esp-15.2.0_20250920/xtensa-esp-elf-15.2.0_20250920-x86_64-w64-mingw32.zip",
    sha256: "48c05de9882a2f14233667d718eb8567a3ba9e83d05b5e76ab46b80ac95f8bfc",
    bytes: 317_567_246,
};
/// Written last into the `esp` toolchain, when all three are in place.
const ESP_DONE: &str = "liyab-installed.txt";

/// Microsoft's installer of its C++ Build Tools. It changes with every release, so it is
/// checked by its Microsoft signature and not by a hash.
const VS_BUILD_TOOLS_URL: &str = "https://aka.ms/vs/17/release/vs_BuildTools.exe";

/// Whether Espressif's Rust is in Liyab's home, all of it.
pub fn esp_installed(paths: &Paths) -> bool {
    paths
        .rustup_home()
        .join("toolchains")
        .join("esp")
        .join(ESP_DONE)
        .is_file()
}

/// Liyab's own toolchain as rustup names it: `1.95.0-x86_64-pc-windows-gnullvm`.
pub fn toolchain_name() -> String {
    format!("{RUST}-{HOST}")
}

/// Whether a toolchain is the one that builds for the board: for the boards of the
/// `stable` channel, Liyab's own Rust; for the others, the channel's own.
pub fn serves(toolchain: &Toolchain, board: &Board) -> bool {
    match board.channel {
        "stable" => toolchain.name == toolchain_name(),
        channel => toolchain.channel() == channel,
    }
}

/// One thing Get ready does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// rustup, cargo, rustc and rustfmt, in Liyab's home.
    Rust,
    /// The part of Rust for one kind of processor.
    Target(String),
    /// Microsoft's C++ Build Tools, through Microsoft's own installer.
    MicrosoftBuildTools,
    /// Espressif's Rust for the Xtensa chips, its sources and the Xtensa GCC.
    EspRust,
    /// The board's crates, fetched and built once.
    Crates,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub piece: Piece,
    /// What it is, in a few words.
    pub title: String,
    /// What it is for, in a sentence.
    pub detail: String,
    /// About how much it fetches from the internet, in megabytes.
    pub download_mb: u32,
    /// About how much room it takes on the computer, in megabytes.
    pub disk_mb: u32,
    /// About how long it takes on a school laptop, in seconds.
    pub seconds: u32,
}

/// Whether a line is a progress bar drawing itself again (curl's `#` bars, rustup's "MiB"
/// and "ETA" lines): the card shows the last one, and a log is better without them.
///
/// Before curl knows how much is to come it draws a mark that flies to and fro, made of
/// `-`, `=`, `#` and `O`: "-=O=-  #   #". A line of nothing but such marks is one too.
pub fn is_progress(line: &str) -> bool {
    let only_marks = !line.trim().is_empty()
        && line
            .chars()
            .all(|mark| matches!(mark, '#' | '=' | '-' | 'O' | '%' | '.' | ' ' | '\t') || mark.is_ascii_digit());
    only_marks
        || line.trim_start().starts_with('#')
        || line.contains("MiB")
        || line.contains("KiB")
        || line.contains("ETA:")
}

/// What a line holds, in the order it holds it. When an attempt fails, curl writes why on
/// the line its bar was drawn on: "##O=#  #      curl: (6) Could not resolve host: ...".
/// Such a line is its bar and its words; any other line is itself. A word begins at a
/// letter, but not at the `O` of the mark that flies while curl does not know how much is
/// to come ("-=O=-", "##O#-#"): an `O` begins a word when a letter follows it.
pub fn parts_of(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let words_at = (0..bytes.len()).find(|&at| {
        let letter = bytes[at];
        letter.is_ascii_alphabetic()
            && (letter != b'O' || bytes.get(at + 1).is_some_and(|next| next.is_ascii_alphabetic()))
    });
    if let Some(at) = words_at.filter(|&at| at > 0) {
        let bar = line[..at].trim();
        let is_bar = bar.contains('#')
            && bar
                .chars()
                .all(|mark| matches!(mark, '#' | '=' | '-' | 'O' | '%' | '.' | ' ' | '\t') || mark.is_ascii_digit());
        if is_bar {
            return vec![bar, line[at..].trim_end()];
        }
    }
    vec![line]
}

/// Keeps a line a tool wrote as what it ended on: the last that names an error, and the
/// last of all. A progress bar and an empty line are neither. curl draws its bar once
/// more after it has said why it stopped, and on 21 December 2026, with no network, what
/// Get ready gave as the reason was that bar: "It said: ##O=# #". A line in curl's own
/// form of an error, "curl: (6) ...", names one.
fn keep_as_last(kept: &mut (String, String), line: &str) {
    if line.trim().is_empty() || is_progress(line) {
        return;
    }
    if line.to_ascii_lowercase().contains("error") || line.starts_with("curl: (") {
        kept.0 = line.to_string();
    }
    kept.1 = line.to_string();
}

/// The line a tool ended on, of the two `keep_as_last` keeps.
fn ended_on(kept: &(String, String)) -> String {
    if kept.0.is_empty() {
        kept.1.clone()
    } else {
        kept.0.clone()
    }
}

/// What Get ready would do for a board.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// The board, as `boards::find` knows it.
    pub board: String,
    pub steps: Vec<Step>,
    /// What Get ready cannot do for this board, in sentences. Empty when it can do all.
    pub cannot: Vec<String>,
}

impl Plan {
    pub fn download_mb(&self) -> u32 {
        self.steps.iter().map(|step| step.download_mb).sum()
    }

    pub fn disk_mb(&self) -> u32 {
        self.steps.iter().map(|step| step.disk_mb).sum()
    }

    pub fn minutes(&self) -> u32 {
        let seconds: u32 = self.steps.iter().map(|step| step.seconds).sum();
        seconds.div_ceil(60).max(1)
    }

    /// The whole of it in a sentence: "About 180 MB from the internet and 2.0 GB on this
    /// computer, in about 7 minutes."
    pub fn summary(&self) -> String {
        format!(
            "About {} from the internet and {} on this computer, in about {} minutes.",
            megabytes(self.download_mb()),
            megabytes(self.disk_mb()),
            self.minutes()
        )
    }
}

/// 180 MB, 2.0 GB.
pub fn megabytes(amount: u32) -> String {
    if amount >= 1000 {
        format!("{:.1} GB", f64::from(amount) / 1000.0)
    } else {
        format!("{amount} MB")
    }
}

/// What Get ready would do for the board, on this computer as it is.
pub fn plan(board: &Board, found: &Found, paths: &Paths) -> Plan {
    let mut plan = Plan {
        board: board.id.to_string(),
        ..Plan::default()
    };
    if !board.can_build() {
        plan.cannot.push(
            format!("{} {}", board.standing_sentence(), board.lacks)
                .trim()
                .to_string(),
        );
        return plan;
    }
    if board.channel != "stable" {
        plan_for_espressif(&mut plan, board, found, paths);
        return plan;
    }
    let ours = found
        .toolchains
        .iter()
        .find(|toolchain| toolchain.ours && toolchain.name == toolchain_name());
    if found.own_cargo.is_none() || ours.is_none() {
        plan.steps.push(Step {
            piece: Piece::Rust,
            title: format!("Rust {RUST}, in Liyab's own folder"),
            detail: "rustup, cargo and the compiler, from rust-lang.org. The Rust every lesson was checked with. Your own Rust, if you have one, is not changed.".to_string(),
            download_mb: 120,
            disk_mb: 660,
            seconds: 120,
        });
    }
    if !ours.is_some_and(|toolchain| toolchain.targets.iter().any(|target| target == board.target)) {
        plan.steps.push(Step {
            piece: Piece::Target(board.target.to_string()),
            title: format!("The part of Rust for the {}", board.chip),
            detail: format!(
                "{}: what the compiler needs to make programs for this chip.",
                board.target
            ),
            download_mb: 20,
            disk_mb: 55,
            seconds: 30,
        });
    }
    push_crates(&mut plan, board, paths);
    plan
}

/// The ESP32, S2 and S3: Microsoft's tools when they are missing, a cargo when there is none,
/// Espressif's Rust when there is none, then the crates.
fn plan_for_espressif(plan: &mut Plan, board: &Board, found: &Found, paths: &Paths) {
    if !found.microsoft_linker {
        plan.steps.push(Step {
            piece: Piece::MicrosoftBuildTools,
            title: "Microsoft's C++ Build Tools".to_string(),
            detail: "Espressif's Rust for this chip links with Microsoft's linker. Microsoft's own installer opens: press Install there and allow it to change this computer. Its licence is Microsoft's.".to_string(),
            download_mb: 2000,
            disk_mb: 6000,
            seconds: 900,
        });
    }
    if !found.has_cargo() {
        plan.steps.push(Step {
            piece: Piece::Rust,
            title: format!("Rust {RUST}, in Liyab's own folder"),
            detail: "rustup and cargo, from rust-lang.org, which build every board. Your own Rust, if you have one, is not changed.".to_string(),
            download_mb: 120,
            disk_mb: 660,
            seconds: 120,
        });
    }
    let esp = found.toolchain("esp");
    let half_done = esp.is_some_and(|toolchain| toolchain.ours) && !esp_installed(paths);
    if esp.is_none() || half_done {
        plan.steps.push(Step {
            piece: Piece::EspRust,
            title: "Espressif's Rust for the ESP32, S2 and S3".to_string(),
            detail: "Rust 1.95.0.0 for the Xtensa processor, its library sources and the Xtensa GCC that links programs for it, from Espressif's pages on GitHub.".to_string(),
            download_mb: 485,
            disk_mb: 1700,
            seconds: 300,
        });
    }
    push_crates(plan, board, paths);
}

/// The board's crates, when anything else is installed or they were never built.
fn push_crates(plan: &mut Plan, board: &Board, paths: &Paths) {
    let built_once = project::target_dir_for(paths, board)
        .is_some_and(|dir| dir.join(board.target).join("release").is_dir());
    if !plan.steps.is_empty() || !built_once {
        plan.steps.push(Step {
            piece: Piece::Crates,
            title: format!("The crates for the {}, built once", board.name),
            detail: "Fetched from crates.io and compiled with a blink, so that your first Verify takes seconds and later ones work without the internet.".to_string(),
            download_mb: 40,
            disk_mb: 1300,
            seconds: 300,
        });
    }
}

/// What happens while Get ready works.
#[derive(Clone, Debug)]
pub enum Event {
    /// A step begins: its place in the plan.
    Started(usize),
    /// A line of what the tools say.
    Line(String),
    Done(usize),
    /// A step failed, and why, in a sentence. Nothing after it is done.
    Failed(usize, String),
    /// The end: whether every step was done.
    Finished(bool),
}

/// Get ready at work, beside the application.
pub struct Job {
    events: Receiver<Event>,
    stop: Arc<AtomicBool>,
    child: Arc<AtomicU32>,
    done: Arc<AtomicBool>,
    started: Instant,
}

impl Job {
    /// What has happened since the last time it was asked.
    pub fn poll(&self) -> Vec<Event> {
        self.events.try_iter().collect()
    }

    /// The next thing that happens, waiting for it. Nothing once it is over. For the
    /// terminal.
    pub fn next(&self) -> Option<Event> {
        self.events.recv().ok()
    }

    pub fn is_done(&self) -> bool {
        self.done.load(Ordering::Relaxed)
    }

    pub fn seconds(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    /// Stops it, with the tool that is running. What was finished stays; pressing Get
    /// ready again continues from there.
    pub fn stop(&self) {
        if self.is_done() {
            return;
        }
        self.stop.store(true, Ordering::Relaxed);
        kill(self.child.load(Ordering::Relaxed));
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop();
    }
}

fn kill(pid: u32) {
    if pid == 0 {
        return;
    }
    #[cfg(windows)]
    {
        let mut command = Command::new("taskkill");
        command.args(["/PID", &pid.to_string(), "/T", "/F"]);
        runner::quiet(&mut command);
        let _ = command.output();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").arg(pid.to_string()).output();
    }
}

/// Starts doing the plan, step after step, beside the application.
pub fn start(plan: &Plan, paths: &Paths, board: &'static Board) -> Job {
    let (send, events) = channel();
    let stop = Arc::new(AtomicBool::new(false));
    let child = Arc::new(AtomicU32::new(0));
    let done = Arc::new(AtomicBool::new(false));
    let worker = Worker {
        send,
        stop: Arc::clone(&stop),
        child: Arc::clone(&child),
        paths: paths.clone(),
    };
    let steps = plan.steps.clone();
    let finished = Arc::clone(&done);
    std::thread::spawn(move || {
        let ok = worker.run(&steps, board);
        finished.store(true, Ordering::Relaxed);
        let _ = worker.send.send(Event::Finished(ok));
    });
    Job {
        events,
        stop,
        child,
        done,
        started: Instant::now(),
    }
}

struct Worker {
    send: Sender<Event>,
    stop: Arc<AtomicBool>,
    child: Arc<AtomicU32>,
    paths: Paths,
}

impl Worker {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn line(&self, text: impl Into<String>) {
        let _ = self.send.send(Event::Line(text.into()));
    }

    fn run(&self, steps: &[Step], board: &'static Board) -> bool {
        for (index, step) in steps.iter().enumerate() {
            if self.stopped() {
                return false;
            }
            let _ = self.send.send(Event::Started(index));
            let result = match &step.piece {
                Piece::Rust => self.rust(),
                Piece::Target(target) => self.target(target),
                Piece::MicrosoftBuildTools => self.microsoft_build_tools(),
                Piece::EspRust => self.esp_rust(),
                Piece::Crates => self.crates(board),
            };
            match result {
                Ok(()) => {
                    let _ = self.send.send(Event::Done(index));
                }
                Err(why) => {
                    let why = if self.stopped() {
                        "Stopped. What was finished is kept: press Get ready to go on.".to_string()
                    } else {
                        why
                    };
                    let _ = self.send.send(Event::Failed(index, why));
                    return false;
                }
            }
        }
        true
    }

    fn rustup(&self) -> PathBuf {
        self.paths.cargo_home().join("bin").join(exe("rustup"))
    }

    /// A command that works on Liyab's own Rust and on nothing else.
    fn command(&self, program: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .env("RUSTUP_HOME", self.paths.rustup_home())
            .env("CARGO_HOME", self.paths.cargo_home())
            // A Rust of the student's own on the path is no reason to stop.
            .env("RUSTUP_INIT_SKIP_PATH_CHECK", "yes")
            .env("RUSTUP_TERM_COLOR", "never")
            .env("RUSTUP_TERM_PROGRESS_WHEN", "always")
            .env("CARGO_TERM_COLOR", "never");
        for leftover in [
            "RUSTUP_TOOLCHAIN",
            "RUSTC",
            "RUSTC_WRAPPER",
            "RUSTFLAGS",
            "CARGO_ENCODED_RUSTFLAGS",
            "CARGO_BUILD_TARGET",
            "CARGO_TARGET_DIR",
        ] {
            command.env_remove(leftover);
        }
        command
    }

    /// Runs a command to its end, passing on its lines. The error is the last line that
    /// says one, or the last line.
    fn run_command(&self, command: Command) -> Result<(), String> {
        let (code, said, program) = self.run_for_code(command)?;
        if code == 0 {
            return Ok(());
        }
        Err(if said.is_empty() {
            format!("{program} did not finish.")
        } else {
            format!("{program} did not finish. It said: {said}")
        })
    }

    /// Runs a command to its end, passing on its lines, and says its exit code, the line it
    /// ended on (the last that names an error, or the last) and its name.
    fn run_for_code(&self, mut command: Command) -> Result<(i32, String, String), String> {
        let program = Path::new(command.get_program())
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        runner::quiet(&mut command);
        let mut child = command
            .spawn()
            .map_err(|error| format!("{program} could not be started: {error}"))?;
        self.child.store(child.id(), Ordering::Relaxed);
        // The last line that names an error, and the last line of all.
        let last = Arc::new(Mutex::new((String::new(), String::new())));
        let mut readers = Vec::new();
        for pipe in [
            child.stdout.take().map(|pipe| Box::new(pipe) as Box<dyn Read + Send>),
            child.stderr.take().map(|pipe| Box::new(pipe) as Box<dyn Read + Send>),
        ]
        .into_iter()
        .flatten()
        {
            let send = self.send.clone();
            let last = Arc::clone(&last);
            readers.push(std::thread::spawn(move || {
                runner::lines_of(pipe, |line| {
                    for part in parts_of(&line) {
                        if let Ok(mut kept) = last.lock() {
                            keep_as_last(&mut kept, part);
                        }
                        let _ = send.send(Event::Line(part.to_string()));
                    }
                });
            }));
        }
        let status = child.wait();
        for reader in readers {
            let _ = reader.join();
        }
        self.child.store(0, Ordering::Relaxed);
        if self.stopped() {
            return Err("Stopped.".to_string());
        }
        let said = last.lock().map(|kept| ended_on(&kept)).unwrap_or_default();
        let code = match status {
            Ok(status) => status.code().unwrap_or(-1),
            Err(_) => -1,
        };
        Ok((code, said, program))
    }

    /// Fetches a file whose size and SHA-256 are known, continuing a half-fetched one.
    fn fetch(&self, url: &str, file: &Path, sha256: &str, bytes: u64) -> Result<(), String> {
        if file.is_file() && sha256_of(file).is_ok_and(|have| have == sha256) {
            return Ok(());
        }
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|error| format!("Could not make {}: {error}", dir.display()))?;
        }
        let part = file.with_extension("part");
        let have = part.metadata().map(|meta| meta.len()).unwrap_or(0);
        if have > bytes {
            let _ = std::fs::remove_file(&part);
        }
        if have != bytes {
            // Windows' own curl, by its full name: it has come with Windows since 2018.
            let curl = std::env::var_os("SystemRoot")
                .map(|root| PathBuf::from(root).join("System32").join("curl.exe"))
                .filter(|path| path.is_file())
                .ok_or("Windows' own curl.exe was not found, so nothing can be fetched.")?;
            let mut command = Command::new(curl);
            command
                .args(["--fail", "--location", "--retry", "3", "--retry-delay", "2"])
                .args(["--progress-bar", "--continue-at", "-", "--output"])
                .arg(&part)
                .arg(url);
            self.run_command(command).map_err(|why| {
                format!("Could not fetch {url}. Is the computer online? {why}")
            })?;
        }
        let got = sha256_of(&part)?;
        if got != sha256 {
            let _ = std::fs::remove_file(&part);
            return Err(format!(
                "What was fetched from {url} is not the file that was published (its SHA-256 is {got}). It was thrown away; press Get ready to try again."
            ));
        }
        std::fs::rename(&part, file)
            .map_err(|error| format!("Could not keep {}: {error}", file.display()))
    }

    /// Fetches Microsoft's installer, checks that Microsoft signed it, and runs it with the
    /// C++ workload chosen. The student finishes it in Microsoft's own window.
    fn microsoft_build_tools(&self) -> Result<(), String> {
        let installer = self.paths.downloads().join("vs_BuildTools.exe");
        self.line("Fetching Microsoft's installer of its C++ Build Tools.");
        self.fetch_unpinned(VS_BUILD_TOOLS_URL, &installer)?;
        let signed = powershell_says(&format!(
            "$s = Get-AuthenticodeSignature -LiteralPath '{}'; \"$($s.Status)|$($s.SignerCertificate.Subject)\"",
            quoted(&installer)
        ))?;
        if !(signed.starts_with("Valid|") && signed.contains("O=Microsoft Corporation")) {
            let _ = std::fs::remove_file(&installer);
            return Err(format!(
                "The installer that was fetched is not signed by Microsoft ({signed}). It was thrown away."
            ));
        }
        self.line("Microsoft signed it. Its window opens now: press Install there, and allow it to change this computer. Liyab waits until it is done.");
        let mut command = Command::new(powershell()?);
        command.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!(
                "$p = Start-Process -FilePath '{}' -ArgumentList '--wait','--norestart','--add','Microsoft.VisualStudio.Workload.VCTools','--includeRecommended' -Wait -PassThru; exit $p.ExitCode",
                quoted(&installer)
            ),
        ]);
        let (code, _, _) = self.run_for_code(command)?;
        match code {
            // 3010: done, and Windows would like to restart some time.
            0 | 3010 => {}
            1602 => {
                return Err("Microsoft's installer was closed before it finished. Press Get ready to open it again.".to_string())
            }
            other => return Err(format!("Microsoft's installer stopped with code {other}.")),
        }
        if !toolchain::microsoft_linker_installed() {
            return Err("Microsoft's installer finished, but its C++ linker is still not found. Open the Visual Studio Installer and check that \"Desktop development with C++\" is installed.".to_string());
        }
        Ok(())
    }

    /// Puts Espressif's Rust, its library sources and the Xtensa GCC among Liyab's toolchains.
    fn esp_rust(&self) -> Result<(), String> {
        let toolchains = self.paths.rustup_home().join("toolchains");
        let esp = toolchains.join("esp");
        std::fs::create_dir_all(&toolchains)
            .map_err(|error| format!("Could not make {}: {error}", toolchains.display()))?;
        let _ = std::fs::remove_file(esp.join(ESP_DONE));
        for archive in [&ESP_RUST, &ESP_RUST_SRC, &XTENSA_GCC] {
            let file = self.paths.downloads().join(archive.file_name());
            self.line(format!("Fetching {}.", archive.file_name()));
            self.fetch(archive.url, &file, archive.sha256, archive.bytes)?;
        }
        self.line("Unpacking Espressif's Rust.");
        self.unzip(&self.paths.downloads().join(ESP_RUST.file_name()), &toolchains)?;
        self.line("Unpacking the sources of its library.");
        unpack_rust_src(
            &self.paths.downloads().join(ESP_RUST_SRC.file_name()),
            &esp.join("lib").join("rustlib").join("src"),
        )?;
        self.line("Unpacking the Xtensa GCC.");
        self.unzip(&self.paths.downloads().join(XTENSA_GCC.file_name()), &esp)?;
        let gcc = esp
            .join("xtensa-esp-elf")
            .join("bin")
            .join(exe("xtensa-esp32-elf-gcc"));
        if !esp.join("bin").join(exe("rustc")).is_file() || !gcc.is_file() {
            return Err("Espressif's Rust was unpacked, but rustc or the Xtensa GCC is not where it should be.".to_string());
        }
        std::fs::write(
            esp.join(ESP_DONE),
            format!(
                "{}\n{}\n{}\n",
                ESP_RUST.file_name(),
                ESP_RUST_SRC.file_name(),
                XTENSA_GCC.file_name()
            ),
        )
        .map_err(|error| format!("Could not write in {}: {error}", esp.display()))?;
        // What was fetched is not needed once it is unpacked: about 480 MB.
        for archive in [&ESP_RUST, &ESP_RUST_SRC, &XTENSA_GCC] {
            let _ = std::fs::remove_file(self.paths.downloads().join(archive.file_name()));
        }
        Ok(())
    }

    /// Unpacks a zip with Windows' own tar, which reads zip files.
    fn unzip(&self, zip: &Path, into: &Path) -> Result<(), String> {
        let tar = std::env::var_os("SystemRoot")
            .map(|root| PathBuf::from(root).join("System32").join("tar.exe"))
            .filter(|path| path.is_file())
            .ok_or("Windows' own tar.exe was not found, so nothing can be unpacked.")?;
        let mut command = Command::new(tar);
        command.arg("-xf").arg(zip).arg("-C").arg(into);
        self.run_command(command)
    }

    /// Fetches a file that has no fixed hash, anew each time.
    fn fetch_unpinned(&self, url: &str, file: &Path) -> Result<(), String> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|error| format!("Could not make {}: {error}", dir.display()))?;
        }
        let part = file.with_extension("part");
        let _ = std::fs::remove_file(&part);
        let curl = std::env::var_os("SystemRoot")
            .map(|root| PathBuf::from(root).join("System32").join("curl.exe"))
            .filter(|path| path.is_file())
            .ok_or("Windows' own curl.exe was not found, so nothing can be fetched.")?;
        let mut command = Command::new(curl);
        command
            .args(["--fail", "--location", "--retry", "3", "--retry-delay", "2"])
            .args(["--progress-bar", "--output"])
            .arg(&part)
            .arg(url);
        self.run_command(command)
            .map_err(|why| format!("Could not fetch {url}. Is the computer online? {why}"))?;
        std::fs::rename(&part, file)
            .map_err(|error| format!("Could not keep {}: {error}", file.display()))
    }

    fn rust(&self) -> Result<(), String> {
        let rustup = self.rustup();
        if !rustup.is_file() {
            let init = self
                .paths
                .downloads()
                .join(format!("rustup-init-{RUSTUP}.exe"));
            self.line(format!("Fetching rustup {RUSTUP} from rust-lang.org."));
            self.fetch(RUSTUP_INIT_URL, &init, RUSTUP_INIT_SHA256, RUSTUP_INIT_BYTES)?;
            self.line("It is the file rust-lang.org published: its SHA-256 matches.");
            let mut command = self.command(&init);
            command.args([
                "-y",
                "--no-modify-path",
                "--profile",
                "minimal",
                "--default-host",
                HOST,
                "--default-toolchain",
                RUST,
                "--component",
                "rustfmt",
            ]);
            self.run_command(command)?;
            // rustup is installed now and keeps itself; its installer is not needed again.
            let _ = std::fs::remove_file(&init);
            Ok(())
        } else {
            let mut command = self.command(&rustup);
            command.args([
                "toolchain",
                "install",
                &toolchain_name(),
                "--profile",
                "minimal",
                "--component",
                "rustfmt",
                "--no-self-update",
            ]);
            self.run_command(command)
        }
    }

    fn target(&self, target: &str) -> Result<(), String> {
        let mut command = self.command(&self.rustup());
        command.args(["target", "add", target, "--toolchain", &toolchain_name()]);
        self.run_command(command)
    }

    /// Builds the board's blink once with Liyab's own Rust, the way Verify does.
    fn crates(&self, board: &'static Board) -> Result<(), String> {
        let found = toolchain::look(&self.paths);
        let examples = examples::for_family(board.family);
        let example = examples
            .iter()
            .find(|example| example.id == "kit-blink")
            .or_else(|| examples.first())
            .ok_or_else(|| format!("Liyab has no example for the {} to build.", board.name))?;
        let project = project::write(
            &self.paths,
            board,
            "get-ready",
            &example.for_board(board),
            &found,
        )?;
        self.line(format!(
            "Building {} for the {}, as Verify does.",
            example.id, board.name
        ));
        let job = runner::build(&project, &found)?;
        let mut first_error = None;
        loop {
            for event in job.poll() {
                match event {
                    runner::Event::Line(line) => self.line(line),
                    runner::Event::Diagnostic(diagnostic) => {
                        if diagnostic.level == runner::Level::Error && first_error.is_none() {
                            first_error = Some(diagnostic.message.clone());
                        }
                        self.line(diagnostic.rendered.lines().next().unwrap_or_default());
                    }
                    runner::Event::Finished(outcome) => {
                        return if outcome.ok {
                            self.line(format!(
                                "The blink built in {:.0} seconds.",
                                outcome.seconds
                            ));
                            Ok(())
                        } else {
                            Err(match first_error {
                                Some(error) => format!("The blink did not build: {error}"),
                                None => "The blink did not build. What the compiler said is in the lines above.".to_string(),
                            })
                        };
                    }
                }
            }
            if self.stopped() {
                job.stop();
                return Err("Stopped.".to_string());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// Windows PowerShell, by its full name.
fn powershell() -> Result<PathBuf, String> {
    std::env::var_os("SystemRoot")
        .map(|root| {
            PathBuf::from(root)
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe")
        })
        .filter(|path| path.is_file())
        .ok_or_else(|| "Windows PowerShell was not found.".to_string())
}

/// What a line of PowerShell prints.
fn powershell_says(script: &str) -> Result<String, String> {
    let mut command = Command::new(powershell()?);
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    runner::quiet(&mut command);
    let output = command
        .output()
        .map_err(|error| format!("PowerShell could not be started: {error}"))?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// A path inside a PowerShell string in single quotes, where a quote is written twice.
fn quoted(path: &Path) -> String {
    path.display().to_string().replace('\'', "''")
}

/// Unpacks the library sources from Espressif's `rust-src-*.tar.xz`: what is under
/// `rust-src-*/rust-src/lib/rustlib/src/` goes into `into`. Windows' own tar cannot read xz,
/// so it is read here.
fn unpack_rust_src(archive: &Path, into: &Path) -> Result<(), String> {
    let unreadable = |error: &dyn std::fmt::Display| format!("Could not read {}: {error}", archive.display());
    let compressed = std::fs::File::open(archive).map_err(|error| unreadable(&error))?;
    let mut tar_bytes = Vec::new();
    lzma_rs::xz_decompress(&mut std::io::BufReader::new(compressed), &mut tar_bytes)
        .map_err(|error| format!("Could not unpack {}: {error:?}", archive.display()))?;
    let mut tarball = tar::Archive::new(std::io::Cursor::new(tar_bytes));
    let mut count = 0;
    for entry in tarball.entries().map_err(|error| unreadable(&error))? {
        let mut entry = entry.map_err(|error| unreadable(&error))?;
        let path = entry.path().map_err(|error| unreadable(&error))?.into_owned();
        let parts: Vec<String> = path
            .components()
            .map(|part| part.as_os_str().to_string_lossy().to_string())
            .collect();
        // rust-src-nightly / rust-src / lib / rustlib / src / what is kept
        let Some(at) = parts
            .windows(4)
            .position(|run| run == ["rust-src", "lib", "rustlib", "src"])
        else {
            continue;
        };
        let rest = &parts[at + 4..];
        if rest.is_empty() || rest.iter().any(|part| part == ".." || part.contains(':')) {
            continue;
        }
        let target = rest.iter().fold(into.to_path_buf(), |path, part| path.join(part));
        if entry.header().entry_type().is_dir() {
            std::fs::create_dir_all(&target)
                .map_err(|error| format!("Could not make {}: {error}", target.display()))?;
            continue;
        }
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|error| format!("Could not make {}: {error}", dir.display()))?;
        }
        entry
            .unpack(&target)
            .map_err(|error| format!("Could not write {}: {error}", target.display()))?;
        count += 1;
    }
    if count == 0 {
        return Err(format!("{} held no library sources.", archive.display()));
    }
    Ok(())
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

/// The SHA-256 of a file, in small hexadecimal letters.
pub fn sha256_of(file: &Path) -> Result<String, String> {
    let mut reader = std::fs::File::open(file)
        .map_err(|error| format!("Could not read {}: {error}", file.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let count = reader
            .read(&mut buffer)
            .map_err(|error| format!("Could not read {}: {error}", file.display()))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards;

    fn toolchain(name: &str, host: &str, targets: &[&str], ours: bool) -> Toolchain {
        Toolchain {
            name: name.to_string(),
            dir: PathBuf::new(),
            version: "rustc 1.95.0 (59807616e 2026-04-14)".to_string(),
            host: host.to_string(),
            targets: targets.iter().map(|target| target.to_string()).collect(),
            has_src: false,
            ours,
        }
    }

    #[test]
    fn an_empty_computer_gets_rust_the_chip_and_the_crates() {
        let paths = Paths::at(crate::test_folder("setup-empty"));
        let board = boards::find("rp2040-zero").unwrap();
        let plan = plan(board, &Found::default(), &paths);
        let pieces: Vec<Piece> = plan.steps.iter().map(|step| step.piece.clone()).collect();
        assert_eq!(
            pieces,
            vec![
                Piece::Rust,
                Piece::Target("thumbv6m-none-eabi".to_string()),
                Piece::Crates
            ]
        );
        assert!(plan.cannot.is_empty());
        assert!(plan.summary().starts_with("About 180 MB from the internet and 2.0 GB"), "{}", plan.summary());
    }

    #[test]
    fn what_is_there_already_is_not_fetched_again() {
        let paths = Paths::at(crate::test_folder("setup-half"));
        let board = boards::find("esp32-c3-supermini").unwrap();
        let found = Found {
            own_cargo: Some(PathBuf::from("cargo.exe")),
            toolchains: vec![toolchain(
                &toolchain_name(),
                HOST,
                &["riscv32imc-unknown-none-elf"],
                true,
            )],
            ..Found::default()
        };
        let plan = plan(board, &found, &paths);
        let pieces: Vec<Piece> = plan.steps.iter().map(|step| step.piece.clone()).collect();
        assert_eq!(pieces, vec![Piece::Crates], "only the crates were never built");
    }

    #[test]
    fn the_xtensa_chips_get_microsofts_tools_and_espressifs_rust() {
        let paths = Paths::at(crate::test_folder("setup-xtensa"));
        let esp32 = boards::find("esp32-devkit-v1").unwrap();
        let pieces = |found: &Found| -> Vec<Piece> {
            plan(esp32, found, &paths)
                .steps
                .iter()
                .map(|step| step.piece.clone())
                .collect()
        };
        assert_eq!(
            pieces(&Found::default()),
            vec![Piece::MicrosoftBuildTools, Piece::Rust, Piece::EspRust, Piece::Crates]
        );
        // On a computer with Microsoft's tools and a cargo, only Espressif's part is fetched.
        let ready_for_it = Found {
            own_cargo: Some(PathBuf::from("cargo.exe")),
            microsoft_linker: true,
            ..Found::default()
        };
        assert_eq!(pieces(&ready_for_it), vec![Piece::EspRust, Piece::Crates]);
        // A board nothing compiles Rust for is said plainly, and nothing is offered.
        let uno = boards::find("arduino-uno").unwrap();
        let plan_uno = plan(uno, &Found::default(), &paths);
        assert!(plan_uno.steps.is_empty() && !plan_uno.cannot.is_empty());
        assert_eq!(ESP_RUST.file_name(), "rust-1.95.0.0-x86_64-pc-windows-msvc.zip");
    }

    #[test]
    fn liyabs_own_rust_builds_for_the_stable_boards_before_the_persons_own() {
        let board = boards::find("rp2040-zero").unwrap();
        let theirs = toolchain(
            "stable-x86_64-pc-windows-msvc",
            "x86_64-pc-windows-msvc",
            &["thumbv6m-none-eabi"],
            false,
        );
        let ours = toolchain(&toolchain_name(), HOST, &["thumbv6m-none-eabi"], true);
        assert!(serves(&ours, board) && !serves(&theirs, board));
        let only_theirs = Found {
            toolchains: vec![theirs.clone()],
            ..Found::default()
        };
        assert_eq!(only_theirs.toolchain_for(board).unwrap().name, theirs.name);
        let both = Found {
            toolchains: vec![theirs, ours.clone()],
            ..Found::default()
        };
        assert_eq!(both.toolchain_for(board).unwrap().name, ours.name);
        assert!(ours.links_by_itself() && !ours.links_with_microsoft());
    }

    #[test]
    fn a_project_built_with_liyabs_own_rust_is_told_its_linker_and_its_homes() {
        let paths = Paths::at(crate::test_folder("setup-project"));
        let board = boards::find("rp2040-zero").unwrap();
        let found = Found {
            own_cargo: Some(paths.cargo_home().join("bin").join("cargo.exe")),
            toolchains: vec![toolchain(&toolchain_name(), HOST, &["thumbv6m-none-eabi"], true)],
            ..Found::default()
        };
        let source = examples::for_family(board.family)
            .into_iter()
            .find(|example| example.id == "kit-blink")
            .unwrap()
            .for_board(board);
        let project = project::write(&paths, board, "blink", &source, &found).unwrap();
        assert_eq!(project.channel, toolchain_name());
        assert_eq!(project.rustup_home, Some(paths.rustup_home()));
        assert_eq!(project.cargo_home, Some(paths.cargo_home()));
        assert_eq!(
            project.env,
            vec![(
                "CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER".to_string(),
                "rust-lld".to_string()
            )]
        );
        // With the person's own Rust, nothing of that.
        let theirs = Found {
            cargo: Some(PathBuf::from("cargo.exe")),
            rustup: Some(PathBuf::from("rustup.exe")),
            toolchains: vec![toolchain(
                "stable-x86_64-pc-windows-msvc",
                "x86_64-pc-windows-msvc",
                &["thumbv6m-none-eabi"],
                false,
            )],
            ..Found::default()
        };
        let project = project::write(&paths, board, "blink", &source, &theirs).unwrap();
        assert_eq!(project.channel, "stable");
        assert!(project.cargo.is_none() && project.cargo_home.is_none() && project.env.is_empty());
    }

    #[test]
    fn a_rust_made_for_microsofts_linker_says_so_when_the_linker_is_missing() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let mut found = Found {
            cargo: Some(PathBuf::from("cargo.exe")),
            rustup: Some(PathBuf::from("rustup.exe")),
            toolchains: vec![toolchain(
                "stable-x86_64-pc-windows-msvc",
                "x86_64-pc-windows-msvc",
                &["riscv32imc-unknown-none-elf"],
                false,
            )],
            ..Found::default()
        };
        let missing = toolchain::first_missing(board, &found, false).expect("no linker");
        assert!(missing.what.starts_with("Microsoft's C++ linker"), "{}", missing.what);
        found.microsoft_linker = true;
        assert!(toolchain::first_missing(board, &found, false).is_none());
    }

    #[test]
    fn a_progress_bar_is_told_from_what_a_tool_says() {
        assert!(is_progress("######################################## 100.0%"));
        assert!(is_progress("  rustc     63.7 MiB /  63.7 MiB (100 %)  10.2 MiB/s in  6s ETA:  0s"));
        assert!(!is_progress("info: installing component 'rustc'"));
        assert!(!is_progress("curl: (6) Could not resolve host: static.rust-lang.org"));
        // The mark that flies while curl does not know how much is to come.
        for mark in ["##O=# #", "-=O=-  #   #    #", "#=#=#", "-#O=#  #", "  3.2%"] {
            assert!(is_progress(mark), "{mark}");
        }
        assert!(!is_progress(""));
        assert!(!is_progress("   "));
        assert!(!is_progress("Only 3 of 9 files came."));
    }

    #[test]
    fn what_a_tool_ended_on_is_what_it_said_and_not_its_bar() {
        // curl with no network, as it wrote in Windows Sandbox on 21 December 2026.
        let mut kept = (String::new(), String::new());
        for line in ["", "##O=# #", "curl: (6) Could not resolve host: static.rust-lang.org", "##O=# #", "   "] {
            keep_as_last(&mut kept, line);
        }
        // curl's own form of an error names one.
        assert_eq!(kept.0, "curl: (6) Could not resolve host: static.rust-lang.org");
        assert_eq!(kept.1, "curl: (6) Could not resolve host: static.rust-lang.org");
        // A line that names an error is kept over what comes after it.
        for line in ["error: toolchain 'esp' is not installed", "info: trying again", "######## 12.5%"] {
            keep_as_last(&mut kept, line);
        }
        assert_eq!(kept.0, "error: toolchain 'esp' is not installed");
        assert_eq!(kept.1, "info: trying again");
    }

    #[test]
    fn what_curl_wrote_on_the_line_of_its_bar_is_its_reason() {
        // Windows' own curl 8.13.0 with no network, as it writes (seen on this computer and
        // in Windows Sandbox, 22 December 2026): every attempt after the first says why it
        // failed on the line its bar was drawn on. The whole line was taken for a bar, and
        // Get ready gave as its reason the line before it: "Warning: Problem : timeout. Will
        // retry in 2 seconds. 1 retry left." The line is filled with blanks up to column 79 (counted on 30 December).
        let filled = |bar: &str| format!("{bar:79}");
        let error = "curl: (6) Could not resolve host: static.rust-lang.org";
        let warning = |left: &str| format!("Warning: Problem : timeout. Will retry in 2 seconds. {left} left.\r\n");
        let said = format!(
            "{error}\r\n{}\r{}{error}\r\n{}\r{}{error}\r\n{}\r{}{error}\r\n\r\n",
            warning("3 retries"),
            filled("#=#=#"),
            warning("2 retries"),
            filled("##O#-#"),
            warning("1 retry"),
            filled("##O=#  #"),
        );
        let mut kept = (String::new(), String::new());
        let mut shown = Vec::new();
        runner::lines_of(said.as_bytes(), |line| {
            for part in parts_of(&line) {
                keep_as_last(&mut kept, part);
                shown.push(part.to_string());
            }
        });
        assert_eq!(ended_on(&kept), error);
        // The four failed attempts are all in the log in words, and no line is a bar and words.
        let told: Vec<_> = shown.iter().filter(|line| !is_progress(line)).collect();
        assert_eq!(told.iter().filter(|line| line.as_str() == error).count(), 4);
        assert!(shown.iter().all(|line| !(line.contains('#') && line.contains("curl"))));
        // What is not a bar with words after it stays whole.
        assert_eq!(parts_of("Warning: Problem : timeout."), vec!["Warning: Problem : timeout."]);
        assert_eq!(parts_of("######## 12.5%"), vec!["######## 12.5%"]);
        assert_eq!(parts_of("-=O=-  #   #    #"), vec!["-=O=-  #   #    #"]);
        assert_eq!(
            parts_of("  rustc     63.7 MiB /  63.7 MiB (100 %)"),
            vec!["  rustc     63.7 MiB /  63.7 MiB (100 %)"]
        );
        assert_eq!(parts_of("1 of 9 files"), vec!["1 of 9 files"]);
        // An O that begins a word begins the words.
        assert_eq!(parts_of("#=#=#   Operation timed out"), vec!["#=#=#", "Operation timed out"]);
    }

    #[test]
    fn the_names_cargo_reads_and_the_hash_are_right() {
        assert_eq!(
            project::linker_variable("x86_64-pc-windows-gnullvm"),
            "CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER"
        );
        let folder = crate::test_folder("setup-hash");
        let file = folder.join("abc.txt");
        std::fs::write(&file, b"abc").unwrap();
        // The example of FIPS 180-2.
        assert_eq!(
            sha256_of(&file).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(megabytes(180), "180 MB");
        assert_eq!(megabytes(2015), "2.0 GB");
    }
}
