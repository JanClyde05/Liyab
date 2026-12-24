//! Finding and replacing, the small windows that ask for one thing, and what the menus do
//! to the text of the editor.
//!
//! The editor is a text box of the window toolkit, which knows typing, selecting and its
//! own undo. What a menu does to the text is done here, to the same text and with the
//! same undo: the text as it was is kept as a step to go back to, the text is changed,
//! and the text as it is now is kept as the step after. Ctrl+Z then takes back a comment
//! that a menu made exactly as it takes back a letter that was typed.

use crate::app::{App, Origin};
use crate::icons::{self, Icon};
use crate::theme;
use crate::ui_editor::byte_of;
use crate::widgets::{self, Look};
use egui::text::{CCursor, CCursorRange};
use egui::{pos2, vec2, Align2, CursorIcon, Rect, Sense, Stroke, Ui};
use liyab_core::edit;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

/// The name the editor has for the window toolkit.
pub fn editor_id() -> egui::Id {
    egui::Id::new("code")
}

/// What is to be done to the text of the editor. The editor does it when it is next
/// drawn, before it shows the text.
#[derive(Clone, Debug)]
pub enum Edit {
    Undo,
    Redo,
    Cut,
    Copy,
    /// What is selected, or the whole sketch, between two fences that say it is Rust.
    CopyForAForum,
    SelectAll,
    /// The lines that are selected, into comments or back.
    Comment,
    /// The lines that are selected, four spaces in, or out.
    Indent(bool),
    /// A text put in where the cursor is, in place of what is selected.
    Insert(String),
    /// The whole text written anew, with what is selected after, in bytes, and what the
    /// bar at the bottom says about it.
    Put {
        text: String,
        select: (usize, usize),
        say: String,
    },
    /// A place selected, in bytes, and brought into view. `focus` gives the editor the keys.
    Select { from: usize, to: usize, focus: bool },
}

/// Finding a text in the sketch, and writing another in its place.
#[derive(Default)]
pub struct Find {
    pub open: bool,
    /// Whether the line that replaces is shown too.
    pub replacing: bool,
    pub query: String,
    pub with: String,
    pub match_case: bool,
    pub whole_word: bool,
    /// Which of the places is the one that is shown, counted from nought.
    pub at: usize,
    /// Every place the text stands, in bytes.
    pub places: Vec<(usize, usize)>,
    /// The same in letters, with the line each is on: what the editor draws from.
    pub in_letters: Vec<(usize, usize, usize)>,
    stamp: u64,
    /// The box is to be given the keys when it is next drawn.
    focus: bool,
    /// After a place was replaced: the next place to show is the first from this byte on.
    resume: Option<usize>,
}

impl Find {
    /// What a script reads of it: whether it is open, what is looked for, and which of
    /// how many places is shown.
    pub fn says(&self) -> String {
        if !self.open && self.query.is_empty() {
            return "closed".to_string();
        }
        let places = if self.query.is_empty() {
            "nothing is looked for".to_string()
        } else if self.places.is_empty() {
            format!("`{}` is not in the sketch", self.query)
        } else {
            format!("`{}`: {} of {}", self.query, self.at + 1, self.places.len())
        };
        format!(
            "{}; {places}{}{}{}",
            if self.open { "open" } else { "put away" },
            if self.replacing { format!("; replace with `{}`", self.with) } else { String::new() },
            if self.match_case { "; large and small letters told apart" } else { "" },
            if self.whole_word { "; whole words only" } else { "" },
        )
    }
}

/// A small window that asks for one thing.
#[derive(Clone, Debug)]
pub enum Asking {
    /// A line to go to.
    Line { typed: String },
    /// Another name for a name, in every place it stands.
    Rename {
        old: String,
        typed: String,
        places: Vec<(usize, usize)>,
        /// Where: "in the function main", "in this sketch".
        within: String,
        /// The part of the sketch the places were looked for in, in bytes.
        part: (usize, usize),
        /// Every place the word stands, also in comments and strings.
        everywhere: bool,
        /// The place the cursor was on.
        at: usize,
        /// The sketch as it was when the places were found: when it is another, the
        /// places are no longer the places.
        stamp: u64,
    },
    /// The parts of the sketch that have a name, to go to one.
    Symbols { filter: String, chosen: usize },
    About,
    /// Another name for a sketch of the sketchbook.
    SketchName { path: PathBuf, typed: String },
    /// Whether a sketch is to be deleted.
    SketchDelete { path: PathBuf },
    /// A new file beside the sketch: what it is, and its name.
    DataNew { kind: liyab_core::data::Kind, typed: String },
    /// Another name for one of those files.
    DataName { old: String, typed: String },
    /// Whether one of them is to be deleted.
    DataDelete { name: String },
    /// What becomes of changes that are not saved, before something else takes the
    /// editor or Liyab closes.
    Keep { pending: crate::app::Pending },
}

fn stamp_of(text: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// Why a text cannot be the name of a sketch, or nothing when it can.
pub fn not_a_file_name(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some("A sketch has a name of at least one letter.".to_string());
    }
    if let Some(wrong) = name.chars().find(|letter| "\\/:*?\"<>|".contains(*letter) || letter.is_control()) {
        return Some(format!("Windows allows no `{wrong}` in the name of a file."));
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Some("The name of a file cannot end in a dot or a space.".to_string());
    }
    // Every name Windows keeps: `COM3` and `LPT9` as much as `CON`. Until 21 December
    // 2026 only the first two of each were known here, and a sketch about a serial port
    // is easily called `com3`.
    if liyab_core::paths::kept_by_windows(name) {
        let bare = name.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
        return Some(format!("Windows keeps the name {bare} for itself."));
    }
    if name.len() > 80 {
        return Some("That is a long name for a file. Eighty letters are the most.".to_string());
    }
    None
}

/// How long ago a moment was, in the words a person uses, and short: they stand in a narrow
/// list.
pub fn ago(seconds: u64) -> String {
    match seconds {
        0..=59 => "just now".to_string(),
        60..=119 => "a minute ago".to_string(),
        120..=3599 => format!("{} min ago", seconds / 60),
        3600..=7199 => "an hour ago".to_string(),
        7200..=86_399 => format!("{} hours ago", seconds / 3600),
        86_400..=172_799 => "yesterday".to_string(),
        _ => format!("{} days ago", seconds / 86_400),
    }
}

/// A small square button of a bar: a picture or a letter or two, lit while it is on.
fn square(ui: &mut Ui, icon: Option<Icon>, text: &str, on: bool, enabled: bool, hint: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(26.0, 26.0),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if ui.is_rect_visible(rect) {
        let hot = enabled && response.hovered();
        if on {
            ui.painter()
                .rect_filled(rect, theme::radius(6), theme::mix(theme::PANEL_RAISED, theme::EMBER, 0.22));
        } else if hot {
            ui.painter().rect_filled(rect, theme::radius(6), theme::PANEL_HOVER);
        }
        let ink = match (enabled, on || hot) {
            (false, _) => theme::TEXT_FAINT,
            (true, true) => theme::TEXT,
            (true, false) => theme::TEXT_DIM,
        };
        match icon {
            Some(icon) => icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(12.0, 12.0)), icon, ink),
            None => {
                ui.painter()
                    .text(rect.center(), Align2::CENTER_CENTER, text, theme::mono_medium(11.0), ink);
            }
        }
    }
    let response = response.on_hover_text(hint);
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

impl App {
    // ----- what the menus do to the text -----

    /// What is selected in the editor, from a byte of the sketch to a byte. The two are
    /// the same where there is only the cursor.
    pub(crate) fn selection(&self, ctx: &egui::Context) -> (usize, usize) {
        let range = egui::TextEdit::load_state(ctx, editor_id())
            .and_then(|state| state.cursor.char_range())
            .unwrap_or_default();
        let [first, last] = range.sorted();
        (
            byte_of(&self.buffer.text, first.index),
            byte_of(&self.buffer.text, last.index),
        )
    }

    /// Whether a line of a menu that works on the editor can be done now.
    pub(crate) fn editor_can(&self, ctx: &egui::Context, key: &str) -> bool {
        let state = egui::TextEdit::load_state(ctx, editor_id());
        let range = state
            .as_ref()
            .and_then(|state| state.cursor.char_range())
            .unwrap_or_default();
        match key {
            "cut" | "copy" | "format-selection" => range.primary != range.secondary,
            "undo" => state.is_some_and(|state| state.undoer().has_undo(&(range, self.buffer.text.clone()))),
            "redo" => state.is_some_and(|state| state.undoer().has_redo(&(range, self.buffer.text.clone()))),
            _ => true,
        }
    }

    /// Puts a text where Paste finds it. A run worked by a script keeps it to itself: the
    /// clipboard of the computer belongs to whoever sits at it.
    pub(crate) fn to_clipboard(&mut self, ctx: &egui::Context, text: String) {
        if self.scripted {
            self.copied = Some(text);
        } else {
            ctx.copy_text(text);
        }
    }

