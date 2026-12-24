//! Running the compiler and the upload tool, and reading what they say.
//!
//! A build runs beside the application, never in it: the window stays alive, the lines the
//! compiler writes are passed on as they come, and each error arrives as a thing with a
//! line and a column, not as text to be searched. Builds run at a lower priority than the
//! window, so that an old laptop still answers while it compiles.

use crate::data;
use crate::elsewhere::Known;
use crate::explain::Help;
use crate::project::Project;
use crate::slips::{self, Mark, Mend};
use crate::toolchain::Found;
use std::io::{BufRead, BufReader, Read};
use std::ops::Range;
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
    /// A change to the sketch that mends it: `toggle` where `togle` was written. It can be
    /// put in with one press.
    pub fix: Option<Fix>,
    /// What Lia says of it, when she knows more than the number of the error tells: found
    /// while the sketch it is about is at hand.
    pub said: Option<Help>,
}

impl Diagnostic {
    /// Whether Lia says this of a sketch that builds, and the compiler has nothing against it:
    /// `slips::tips`.
    pub fn is_a_tip(&self) -> bool {
        self.level == Level::Warning && self.code.is_none() && self.rendered.starts_with(LIAS_OWN)
    }
}

/// How what Lia says of a sketch that builds begins, where the words of the compiler would stand.
pub(crate) const LIAS_OWN: &str = "Lia: ";

/// Who proposes a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Compiler,
    Lia,
}

/// A change to the sketch that mends an error. When it has several parts, they go in together
/// or not at all: a quotation mark at both ends of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub changes: Vec<Change>,
    /// What is said of it: "there is a method `toggle` with a similar name".
    pub says: String,
    pub by: By,
}

/// One place of the sketch written anew: what stands from a line and a column to a line and a
/// column, counted from one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
    /// What is written there in its place.
    pub put: String,
    /// The whole first line as it was when the sketch was built. An error is still shown while
    /// the sketch is edited, and then its place has moved, or is gone.
    pub stood: Option<String>,
}

/// What a change does to one line of the sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// The line stays as it is, between others that change.
    Stays,
    /// The line below it, as it was before: something in it goes.
    Was,
    /// Some of what is in it is written anew.
    Changes,
    /// It was not there before.
    Comes,
    /// It is taken out.
    Goes,
}

/// One line that a change touches, so that the change can be seen before it is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownLine {
    /// Its number in the sketch as it will be. Of a line that goes or was, its number now.
    pub number: usize,
    pub text: String,
    pub does: Does,
    /// The bytes that are new in a line that changes, and those that go in what it was.
    pub lit: Vec<Range<usize>>,
}

/// A sketch with its changes made.
struct Anew {
    text: String,
    /// What each change left, in the order of the text.
    left: Vec<Left>,
}

/// What a change left in the sketch.
enum Left {
    /// The bytes of the new text it wrote, and the bytes of the old one that stood there.
    /// Where whole lines came between others, nothing stood there.
    Put {
        place: Range<usize>,
        stood: Option<Range<usize>>,
    },
    /// Whole lines went: the number of the first, and how many.
    Nothing { first: usize, count: usize },
}

/// A text by its lines.
struct Lines<'a> {
    lines: Vec<&'a str>,
    begins: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn of(text: &'a str) -> Self {
        let mut begins = vec![0];
        begins.extend(text.match_indices('\n').map(|(at, _)| at + 1));
        let line_from = |begin: &usize| text[*begin..].lines().next().unwrap_or("");
        Self {
            lines: begins.iter().map(line_from).collect(),
            begins,
        }
    }

    /// The number of the line a byte stands in, counted from one.
    fn number(&self, byte: usize) -> usize {
        self.begins.partition_point(|begin| *begin <= byte)
    }

    /// The lines a place touches, without those that hold nothing.
    fn touched(&self, place: &Range<usize>) -> Vec<(usize, &'a str)> {
        (self.number(place.start)..=self.number(place.end))
            .map(|number| (number, self.lines[number - 1]))
            .filter(|(_, line)| !line.trim().is_empty())
            .collect()
    }
}

/// Where a piece of a text stands without the line breaks at its two ends.
fn between_breaks(piece: &str) -> Range<usize> {
    let from = piece.len() - piece.trim_start_matches(['\r', '\n']).len();
    let to = piece.trim_end_matches(['\r', '\n']).len();
    from.min(to)..to
}

