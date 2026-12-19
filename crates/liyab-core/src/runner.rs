//! Running the compiler and the upload tool, and reading what they say.
//!
//! A build runs beside the application, never in it: the window stays alive, the lines the
//! compiler writes are passed on as they come, and each error arrives as a thing with a
//! line and a column, not as text to be searched. Builds run at a lower priority than the
//! window, so that an old laptop still answers while it compiles.

use crate::project::Project;
use crate::toolchain::Found;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Instant;

/// Makes a command run without a console window of its own, and below the window's
/// priority.
pub fn quiet(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
        command.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
    }
    #[cfg(not(windows))]
    {
        let _ = command;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
    Note,
}

/// One thing the compiler said about the program.
#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub level: Level,
    /// `E0382` and the like, when the compiler gave one.
    pub code: Option<String>,
    pub message: String,
    /// Where, counted from one. Zero when it is not about a place in the sketch.
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
    /// What the compiler wrote under the place.
    pub label: String,
    /// What it suggests.
    pub help: Vec<String>,
    /// The whole message as the compiler prints it.
    pub rendered: String,
    pub in_sketch: bool,
    /// A fallback location is useful in the editor but not proof of a single primary span.
    pub one_primary: bool,
    /// A change the compiler itself proposes to the sketch: `toggle` where `togle` was
    /// written. It can be put in with one press.
    pub fix: Option<Fix>,
}

/// A change the compiler proposes at a place of the sketch: what stands from a line and
/// a column to a line and a column, counted from one, written anew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
    /// What is written there in its place.
    pub put: String,
    /// What the compiler says of it: "there is a method `toggle` with a similar name".
    pub says: String,
}

impl Fix {
    /// The sketch with the change made, and the byte the change ends at. Nothing when
    /// the place is not in the sketch as it stands now: it was changed since.
    pub fn applied(&self, source: &str) -> Option<(String, usize)> {
        let byte_at = |line: usize, column: usize| -> Option<usize> {
            let start: usize = source.split_inclusive('\n').take(line.checked_sub(1)?).map(str::len).sum();
            let text = source[start..].lines().next().unwrap_or("");
            let within = text
                .char_indices()
                .nth(column.checked_sub(1)?)
                .map_or(text.len(), |(byte, _)| byte);
            (line <= source.lines().count().max(1)).then_some(start + within)
        };
        let from = byte_at(self.line, self.column)?;
        let to = byte_at(self.end_line, self.end_column)?;
        if to < from {
            return None;
        }
        Some((
            format!("{}{}{}", &source[..from], self.put, &source[to..]),
            from + self.put.len(),
        ))
    }
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub ok: bool,
    pub seconds: f32,
    /// The finished program, when a build made one.
    pub program: Option<PathBuf>,
    /// How much of the chip's flash it takes.
    pub flash_bytes: Option<u64>,
}

#[derive(Clone, Debug)]
pub enum Event {
    /// A line of progress: "Compiling esp-hal v1.2.3".
    Line(String),
    Diagnostic(Diagnostic),
    Finished(Outcome),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Build,
    Upload,
    /// Any other command whose lines are shown: an installation.
    Other,
}

/// Something that is running beside the application.
pub struct Job {
    pub kind: Kind,
    events: Receiver<Event>,
    pid: u32,
    done: Arc<AtomicBool>,
    started: Instant,
}

impl Job {
    /// What has happened since the last time it was asked.
    pub fn poll(&self) -> Vec<Event> {
        self.events.try_iter().collect()
    }

    /// Waits for the end, and gives everything that happened. For tests and the terminal.
    pub fn wait(&self) -> Vec<Event> {
        let mut all = Vec::new();
        while let Ok(event) = self.events.recv() {
            let last = matches!(event, Event::Finished(_));
            all.push(event);
            if last {
                break;
            }
        }
        all
    }