    /// Paste, from a menu. Windows hands the text over at the next frame, and the editor
    /// takes it as it takes Ctrl+V.
    pub(crate) fn paste(&mut self, ctx: &egui::Context) {
        if self.scripted {
            match self.copied.clone() {
                Some(text) => self.edits.push(Edit::Insert(text)),
                None => self.note("Nothing was cut or copied yet."),
            }
        } else {
            let into = if self.data.open.is_some() { crate::ui_data::data_editor_id() } else { editor_id() };
            ctx.memory_mut(|memory| memory.request_focus(into));
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        }
    }

    /// Puts lines of a program into the sketch, under the line the cursor is on and as
    /// far in as that line stands: a sample of a library, or the lines of an answer. An
    /// empty line takes them itself. Nothing is put in until the cursor has been placed:
    /// where they belong is for the student to say.
    pub(crate) fn put_lines_in(&mut self, lines: &str) {
        let Some((line, _)) = self.workspace.caret else {
            self.note("Click in the sketch first, on the line the new lines should go under. Inside main, for most of them.");
            return;
        };
        let done = liyab_core::slips::put_in::lines_put_in(&self.buffer.text, line, lines);
        let were = |count: usize| if count == 1 { "1 line was".to_string() } else { format!("{count} lines were") };
        let say = match (done.above, done.under) {
            (0, 1) => format!("1 line was put in under line {line}. Ctrl+Z takes it out again."),
            (0, count) => format!("{count} lines were put in under line {line}. Ctrl+Z takes them out again."),
            (count, 0) => format!("{} put in above the loop, where things are made once. Ctrl+Z takes that back.", were(count)),
            (above, under) => {
                let what = if above == 1 { "what is made once".to_string() } else { format!("{above} that make something once") };
                format!("{} put in, {what} above the loop. Ctrl+Z takes them out again.", were(above + under))
            }
        };
        self.edits.push(Edit::Put { text: done.text, select: (done.after, done.after), say });
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Note, now, 1.8);
    }

    /// An answer in Ask that named a line of the sketch, or ran it, belongs to the text
    /// as it was, and is let go when the text changes. What a note or a library says
    /// stays true, and stays: its lines may just have been put into the sketch.
    pub(crate) fn forget_an_answer_about_the_sketch(&mut self) {
        let about_the_sketch = self
            .studio
            .reply
            .as_ref()
            .is_some_and(|reply| reply.line.is_some() || reply.simulate);
        if about_the_sketch {
            self.studio.reply = None;
        }
    }

    /// The text of the editor was changed by something other than typing: what belonged
    /// to the text as it was is let go.
    pub(crate) fn text_was_changed(&mut self) {
        self.forget_an_answer_about_the_sketch();
        self.forget_the_trace();
        self.looking.peek = None;
    }

    /// Does what the menus asked to have done to the text, before the editor shows it.
    pub(crate) fn apply_edits(&mut self, ctx: &egui::Context) {
        if self.edits.is_empty() {
            return;
        }
        let id = editor_id();
        let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        let mut focus = false;
        for wanted in std::mem::take(&mut self.edits) {
            let range = state.cursor.char_range().unwrap_or_default();
            let [first, last] = range.sorted();
            let from = byte_of(&self.buffer.text, first.index);
            let to = byte_of(&self.buffer.text, last.index);
            // A place that was worked out for the text as it was before an edit in the
            // same list of edits may be no place of the text as it is now.
            let letters = |text: &str, byte: usize| text[..edit::settled(text, byte)].chars().count();
            // The text as it is to be, what is selected in it, and what the bar says.
            let put: (String, (usize, usize), Option<String>) = match wanted {
                Edit::Undo | Edit::Redo => {
                    let back = matches!(wanted, Edit::Undo);
                    let mut undoer = state.undoer();
                    let now = (range, self.buffer.text.clone());
                    let step = if back {
                        undoer.undo(&now).cloned()
                    } else {
                        undoer.redo(&now).cloned()
                    };
                    state.set_undoer(undoer);
                    match step {
                        Some((range, text)) => {
                            let lines_before = self.buffer.text.lines().count();
                            self.buffer.text = text;
                            state.cursor.set_char_range(Some(range));
                            self.text_was_changed();
                            if self.buffer.text.lines().count() != lines_before {
                                self.studio.debug.stops.clear();
                            }
                            self.reveal = Some(range.primary.index);
                            focus = true;
                        }
                        None => self.note(if back {
                            "There is nothing to take back."
                        } else {
                            "There is nothing to put back."
                        }),
                    }
                    continue;
                }
                Edit::SelectAll => {
                    let all = self.buffer.text.chars().count();
                    state
                        .cursor
                        .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(all))));
                    focus = true;
                    continue;
                }
                Edit::Select { from, to, focus: wants } => {
                    let (a, b) = (letters(&self.buffer.text, from), letters(&self.buffer.text, to));
                    state
                        .cursor
                        .set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
                    self.reveal = Some(a);
                    focus |= wants;
                    continue;
                }
                Edit::Copy | Edit::Cut => {
                    if from == to {
                        self.note("Nothing is selected. Drag over some text first, or hold Shift and use the arrows.");
                        continue;
                    }
                    let chosen = self.buffer.text[from..to].to_string();
                    let lines = chosen.lines().count().max(1);
                    self.to_clipboard(ctx, chosen);
                    if matches!(wanted, Edit::Copy) {
                        self.note(if lines == 1 {
                            "Copied. Ctrl+V puts it in where the cursor is.".to_string()
                        } else {
                            format!("Copied {lines} lines. Ctrl+V puts them in where the cursor is.")
                        });
                        focus = true;
                        continue;
                    }
                    (
                        format!("{}{}", &self.buffer.text[..from], &self.buffer.text[to..]),
                        (from, from),
                        None,
                    )
                }
                Edit::CopyForAForum => {
                    let all = from == to;
                    let chosen = if all { &self.buffer.text } else { &self.buffer.text[from..to] };
                    let fenced = edit::as_markdown(chosen);
                    self.to_clipboard(ctx, fenced);
                    self.note(if all {
                        "The whole sketch is copied between two fences that say it is Rust. Paste it into a forum, a chat or a README."
                    } else {
                        "What is selected is copied between two fences that say it is Rust. Paste it into a forum, a chat or a README."
                    });
                    let now = self.now();
                    self.studio.fidget(liyab_mascot::Pose::Paper, now, 1.8);
                    focus = true;
                    continue;
                }
                Edit::Insert(text) => {
                    let after = from + text.len();
                    (
                        format!("{}{}{}", &self.buffer.text[..from], text, &self.buffer.text[to..]),
                        (after, after),
                        None,
                    )
                }
                Edit::Comment => {
                    let change = edit::toggle_comment(&self.buffer.text, from, to);
                    let say = format!(
                        "{} made {}. Ctrl+/ again takes it back.",
                        if change.count == 1 { "1 line was".to_string() } else { format!("{} lines were", change.count) },
                        change.what
                    );
                    // A line that is switched off does not speak: a finger to her lips.
                    let now = self.now();
                    let pose = if change.what == "into a comment" {
                        liyab_mascot::Pose::Hush
                    } else {
                        liyab_mascot::Pose::Yes
                    };
                    self.studio.fidget(pose, now, 1.4);
                    (change.text, (change.from, change.to), Some(say))
                }
                Edit::Indent(more) => {
                    let change = edit::indent(&self.buffer.text, from, to, more);
                    if change.count == 0 {
                        self.note("Those lines stand at the edge already.");
                        continue;
                    }
                    (change.text, (change.from, change.to), None)
                }
                Edit::Put { text, select, say } => (text, select, Some(say)),
            };
            let (text, select, say) = put;
            let after = CCursorRange::two(
                CCursor::new(letters(&text, select.0)),
                CCursor::new(letters(&text, select.1)),
            );
            if text != self.buffer.text {
                let mut undoer = state.undoer();
                undoer.add_undo(&(range, self.buffer.text.clone()));
                let lines_before = self.buffer.text.lines().count();
                self.buffer.text = text;
                undoer.add_undo(&(after, self.buffer.text.clone()));
                state.set_undoer(undoer);
                self.text_was_changed();
                if self.buffer.text.lines().count() != lines_before {
                    // The lines moved: a mark on a line would now stand on another.
                    self.studio.debug.stops.clear();
                }
            }
            state.cursor.set_char_range(Some(after));
            self.reveal = Some(after.primary.index);
            if let Some(say) = say.filter(|say| !say.is_empty()) {
                self.note(say);
            }
            focus = true;
        }
        state.store(ctx, id);
        if focus {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
    }

    // ----- tidying with rustfmt -----

    /// Has rustfmt tidy the sketch, or only the lines that are selected. It works beside
    /// the window: what it made is put in when it is done (`tidying_tick`).
    pub(crate) fn format(&mut self, ctx: &egui::Context, selection_only: bool) {
        if self.tidying.is_some() {
            return;
        }
        let Some(tool) = self.found.tool("rustfmt") else {
            self.note("rustfmt was not found on this computer. It comes with Rust: `rustup component add rustfmt` gets it.");
            return;
        };
        let (from, to) = self.selection(ctx);
        let lines = selection_only.then(|| edit::lines_touched(&self.buffer.text, from, to));
        let program = tool.path.clone();
        let source = self.buffer.text.clone();
        let channel = self.found.toolchain("stable").map(|_| "stable".to_string());
        let (send, receiver) = std::sync::mpsc::channel();
        let sent = source.clone();
        std::thread::spawn(move || {
            let _ = send.send(edit::tidy(&program, &source, channel.as_deref()));
        });
        self.tidying = Some(Tidying {
            receiver,
            sent,
            lines,
            cursor: from,
            since: self.now(),
        });
        self.note("rustfmt is tidying the sketch.");
    }

    /// Takes what rustfmt made, when it is done, and puts it in the editor.
    pub(crate) fn tidying_tick(&mut self, ctx: &egui::Context) {
        let Some(tidying) = &self.tidying else {
            return;
        };
        let made = match tidying.receiver.try_recv() {
            Ok(made) => made,
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                if self.now() - tidying.since > 20.0 {
                    self.tidying = None;
                    self.note("rustfmt did not answer in twenty seconds. The sketch is as it was.");
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(40));
                }
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.tidying = None;
                self.note("rustfmt stopped without an answer. The sketch is as it was.");
                return;
            }
        };
        let Some(tidying) = self.tidying.take() else {
            return;
        };
        let now = self.now();
        let tidied = match made {
            Ok(tidied) => tidied,
            Err(why) => {
                self.warn(why);
                self.studio.fidget(liyab_mascot::Pose::Concern, now, 1.8);
                return;
            }
        };
        if self.buffer.text != tidying.sent {
            self.note("The sketch was changed while rustfmt worked, so nothing was written over. Ctrl+T tidies it as it is now.");
            return;
        }
        let old = &tidying.sent;
        let (text, changed, what) = match tidying.lines {
            Some((first, last)) => {
                let (text, changed) = edit::tidied_within(old, &tidied, first, last);
                let what = if first == last { format!("Line {first}") } else { format!("Lines {first} to {last}") };
                (text, changed, what)
            }
            None => {
                let changed = edit::tidied_within(old, &tidied, 1, usize::MAX).1;
                (tidied, changed, "The sketch".to_string())
            }
        };
        if text == *old {
            self.note(match tidying.lines {
                Some((first, last)) if first == last => format!("Line {first} is written the way rustfmt writes it already."),
                Some((first, last)) => format!("Lines {first} to {last} are written the way rustfmt writes them already."),
                None => "The sketch is written the way rustfmt writes it already. Nothing was changed.".to_string(),
            });
            self.studio.fidget(liyab_mascot::Pose::Thumb, now, 1.6);
            return;
        }
        // The cursor stays on its line, as far along it as the line still goes.
        let line = edit::line_of(old, tidying.cursor);
        let column = tidying.cursor - edit::line_start(old, line);
        let start = edit::line_start(&text, line);
        let length = text[start..].lines().next().map_or(0, str::len);
        let mut cursor = start + column.min(length);
        while !text.is_char_boundary(cursor) {
            cursor -= 1;
        }
        let say = format!(
            "{what} was tidied by rustfmt: {} written anew. Ctrl+Z takes it back.",
            if changed == 1 { "1 line was".to_string() } else { format!("{changed} lines were") }
        );
        self.edits.push(Edit::Put {
            text,
            select: (cursor, cursor),
            say,
        });
        // A spanner held up: tidied.
        self.studio.fidget(liyab_mascot::Pose::Wrench, now, 2.0);
    }

    // ----- finding and replacing -----

    /// Looks the text up again when the sketch, the text or how it is looked for changed.
    pub(crate) fn find_refresh(&mut self) {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.buffer.text.hash(&mut hasher);
        self.find.query.hash(&mut hasher);
        (self.find.match_case, self.find.whole_word).hash(&mut hasher);
        let stamp = hasher.finish();
        if stamp == self.find.stamp {
            return;
        }
        self.find.stamp = stamp;
        let text = &self.buffer.text;
        self.find.places = edit::find_all(text, &self.find.query, self.find.match_case, self.find.whole_word);
        // The same places in letters, with their lines, counted in one walk of the text.
        let mut in_letters = Vec::with_capacity(self.find.places.len());
        let (mut byte, mut letter, mut line) = (0, 0, 1);
        for (from, to) in &self.find.places {
            let before = &text[byte..*from];
            letter += before.chars().count();
            line += before.bytes().filter(|byte| *byte == b'\n').count();
            let long = text[*from..*to].chars().count();
            in_letters.push((letter, letter + long, line));
            line += text[*from..*to].bytes().filter(|byte| *byte == b'\n').count();
            letter += long;
            byte = *to;
        }
        self.find.in_letters = in_letters;
        if let Some(byte) = self.find.resume.take() {
            self.find.at = self.find.places.iter().position(|(from, _)| *from >= byte).unwrap_or(0);
        }
        if self.find.at >= self.find.places.len() {
            self.find.at = 0;
        }
    }

    /// Opens the bar that finds, with the line that replaces or without. What is selected
    /// on one line is what is looked for.
    pub(crate) fn open_find(&mut self, ctx: &egui::Context, replacing: bool) {
        let (from, to) = self.selection(ctx);
        let chosen = &self.buffer.text[from..to];
        if !chosen.is_empty() && !chosen.contains('\n') && chosen.len() <= 80 {
            self.find.query = chosen.to_string();
        }
        // The line that replaces stays while the bar stays: a bar that was put away
        // comes back as the one that was asked for.
        let was_open = self.find.open;
        self.find.open = true;
        self.find.replacing = replacing || (self.find.replacing && was_open);
        self.find.focus = true;
        self.find_refresh();
        // The first place from the cursor on is the one that is shown.
        self.find.at = self.find.places.iter().position(|(start, _)| *start >= from).unwrap_or(0);
        if !self.find.places.is_empty() {
            let (start, end) = self.find.places[self.find.at];
            self.edits.push(Edit::Select { from: start, to: end, focus: false });
        }
        // A glass held to her eye.
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Magnify, now, 1.6);
    }

    pub(crate) fn close_find(&mut self, ctx: &egui::Context) {
        self.find.open = false;
        ctx.memory_mut(|memory| memory.request_focus(editor_id()));
    }

    /// On to the next place the text stands, or back to the one before.
    pub(crate) fn find_step(&mut self, by: i32) {
        if self.find.query.is_empty() {
            self.note("Nothing is being looked for yet. Ctrl+F asks for a text to find.");
            return;
        }
        self.find_refresh();
        let count = self.find.places.len();
        if count == 0 {
            self.note(format!("`{}` is not in the sketch.", self.find.query));
            return;
        }
        self.find.at = (self.find.at as i64 + i64::from(by)).rem_euclid(count as i64) as usize;
        let (from, to) = self.find.places[self.find.at];
        self.edits.push(Edit::Select { from, to, focus: !self.find.open });
        self.note(format!(
            "`{}`: place {} of {count}, on line {}.",
            self.find.query,
            self.find.at + 1,
            edit::line_of(&self.buffer.text, from)
        ));
    }

    /// Looks for what is selected, or for the word the cursor is on.
    pub(crate) fn find_what_is_selected(&mut self, ctx: &egui::Context) {
        let (from, to) = self.selection(ctx);
        let (from, to) = if from == to {
            match liyab_core::peek::word_at(&self.buffer.text, from) {
                Some(word) => word,
                None => {
                    self.note("Select some text, or put the cursor on a word, and it is looked for.");
                    return;
                }
            }
        } else {
            (from, to)
        };
        let chosen = &self.buffer.text[from..to];
        if chosen.contains('\n') {
            self.note("What is looked for has to be on one line.");
            return;
        }
        self.find.query = chosen.to_string();
        self.find.open = true;
        self.find_refresh();
        self.find.at = self.find.places.iter().position(|(start, _)| *start >= from).unwrap_or(0);
        let count = self.find.places.len();
        self.note(format!(
            "`{}` stands in {}. F3 goes to the next.",
            self.find.query,
            if count == 1 { "1 place".to_string() } else { format!("{count} places") }
        ));
    }

    /// Writes the other text in the place that is shown, and goes on to the next.
    pub(crate) fn replace_one(&mut self) {
        self.find_refresh();
        let count = self.find.places.len();
        if count == 0 {
            self.note(format!("`{}` is not in the sketch, so there is nothing to replace.", self.find.query));
            return;
        }
        let (from, to) = self.find.places[self.find.at];
        let text = edit::replace_all(&self.buffer.text, &[(from, to)], &self.find.with);
        let after = from + self.find.with.len();
        self.find.resume = Some(after);
        self.edits.push(Edit::Put {
            text,
            select: (after, after),
            say: format!(
                "Replaced one `{}` with `{}`. {} left.",
                self.find.query,
                self.find.with,
                count - 1
            ),
        });
    }

    /// Writes the other text in every place at once.
    pub(crate) fn replace_everywhere(&mut self) {
        self.find_refresh();
        let count = self.find.places.len();
        if count == 0 {
            self.note(format!("`{}` is not in the sketch, so there is nothing to replace.", self.find.query));
            return;
        }
        let text = edit::replace_all(&self.buffer.text, &self.find.places, &self.find.with);
        let (from, _) = self.find.places[0];
        self.edits.push(Edit::Put {
            text,
            select: (from, from),
            say: format!(
                "Replaced `{}` with `{}` in {}. Ctrl+Z takes it all back at once.",
                self.find.query,
                self.find.with,
                if count == 1 { "1 place".to_string() } else { format!("{count} places") }
            ),
        });
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Thumb, now, 1.6);
    }

    /// The bar that finds and replaces, over the top right corner of the editor.
    pub(crate) fn find_bar(&mut self, ui: &mut Ui, area: Rect) {
        if !self.find.open {
            return;
        }
        let ctx = ui.ctx().clone();
        let width = (area.width() - 34.0).clamp(236.0, 468.0);
        let narrow = width < 330.0;
        let rows = if self.find.replacing { 2.0 } else { 1.0 };
        let rect = Rect::from_min_size(
            pos2(area.right() - width - 18.0, area.top() + 6.0),
            vec2(width, 10.0 + rows * 30.0),
        );
        self.places.insert("find", rect);
        let painter = ui.painter();
        painter.rect_filled(rect.translate(vec2(0.0, 3.0)).expand(1.0), theme::radius(11), egui::Color32::from_black_alpha(70));
        painter.rect_filled(rect, theme::radius(10), theme::PANEL_RAISED);
        painter.rect_stroke(rect, theme::radius(10), Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
        // Nothing under the bar is pressed through it.
        ui.interact(rect, egui::Id::new("find-ground"), Sense::click());
        let inner = rect.shrink2(vec2(6.0, 5.0));
        let count = self.find.places.len();
        let fixed = 26.0 + 5.0 * 4.0 + 26.0 * 3.0 + if narrow { 44.0 } else { 62.0 + 2.0 * 30.0 };
        let field_width = (inner.width() - fixed).max(60.0);
        let mut close = false;
        let mut step: Option<i32> = None;
        let mut replace: Option<bool> = None;
        let mut first = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_size(inner.min, vec2(inner.width(), 28.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        first.spacing_mut().item_spacing.x = 4.0;
        let fold = square(
            &mut first,
            Some(if self.find.replacing { Icon::ChevronDown } else { Icon::ChevronRight }),
            "",
            false,
            true,
            "Show or hide the line that replaces. Ctrl+H",
        );
        if fold.clicked() {
            self.find.replacing = !self.find.replacing;
        }
        let field_id = egui::Id::new("find-field");
        let field = first.add(
            egui::TextEdit::singleline(&mut self.find.query)
                .id(field_id)
                .hint_text("Find")
                .font(theme::mono(12.0))
                .desired_width(field_width - 12.0)
                .margin(egui::Margin::symmetric(6, 4)),
        );
        if std::mem::take(&mut self.find.focus) {
            field.request_focus();
        }
        let enter = ctx.input(|input| input.key_pressed(egui::Key::Enter));
        let shift = ctx.input(|input| input.modifiers.shift);
        if field.changed() {
            let (from, _) = self.selection(&ctx);
            self.find_refresh();
            self.find.at = self.find.places.iter().position(|(start, _)| *start >= from).unwrap_or(0);
            if let Some((start, end)) = self.find.places.get(self.find.at).copied() {
                self.edits.push(Edit::Select { from: start, to: end, focus: false });
            }
        }
        if field.lost_focus() && enter {
            step = Some(if shift { -1 } else { 1 });
            field.request_focus();
        }
        // How many places there are, and which of them is shown.
        let said = if self.find.query.is_empty() {
            String::new()
        } else if count == 0 {
            "none".to_string()
        } else {
            format!("{} of {count}", self.find.at + 1)
        };
        let (cell, _) = first.allocate_exact_size(vec2(if narrow { 44.0 } else { 62.0 }, 26.0), Sense::hover());
        first.painter().text(
            cell.center(),
            Align2::CENTER_CENTER,
            said,
            theme::body(11.5),
            if count == 0 && !self.find.query.is_empty() { theme::AMBER } else { theme::TEXT_DIM },
        );
        if !narrow {
            if square(&mut first, None, "Aa", self.find.match_case, true, "Tell large and small letters apart").clicked() {
                self.find.match_case = !self.find.match_case;
            }
            if square(&mut first, None, "ab", self.find.whole_word, true, "Whole words only: led is then not found in misled").clicked() {
                self.find.whole_word = !self.find.whole_word;
            }
        }
        if square(&mut first, Some(Icon::ChevronUp), "", false, count > 0, "The place before. Shift+F3").clicked() {
            step = Some(-1);
        }
        if square(&mut first, Some(Icon::ChevronDown), "", false, count > 0, "The next place. F3, or Enter").clicked() {
            step = Some(1);
        }
        if square(&mut first, Some(Icon::Cross), "", false, true, "Put the bar away. Esc").clicked() {
            close = true;
        }
        if self.find.replacing {
            let mut second = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_size(inner.min + vec2(0.0, 30.0), vec2(inner.width(), 28.0)))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            second.spacing_mut().item_spacing.x = 4.0;
            second.add_space(30.0);
            let with = second.add(
                egui::TextEdit::singleline(&mut self.find.with)
                    .id(egui::Id::new("replace-field"))
                    .hint_text("Replace with")
                    .font(theme::mono(12.0))
                    .desired_width(field_width - 12.0)
                    .margin(egui::Margin::symmetric(6, 4)),
            );
            if with.lost_focus() && enter {
                replace = Some(false);
                with.request_focus();
            }
            if widgets::button(&mut second, None, "Replace", Look::Quiet, count > 0)
                .on_hover_text("Writes it in the place that is shown, and goes on to the next. Enter in this box does the same.")
                .clicked()
            {
                replace = Some(false);
            }
            if widgets::button(&mut second, None, "All", Look::Quiet, count > 0)
                .on_hover_text("Writes it in every place at once. Ctrl+Z takes it all back.")
                .clicked()
            {
                replace = Some(true);
            }
        }
        if let Some(by) = step {
            self.find_step(by);
        }
        match replace {
            Some(true) => self.replace_everywhere(),
            Some(false) => self.replace_one(),
            None => {}
        }
        if close {
            self.close_find(&ctx);
        }
    }

    // ----- the small windows that ask for one thing -----

    /// Shows a small window that asks for one thing, in the place of any that was there.
    pub(crate) fn ask(&mut self, asking: Asking) {
        self.menus.close();
        self.close_menus_soon = true;
        self.asking = Some(asking);
        self.asking_focus = true;
    }

    /// Opens the window that asks for another name for the name at a byte of the sketch.
    /// With `everywhere` it is the word that is changed, wherever it stands, and not the
    /// name: what comments say and what strings hold is changed too.
    pub(crate) fn begin_rename(&mut self, byte: usize, everywhere: bool) {
        use liyab_core::peek;
        let text = &self.buffer.text;
        let Some((from, to)) = peek::word_at(text, byte) else {
            self.note("Put the cursor on a name first.");
            return;
        };
        let old = text[from..to].to_string();
        let whole = (0, text.len());
        let (part, within) = if everywhere {
            (whole, "in this sketch, comments and strings too".to_string())
        } else {
            if let Some(why) = edit::not_a_name(&old).filter(|_| old.chars().next().is_some_and(|first| !first.is_ascii_digit())) {
                self.note(format!("{why} It cannot be given another name."));
                return;
            }
            if old.chars().next().is_some_and(|first| first.is_ascii_digit()) {
                self.note(format!("{old} is a number, not a name."));
                return;
            }
            let index = self.take_index();
            let found = peek::find(&index, peek::SKETCH, from);
            self.keep_index(index);
            let definitions = found.map(|found| found.definitions).unwrap_or_default();
            if !definitions.is_empty() && definitions.iter().all(|definition| !definition.in_the_sketch()) {
                self.note(format!(
                    "{old} is written in the Liyab libraries, not in your sketch, and has that name for everybody. Change all occurrences changes the word in this sketch all the same."
                ));
                return;
            }
            let text = &self.buffer.text;
            let before = text[..from].trim_end();
            let after = &text[to..];
            let from_elsewhere = definitions.is_empty()
                && (old.chars().next().is_some_and(char::is_uppercase)
                    || before.ends_with("::")
                    || before.ends_with('.')
                    || after.starts_with("::")
                    || after.starts_with('!'));
            if from_elsewhere {
                self.note(format!(
                    "{old} is not a name made in this sketch: it comes from Rust or from a crate, and has that name there."
                ));
                return;
            }
            let local = definitions.iter().all(|definition| definition.kind == peek::Kind::Variable);
            match edit::enclosing_fn(text, from).filter(|_| local) {
                Some((begin, end, name)) => ((begin, end), format!("in the function {name}")),
                None => (whole, "in this sketch".to_string()),
            }
        };
        let text = &self.buffer.text;
        let places = edit::occurrences(text, &old, part, everywhere);
        if places.is_empty() {
            self.note(format!("{old} is only spoken of here: it is no name in the code. Change all occurrences changes the word itself."));
            return;
        }
        let stamp = stamp_of(text);
        self.ask(Asking::Rename {
            typed: old.clone(),
            old,
            places,
            within,
            part,
            everywhere,
            at: from,
            stamp,
        });
    }

    /// What the small window says, for a script to hold it to.
    pub(crate) fn asking_says(&self) -> String {
        match &self.asking {
            None => "closed".to_string(),
            Some(Asking::Line { typed }) => format!(
                "Go to line: `{typed}`; the sketch has {} lines{}",
                self.buffer.text.lines().count(),
                self.line_problem(typed).map(|why| format!("; {why}")).unwrap_or_default()
            ),
            Some(Asking::Rename { old, typed, places, within, part, everywhere, .. }) => format!(
                "{} {old}: `{typed}`; {} {within}{}",
                if *everywhere { "Change every" } else { "Rename" },
                if places.len() == 1 { "1 place".to_string() } else { format!("{} places", places.len()) },
                self.rename_problem(old, typed, *part, *everywhere)
                    .map(|why| format!("; {why}"))
                    .unwrap_or_default()
            ),
            Some(Asking::Symbols { filter, chosen }) => {
                let found = self.symbols_shown(filter);
                format!(
                    "Go to a part of the sketch: `{filter}`; {}",
                    found
                        .iter()
                        .enumerate()
                        .map(|(index, symbol)| format!(
                            "{}{} {} (line {})",
                            if index == *chosen { "> " } else { "" },
                            symbol.kind,
                            symbol.name,
                            symbol.line
                        ))
                        .collect::<Vec<_>>()
                        .join("; ")
                )
            }
            Some(Asking::About) => format!(
                "About: {} {}; Created by Jan Clyde T. Talosig",
                liyab_core::announced(),
                env!("CARGO_PKG_VERSION")
            ),
            Some(Asking::SketchName { path, typed }) => format!(
                "Rename the sketch {}: `{typed}`{}",
                sketch_name(path),
                self.sketch_name_problem(path, typed).map(|why| format!("; {why}")).unwrap_or_default()
            ),
            Some(Asking::SketchDelete { path }) => format!("Delete the sketch {}?", sketch_name(path)),
            Some(Asking::DataNew { kind, typed }) => format!(
                "New data file: {}, `{typed}`{}",
                kind.title(),
                self.data_name_problem(typed, *kind, None).map(|why| format!("; {why}")).unwrap_or_default()
            ),
            Some(Asking::DataName { old, typed }) => format!(
                "Rename the file {old}: `{typed}`{}",
                self.data_name_problem(typed, liyab_core::data::Kind::of(old), Some(old))
                    .map(|why| format!("; {why}"))
                    .unwrap_or_default()
            ),
            Some(Asking::DataDelete { name }) => format!("Delete the file {name}?"),
            Some(Asking::Keep { pending }) => format!(
                "Save your changes? {} {}",
                self.what_was_changed(),
                pending.words()
            ),
        }
    }

    /// What was changed and is not saved, in a sentence for the window that asks.
    fn what_was_changed(&self) -> String {
        match &self.buffer.origin {
            Origin::Sketch(_) => format!("{}.rs was changed since it was last saved.", self.buffer.name),
            _ => format!(
                "You changed the example {}. Saved, it becomes a sketch of your own, kept in your sketchbook.",
                self.buffer.name
            ),
        }
    }

    /// Why the line that was typed cannot be gone to, or nothing when it can.
    fn line_problem(&self, typed: &str) -> Option<String> {
        let typed = typed.trim();
        if typed.is_empty() {
            return None;
        }
        let lines = self.buffer.text.lines().count().max(1);
        match typed.parse::<usize>() {
            Ok(line) if (1..=lines).contains(&line) => None,
            Ok(line) => Some(format!("There is no line {line}: the sketch has {lines}.")),
            Err(_) => Some("A line is a whole number, such as 12.".to_string()),
        }
    }

    /// Why a name cannot be changed into what was typed, or nothing when it can.
    fn rename_problem(&self, old: &str, typed: &str, part: (usize, usize), everywhere: bool) -> Option<String> {
        if typed == old {
            return Some("That is the name it has.".to_string());
        }
        if everywhere {
            if typed.is_empty() {
                return Some("Type what the word becomes.".to_string());
            }
            return typed
                .contains('\n')
                .then(|| "A word has no line break in it.".to_string());
        }
        if let Some(why) = edit::not_a_name(typed) {
            return Some(why);
        }
        (!edit::occurrences(&self.buffer.text, typed, part, false).is_empty()).then(|| {
            format!("{typed} is a name here already. The two would become one, and the sketch would do something else.")
        })
    }

    /// Why a sketch cannot have the name that was typed, or nothing when it can.
    fn sketch_name_problem(&self, path: &Path, typed: &str) -> Option<String> {
        let typed = typed.trim();
        if let Some(why) = not_a_file_name(typed) {
            return Some(why);
        }
        if typed == sketch_name(path) {
            return Some("That is the name it has.".to_string());
        }
        let other = path.with_file_name(format!("{typed}.rs"));
        let same_but_for_its_letters = sketch_name(path).eq_ignore_ascii_case(typed);
        (other.exists() && !same_but_for_its_letters).then(|| format!("There is a sketch called {typed} already."))
    }

    /// The parts of the sketch whose name holds what was typed.
    fn symbols_shown(&self, filter: &str) -> Vec<edit::Symbol> {
        let wanted = filter.trim().to_lowercase();
        edit::symbols(&self.buffer.text)
            .into_iter()
            .filter(|symbol| wanted.is_empty() || symbol.name.to_lowercase().contains(&wanted))
            .collect()
    }

    /// Types into the small window that is open, as a hand would: for a script.
    pub(crate) fn asking_type(&mut self, text: &str) {
        match &mut self.asking {
            Some(Asking::Line { typed })
            | Some(Asking::Rename { typed, .. })
            | Some(Asking::SketchName { typed, .. })
            | Some(Asking::DataNew { typed, .. })
            | Some(Asking::DataName { typed, .. }) => *typed = text.to_string(),
            Some(Asking::Symbols { filter, chosen }) => {
                *filter = text.to_string();
                *chosen = 0;
            }
            _ => self.note("No window is open that takes a text."),
        }
    }

    /// Draws the small window that is open, and does what is chosen in it.
    pub(crate) fn asking_window(&mut self, ctx: &egui::Context) {
        let Some(mut asking) = self.asking.take() else {
            self.asking_enter = false;
            self.asking_other = false;
            return;
        };
        // A name is changed in the places that were found. When the sketch is another
        // by now, they are no longer the places.
        if let Asking::Rename { stamp, .. } = &asking {
            if *stamp != stamp_of(&self.buffer.text) {
                self.note("The sketch was changed, so the window for the new name was put away.");
                return;
            }
        }
        let editor = self
            .places
            .get("editor")
            .copied()
            .unwrap_or_else(|| ctx.screen_rect());
        let screen = ctx.screen_rect();
        let wanted: f32 = match &asking {
            Asking::Symbols { .. } => 400.0,
            Asking::About | Asking::DataNew { .. } => 420.0,
            _ => 356.0,
        };
        let width = wanted.min(screen.width() - 40.0);
        let left = (editor.center().x - width / 2.0).clamp(screen.left() + 8.0, screen.right() - width - 32.0);
        // In a low window a tall one moves up, until its buttons can be seen.
        let id = egui::Id::new("asking");
        let high = ctx.memory(|memory| memory.area_rect(id)).map_or(0.0, |rect| rect.height());
        let top = (editor.top() + 46.0).min(screen.bottom() - high - 10.0).max(screen.top() + 8.0);
        let at = pos2(left, top);
        let focus = std::mem::take(&mut self.asking_focus);
        let entered = std::mem::take(&mut self.asking_enter) || ctx.input(|input| input.key_pressed(egui::Key::Enter));
        let other = std::mem::take(&mut self.asking_other);
        let mut keep = true;
        let shown = egui::Area::new(id)
            .order(egui::Order::Foreground)
            .fixed_pos(at)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(width);
                        keep = self.asking_body(ui, &mut asking, focus, entered, other);
                    });
            });
        self.places.insert("box", shown.response.rect);
        if keep && self.asking.is_none() {
            self.asking = Some(asking);
        }
    }

    /// The head of a small window: a picture, what it asks, and a cross that puts it away.
    fn asking_head(ui: &mut Ui, icon: Icon, title: &str) -> bool {
        let mut close = false;
        ui.horizontal(|ui| {
            let (tile, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
            ui.painter()
                .rect_filled(tile, theme::radius(7), theme::with_alpha(theme::EMBER, 0.14));
            icons::paint(ui.painter(), tile.shrink(5.5), icon, theme::EMBER);
            let room = ui.available_width() - 30.0;
            let (words, _) = ui.allocate_exact_size(vec2(room.max(40.0), 24.0), Sense::hover());
            widgets::paint_line(ui, words.left_center(), title, theme::heading(13.5), theme::TEXT, words.width());
            if square(ui, Some(Icon::Cross), "", false, true, "Put it away. Esc").clicked() {
                close = true;
            }
        });
        ui.add_space(6.0);
        close
    }

    /// What is in the small window. Whether it stays open.
    fn asking_body(&mut self, ui: &mut Ui, asking: &mut Asking, focus: bool, entered: bool, other: bool) -> bool {
        let field = |ui: &mut Ui, text: &mut String, hint: &str, mono: bool| {
            let response = ui.add(
                egui::TextEdit::singleline(text)
                    .id(egui::Id::new("asking-field"))
                    .hint_text(hint)
                    .font(if mono { theme::mono(13.0) } else { theme::body(13.0) })
                    .desired_width(f32::INFINITY)
                    .margin(egui::Margin::symmetric(8, 6)),
            );
            if focus {
                response.request_focus();
                // What is there is selected, so that typing writes over it.
                if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), response.id) {
                    let all = text.chars().count();
                    state
                        .cursor
                        .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(all))));
                    state.store(ui.ctx(), response.id);
                }
            }
            response
        };
        let problem = |ui: &mut Ui, why: &Option<String>| {
            if let Some(why) = why {
                ui.add_space(4.0);
                widgets::words(ui, why, theme::body(11.5), theme::AMBER);
            }
        };
        // The two buttons at the foot: the one that does it, and the one that does not.
        let foot = |ui: &mut Ui, yes: &str, no: &str, may: bool, danger: bool| -> (bool, bool) {
            ui.add_space(10.0);
            let mut pressed = (false, false);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let look = if danger { Look::Quiet } else { Look::Primary };
                    let does = widgets::button(ui, danger.then_some(Icon::Trash), yes, look, may);
                    pressed.0 = does.clicked();
                    pressed.1 = widgets::button(ui, None, no, Look::Bare, true).clicked();
                });
            });
            pressed
        };
        match asking {
            Asking::Line { typed } => {
                if Self::asking_head(ui, Icon::GoToLine, "Go to line") {
                    return false;
                }
                let lines = self.buffer.text.lines().count().max(1);
                field(ui, typed, &format!("1 to {lines}"), true);
                let why = self.line_problem(typed);
                problem(ui, &why);
                if why.is_none() {
                    ui.add_space(4.0);
                    widgets::words(
                        ui,
                        &format!("The sketch has {lines} lines. The compiler names its errors by line."),
                        theme::body(11.5),
                        theme::TEXT_DIM,
                    );
                }
                let line = typed.trim().parse::<usize>().ok().filter(|_| why.is_none());
                let (go, cancel) = foot(ui, "Go", "Cancel", line.is_some(), false);
                if cancel {
                    return false;
                }
                if let (true, Some(line)) = (go || entered, line) {
                    self.jump_to = Some(line);
                    self.note(format!("Line {line}."));
                    let now = self.now();
                    self.studio.fidget(liyab_mascot::Pose::Point, now, 1.4);
                    return false;
                }
                true
            }
            Asking::Rename { old, typed, places, within, part, everywhere, at, .. } => {
                let title = if *everywhere {
                    format!("Change every {old}")
                } else {
                    format!("Rename {old}")
                };
                if Self::asking_head(ui, if *everywhere { Icon::Replace } else { Icon::Rename }, &title) {
                    return false;
                }
                field(ui, typed, "the new name", true);
                let why = self.rename_problem(old, typed, *part, *everywhere);
                // That nothing was typed yet is no mistake to point out.
                problem(ui, &why.clone().filter(|_| typed != old));
                ui.add_space(4.0);
                widgets::words(
                    ui,
                    &format!(
                        "{} {within}.{}",
                        if places.len() == 1 { "1 place".to_string() } else { format!("{} places", places.len()) },
                        if *everywhere {
                            ""
                        } else {
                            " What a comment or a string only says of it is left as it is."
                        }
                    ),
                    theme::body(11.5),
                    theme::TEXT_DIM,
                );
                let label = if *everywhere { "Change all" } else { "Rename" };
                let (does, cancel) = foot(ui, label, "Cancel", why.is_none(), false);
                if cancel {
                    return false;
                }
                if (does || entered) && why.is_none() {
                    let text = edit::replace_all(&self.buffer.text, places, typed);
                    // The cursor stays on the name it was on, at its end.
                    let before = places.iter().filter(|(from, _)| *from < *at).count();
                    let grown = typed.len() as isize - old.len() as isize;
                    let on_it = places.iter().any(|(from, _)| *from == *at);
                    let cursor = (*at as isize + before as isize * grown) as usize + if on_it { typed.len() } else { 0 };
                    let cursor = cursor.min(text.len());
                    let say = format!(
                        "{old} is {typed} now, in {} {within}. Ctrl+Z takes it back.",
                        if places.len() == 1 { "1 place".to_string() } else { format!("{} places", places.len()) }
                    );
                    self.edits.push(Edit::Put { text, select: (cursor, cursor), say });
                    let now = self.now();
                    self.studio.fidget(liyab_mascot::Pose::Note, now, 2.0);
                    return false;
                }
                true
            }
            Asking::Symbols { filter, chosen } => {
                if Self::asking_head(ui, Icon::Symbols, "Go to a part of the sketch") {
                    return false;
                }
                // The arrows move through the list, and are not for the box.
                let down = ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
                let up = ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp));
                let typed = field(ui, filter, "a part of its name", true);
                if typed.changed() {
                    *chosen = 0;
                }
                let found = self.symbols_shown(filter);
                if down && *chosen + 1 < found.len() {
                    *chosen += 1;
                }
                if up {
                    *chosen = chosen.saturating_sub(1);
                }
                *chosen = (*chosen).min(found.len().saturating_sub(1));
                ui.add_space(6.0);
                let mut go: Option<usize> = None;
                if found.is_empty() {
                    widgets::words(
                        ui,
                        if filter.trim().is_empty() {
                            "This sketch has no function or fixed value with a name yet."
                        } else {
                            "No part of the sketch has that in its name."
                        },
                        theme::body(12.0),
                        theme::TEXT_DIM,
                    );
                }
                egui::ScrollArea::vertical().max_height(264.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for (index, symbol) in found.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
                        let lit = index == *chosen;
                        if lit || response.hovered() {
                            ui.painter().rect_filled(
                                rect,
                                theme::radius(6),
                                if lit { theme::mix(theme::PANEL_HOVER, theme::EMBER, 0.12) } else { theme::PANEL_HOVER },
                            );
                        }
                        let tint = match symbol.kind {
                            "fn" => theme::BLUE,
                            "const" | "static" => theme::AMBER,
                            "struct" | "enum" | "union" | "type" | "trait" => theme::GREEN,
                            _ => theme::VIOLET,
                        };
                        let x = rect.left() + 8.0 + 12.0 * symbol.depth.min(3) as f32;
                        let kind_width = widgets::text_width(ui, symbol.kind, theme::mono(11.0));
                        ui.painter().text(
                            pos2(x, rect.center().y),
                            Align2::LEFT_CENTER,
                            symbol.kind,
                            theme::mono(11.0),
                            tint,
                        );
                        widgets::paint_line(
                            ui,
                            pos2(x + kind_width + 8.0, rect.center().y),
                            &symbol.name,
                            theme::mono_medium(12.5),
                            theme::TEXT,
                            rect.right() - x - kind_width - 70.0,
                        );
                        ui.painter().text(
                            pos2(rect.right() - 8.0, rect.center().y),
                            Align2::RIGHT_CENTER,
                            format!("line {}", symbol.line),
                            theme::body(11.0),
                            theme::TEXT_FAINT,
                        );
                        if lit && (down || up) {
                            ui.scroll_to_rect(rect, None);
                        }
                        if response
                            .on_hover_text(&symbol.head)
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            go = Some(index);
                        }
                    }
                });
                ui.add_space(6.0);
                widgets::words(
                    ui,
                    "Type to narrow the list. The arrows choose, Enter goes there.",
                    theme::body(11.0),
                    theme::TEXT_FAINT,
                );
                if entered && go.is_none() && !found.is_empty() {
                    go = Some(*chosen);
                }
                if let Some(symbol) = go.and_then(|index| found.get(index)) {
                    self.jump_to = Some(symbol.line);
                    self.note(format!("Line {}: {}.", symbol.line, symbol.head));
                    let now = self.now();
                    self.studio.fidget(liyab_mascot::Pose::Point, now, 1.4);
                    return false;
                }
                true
            }
            Asking::About => {
                let mut close = false;
                ui.horizontal(|ui| {
                    let (mark, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                    icons::logo(ui.painter(), mark);
                    ui.vertical(|ui| {
                        ui.add_space(2.0);
                        widgets::words(ui, liyab_core::FULL_NAME, theme::bold(18.0), theme::TEXT);
                        widgets::words(ui, liyab_core::TAGLINE, theme::body(12.5), theme::TEXT_DIM);
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if square(ui, Some(Icon::Cross), "", false, true, "Put it away. Esc").clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(8.0);
                widgets::words(
                    ui,
                    "Created by Jan Clyde T. Talosig",
                    theme::heading(13.0),
                    theme::EMBER,
                );
                ui.add_space(4.0);
                let (written, _) = liyab_core::lessons::count();
                let building = liyab_core::boards::all().iter().filter(|board| board.can_build()).count();
                widgets::words(
                    ui,
                    &format!(
                        "Version {}. A place to write Rust for a microcontroller, build it and put it on the board, with Lia teaching beside the editor. {written} lessons, each one spoken, and {building} boards it builds for.",
                        env!("CARGO_PKG_VERSION")
                    ),
                    theme::body(12.0),
                    theme::TEXT_DIM,
                );
                ui.add_space(6.0);
                widgets::words(
                    ui,
                    "Liyab is written in Rust itself. Lia, her voice and every lesson are inside the program: nothing is fetched while you work.",
                    theme::body(12.0),
                    theme::TEXT_DIM,
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    widgets::words(ui, "Its source:", theme::body(12.0), theme::TEXT_DIM);
                    ui.hyperlink_to(
                        egui::RichText::new("github.com/JanClyde05/Liyab").font(theme::medium(12.0)),
                        "https://github.com/JanClyde05/Liyab",
                    );
                });
                let (closed, _) = foot(ui, "Close", "", true, false);
                !(close || closed || entered)
            }
            Asking::SketchName { path, typed } => {
                let name = sketch_name(path);
                if Self::asking_head(ui, Icon::Rename, &format!("Rename the sketch {name}")) {
                    return false;
                }
                field(ui, typed, "the new name", false);
                let why = self.sketch_name_problem(path, typed);
                problem(ui, &why.clone().filter(|_| typed.trim() != name));
                ui.add_space(4.0);
                widgets::words(
                    ui,
                    "Its file gets the new name, with .rs after it. What is in it stays as it is.",
                    theme::body(11.5),
                    theme::TEXT_DIM,
                );
                let (does, cancel) = foot(ui, "Rename", "Cancel", why.is_none(), false);
                if cancel {
                    return false;
                }
                if (does || entered) && why.is_none() {
                    let (path, typed) = (path.clone(), typed.trim().to_string());
                    if let Err(error) = self.sketch_rename(&path, &typed) {
                        self.warn(error);
                    }
                    return false;
                }
                true
            }
            Asking::SketchDelete { path } => {
                let name = sketch_name(path);
                if Self::asking_head(ui, Icon::Trash, &format!("Delete the sketch {name}?")) {
                    return false;
                }
                widgets::words(
                    ui,
                    "It goes to the Recycle Bin of Windows, and can be taken back from there. Nothing is deleted for good.",
                    theme::body(12.0),
                    theme::TEXT_DIM,
                );
                let (does, cancel) = foot(ui, "Delete", "Keep it", true, true);
                if cancel {
                    return false;
                }
                if does || entered {
                    let path = path.clone();
                    if let Err(error) = self.sketch_delete(&path) {
                        self.warn(error);
                    }
                    return false;
                }
                true
            }
            Asking::DataNew { kind, typed } => {
                if Self::asking_head(ui, Icon::Plus, "A new file beside the sketch") {
                    return false;
                }
                self.data_kinds(ui, kind, typed);
                ui.add_space(8.0);
                widgets::words(ui, kind.about(), theme::body(12.0), theme::TEXT_DIM);
                ui.add_space(8.0);
                field(ui, typed, "its name", false);
                let why = self.data_name_problem(typed, *kind, None);
                problem(ui, &why);
                if why.is_none() {
                    let whole = liyab_core::data::with_its_ending(typed, *kind);
                    ui.add_space(6.0);
                    widgets::words(ui, "One line takes it into the sketch. A button writes that line for you:", theme::body(11.5), theme::TEXT_DIM);
                    ui.add_space(4.0);
                    widgets::code_box(ui, &liyab_core::data::line_for(&whole));
                }
                let (does, cancel) = foot(ui, "Make it", "Cancel", why.is_none(), false);
                if cancel {
                    return false;
                }
                if (does || entered) && why.is_none() {
                    let (typed, kind) = (typed.clone(), *kind);
                    self.data_make(&typed, kind);
                    return false;
                }
                true
            }
            Asking::DataName { old, typed } => {
                if Self::asking_head(ui, Icon::Rename, &format!("Rename the file {old}")) {
                    return false;
                }
                field(ui, typed, "the new name", false);
                let why = self.data_name_problem(typed, liyab_core::data::Kind::of(old), Some(old));
                let is_new = typed.trim() != liyab_core::data::last_of(old);
                problem(ui, &why.clone().filter(|_| is_new));
                if why.is_none() && liyab_core::data::taken_in(&self.buffer.text).iter().any(|(name, _)| name == old) {
                    ui.add_space(6.0);
                    widgets::words(
                        ui,
                        "The sketch takes this file in. The name in that line is changed with it.",
                        theme::body(11.5),
                        theme::TEXT_DIM,
                    );
                }
                let (does, cancel) = foot(ui, "Rename", "Cancel", why.is_none() && is_new, false);
                if cancel {
                    return false;
                }
                if (does || entered) && why.is_none() {
                    let (old, typed) = (old.clone(), typed.clone());
                    if is_new {
                        self.data_rename(&old, &typed);
                    }
                    return false;
                }
                true
            }
            Asking::DataDelete { name } => {
                if Self::asking_head(ui, Icon::Trash, &format!("Delete the file {name}?")) {
                    return false;
                }
                widgets::words(
                    ui,
                    "It goes to the Recycle Bin of Windows, and can be taken back from there. A sketch that takes it in does not build without it.",
                    theme::body(12.0),
                    theme::TEXT_DIM,
                );
                let (does, cancel) = foot(ui, "Delete", "Keep it", true, true);
                if cancel {
                    return false;
                }
                if does || entered {
                    let name = name.clone();
                    self.data_delete(&name);
                    return false;
                }
                true
            }
            Asking::Keep { pending } => {
                if Self::asking_head(ui, Icon::Save, "Save your changes?") {
                    return false;
                }
                widgets::words(ui, &self.what_was_changed(), theme::body(12.5), theme::TEXT);
                ui.add_space(4.0);
                widgets::words(ui, &pending.words(), theme::body(12.0), theme::TEXT_DIM);
                ui.add_space(10.0);
                // Three ways on: keep them, let them go, or stay where things are.
                let (mut save, mut let_go, mut stay) = (false, false, false);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        save = widgets::button(ui, Some(Icon::Save), "Save", Look::Primary, true)
                            .on_hover_text("Keeps what you changed, and goes on. Enter")
                            .clicked();
                        let_go = widgets::button(ui, None, "Do not save", Look::Quiet, true)
                            .on_hover_text("Lets what you changed go, and goes on.")
                            .clicked();
                        stay = widgets::button(ui, None, "Cancel", Look::Bare, true)
                            .on_hover_text("Stays where things are: nothing is saved, nothing is opened. Esc")
                            .clicked();
                    });
                });
                if stay {
                    return false;
                }
                if save || entered || let_go || other {
                    let pending = pending.clone();
                    let ctx = ui.ctx().clone();
                    self.settle(&ctx, pending, save || entered);
                    return false;
                }
                true
            }
        }
    }

    // ----- the sketches of the sketchbook: another name, a copy, and the bin -----

    /// Gives a sketch another name. Its file is renamed. When it is the one in the
    /// editor, what was changed in it is saved first, and the editor goes with it.
    pub(crate) fn sketch_rename(&mut self, path: &Path, name: &str) -> Result<(), String> {
        let open = matches!(&self.buffer.origin, Origin::Sketch(open) if open == path);
        if open && self.buffer.changed() {
            self.save()?;
        }
        let to = path.with_file_name(format!("{name}.rs"));
        let front = self.data.open.clone().filter(|_| open);
        if open {
            self.data_close();
        }
        std::fs::rename(path, &to).map_err(|error| format!("{} could not be renamed: {error}", sketch_name(path)))?;
        // The folder with its other files is named after it.
        let (from, into) = (liyab_core::data::folder_of(path), liyab_core::data::folder_of(&to));
        if from.is_dir() && !into.exists() {
            if let Err(error) = std::fs::rename(&from, &into) {
                self.warn(format!("The files beside {} stayed in {}: {error}", sketch_name(path), from.display()));
            }
        }
        crate::files::forget(&mut self.settings.recent, path);
        self.sketches_changed();
        if open {
            self.buffer.name = name.to_string();
            self.buffer.origin = Origin::Sketch(to.clone());
            self.remember_sketch(&to);
            if let Some(file) = front {
                self.data_open(&file);
            }
        }
        self.note(format!("{} is called {name} now.", sketch_name(path)));
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Note, now, 1.8);
        Ok(())
    }

    /// Makes a copy of a sketch beside it, under the next free name: `blink-2`.
    pub(crate) fn sketch_duplicate(&mut self, path: &Path) -> Result<PathBuf, String> {
        let open = matches!(&self.buffer.origin, Origin::Sketch(open) if open == path);
        let text = if open {
            self.buffer.text.clone()
        } else {
            std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?
        };
        // `blink-2` is copied as `blink-3`, not as `blink-2-2`.
        let name = sketch_name(path);
        let base = match name.rsplit_once('-') {
            Some((base, number)) if !base.is_empty() && number.parse::<u32>().is_ok() => base.to_string(),
            _ => name.clone(),
        };
        let to = self.free_name(&base);
        Self::write_sketch(&to, &text)?;
        if open {
            self.data_save();
        }
        liyab_core::data::give(&liyab_core::data::Files::In(liyab_core::data::folder_of(path)), &to)?;
        self.sketches_changed();
        self.note(format!("A copy of {name} is kept as {}.", sketch_name(&to)));
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Paper, now, 1.8);
        Ok(to)
    }

    /// Puts a sketch in the Recycle Bin of Windows. When it was the one in the editor,
    /// the editor takes the sketch that stood beside it, or the first example.
    pub(crate) fn sketch_delete(&mut self, path: &Path) -> Result<(), String> {
        let name = sketch_name(path);
        let open = matches!(&self.buffer.origin, Origin::Sketch(open) if open == path);
        let others: Vec<PathBuf> = self.sketches().into_iter().filter(|other| other != path).collect();
        // A run worked by a script deletes its own files for good: the Recycle Bin
        // belongs to whoever sits at the computer. `liyab --recycle` tries the bin.
        // The files beside it go with it, and what was typed into one of them last.
        if open {
            self.data = Default::default();
        }
        let beside = liyab_core::data::folder_of(path);
        if beside.is_dir() {
            let gone = if self.scripted {
                std::fs::remove_dir_all(&beside).map_err(|error| error.to_string())
            } else {
                crate::files::recycle(&beside)
            };
            gone.map_err(|error| format!("The files beside {name} could not be deleted, so {name} is still there: {error}"))?;
        }
        let said = if self.scripted {
            std::fs::remove_file(path).map_err(|error| format!("{name} could not be deleted: {error}"))?;
            format!("{name} was deleted. A run worked by a script does not fill the Recycle Bin.")
        } else {
            crate::files::recycle(path)?;
            format!("{name} is in the Recycle Bin of Windows now. It can be taken back from there.")
        };
        crate::files::forget(&mut self.settings.recent, path);
        self.sketches_changed();
        if open {
            // What was in the editor is the file that is gone: nothing of it is kept.
            self.buffer.saved = self.buffer.text.clone();
            self.settings.sketch = None;
            match others.first() {
                Some(next) => self.open_sketch(next)?,
                None => {
                    let first = liyab_core::examples::for_family(self.board.family)
                        .first()
                        .map(|example| example.id);
                    if let Some(id) = first {
                        self.open_example(id);
                    }
                }
            }
        }
        self.note(said);
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Bye, now, 1.8);
        Ok(())
    }

    // ----- what a script does by the name of a thing -----

    /// Opens the bar that finds with a text in it, as typing it there does.
    pub(crate) fn find_text(&mut self, text: &str) {
        self.find.query = text.to_string();
        self.find.open = true;
        self.find_refresh();
        let (from, _) = self.workspace.selection;
        self.find.at = self.find.places.iter().position(|(start, _)| *start >= from).unwrap_or(0);
        if let Some((start, end)) = self.find.places.get(self.find.at).copied() {
            self.edits.push(Edit::Select { from: start, to: end, focus: false });
        }
    }

    /// Selects in the editor by a name: `all`, `none`, `line N`, `lines A B`, `end N`
    /// for the cursor at the end of a line with nothing selected, or a word of the
    /// sketch where it first stands from the line of the cursor on.
    pub(crate) fn select_by_name(&mut self, what: &str) {
        let text = &self.buffer.text;
        let words: Vec<&str> = what.split_whitespace().collect();
        let lines = |first: usize, last: usize| {
            let from = edit::line_start(text, first);
            let after = edit::line_start(text, last + 1);
            let to = if after > from && text.as_bytes()[after - 1] == b'\n' { after - 1 } else { after };
            (from, to)
        };
        let place = match words.as_slice() {
            ["all"] => {
                self.edits.push(Edit::SelectAll);
                return;
            }
            ["none"] => {
                let (from, _) = self.workspace.selection;
                Some((from, from))
            }
            ["line", line] => line.parse::<usize>().ok().map(|line| lines(line, line)),
            ["end", line] => line.parse::<usize>().ok().map(|line| {
                let (_, to) = lines(line, line);
                (to, to)
            }),
            ["lines", first, last] => match (first.parse::<usize>(), last.parse::<usize>()) {
                (Ok(first), Ok(last)) if first <= last => Some(lines(first, last)),
                _ => None,
            },
            _ => {
                let from = self
                    .workspace
                    .caret
                    .map(|(line, _)| edit::line_start(text, line))
                    .unwrap_or(0)
                    .min(text.len());
                liyab_core::peek::first_place(&text[from..], what)
                    .map(|at| from + at)
                    .or_else(|| liyab_core::peek::first_place(text, what))
                    .or_else(|| text.find(what))
                    .map(|at| (at, at + what.len()))
            }
        };
        match place {
            Some((from, to)) => self.edits.push(Edit::Select { from, to, focus: true }),
            None => self.note(format!("`{what}` is not in the sketch, so it was not selected.")),
        }
    }

    /// Does a thing with a sketch of the sketchbook by its name, as the menu of the
    /// right button on its row does.
    pub(crate) fn sketch_by_name(&mut self, what: &str, name: &str) {
        // A dot is the sketch in the editor, whatever it is called: a script does not
        // know which number a new sketch was given.
        let name = if name == "." { self.buffer.name.as_str() } else { name };
        let Some(path) = self.sketches().into_iter().find(|path| sketch_name(path) == name) else {
            self.note(format!("There is no sketch called {name} in the sketchbook."));
            return;
        };
        match what {
            "open" => self.open_sketch_asked(&path),
            "rename" => self.ask(Asking::SketchName { typed: name.to_string(), path }),
            "delete" => self.ask(Asking::SketchDelete { path }),
            "duplicate" => {
                if let Err(error) = self.sketch_duplicate(&path) {
                    self.warn(error);
                }
            }
            // The menu itself: the right button, pressed on its row.
            _ => match self.sketch_places.iter().find(|(row, _)| *row == path) {
                Some((_, rect)) => {
                    let pos = rect.left_center() + vec2(70.0, 0.0);
                    self.pointer_at = Some(pos);
                    self.pointer_frames.push_back((vec![egui::Event::PointerMoved(pos)], false));
                    for pressed in [true, false] {
                        self.pointer_frames.push_back((
                            vec![egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Secondary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            }],
                            false,
                        ));
                    }
                }
                None => self.note("The Sketches list is not open, so the row of that sketch is not on the screen."),
            },
        }
    }
}