/// A line cut into its words, its signs and the spaces between them. Signs that make one
/// together, as in `==`, stay together.
fn pieces(line: &str) -> Vec<Range<usize>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Kind {
        Word,
        Space,
        Sum,
        Alone,
    }
    let kind = |sign: char| match sign {
        '_' => Kind::Word,
        _ if sign.is_alphanumeric() => Kind::Word,
        _ if sign.is_whitespace() => Kind::Space,
        '=' | '<' | '>' | '!' | '&' | '|' | '+' | '-' | '*' | '/' | '%' | ':' => Kind::Sum,
        _ => Kind::Alone,
    };
    let mut pieces: Vec<Range<usize>> = Vec::new();
    let mut last = Kind::Alone;
    for (at, sign) in line.char_indices() {
        let (now, end) = (kind(sign), at + sign.len_utf8());
        match pieces.last_mut() {
            Some(piece) if now == last && now != Kind::Alone => piece.end = end,
            _ => pieces.push(at..end),
        }
        last = now;
    }
    pieces
}

/// What two lines do not have in common, in whole words and signs: what goes of the old one,
/// and what is new in the new one. When there is little that stays, it is all of both.
fn what_differs(old: &str, new: &str) -> [Vec<Range<usize>>; 2] {
    /// More than this in one line, times what is in the other, is not compared piece by piece.
    const MOST: usize = 40_000;
    /// Below this share of letters that stay, the two are no longer read as one line.
    const ENOUGH_STAYS: f32 = 0.4;
    let whole = |line: &str| {
        let from = line.len() - line.trim_start().len();
        let to = line.trim_end().len();
        if from < to {
            vec![from..to]
        } else {
            Vec::new()
        }
    };
    let (olds, news) = (pieces(old), pieces(new));
    let (rows, columns) = (olds.len(), news.len());
    if rows * columns > MOST {
        return [whole(old), whole(new)];
    }
    // The most letters that can stay from each pair of places on: the longest common row of
    // pieces, with a word worth as much as it is long.
    let same = |row: usize, column: usize| old[olds[row].clone()] == new[news[column].clone()];
    let mut stays = vec![0; (rows + 1) * (columns + 1)];
    let at = |row: usize, column: usize| row * (columns + 1) + column;
    for row in (0..rows).rev() {
        for column in (0..columns).rev() {
            let either = stays[at(row + 1, column)].max(stays[at(row, column + 1)]);
            let both = if same(row, column) {
                stays[at(row + 1, column + 1)] + olds[row].len()
            } else {
                0
            };
            stays[at(row, column)] = either.max(both);
        }
    }
    let (mut goes, mut comes) = (vec![true; rows], vec![true; columns]);
    let (mut row, mut column) = (0, 0);
    while row < rows && column < columns {
        if same(row, column) && stays[at(row, column)] == stays[at(row + 1, column + 1)] + olds[row].len() {
            (goes[row], comes[column]) = (false, false);
            (row, column) = (row + 1, column + 1);
        } else if stays[at(row + 1, column)] >= stays[at(row, column + 1)] {
            row += 1;
        } else {
            column += 1;
        }
    }
    let letters = |line: &str| line.chars().filter(|sign| !sign.is_whitespace()).count() as f32;
    // What is left over, with the spaces between two such pieces.
    let parts = |line: &str, pieces: &[Range<usize>], over: &[bool]| {
        let mut parts: Vec<Range<usize>> = Vec::new();
        for (piece, _) in pieces.iter().zip(over).filter(|(_, over)| **over) {
            if line[piece.clone()].trim().is_empty() {
                continue;
            }
            match parts.last_mut() {
                Some(part) if line[part.end..piece.start].trim().is_empty() => part.end = piece.end,
                _ => parts.push(piece.clone()),
            }
        }
        parts
    };
    let (out, in_it) = (parts(old, &olds, &goes), parts(new, &news, &comes));
    let over: f32 = out.iter().map(|part| letters(&old[part.clone()])).sum();
    let all = letters(old);
    if all > 0.0 && (all - over) / all.max(letters(new)) < ENOUGH_STAYS {
        return [whole(old), whole(new)];
    }
    [out, in_it]
}

impl Fix {
    /// The sketch with the change made, and the byte the last part of it ends at. Nothing when
    /// the place is no longer in the sketch as it stands now.
    pub fn applied(&self, source: &str) -> Option<(String, usize)> {
        let anew = self.anew(source)?;
        let last = anew.left.iter().rev().find_map(|left| match left {
            Left::Put { place, .. } => Some(place.end),
            Left::Nothing { .. } => None,
        });
        let behind = last.or_else(|| self.byte_of_first(source))?;
        Some((anew.text, behind))
    }

    /// The lines that change, as they will stand: their numbers in the new text, and what is
    /// in them. A line that only goes is not among them.
    pub fn shown(&self, source: &str) -> Vec<(usize, String)> {
        self.lines(source)
            .into_iter()
            .filter(|line| !matches!(line.does, Does::Was | Does::Goes))
            .map(|line| (line.number, line.text))
            .collect()
    }