    pub fn seconds(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    pub fn is_done(&self) -> bool {
        self.done.load(Ordering::Relaxed)
    }

    /// Stops it, with everything it started.
    pub fn stop(&self) {
        if self.is_done() {
            return;
        }
        #[cfg(windows)]
        {
            let mut kill = Command::new("taskkill");
            kill.args(["/PID", &self.pid.to_string(), "/T", "/F"]);
            quiet(&mut kill);
            let _ = kill.output();
        }
        #[cfg(not(windows))]
        {
            let _ = Command::new("kill").arg(self.pid.to_string()).output();
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Reads lines from a pipe, also ones that end in a carriage return, as progress bars do.
pub(crate) fn lines_of(pipe: impl Read, mut each: impl FnMut(String)) {
    let mut reader = BufReader::new(pipe);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        match reader.read_until(b'\n', &mut bytes) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&bytes);
                for part in text.split(['\r', '\n']) {
                    let part = part.trim_end();
                    if !part.is_empty() {
                        each(part.to_string());
                    }
                }
            }
        }
    }
}

fn start(mut command: Command, kind: Kind, program: Option<PathBuf>) -> Result<Job, String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    quiet(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| format!("Could not start {:?}: {error}", command.get_program()))?;
    let pid = child.id();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let (send, events) = channel::<Event>();
    let done = Arc::new(AtomicBool::new(false));
    let started = Instant::now();

    let to_out: Sender<Event> = send.clone();
    let out = std::thread::spawn(move || {
        if let Some(pipe) = stdout {
            lines_of(pipe, |line| {
                let event = match kind {
                    Kind::Build => match read_message(&line) {
                        Message::Diagnostic(diagnostic) => Some(Event::Diagnostic(diagnostic)),
                        Message::Nothing => None,
                        Message::NotJson => Some(Event::Line(line)),
                    },
                    _ => Some(Event::Line(line)),
                };
                if let Some(event) = event {
                    let _ = to_out.send(event);
                }
            });
        }
    });
    let to_err: Sender<Event> = send.clone();
    let err = std::thread::spawn(move || {
        if let Some(pipe) = stderr {
            lines_of(pipe, |line| {
                let _ = to_err.send(Event::Line(line));
            });
        }
    });
    let finished = Arc::clone(&done);
    std::thread::spawn(move || {
        let _ = out.join();
        let _ = err.join();
        let ok = child.wait().map(|status| status.success()).unwrap_or(false);
        finished.store(true, Ordering::Relaxed);
        let program = program.filter(|path| ok && path.is_file());
        let flash_bytes = program.as_deref().and_then(flash_bytes);
        let _ = send.send(Event::Finished(Outcome {
            ok,
            seconds: started.elapsed().as_secs_f32(),
            program,
            flash_bytes,
        }));
    });
    Ok(Job {
        kind,
        events,
        pid,
        done,
        started,
    })
}

/// How many compilers to run at once: half the processors, so the computer stays usable.
pub fn polite_jobs() -> usize {
    std::thread::available_parallelism()
        .map(|count| (count.get() / 2).max(1))
        .unwrap_or(2)
}

/// Builds a project. The events say how it goes.
pub fn build(project: &Project, found: &Found) -> Result<Job, String> {
    // Liyab's own cargo when the project is built with Liyab's own Rust.
    let cargo = project
        .cargo
        .clone()
        .or_else(|| found.cargo.clone())
        .ok_or("Rust is not installed on this computer, so there is nothing to build with.")?;
    let mut command = Command::new(cargo);
    command
        .current_dir(&project.dir)
        .args(["build", "--release", "--message-format=json", "-j"])
        .arg(polite_jobs().to_string())
        .env("CARGO_TARGET_DIR", &project.target_dir)
        .env("RUSTUP_TOOLCHAIN", &project.channel)
        .env("CARGO_TERM_COLOR", "never");
    // What a cargo that started this application may have left behind.
    for leftover in [
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_TARGET",
    ] {
        command.env_remove(leftover);
    }
    if let Some(home) = &project.rustup_home {
        command.env("RUSTUP_HOME", home);
    }
    if let Some(home) = &project.cargo_home {
        command.env("CARGO_HOME", home);
    }
    for (name, value) in &project.env {
        command.env(name, value);
    }
    if !project.path_first.is_empty() {
        let mut dirs = project.path_first.clone();
        if let Some(path) = std::env::var_os("PATH") {
            dirs.extend(std::env::split_paths(&path));
        }
        if let Ok(joined) = std::env::join_paths(dirs) {
            command.env("PATH", joined);
        }
    }
    start(command, Kind::Build, Some(project.elf.clone()))
}