/// The name of a sketch: its file without `.rs`.
pub fn sketch_name(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// rustfmt at work beside the window.
pub struct Tidying {
    receiver: std::sync::mpsc::Receiver<Result<String, String>>,
    /// The sketch as it was handed over.
    sent: String,
    /// The lines that are to be tidied, when it is not the whole sketch.
    lines: Option<(usize, usize)>,
    /// Where the cursor was, in bytes.
    cursor: usize,
    since: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_cannot_be_the_name_of_a_file_says_why() {
        for good in ["blink", "blink-2", "my light", "ilaw.v2", "Servo_Test"] {
            assert_eq!(not_a_file_name(good), None, "{good}");
        }
        assert!(not_a_file_name("  ").unwrap().contains("at least one letter"));
        assert!(not_a_file_name("a/b").unwrap().contains("`/`"));
        assert!(not_a_file_name("what?").unwrap().contains("`?`"));
        assert!(not_a_file_name("light.").unwrap().contains("dot"));
        assert!(not_a_file_name("con").unwrap().contains("CON"));
        assert!(not_a_file_name("COM1.old").unwrap().contains("COM1"));
        for kept in ["com3", "COM9", "lpt3", "Lpt9.rs", "nul", "aux.old", "prn"] {
            assert!(not_a_file_name(kept).unwrap().contains("keeps the name"), "{kept}");
        }
        for free in ["com", "com10", "comet", "console", "null", "lpt"] {
            assert_eq!(not_a_file_name(free), None, "{free}");
        }
        assert!(not_a_file_name(&"x".repeat(81)).is_some());
    }

    #[test]
    fn a_moment_ago_is_said_in_the_words_a_person_uses() {
        assert_eq!(ago(5), "just now");
        assert_eq!(ago(75), "a minute ago");
        assert_eq!(ago(12 * 60), "12 min ago");
        assert_eq!(ago(3700), "an hour ago");
        assert_eq!(ago(5 * 3600), "5 hours ago");
        assert_eq!(ago(30 * 3600), "yesterday");
        assert_eq!(ago(12 * 86_400), "12 days ago");
    }

    #[test]
    fn the_bar_that_finds_says_where_it_is() {
        let mut find = Find::default();
        assert_eq!(find.says(), "closed");
        find.open = true;
        assert_eq!(find.says(), "open; nothing is looked for");
        find.query = "led".to_string();
        assert_eq!(find.says(), "open; `led` is not in the sketch");
        find.places = vec![(0, 3), (9, 12)];
        find.at = 1;
        find.whole_word = true;
        assert_eq!(find.says(), "open; `led`: 2 of 2; whole words only");
        find.replacing = true;
        find.with = "light".to_string();
        find.open = false;
        assert_eq!(find.says(), "put away; `led`: 2 of 2; replace with `light`; whole words only");
    }
}