    /// Every line the change touches, in the order of the sketch, and what it does to it.
    /// Lines with nothing in them are left out. None at all when the place is no longer in
    /// the sketch.
    pub fn lines(&self, source: &str) -> Vec<ShownLine> {
        let Some(anew) = self.anew(source) else {
            return Vec::new();
        };
        let (old, new) = (Lines::of(source), Lines::of(&anew.text));
        let alike = |one: &str, other: &str| one.trim() == other.trim();
        let line = |does: Does, number: usize, line: &str| ShownLine {
            number,
            text: line.to_string(),
            does,
            lit: Vec::new(),
        };
        let mut shown: Vec<ShownLine> = Vec::new();
        // The last line of the new text that is in the list. Two changes can stand in one line.
        let mut last = 0;
        for left in &anew.left {
            let (place, stood) = match left {
                Left::Put { place, stood } => (place, stood),
                Left::Nothing { first, count } => {
                    let went = (*first..first + count).map(|number| line(Does::Goes, number, old.lines[number - 1]));
                    shown.extend(went.filter(|line| !line.text.trim().is_empty()));
                    continue;
                }
            };
            let before = stood.as_ref().map(|stood| old.touched(stood)).unwrap_or_default();
            let now = new.touched(place);
            // The old lines that are in none of the new ones, for the new ones that are in none
            // of the old: one in the place of the other.
            let mut in_its_place = before
                .iter()
                .filter(|(_, line)| !now.iter().any(|(_, other)| alike(line, other)));
            for (number, text) in &now {
                let stays = before.iter().any(|(_, other)| alike(text, other));
                let was = if stays { None } else { in_its_place.next() };
                if *number <= last {
                    continue;
                }
                last = *number;
                match was {
                    _ if stays => shown.push(line(Does::Stays, *number, text)),
                    None => shown.push(line(Does::Comes, *number, text)),
                    Some((old_number, old_text)) => {
                        let [goes, comes] = what_differs(old_text, text);
                        if !goes.is_empty() {
                            shown.push(ShownLine {
                                lit: goes,
                                ..line(Does::Was, *old_number, old_text)
                            });
                        }
                        shown.push(ShownLine {
                            lit: comes,
                            ..line(Does::Changes, *number, text)
                        });
                    }
                }
            }
            shown.extend(in_its_place.map(|(number, text)| line(Does::Goes, *number, text)));
        }
        shown
    }

    /// What was done, once it is done: "Line 12 is changed. Line 14 is new."
    pub fn done_in_words(&self, source: &str) -> String {
        let lines = self.lines(source);
        let sentence = |does: Does, one: &str, many: &str| {
            let numbers: Vec<usize> = lines
                .iter()
                .filter(|line| line.does == does)
                .map(|line| line.number)
                .collect();
            match numbers.as_slice() {
                [] => None,
                [number] => Some(format!("Line {number} {one}.")),
                [first, second] => Some(format!("Lines {first} and {second} {many}.")),
                [first, .., last] if last - first + 1 == numbers.len() => {
                    Some(format!("Lines {first} to {last} {many}."))
                }
                _ => Some(format!("{} lines {many}.", numbers.len())),
            }
        };
        let said: Vec<String> = [
            sentence(Does::Changes, "is changed", "are changed"),
            sentence(Does::Comes, "is new", "are new"),
            sentence(Does::Goes, "is taken out", "are taken out"),
        ]
        .into_iter()
        .flatten()
        .collect();
        if said.is_empty() {
            "The change is in.".to_string()
        } else {
            said.join(" ")
        }
    }

    fn byte_of_first(&self, source: &str) -> Option<usize> {
        let first = self.placed(source)?.into_iter().next()?;
        byte_at(source, first.line, first.column)
    }

    /// The parts where they stand now, in the order of the text. When the sketch was edited
    /// since the build, the lines they belong to are looked for: all of them moved up or down
    /// by the same number of lines.
    fn placed(&self, source: &str) -> Option<Vec<Change>> {
        let lines: Vec<&str> = source.lines().collect();
        let stands = |by: isize| {
            self.changes.iter().all(|change| match &change.stood {
                None => by == 0,
                Some(stood) => change
                    .line
                    .checked_add_signed(by)
                    .and_then(|line| line.checked_sub(1))
                    .is_some_and(|at| lines.get(at).copied().unwrap_or("") == stood),
            })
        };
        let tells_its_place = |change: &Change| change.stood.as_deref().is_some_and(|line| !line.trim().is_empty());
        let by = if stands(0) {
            0
        } else if self.changes.iter().any(tells_its_place) {
            (1..=lines.len() as isize).flat_map(|far| [far, -far]).find(|by| stands(*by))?
        } else {
            return None;
        };
        let mut placed = self.changes.clone();
        for change in &mut placed {
            change.line = change.line.checked_add_signed(by)?;
            change.end_line = change.end_line.checked_add_signed(by)?;
        }
        placed.sort_by_key(|change| (change.line, change.column, change.end_line, change.end_column));
        Some(placed)
    }