/// Runs any command and passes its lines on.
pub fn run(command: Command, kind: Kind) -> Result<Job, String> {
    start(command, kind, None)
}

/// One line of what cargo wrote, read.
pub enum Message {
    Diagnostic(Diagnostic),
    /// A message of cargo's that is of no interest here.
    Nothing,
    NotJson,
}

/// Reads one line of what cargo writes with `--message-format=json`.
pub fn read_message(line: &str) -> Message {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
        return Message::NotJson;
    };
    if value["reason"] != "compiler-message" {
        return Message::Nothing;
    }
    let message = &value["message"];
    let text = message["message"].as_str().unwrap_or_default();
    // The compiler's own summary lines repeat what was already said.
    if text.starts_with("aborting due to")
        || text.contains("warning emitted")
        || text.contains("warnings emitted")
    {
        return Message::Nothing;
    }
    let level = match message["level"].as_str().unwrap_or_default() {
        "error" | "error: internal compiler error" => Level::Error,
        "warning" => Level::Warning,
        _ => Level::Note,
    };
    let spans = message["spans"].as_array().cloned().unwrap_or_default();
    let primary = spans
        .iter()
        .find(|span| span["is_primary"] == true)
        .or_else(|| spans.first());
    let number = |span: &serde_json::Value, key: &str| span[key].as_u64().unwrap_or(0) as usize;
    let mut help = Vec::new();
    for child in message["children"].as_array().into_iter().flatten() {
        let mut line = child["message"].as_str().unwrap_or_default().to_string();
        let replacement = child["spans"]
            .as_array()
            .into_iter()
            .flatten()
            .find_map(|span| span["suggested_replacement"].as_str())
            .filter(|replacement| !replacement.trim().is_empty());
        if let Some(replacement) = replacement {
            line = format!("{line}: `{}`", replacement.trim());
        }
        if !line.is_empty() {
            help.push(line);
        }
    }
    let file = primary
        .and_then(|span| span["file_name"].as_str())
        .unwrap_or_default()
        .replace('\\', "/");
    // A change the compiler proposes to the sketch itself, when it is sure enough of it
    // to write it out: the first such, in the order it gives them.
    // The compiler may offer to discard a future with `let _ =`.
    // Preserve its full diagnostic, but never present ignoring it as a repair.
    let dropped_future = message["code"]["code"] == "unused_must_use"
        && help.iter().any(|s| s.contains("futures do nothing unless"));
    let mut fix = None;
    for child in message["children"].as_array().into_iter().flatten() {
        for span in child["spans"].as_array().into_iter().flatten() {
            let Some(put) = span["suggested_replacement"].as_str() else {
                continue;
            };
            if dropped_future && put.trim() == "let _ =" {
                continue;
            }
            let sure = matches!(
                span["suggestion_applicability"].as_str(),
                Some("MachineApplicable" | "MaybeIncorrect")
            );
            let in_the_sketch = span["file_name"].as_str().unwrap_or_default().replace('\\', "/") == "src/main.rs";
            if fix.is_none() && sure && in_the_sketch && !put.contains('\n') {
                fix = Some(Fix {
                    line: number(span, "line_start"),
                    column: number(span, "column_start"),
                    end_line: number(span, "line_end"),
                    end_column: number(span, "column_end"),
                    put: put.to_string(),
                    says: child["message"].as_str().unwrap_or_default().to_string(),
                });
            }
        }
    }
    Message::Diagnostic(Diagnostic {
        level,
        code: message["code"]["code"].as_str().map(str::to_string),
        message: text.to_string(),
        line: primary.map(|span| number(span, "line_start")).unwrap_or(0),
        column: primary
            .map(|span| number(span, "column_start"))
            .unwrap_or(0),
        end_line: primary.map(|span| number(span, "line_end")).unwrap_or(0),
        end_column: primary.map(|span| number(span, "column_end")).unwrap_or(0),
        label: primary
            .and_then(|span| span["label"].as_str())
            .unwrap_or_default()
            .to_string(),
        help,
        rendered: message["rendered"]
            .as_str()
            .unwrap_or_default()
            .trim_end()
            .to_string(),
        in_sketch: file == "src/main.rs",
        one_primary: spans.iter().filter(|s| s["is_primary"] == true).count() == 1,
        fix,
    })
}