    fn anew(&self, source: &str) -> Option<Anew> {
        let ends = if source.contains("\r\n") { "\r\n" } else { "\n" };
        let mut anew = Anew {
            text: String::with_capacity(source.len() + 64),
            left: Vec::new(),
        };
        let mut done = 0;
        for change in self.placed(source)? {
            let from = byte_at(source, change.line, change.column)?;
            let to = byte_at(source, change.end_line, change.end_column)?;
            if from < done || to < from {
                return None;
            }
            anew.text.push_str(&source[done..from]);
            let start = anew.text.len();
            let put = change.put.replace('\n', ends);
            anew.text.push_str(&put);
            done = to;
            let whole_lines = change.column == 1 && change.end_column == 1 && change.end_line > change.line;
            anew.left.push(if put.is_empty() && whole_lines {
                Left::Nothing {
                    first: change.line,
                    count: change.end_line - change.line,
                }
            } else {
                // The breaks at its two ends belong to the lines before and behind it.
                let written = between_breaks(&put);
                let stood = between_breaks(&source[from..to]);
                // With a break of its own at the beginning or the end of a line, it comes
                // between the lines and takes the place of none.
                let begins = from == 0 || source[..from].ends_with('\n');
                let ends = to == source.len() || source[to..].starts_with(['\r', '\n']);
                let between = from == to && (begins && written.end < put.len() || ends && written.start > 0);
                Left::Put {
                    place: start + written.start..start + written.end,
                    stood: (!between).then(|| from + stood.start..from + stood.end),
                }
            });
        }
        anew.text.push_str(&source[done..]);
        Some(anew)
    }
}

/// The byte a line and a column stand at. Behind the end of a line it is the end of the line.
/// The line behind the last one begins at the end of the text, and there is none after it.
fn byte_at(source: &str, line: usize, column: usize) -> Option<usize> {
    let before = line.checked_sub(1)?;
    let start = if before == 0 {
        0
    } else {
        let mut ends = source.match_indices('\n').map(|(at, _)| at + 1);
        match ends.nth(before - 1) {
            Some(start) => start,
            None if before == source.lines().count() => source.len(),
            None => return None,
        }
    };
    let text = source[start..].lines().next().unwrap_or("");
    let within = text
        .char_indices()
        .nth(column.checked_sub(1)?)
        .map_or(text.len(), |(byte, _)| byte);
    Some(start + within)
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

/// `known` is the sketch that is built, for what is said of its errors.
fn start(mut command: Command, kind: Kind, program: Option<PathBuf>, known: Known) -> Result<Job, String> {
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
                    Kind::Build => match read_message(&line, &known) {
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
    let sketch = std::fs::read_to_string(project.dir.join("src").join("main.rs")).unwrap_or_default();
    let files = data::list(&project.dir.join(data::IN_THE_PROJECT));
    let known = Known::of(&sketch).with_files(files.into_iter().map(|file| file.name).collect());
    start(command, Kind::Build, Some(project.elf.clone()), known)
}

/// Runs any command and passes its lines on.
pub fn run(command: Command, kind: Kind) -> Result<Job, String> {
    start(command, kind, None, Known::default())
}

/// One line of what cargo wrote, read.
pub enum Message {
    Diagnostic(Diagnostic),
    /// A message of cargo's that is of no interest here.
    Nothing,
    NotJson,
}

/// Reads one line of what cargo writes with `--message-format=json`. `known` is the sketch it
/// is about, as it was built.
pub fn read_message(line: &str, known: &Known) -> Message {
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
    let spans: Vec<serde_json::Value> = message["spans"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|span| in_a_data_file(span, known).unwrap_or_else(|| span.clone()))
        .collect();
    let primary = spans
        .iter()
        .find(|span| span["is_primary"] == true)
        .or_else(|| spans.first());
    let children = || message["children"].as_array().into_iter().flatten();
    let mut help = Vec::new();
    for child in children() {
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
    // The compiler may offer to discard a future with `let _ =`.
    // Preserve its full diagnostic, but never present ignoring it as a repair.
    let dropped_future = message["code"]["code"] == "unused_must_use"
        && help.iter().any(|s| s.contains("futures do nothing unless"));
    let ignores_it = |fix: &Fix| fix.changes.iter().any(|change| change.put.trim() == "let _ =");
    let fix = children()
        .filter_map(|child| proposed(child, known))
        .find(|fix| !(dropped_future && ignores_it(fix)));
    let marks: Vec<Mark> = spans
        .iter()
        .filter(|span| in_the_sketch(span))
        .map(|span| Mark {
            line: number_in(span, "line_start"),
            column: number_in(span, "column_start"),
            end_line: number_in(span, "line_end"),
            end_column: number_in(span, "column_end"),
            label: span["label"].as_str().unwrap_or_default().to_string(),
            primary: span["is_primary"] == true,
            source: line_of_span(span, known).unwrap_or_default(),
        })
        .collect();
    let place = |key: &str| primary.map_or(0, |span| number_in(span, key));
    let mut diagnostic = Diagnostic {
        level,
        code: message["code"]["code"].as_str().map(str::to_string),
        message: text.to_string(),
        line: place("line_start"),
        column: place("column_start"),
        end_line: place("line_end"),
        end_column: place("column_end"),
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
        in_sketch: primary.is_some_and(in_the_sketch),
        one_primary: spans.iter().filter(|s| s["is_primary"] == true).count() == 1,
        fix,
        said: None,
    };
    if let Some(found) = slips::found(&diagnostic, &marks, known) {
        diagnostic.said = found.help;
        match found.mend {
            Mend::Own(fix) => diagnostic.fix = Some(fix),
            Mend::Drop => diagnostic.fix = None,
            Mend::Keep => {}
        }
    }
    Message::Diagnostic(diagnostic)
}

fn number_in(span: &serde_json::Value, key: &str) -> usize {
    span[key].as_u64().unwrap_or(0) as usize
}

fn in_the_sketch(span: &serde_json::Value) -> bool {
    span["file_name"].as_str().unwrap_or_default().replace('\\', "/") == "src/main.rs"
}

/// A place in a file of the data folder, as the place in the sketch that takes the file in. The
/// compiler points into a picture that is no text, or at the whole of a page where bytes are
/// wanted. The line that has to change is in the sketch.
fn in_a_data_file(span: &serde_json::Value, known: &Known) -> Option<serde_json::Value> {
    let file = span["file_name"].as_str()?.replace('\\', "/");
    let path = &file[file.find(&format!("../{}/", data::IN_THE_PROJECT))?..];
    let taken = data::places_in(known.text()).into_iter().find(|taken| taken.path == path)?;
    let mut place = span.clone();
    place["file_name"] = "src/main.rs".into();
    place["line_start"] = taken.line.into();
    place["line_end"] = taken.line.into();
    place["column_start"] = taken.from.into();
    place["column_end"] = taken.to.into();
    Some(place)
}

/// The whole first line a place stands in, as it was built.
fn line_of_span(span: &serde_json::Value, known: &Known) -> Option<String> {
    known
        .line(number_in(span, "line_start"))
        .or_else(|| span["text"][0]["text"].as_str())
        .map(str::to_string)
}

/// What a hint of the compiler would change in the sketch, when it is sure enough of it to
/// write it out.
///
/// The parts of one proposal stand behind each other: two quotation marks, one for each end of
/// a text. The parts of a second proposal stand behind those of the first. So a place that
/// comes again means that there is a choice, and that is for the person to make.
fn proposed(child: &serde_json::Value, known: &Known) -> Option<Fix> {
    // What makes the compiler content and the sketch no better: a stop when a sensor is
    // silent, a name nobody would write, a hole that is still to be filled.
    const NEVER: [&str; 6] = ["unwrap()", ".expect(", "r#", "unsafe", "todo!", "/*"];
    let mut changes: Vec<Change> = Vec::new();
    for span in child["spans"].as_array()? {
        let Some(put) = span["suggested_replacement"].as_str() else {
            continue;
        };
        let sure = matches!(
            span["suggestion_applicability"].as_str(),
            Some("MachineApplicable" | "MaybeIncorrect")
        );
        if !sure || !in_the_sketch(span) || NEVER.iter().any(|part| put.contains(part)) {
            return None;
        }
        let change = Change {
            line: number_in(span, "line_start"),
            column: number_in(span, "column_start"),
            end_line: number_in(span, "line_end"),
            end_column: number_in(span, "column_end"),
            put: put.to_string(),
            stood: line_of_span(span, known),
        };
        let same_place = |other: &Change| {
            (other.line, other.column, other.end_line, other.end_column)
                == (change.line, change.column, change.end_line, change.end_column)
        };
        if changes.iter().any(same_place) {
            return None;
        }
        changes.push(change);
    }
    (!changes.is_empty()).then(|| Fix {
        changes,
        says: child["message"].as_str().unwrap_or_default().to_string(),
        by: By::Compiler,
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

    fn read(message: &str, sketch: &str) -> Diagnostic {
        match read_message(message, &Known::of(sketch)) {
            Message::Diagnostic(found) => found,
            _ => panic!("not read as an error"),
        }
    }

    #[test]
    fn an_error_of_the_compiler_becomes_a_place_and_a_sentence() {
        let found = read(MOVED, "");
        assert_eq!(found.level, Level::Error);
        assert_eq!(found.code.as_deref(), Some("E0382"));
        assert_eq!((found.line, found.column, found.end_column), (21, 9, 12));
        assert_eq!(found.label, "value used here after move");
        assert!(found.in_sketch);
        assert!(found.help.iter().any(|line| line.contains("`&mut led`")));
    }

    /// What the compiler says when `togle` is written where the libraries say `toggle`.
    const MISSPELT: &str = r#"{"reason":"compiler-message","message":{"rendered":"error[E0599]: no method named `togle` found for struct `Light` in the current scope\n","children":[{"children":[],"code":null,"level":"help","message":"there is a method `toggle` with a similar name","rendered":null,"spans":[{"file_name":"src\\main.rs","line_start":3,"line_end":3,"column_start":15,"column_end":20,"is_primary":true,"label":null,"suggested_replacement":"toggle","suggestion_applicability":"MaybeIncorrect"}]}],"level":"error","message":"no method named `togle` found for struct `Light` in the current scope","spans":[{"column_end":20,"column_start":15,"file_name":"src\\main.rs","is_primary":true,"label":"method not found in `Light`","line_end":3,"line_start":3,"suggested_replacement":null,"suggestion_applicability":null}],"code":{"code":"E0599","explanation":"..."}}}"#;

    const TOGLE: &str = "fn main() {\n    loop {\n    board.led.togle();\n    }\n}\n";

    #[test]
    fn a_change_the_compiler_proposes_can_be_put_in() {
        let fix = read(MISSPELT, TOGLE).fix.expect("the compiler proposed a word");
        assert_eq!(fix.by, By::Compiler);
        let [change] = fix.changes.as_slice() else {
            panic!("one word, one place");
        };
        assert_eq!((change.line, change.column, change.end_column), (3, 15, 20));
        assert_eq!(change.put, "toggle");
        assert!(fix.says.contains("similar name"));
        let (mended, cursor) = fix.applied(TOGLE).unwrap();
        assert_eq!(mended, TOGLE.replace("togle", "toggle"));
        assert_eq!(&mended[..cursor], "fn main() {\n    loop {\n    board.led.toggle");
        assert_eq!(fix.shown(TOGLE), [(3, "    board.led.toggle();".to_string())]);
        // A sketch that has fewer lines by now has no such place.
        assert_eq!(fix.applied("fn main() {}\n"), None);
        // What the compiler only talks about, without writing it out, is no change.
        assert_eq!(read(MOVED, "").fix, None);
    }

    #[test]
    fn a_change_finds_its_place_in_a_sketch_that_was_edited_since() {
        let fix = read(MISSPELT, TOGLE).fix.expect("the compiler proposed a word");
        let edited = format!("// mine\n\n{TOGLE}");
        let (mended, _) = fix.applied(&edited).expect("two lines further down");
        assert_eq!(mended, edited.replace("togle", "toggle"));
        assert_eq!(fix.shown(&edited), [(5, "    board.led.toggle();".to_string())]);
        // The line itself was changed: it may be mended already.
        let mended = TOGLE.replace("togle", "toggle");
        assert_eq!(fix.applied(&mended), None);
        assert!(fix.shown(&mended).is_empty());
        // Without a sketch the line of the message says how it stood, and here it has none.
        let unknown = read(MISSPELT, "").fix.expect("the compiler proposed a word");
        assert_eq!(unknown.changes[0].stood, None);
        assert!(unknown.applied(TOGLE).is_some());
    }

    /// What the compiler proposes in one hint with these parts, before Lia looks at it.
    fn theirs(parts: &str, sketch: &str) -> Option<Fix> {
        let hint = format!(r#"{{"level":"help","message":"use double quotes","spans":[{parts}]}}"#);
        proposed(&serde_json::from_str(&hint).unwrap(), &Known::of(sketch))
    }

    fn part(from: usize, to: usize, put: &str) -> String {
        format!(
            r#"{{"file_name":"src\\main.rs","line_start":1,"line_end":1,"column_start":{from},"column_end":{to},"is_primary":true,"label":null,"suggested_replacement":"{put}","suggestion_applicability":"MachineApplicable"}}"#
        )
    }

    #[test]
    fn the_parts_of_a_change_go_in_together_and_a_choice_is_left_to_the_person() {
        let sketch = "println!('hello');\n";
        let both = format!("{},{}", part(10, 11, "\\\""), part(16, 17, "\\\""));
        let fix = theirs(&both, sketch).expect("two parts");
        assert_eq!(fix.changes.len(), 2);
        let (mended, cursor) = fix.applied(sketch).unwrap();
        assert_eq!(mended, "println!(\"hello\");\n");
        assert_eq!(cursor, "println!(\"hello\"".len());
        let choice = format!("{},{}", part(1, 3, "a"), part(1, 3, "b"));
        assert_eq!(theirs(&choice, sketch), None);
        // What would stop the chip, or leaves a hole, is not offered.
        for never in ["unwrap().", "unsafe { ", ": /* Type */"] {
            assert_eq!(theirs(&part(1, 1, never), sketch), None);
        }
    }

    #[test]
    fn whole_lines_come_and_go() {
        let change = |line: usize, column: usize, end_line: usize, end_column: usize, put: &str, stood: &str| Change {
            line,
            column,
            end_line,
            end_column,
            put: put.to_string(),
            stood: Some(stood.to_string()),
        };
        let fix = |changes: Vec<Change>| Fix {
            changes,
            says: String::new(),
            by: By::Lia,
        };
        let sketch = "one\ntwo\nthree\n";
        let out = fix(vec![change(2, 1, 3, 1, "", "two")]);
        assert_eq!(out.applied(sketch), Some(("one\nthree\n".to_string(), 4)));
        assert!(out.shown(sketch).is_empty());
        let before = fix(vec![change(3, 1, 3, 1, "  new\n", "three")]);
        assert_eq!(before.applied(sketch), Some(("one\ntwo\n  new\nthree\n".to_string(), 13)));
        assert_eq!(before.shown(sketch), [(3, "  new".to_string())]);
        // The end of the sketch is where it was only as long as nothing was written there.
        let last = fix(vec![change(4, 1, 4, 1, "}\n", "")]);
        assert_eq!(last.applied(sketch), Some(("one\ntwo\nthree\n}\n".to_string(), 15)));
        assert_eq!(last.applied("one\ntwo\nthree\nfour\n"), None);
        // The line ends of the sketch are kept.
        let windows = sketch.replace('\n', "\r\n");
        assert_eq!(before.applied(&windows).unwrap().0, "one\r\ntwo\r\n  new\r\nthree\r\n");
        // Two parts, given in any order, and two that would write over each other.
        let two = fix(vec![change(3, 1, 3, 6, "3", "three"), change(1, 1, 1, 4, "1", "one")]);
        assert_eq!(two.applied(sketch), Some(("1\ntwo\n3\n".to_string(), 7)));
        assert_eq!(two.shown(sketch), [(1, "1".to_string()), (3, "3".to_string())]);
        let over = fix(vec![change(1, 1, 1, 4, "1", "one"), change(1, 2, 1, 3, "x", "one")]);
        assert_eq!(over.applied(sketch), None);
    }

    /// A change of Lia's own: where it begins and ends, what is put there, and the line that
    /// stood there.
    fn by_lia(changes: &[((usize, usize), (usize, usize), &str, &str)]) -> Fix {
        let change = |((line, column), (end_line, end_column), put, stood): &((usize, usize), (usize, usize), &str, &str)| Change {
            line: *line,
            column: *column,
            end_line: *end_line,
            end_column: *end_column,
            put: put.to_string(),
            stood: Some(stood.to_string()),
        };
        Fix {
            changes: changes.iter().map(change).collect(),
            says: String::new(),
            by: By::Lia,
        }
    }

    /// What is seen of a change: the number of each line, what it does, and its text with what
    /// is lit in it between `[` and `]`.
    fn seen(fix: &Fix, sketch: &str) -> Vec<(usize, Does, String)> {
        let marked = |line: &ShownLine| {
            let mut marked = line.text.clone();
            for part in line.lit.iter().rev() {
                marked.insert(part.end, ']');
                marked.insert(part.start, '[');
            }
            marked
        };
        fix.lines(sketch)
            .iter()
            .map(|line| (line.number, line.does, marked(line)))
            .collect()
    }

    fn is_seen(fix: &Fix, sketch: &str, wanted: &[(usize, Does, &str)]) {
        let wanted: Vec<(usize, Does, String)> = wanted
            .iter()
            .map(|(number, does, line)| (*number, *does, line.to_string()))
            .collect();
        assert_eq!(seen(fix, sketch), wanted);
    }

    #[test]
    fn what_differs_between_two_lines_is_lit_in_whole_words() {
        let lit = |old: &str, new: &str| {
            let lines = what_differs(old, new);
            [old, new]
                .iter()
                .zip(lines)
                .map(|(line, parts)| parts.into_iter().map(|part| &line[part]).collect::<Vec<_>>().join("|"))
                .collect::<Vec<String>>()
        };
        assert_eq!(lit("    board.led.togle();", "    board.led.toggle();"), ["togle", "toggle"]);
        assert_eq!(lit("board.led.on()", "board.led.on();"), ["", ";"]);
        assert_eq!(lit("let list = vec![1, 2, 3];", "let list = [1, 2, 3];"), ["vec!", ""]);
        assert_eq!(lit("blink(&mut led, x);", "blink(led, x);"), ["&mut", ""]);
        assert_eq!(lit("println!('hello');", "println!(\"hello\");"), ["'|'", "\"|\""]);
        // Signs that make one together are one.
        assert_eq!(lit("if count = 5 {", "if count == 5 {"), ["=", "=="]);
        assert_eq!(lit("count =- 1;", "count -= 1;"), ["=-", "-="]);
        // Two words beside each other are lit with the space between them.
        assert_eq!(lit("int count = 5;", "let mut count = 5;"), ["int", "let mut"]);
        assert_eq!(lit("let größe = 5;", "let größer = 5;"), ["größe", "größer"]);
        // With hardly anything in common, it is another line.
        let one = "  digitalWrite(LED_BUILTIN, HIGH);";
        assert_eq!(lit(one, "  board.led.on();"), [one.trim(), "board.led.on();"]);
        assert_eq!(lit("", "a"), ["", "a"]);
        let long = "a b ".repeat(200);
        assert_eq!(lit(&long, "a c"), [long.trim(), "a c"]);
    }

    #[test]
    fn a_line_that_changes_is_shown_as_it_was_and_as_it_will_be() {
        let fix = read(MISSPELT, TOGLE).fix.expect("the compiler proposed a word");
        let pair = [
            (3, Does::Was, "    board.led.[togle]();"),
            (3, Does::Changes, "    board.led.[toggle]();"),
        ];
        is_seen(&fix, TOGLE, &pair);
        assert_eq!(fix.done_in_words(TOGLE), "Line 3 is changed.");
        // Where nothing goes, what the line was says nothing more.
        let sketch = "one\nboard.led.on()\n";
        let end = by_lia(&[((2, 15), (2, 15), ";", "board.led.on()")]);
        is_seen(&end, sketch, &[(2, Does::Changes, "board.led.on()[;]")]);
        // Two changes in one line are one line.
        let quotes = "println!('hello');\n";
        let both = by_lia(&[
            ((1, 10), (1, 11), "\"", "println!('hello');"),
            ((1, 16), (1, 17), "\"", "println!('hello');"),
        ]);
        let pair = [
            (1, Does::Was, "println!([']hello[']);"),
            (1, Does::Changes, "println!([\"]hello[\"]);"),
        ];
        is_seen(&both, quotes, &pair);
        assert_eq!(both.done_in_words(quotes), "Line 1 is changed.");
    }

    #[test]
    fn lines_that_come_and_go_are_told_from_those_that_change() {
        let sketch = "one\n    two\nthree\nfour\n";
        let out = by_lia(&[((2, 1), (4, 1), "", "    two")]);
        is_seen(&out, sketch, &[(2, Does::Goes, "    two"), (3, Does::Goes, "three")]);
        assert_eq!(out.done_in_words(sketch), "Lines 2 and 3 are taken out.");
        assert!(out.shown(sketch).is_empty());
        // Before a line, and behind the end of one.
        let before = by_lia(&[((3, 1), (3, 1), "new\n\nnewer\n", "three")]);
        is_seen(&before, sketch, &[(3, Does::Comes, "new"), (5, Does::Comes, "newer")]);
        assert_eq!(before.done_in_words(sketch), "Lines 3 and 5 are new.");
        let behind = by_lia(&[((3, 6), (3, 6), "\nnew", "three")]);
        is_seen(&behind, sketch, &[(4, Does::Comes, "new")]);
        assert_eq!(behind.done_in_words(sketch), "Line 4 is new.");
        // One line becomes three.
        let sketch = "if x board.led.on();\nlast\n";
        let block = by_lia(&[((1, 1), (1, 21), "if x {\n    board.led.on();\n}", "if x board.led.on();")]);
        assert_eq!(block.done_in_words(sketch), "Line 1 is changed. Lines 2 and 3 are new.");
        assert_eq!(block.lines(sketch).len(), 4);
        // Three become one, and it is one of them.
        let sketch = "a = 1;\nb = 2;\nc = 3;\n";
        let one = by_lia(&[((1, 1), (3, 7), "b = 2;", "a = 1;")]);
        let two_go = [
            (1, Does::Stays, "b = 2;"),
            (1, Does::Goes, "a = 1;"),
            (3, Does::Goes, "c = 3;"),
        ];
        is_seen(&one, sketch, &two_go);
        // The line ends of Windows are no part of a line.
        is_seen(&one, &sketch.replace('\n', "\r\n"), &two_go);
        // Nothing is left of a line but its end.
        let blank = by_lia(&[((2, 1), (2, 7), "", "b = 2;")]);
        is_seen(&blank, sketch, &[(2, Does::Goes, "b = 2;")]);
        let many = by_lia(&[((1, 1), (3, 7), "1\n2\n3\n4\n5", "a = 1;")]);
        assert_eq!(many.done_in_words(sketch), "Lines 1 to 3 are changed. Lines 4 and 5 are new.");
        assert_eq!(many.done_in_words("another sketch\n"), "The change is in.");
    }

    #[test]
    fn what_is_not_about_the_program_is_left_out() {
        assert!(matches!(
            read_message(r#"{"reason":"build-finished","success":true}"#, &Known::default()),
            Message::Nothing
        ));
        assert!(matches!(
            read_message("   Compiling esp-hal v1.2.3", &Known::default()),
            Message::NotJson
        ));
        let summary = r#"{"reason":"compiler-message","message":{"level":"error","message":"aborting due to 1 previous error","spans":[],"children":[],"code":null,"rendered":""}}"#;
        assert!(matches!(read_message(summary, &Known::default()), Message::Nothing));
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