/// How many bytes of a finished program go into the chip's flash: what its loadable
/// segments hold. Read from the ELF file's own table; 32-bit, little-endian, as every chip
/// here is.
pub fn flash_bytes(elf: &Path) -> Option<u64> {
    let bytes = std::fs::read(elf).ok()?;
    if bytes.len() < 52 || &bytes[..4] != b"\x7fELF" || bytes[4] != 1 || bytes[5] != 1 {
        return None;
    }
    let u16_at = |at: usize| {
        bytes
            .get(at..at + 2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]) as usize)
    };
    let u32_at = |at: usize| {
        bytes
            .get(at..at + 4)
            .map(|four| u32::from_le_bytes([four[0], four[1], four[2], four[3]]) as u64)
    };
    let table = u32_at(0x1C)? as usize;
    let entry_size = u16_at(0x2A)?;
    let entries = u16_at(0x2C)?;
    let mut total = 0;
    for index in 0..entries {
        let at = table + index * entry_size;
        const LOADABLE: u64 = 1;
        if u32_at(at)? == LOADABLE {
            total += u32_at(at + 16)?;
        }
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOVED: &str = r#"{"reason":"compiler-message","package_id":"x","manifest_path":"x","target":{"name":"blink"},"message":{"rendered":"error[E0382]: use of moved value: `led`\n --> src\\main.rs:21:9\n","$message_type":"diagnostic","children":[{"children":[],"code":null,"level":"note","message":"consider changing this parameter type in function `blink` to borrow instead if owning the value isn't necessary","rendered":null,"spans":[]},{"children":[],"code":null,"level":"help","message":"consider borrowing","rendered":null,"spans":[{"suggested_replacement":"&mut led","file_name":"src\\main.rs","line_start":20,"line_end":20,"column_start":11,"column_end":14,"is_primary":true,"label":null}]}],"level":"error","message":"use of moved value: `led`","spans":[{"byte_end":500,"byte_start":497,"column_end":12,"column_start":9,"expansion":null,"file_name":"src\\main.rs","is_primary":true,"label":"value used here after move","line_end":21,"line_start":21,"suggested_replacement":null,"suggestion_applicability":null,"text":[]}],"code":{"code":"E0382","explanation":"..."}}}"#;

    #[test]
    fn an_error_of_the_compiler_becomes_a_place_and_a_sentence() {
        let Message::Diagnostic(found) = read_message(MOVED) else {
            panic!("not read as an error");
        };
        assert_eq!(found.level, Level::Error);
        assert_eq!(found.code.as_deref(), Some("E0382"));
        assert_eq!((found.line, found.column, found.end_column), (21, 9, 12));
        assert_eq!(found.label, "value used here after move");
        assert!(found.in_sketch);
        assert!(found.help.iter().any(|line| line.contains("`&mut led`")));
    }

    /// What the compiler says when `togle` is written where the libraries say `toggle`.
    const MISSPELT: &str = r#"{"reason":"compiler-message","message":{"rendered":"error[E0599]: no method named `togle` found for struct `Light` in the current scope\n","children":[{"children":[],"code":null,"level":"help","message":"there is a method `toggle` with a similar name","rendered":null,"spans":[{"file_name":"src\\main.rs","line_start":3,"line_end":3,"column_start":15,"column_end":20,"is_primary":true,"label":null,"suggested_replacement":"toggle","suggestion_applicability":"MaybeIncorrect"}]}],"level":"error","message":"no method named `togle` found for struct `Light` in the current scope","spans":[{"column_end":20,"column_start":15,"file_name":"src\\main.rs","is_primary":true,"label":"method not found in `Light`","line_end":3,"line_start":3,"suggested_replacement":null,"suggestion_applicability":null}],"code":{"code":"E0599","explanation":"..."}}}"#;

    #[test]
    fn a_change_the_compiler_proposes_can_be_put_in() {
        let Message::Diagnostic(found) = read_message(MISSPELT) else {
            panic!("not read as an error");
        };
        let fix = found.fix.expect("the compiler proposed a word");
        assert_eq!((fix.line, fix.column, fix.end_column), (3, 15, 20));
        assert_eq!(fix.put, "toggle");
        assert!(fix.says.contains("similar name"));
        let sketch = "fn main() {\n    loop {\n    board.led.togle();\n    }\n}\n";
        let (mended, cursor) = fix.applied(sketch).unwrap();
        assert_eq!(mended, sketch.replace("togle", "toggle"));
        assert_eq!(&mended[..cursor], "fn main() {\n    loop {\n    board.led.toggle");
        // A sketch that has fewer lines by now has no such place.
        assert_eq!(fix.applied("fn main() {}\n"), None);
        // What the compiler only talks about, without writing it out, is no change.
        let Message::Diagnostic(moved) = read_message(MOVED) else {
            panic!("not read as an error");
        };
        assert_eq!(moved.fix, None);
    }

    #[test]
    fn what_is_not_about_the_program_is_left_out() {
        assert!(matches!(
            read_message(r#"{"reason":"build-finished","success":true}"#),
            Message::Nothing
        ));
        assert!(matches!(
            read_message("   Compiling esp-hal v1.2.3"),
            Message::NotJson
        ));
        let summary = r#"{"reason":"compiler-message","message":{"level":"error","message":"aborting due to 1 previous error","spans":[],"children":[],"code":null,"rendered":""}}"#;
        assert!(matches!(read_message(summary), Message::Nothing));
    }

    #[test]
    fn a_file_that_is_not_a_program_has_no_size() {
        let path = crate::test_folder("not-a-program").join("file");
        std::fs::write(
            &path,
            b"not a program at all, only some bytes that are long enough to look at",
        )
        .unwrap();
        assert_eq!(flash_bytes(&path), None);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_program_is_as_large_as_what_it_loads() {
        // The smallest thing that is still such a file: a header, and one segment of 12 bytes.
        let mut elf = vec![0u8; 52 + 32];
        elf[..4].copy_from_slice(b"\x7fELF");
        elf[4] = 1;
        elf[5] = 1;
        elf[0x1C..0x20].copy_from_slice(&52u32.to_le_bytes());
        elf[0x2A..0x2C].copy_from_slice(&32u16.to_le_bytes());
        elf[0x2C..0x2E].copy_from_slice(&1u16.to_le_bytes());
        elf[52..56].copy_from_slice(&1u32.to_le_bytes());
        elf[52 + 16..52 + 20].copy_from_slice(&12u32.to_le_bytes());
        let path = crate::test_folder("small-program").join("file");
        std::fs::write(&path, &elf).unwrap();
        assert_eq!(flash_bytes(&path), Some(12));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_command_that_runs_says_its_lines_and_how_it_ended() {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("cmd");
            command.args(["/C", "echo one& echo two"]);
            command
        } else {
            let mut command = Command::new("sh");
            command.args(["-c", "echo one; echo two"]);
            command
        };
        command.env("LIYAB_TEST", "1");
        let job = run(command, Kind::Other).unwrap();
        let events = job.wait();
        let lines: Vec<&str> = events
            .iter()
            .filter_map(|event| match event {
                Event::Line(line) => Some(line.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(lines, ["one", "two"]);
        assert!(matches!(events.last(), Some(Event::Finished(outcome)) if outcome.ok));
        assert!(job.is_done());
    }
}
