//! Looking inside a word of the sketch, where the word stands.
//!
//! The cursor on a word and Alt+F12, or Ctrl and a click, opens a panel under the line:
//! the place the word is written, with its own line numbers and colors, whether that is
//! in the sketch or in the Liyab libraries beside it. F12 goes there, when there is in
//! the sketch, and Alt and the left arrow comes back. A word inside the panel can be
//! looked into in turn. The pointer resting on a word says in a line what it is.
//!
//! What a word stands for is worked out in `liyab_core::peek`. This file is the panel
//! and the ways to ask for it.

use crate::app::App;
use crate::highlight;
use crate::icons::{self, Icon};
use crate::theme;
use crate::ui_editor::byte_of;
use crate::widgets::{self, Look};
use egui::text::CCursor;
use egui::{pos2, vec2, Align2, FontId, Pos2, Rect, Sense, Stroke, Ui};
use liyab_core::peek::{self, Definition, Index};
use std::hash::{Hash, Hasher};

/// One thing that is looked into: a word, and every place it is written.
pub struct View {
    pub word: String,
    pub definitions: Vec<Definition>,
    /// Which of the places is shown, when there are several.
    pub chosen: usize,
}

/// What is being looked into, under the line of the sketch that names it.
pub struct Peek {
    /// The line it hangs under, counted from one.
    pub line: usize,
    /// What is shown, and under it what was shown before: looking into a word of what
    /// is shown puts that on top, and Back takes it off again.
    pub views: Vec<View>,
}

/// What was asked for by a key or by a script, until the editor is drawn and does it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// The word the cursor is on. `go` goes to where it is written, when that is in the
    /// sketch, and looks into it otherwise.
    AtTheCursor { go: bool },
    /// The word at a byte of the sketch.
    At { byte: usize, go: bool },
}

/// Everything about looking inside words that the window keeps from frame to frame.
#[derive(Default)]
pub struct Looking {
    pub peek: Option<Peek>,
    pub wanted: Option<Wanted>,
    /// The sketch and the libraries as they were last read, and the mark of the sketch
    /// and the board they were read for. They are read again when either changes.
    index: Option<(u64, Index)>,
    /// The lines the cursor went from to a definition, for the way back.
    pub came_from: Vec<usize>,
    /// The word the pointer rests on: where it stands in the sketch, and since when.
    hover: Option<(usize, usize, f64)>,
    /// The byte of the sketch a menu was asked for at.
    menu_at: Option<usize>,
    /// A word a script asked to have the pointer put on, until the editor is drawn.
    pub point_at: Option<String>,
    /// What the pointer is told of the word it rests on, while it is told, and whether
    /// the menu of a word is open. A script cannot see them, so they are kept.
    told: Option<String>,
    menu_open: bool,
    /// How many words have been looked into, and how many definitions gone to, since
    /// Liyab was opened: a step of a lesson that asks for one sees that it was done.
    pub peeks: u32,
    pub goes: u32,
}

impl Looking {
    /// Whether the menu of the right button is open in the editor.
    pub fn menu_is_open(&self) -> bool {
        self.menu_open
    }

    /// The same with nothing looked into and nowhere to go back to: another program is
    /// in the editor. How often words were looked into is kept.
    pub fn afresh(&self) -> Looking {
        Looking {
            peeks: self.peeks,
            goes: self.goes,
            ..Default::default()
        }
    }
}

/// How long the pointer rests on a word before it is told what the word is.
const RESTS: f64 = 0.55;
/// How many lines of a definition are shown before the panel scrolls.
const ROWS_AT_MOST: usize = 12;

/// What the editor knows as it is drawn, that the panel needs.
pub(crate) struct EditorView<'a> {
    pub galley: &'a std::sync::Arc<egui::Galley>,
    /// Where the text of the editor begins on the screen.
    pub origin: Pos2,
    /// What of the editor is in view.
    pub view: Rect,
    /// The row each line of the sketch begins on.
    pub rows: &'a [Rect],
    pub gutter: f32,
    pub font: FontId,
    pub row_height: f32,
    pub response: &'a egui::Response,
}

/// The line a byte of a text is on, counted from one.
fn line_of(text: &str, byte: usize) -> usize {
    text[..byte.min(text.len())].bytes().filter(|byte| *byte == b'\n').count() + 1
}

/// The byte at which a line of a text begins, the line counted from one.
fn start_of(text: &str, line: usize) -> usize {
    text.split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum()
}

impl App {
    /// The sketch and the libraries, read. They are read once for a sketch as it stands
    /// and a board, and kept until either changes.
    pub(crate) fn take_index(&mut self) -> Index {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.buffer.text.hash(&mut hasher);
        self.board.id.hash(&mut hasher);
        let mark = hasher.finish();
        match self.looking.index.take() {
            Some((kept, index)) if kept == mark => index,
            _ => Index::of(&self.buffer.text, self.board),
        }
    }

    pub(crate) fn keep_index(&mut self, index: Index) {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.buffer.text.hash(&mut hasher);
        self.board.id.hash(&mut hasher);
        self.looking.index = Some((hasher.finish(), index));
    }

    /// The byte of the sketch the cursor is at.
    pub(crate) fn byte_at_the_cursor(&self) -> Option<usize> {
        let (line, column) = self.workspace.caret?;
        let start = start_of(&self.buffer.text, line);
        let in_line = self.buffer.text[start..].lines().next().unwrap_or("");
        Some(start + byte_of(in_line, column.saturating_sub(1)))
    }

    /// Looks into the word at a byte of the sketch. With `go`, a word that is written
    /// in the sketch itself is gone to, and the way back is kept.
    pub fn look_into(&mut self, byte: usize, go: bool) {
        let index = self.take_index();
        let found = peek::find(&index, peek::SKETCH, byte);
        self.keep_index(index);
        let Some(found) = found else {
            self.note("There is no word there to look into. Put the cursor on a word first.");
            return;
        };
        let one_in_the_sketch = match found.definitions.as_slice() {
            [only] if only.in_the_sketch() => Some(only.line),
            _ => None,
        };
        if let (true, Some(line)) = (go, one_in_the_sketch) {
            let here = line_of(&self.buffer.text, found.from);
            if here == line {
                self.note(format!("This is where {} is written.", found.word));
                return;
            }
            self.looking.came_from.push(here);
            self.looking.peek = None;
            self.looking.goes += 1;
            self.jump_to = Some(line);
            self.note(format!(
                "Line {line}: where {} is written. Alt and the left arrow goes back to line {here}.",
                found.word
            ));
            return;
        }
        self.looking.peeks += 1;
        self.looking.peek = Some(Peek {
            line: line_of(&self.buffer.text, found.from),
            views: vec![View {
                word: found.word,
                definitions: found.definitions,
                chosen: 0,
            }],
        });
        // She looks at what is looked into.
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Magnify, now, 1.8);
    }

    /// Looks inside what a line of the sketch calls: the last function on it that Liyab
    /// has the source of, which is the one the line is there for. `board.led.toggle()`
    /// opens `toggle`.
    pub fn look_inside_line(&mut self, line: usize) {
        let start = start_of(&self.buffer.text, line);
        let text = self.buffer.text[start..].lines().next().unwrap_or("").to_string();
        let code = text.split("//").next().unwrap_or("");
        let index = self.take_index();
        let mut called: Option<usize> = None;
        let bytes = code.as_bytes();
        let mut at = 0;
        while at < bytes.len() {
            let Some((from, to)) = peek::word_at(code, at).filter(|(from, _)| *from >= at) else {
                at += 1;
                continue;
            };
            let after = code[to..].trim_start();
            if after.starts_with('(') || after.starts_with('!') {
                let found = peek::find(&index, peek::SKETCH, start + from);
                let is_a_call = found.as_ref().is_some_and(|found| {
                    found.definitions.iter().any(|definition| {
                        matches!(
                            definition.kind,
                            peek::Kind::Function | peek::Kind::Method | peek::Kind::Maker | peek::Kind::Macro
                        )
                    })
                });
                if is_a_call {
                    called = Some(start + from);
                }
            }
            at = to.max(at + 1);
        }
        self.keep_index(index);
        match called {
            Some(byte) => self.look_into(byte, false),
            None => self.note(format!(
                "Line {line} calls nothing that is written in your sketch or in the Liyab libraries."
            )),
        }
    }

    /// Goes back to where the cursor was before it went to a definition.
    pub fn go_back(&mut self) -> bool {
        match self.looking.came_from.pop() {
            Some(line) => {
                self.jump_to = Some(line);
                true
            }
            None => false,
        }
    }

    /// Puts the panel away. Whether there was one.
    pub fn close_peek(&mut self) -> bool {
        self.looking.peek.take().is_some()
    }

    /// What the panel says, for a script to hold it to: the word, what it is and where,
    /// its head, what is written over it, and the lines that are shown.
    pub fn peek_says(&mut self) -> String {
        let Some(peek) = &self.looking.peek else {
            return "nothing is looked into".to_string();
        };
        let Some(view) = peek.views.last() else {
            return String::new();
        };
        let Some(definition) = view.definitions.get(view.chosen) else {
            return format!("{}: Liyab has no source for it", view.word);
        };
        let (word, definition) = (view.word.clone(), definition.clone());
        let places = view.definitions.len();
        let index = self.take_index();
        let lines = index.lines(&definition);
        self.keep_index(index);
        format!(
            "{word}: {}, {}; under line {}; {places} place(s)\n{}\n{}\n{lines}",
            definition.what(),
            definition.place(),
            self.looking.peek.as_ref().map_or(0, |peek| peek.line),
            definition.head,
            definition.says
        )
    }

    /// What the pointer of the mouse meets, for a script: what it is told of the word it
    /// rests on, and the word whose menu is open.
    pub fn pointer_says(&self) -> String {
        let menu = match self.looking.menu_at.filter(|_| self.looking.menu_open) {
            Some(byte) => peek::word_at(&self.buffer.text, byte)
                .map(|(from, to)| self.buffer.text[from..to].to_string())
                .unwrap_or_else(|| "no word".to_string()),
            None => "closed".to_string(),
        };
        format!("told: {}; menu: {menu}", self.looking.told.as_deref().unwrap_or("nothing"))
    }

    /// The middle of a word of the sketch on the screen, where it first stands from the
    /// line of the cursor on, or from the top: for a script that works the pointer.
    fn point_of(&self, editor: &EditorView<'_>, word: &str) -> Option<Pos2> {
        let text = &self.buffer.text;
        let from = self
            .workspace
            .caret
            .map(|(line, _)| start_of(text, line))
            .unwrap_or(0)
            .min(text.len());
        let byte = peek::first_place(&text[from..], word)
            .map(|at| from + at)
            .or_else(|| peek::first_place(text, word))?;
        let (begins, ends) = peek::word_at(text, byte)?;
        let letters = |byte: usize| text[..byte].chars().count();
        let first = editor.galley.pos_from_ccursor(CCursor::new(letters(begins)));
        let last = editor.galley.pos_from_ccursor(CCursor::new(letters(ends)));
        let point = Rect::from_min_max(first.left_top(), last.right_bottom())
            .translate(editor.origin.to_vec2())
            .center();
        editor.view.contains(point).then_some(point)
    }

    /// What a name holds at the step the simulator is at, when the simulator shows and
    /// the name is one it knows there.
    pub(crate) fn value_now(&self, name: &str) -> Option<String> {
        if !self.debug_visible() {
            return None;
        }
        let dbg = &self.studio.debug;
        let frame = dbg.trace.frames.get(dbg.index)?;
        frame
            .locals
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| value.clone())
    }

    /// What is told of the word at a byte of the sketch when the pointer rests on it.
    fn told_of(&mut self, byte: usize) -> Option<String> {
        let index = self.take_index();
        let found = peek::find(&index, peek::SKETCH, byte);
        self.keep_index(index);
        let found = found?;
        let first = found.definitions.first()?;
        let mut told = format!("{}\n{}, {}", first.head, first.what(), first.place());
        if found.definitions.len() > 1 {
            told = format!(
                "{} is written in {} places. Alt+F12 shows each.",
                found.word,
                found.definitions.len()
            );
        } else if !first.first_sentence().is_empty() {
            told += &format!("\n\n{}", first.first_sentence());
        } else if !first.gives.is_empty() && first.kind == peek::Kind::Variable {
            told += &format!("\n\nIt is a {}.", first.gives);
        }
        // While the simulator shows, a name says what it holds at the step it is at.
        if let Some(value) = self.value_now(&found.word) {
            told += &format!("\n\nAt this step of the simulator it holds {value}.");
        }
        Some(told + "\n\nAlt+F12 looks inside. F12 goes there.")
    }

    /// The byte of the sketch under a point of the screen, when the point is on a letter.
    fn byte_under(&self, editor: &EditorView<'_>, point: Pos2) -> Option<usize> {
        if !editor.view.contains(point) {
            return None;
        }
        let cursor = editor.galley.cursor_from_pos(point - editor.origin);
        let byte = byte_of(&self.buffer.text, cursor.ccursor.index);
        let (from, to) = peek::word_at(&self.buffer.text, byte)?;
        // The nearest letter is found for any point: the point has to be on the word.
        let letters = |byte: usize| self.buffer.text[..byte].chars().count();
        let begins = editor.galley.pos_from_ccursor(CCursor::new(letters(from)));
        let ends = editor.galley.pos_from_ccursor(CCursor::new(letters(to)));
        let on_it = Rect::from_min_max(begins.left_top(), ends.right_bottom())
            .translate(editor.origin.to_vec2())
            .expand2(vec2(1.0, 0.0));
        on_it.contains(point).then_some(byte)
    }

    /// What the editor does about looking inside words, each frame: what a key or a
    /// script asked for, Ctrl and a click, the menu of a word, what the pointer rests
    /// on, and the panel itself.
    pub(crate) fn peek_frame(&mut self, ui: &mut Ui, editor: &EditorView<'_>) {
        if let Some(wanted) = self.looking.wanted.take() {
            let (byte, go) = match wanted {
                Wanted::AtTheCursor { go } => (self.byte_at_the_cursor(), go),
                Wanted::At { byte, go } => (Some(byte), go),
            };
            match byte {
                Some(byte) => self.look_into(byte, go),
                None => self.note("Click on a word in the editor first, then look into it."),
            }
        }
        // A script that works the pointer names a word: the pointer goes to it at the
        // next frame, as a mouse would have brought it there.
        if let Some(word) = self.looking.point_at.take() {
            match self.point_of(editor, &word) {
                Some(point) => {
                    self.pointer_at = Some(point);
                    self.pointer_frames.push_back((vec![egui::Event::PointerMoved(point)], false));
                }
                None => self.note(format!("{word} is not a word in view in the editor.")),
            }
        }
        // The word the pointer of a script or a lesson is on is a part of the window
        // like any other: the light of a lesson goes to it.
        if let Some(point) = self.pointer_at.filter(|point| editor.view.contains(*point)) {
            self.places.insert(
                "word",
                Rect::from_center_size(point, vec2(64.0, editor.row_height + 4.0)),
            );
        }
        self.looking.menu_open = ui.ctx().is_context_menu_open();
        let pointer = ui.input(|input| input.pointer.hover_pos());
        let held = ui.input(|input| input.modifiers.command || input.modifiers.ctrl);
        // Ctrl and a click on a word: to where it is written.
        if editor.response.clicked() && held {
            if let Some(byte) = pointer.and_then(|point| self.byte_under(editor, point)) {
                self.look_into(byte, true);
            }
        }
        if held {
            if let Some(point) = pointer.filter(|point| self.byte_under(editor, *point).is_some()) {
                let _ = point;
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }
        // The menu of the right button: what the Arduino IDE has there, and, while the
        // simulator shows, the lines that work it from where the pointer is.
        if editor.response.secondary_clicked() {
            self.looking.menu_at = pointer.and_then(|point| self.byte_under(editor, point));
            // The line under the pointer, whether a word stands there or not.
            let line = pointer
                .filter(|point| editor.view.contains(*point))
                .map(|point| editor.galley.cursor_from_pos(point - editor.origin).pcursor.paragraph + 1);
            self.menus.target = line.map(|line| (self.looking.menu_at, line));
        }
        let menu_at = self.looking.menu_at;
        let ctx = ui.ctx().clone();
        let mut chosen: Option<&'static str> = None;
        editor.response.context_menu(|ui| {
            ui.set_width(292.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            // What this menu says is kept as what a menu at the top says is: a script
            // reads it.
            self.menus.lines.clear();
            let word = menu_at.and_then(|byte| peek::word_at(&self.buffer.text, byte));
            let name = word.map(|(from, to)| self.buffer.text[from..to].to_string());
            let stepping = self.debug_visible();
            let mut groups: Vec<Vec<&'static str>> = Vec::new();
            if stepping {
                // First, while the simulator shows: this is what the hand is there for.
                groups.push(vec!["run-to-line", "breakpoint"]);
            }
            if name.is_some() {
                groups.push(vec!["definition", "peek", "symbols"]);
                groups.push(vec!["rename", "change-all"]);
            } else {
                groups.push(vec!["symbols"]);
            }
            groups.push(vec!["format", "format-selection", "comment"]);
            // A low window has not the height for every line: Undo and Redo are then
            // left to the Edit menu and to their keys, and no line is cut off.
            if ui.ctx().screen_rect().height() >= 600.0 {
                groups.push(vec!["undo", "redo"]);
            }
            groups.push(vec!["cut", "copy", "paste"]);
            if !stepping {
                groups.push(vec!["breakpoint", "step-through"]);
            }
            if name.is_some() {
                groups.push(vec!["ask-word"]);
            }
            // The word the menu is about, and what it holds at this step of the simulator.
            if let Some(name) = &name {
                let holds = self.value_now(name);
                // A script reads the word the menu is about, and what it holds, as a
                // line of the menu.
                self.menus.lines.push(match &holds {
                    Some(value) => format!("{name}: {value} at this step"),
                    None => name.clone(),
                });
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(name)
                            .font(theme::mono_medium(12.0))
                            .color(theme::EMBER),
                    );
                    if let Some(value) = &holds {
                        widgets::tag(ui, &format!("{value} at this step"), theme::GREEN);
                    }
                });
                widgets::menu_gap(ui);
            }
            let groups_count = groups.len();
            for (index, group) in groups.into_iter().enumerate() {
                for key in group {
                    if self.line(ui, key) {
                        chosen = Some(key);
                        ui.close_menu();
                    }
                }
                if index + 1 < groups_count {
                    widgets::menu_gap(ui);
                }
            }
        });
        if let Some(key) = chosen {
            self.act(&ctx, key);
        }
        // What the pointer rests on is told what it is, after a moment.
        let now = self.now();
        let resting = pointer
            .filter(|_| !ui.input(|input| input.pointer.any_down()) && !ui.ctx().is_context_menu_open())
            .filter(|point| !self.places.get("peek").is_some_and(|panel| panel.contains(*point)))
            .and_then(|point| self.byte_under(editor, point))
            .and_then(|byte| peek::word_at(&self.buffer.text, byte));
        // What it is told is kept only for as long as it is told.
        self.looking.told = None;
        match (resting, self.looking.hover) {
            (Some((from, to)), Some((was_from, was_to, since))) if (from, to) == (was_from, was_to) => {
                if now - since >= RESTS {
                    if let Some(told) = self.told_of(from) {
                        self.looking.told = Some(told.replace('\n', " | "));
                        egui::show_tooltip_at_pointer(
                            ui.ctx(),
                            ui.layer_id(),
                            egui::Id::new("told-of-a-word"),
                            |ui| {
                                ui.set_max_width(430.0);
                                let mut lines = told.splitn(2, '\n');
                                ui.label(
                                    egui::RichText::new(lines.next().unwrap_or(""))
                                        .font(theme::mono(12.0))
                                        .color(theme::TEXT),
                                );
                                ui.label(
                                    egui::RichText::new(lines.next().unwrap_or(""))
                                        .font(theme::body(12.0))
                                        .color(theme::TEXT_DIM),
                                );
                            },
                        );
                    }
                } else {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
            (Some((from, to)), _) => {
                self.looking.hover = Some((from, to, now));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
            }
            (None, _) => self.looking.hover = None,
        }
        self.peek_panel(ui, editor);
    }

    /// Asks Lia about the word at a byte of the sketch, in the way she knows it by.
    pub(crate) fn ask_about(&mut self, byte: usize) {
        let index = self.take_index();
        let found = peek::find(&index, peek::SKETCH, byte);
        self.keep_index(index);
        let Some(found) = found else {
            return;
        };
        let question = match found.definitions.first() {
            Some(definition) => question_about(definition),
            None => format!("what is {}", found.word),
        };
        self.ask_lia(&question);
    }

    /// The panel under the line: the word, what it is and where, and its lines.
    fn peek_panel(&mut self, ui: &mut Ui, editor: &EditorView<'_>) {
        let Some(peek) = &self.looking.peek else {
            return;
        };
        let Some(anchor) = editor.rows.get(peek.line.saturating_sub(1)).copied() else {
            self.looking.peek = None;
            return;
        };
        let view = editor.view;
        // The line it hangs under has been scrolled away: it comes back with the line.
        if anchor.bottom() < view.top() || anchor.top() > view.bottom() {
            return;
        }
        let Some(top) = peek.views.last() else {
            self.looking.peek = None;
            return;
        };
        let depth = peek.views.len();
        let word = top.word.clone();
        let places: Vec<Definition> = top.definitions.clone();
        let chosen = top.chosen.min(places.len().saturating_sub(1));
        let definition = places.get(chosen).cloned();
        let index = self.take_index();
        let shown = definition.as_ref().map(|definition| index.lines(definition)).unwrap_or_default();
        let rows = shown.lines().count().clamp(1, ROWS_AT_MOST);
        let row_height = editor.row_height;
        let body = if definition.is_some() { rows as f32 * row_height + 14.0 } else { 62.0 };
        let height = 40.0 + if places.len() > 1 { 32.0 } else { 0.0 } + body;
        let left = view.left() + editor.gutter + 2.0;
        let width = (view.right() - left - 14.0).clamp(280.0, 820.0);
        let below = anchor.bottom() + 5.0;
        let top_edge = if below + height <= view.bottom() - 4.0 {
            below
        } else if anchor.top() - 5.0 - height >= view.top() {
            anchor.top() - 5.0 - height
        } else {
            (view.bottom() - 4.0 - height).max(view.top())
        };
        let place = Rect::from_min_size(pos2(left, top_edge), vec2(width, height));
        self.places.insert("peek", place);

        let mut close = false;
        let mut back = false;
        let mut go_to: Option<usize> = None;
        let mut ask = false;
        let mut choose: Option<usize> = None;
        let mut deeper: Option<usize> = None;
        egui::Area::new(egui::Id::new("peek"))
            .order(egui::Order::Middle)
            .fixed_pos(place.min)
            .show(ui.ctx(), |ui| {
                // The whole of the panel is its own: a click on it is not a click on the
                // editor under it, and what is in it can be pressed.
                let _ = ui.allocate_rect(place, Sense::click_and_drag());
                let painter = ui.painter();
                painter.rect_filled(place.translate(vec2(0.0, 3.0)), theme::radius(10), egui::Color32::from_black_alpha(120));
                painter.rect_filled(place, theme::radius(10), theme::PANEL_RAISED);
                painter.rect_stroke(
                    place,
                    theme::radius(10),
                    Stroke::new(1.2, theme::with_alpha(theme::EMBER, 0.7)),
                    egui::StrokeKind::Inside,
                );
                let mut inside = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(place.shrink2(vec2(10.0, 6.0)))
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                let ui = &mut inside;
                ui.set_clip_rect(place);
                // The head: the word, what it is, where it is, and what can be done.
                //
                // What can be done is given its room first, from the right, and the words
                // at the left take what is left and end in "…" where that is too little.
                // It used to be laid out from the left, and what did not fit was cut off:
                // in a window of 960 points the cross that puts the panel away was out of
                // sight, and "Ask Lia" was "Ask L" (seen on 21 December 2026). Where even
                // the buttons with their words leave the word no room, they are pictures,
                // and say what they do when the pointer rests on them.
                ui.horizontal(|ui| {
                    ui.set_height(26.0);
                    let room = ui.available_width();
                    let gap = ui.spacing().item_spacing.x;
                    let line_to_go_to = definition
                        .as_ref()
                        .filter(|definition| definition.in_the_sketch())
                        .map(|definition| definition.line);
                    let go_label = line_to_go_to.map(|line| format!("Go to line {line}"));
                    let width_of_buttons = |ui: &Ui, with_words: bool| -> f32 {
                        let word_of = |words: &str| if with_words { words.to_string() } else { String::new() };
                        let mut wide = 20.0 + gap + widgets::button_width(ui, true, &word_of("Ask Lia"));
                        if let Some(label) = &go_label {
                            wide += gap + widgets::button_width(ui, true, &word_of(label));
                        }
                        if depth > 1 {
                            wide += gap + widgets::button_width(ui, true, &word_of("Back"));
                        }
                        wide
                    };
                    let word_font = theme::mono_medium(13.0);
                    let word_wide = widgets::text_width(ui, &word, word_font.clone());
                    let with_words = 16.0 + gap + word_wide.min(150.0) + gap + width_of_buttons(ui, true) <= room;
                    let at_the_right = width_of_buttons(ui, with_words);
                    let at_the_left = (room - 16.0 - gap - at_the_right - gap).max(24.0);

                    let (mark, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                    icons::paint(ui.painter(), mark.shrink(1.0), Icon::Code, theme::EMBER);
                    let name = widgets::one_line(ui, &word, word_font, theme::TEXT, at_the_left);
                    let name_wide = name.size().x;
                    ui.add(egui::Label::new(name).selectable(false));
                    if let Some(definition) = &definition {
                        let rest = at_the_left - name_wide - gap;
                        if rest >= 48.0 {
                            let says = format!("{}, {}", definition.what(), definition.place());
                            let says = widgets::one_line(ui, &says, theme::body(12.0), theme::TEXT_DIM, rest);
                            ui.add(egui::Label::new(says).selectable(false));
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (cross, pressed) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                        icons::paint(ui.painter(), cross.shrink(5.0), Icon::Cross, theme::TEXT_DIM);
                        if pressed
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Put this away (Esc)")
                            .clicked()
                        {
                            close = true;
                        }
                        // A button with its words, or the picture alone with the words
                        // for the pointer.
                        let press = |ui: &mut Ui, icon: Icon, words: &str| -> bool {
                            if with_words {
                                widgets::button(ui, Some(icon), words, Look::Quiet, true).clicked()
                            } else {
                                widgets::button(ui, Some(icon), "", Look::Quiet, true)
                                    .on_hover_text(words)
                                    .clicked()
                            }
                        };
                        if press(ui, Icon::Chat, "Ask Lia") {
                            ask = true;
                        }
                        if let (Some(line), Some(label)) = (line_to_go_to, &go_label) {
                            if press(ui, Icon::Link, label) {
                                go_to = Some(line);
                            }
                        }
                        if depth > 1 && press(ui, Icon::Back, "Back") {
                            back = true;
                        }
                    });
                });
                // Several places: whose it is here could not be worked out, and each is offered.
                if places.len() > 1 {
                    ui.horizontal(|ui| {
                        ui.set_height(26.0);
                        ui.label(
                            egui::RichText::new("It is written in several places:")
                                .font(theme::body(12.0))
                                .color(theme::TEXT_DIM),
                        );
                        for (number, other) in places.iter().enumerate() {
                            let name = if other.owner.is_empty() { other.file.as_str() } else { other.owner.as_str() };
                            let look = if number == chosen { Look::Primary } else { Look::Quiet };
                            if widgets::button(ui, None, name, look, true).clicked() {
                                choose = Some(number);
                            }
                        }
                    });
                }
                ui.add_space(2.0);
                let Some(definition) = &definition else {
                    widgets::words(
                        ui,
                        &format!(
                            "Liyab has no source for {word}. It is a word of Rust itself, or it comes from a crate whose source is not kept beside your sketch. Ask Lia tells you what she knows of it."
                        ),
                        theme::body(12.5),
                        theme::TEXT,
                    );
                    return;
                };
                // Its lines, with the numbers they have in their own file.
                egui::ScrollArea::both()
                    .id_salt(("peek-lines", depth, chosen))
                    .auto_shrink([false, false])
                    .max_height(rows as f32 * row_height + 6.0)
                    .show(ui, |ui| {
                        let job = highlight::job(&shown, editor.font.clone(), None, &[]);
                        let galley = ui.fonts(|fonts| fonts.layout_job(job));
                        let numbers = 44.0;
                        let (area, response) = ui.allocate_exact_size(
                            vec2(numbers + galley.size().x + 12.0, galley.size().y + 4.0),
                            Sense::click(),
                        );
                        let origin = area.min + vec2(numbers, 2.0);
                        let painter = ui.painter();
                        for (row, _) in shown.lines().enumerate() {
                            let line = definition.first + row;
                            let y = origin.y + row as f32 * row_height;
                            let named = line == definition.line;
                            if named {
                                painter.rect_filled(
                                    Rect::from_min_max(pos2(area.left(), y), pos2(area.right().max(ui.clip_rect().right()), y + row_height)),
                                    0,
                                    theme::with_alpha(theme::EMBER, 0.14),
                                );
                            }
                            painter.text(
                                pos2(area.left() + numbers - 12.0, y + row_height / 2.0),
                                Align2::RIGHT_CENTER,
                                line.to_string(),
                                theme::mono(10.5),
                                if named { theme::EMBER } else { theme::TEXT_FAINT },
                            );
                        }
                        painter.galley(origin, galley.clone(), theme::TEXT);
                        // A word of what is shown can be looked into in turn.
                        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                        if response.clicked() {
                            if let Some(point) = response.interact_pointer_pos() {
                                let cursor = galley.cursor_from_pos(point - origin);
                                deeper = Some(byte_of(&shown, cursor.ccursor.index));
                            }
                        }
                        response.on_hover_text("Click a word to look inside it in turn.");
                    });
            });
        // What was pressed, now that the panel is drawn.
        if let (Some(in_shown), Some(definition)) = (deeper, &definition) {
            let byte = start_of(index.text(&definition.file), definition.first) + in_shown;
            match peek::find(&index, &definition.file, byte) {
                Some(found) if !found.definitions.is_empty() => {
                    // Its own name, where it is written, leads nowhere new.
                    let same = found.definitions.len() == 1 && found.definitions[0] == *definition;
                    if !same {
                        if let Some(peek) = &mut self.looking.peek {
                            peek.views.push(View {
                                word: found.word,
                                definitions: found.definitions,
                                chosen: 0,
                            });
                        }
                    }
                }
                Some(found) => self.notice = Some((
                    format!("Liyab has no source for {}: it is a word of Rust itself, or of a crate.", found.word),
                    self.now(),
                )),
                None => {}
            }
        }
        self.keep_index(index);
        if let Some(number) = choose {
            if let Some(view) = self.looking.peek.as_mut().and_then(|peek| peek.views.last_mut()) {
                view.chosen = number;
            }
        }
        if back {
            if let Some(peek) = &mut self.looking.peek {
                peek.views.pop();
            }
        }
        if let Some(line) = go_to {
            let here = self.looking.peek.as_ref().map_or(line, |peek| peek.line);
            if here != line {
                self.looking.came_from.push(here);
            }
            self.looking.peek = None;
            self.jump_to = Some(line);
        }
        if ask {
            let question = match &definition {
                Some(definition) => question_about(definition),
                None => format!("what is {word}"),
            };
            self.ask_lia(&question);
        }
        if close {
            self.looking.peek = None;
        }
    }
}

/// The question that asks Lia about a thing in the way she knows it by: a word of the
/// libraries with the part it belongs to, a line of the sketch by its number.
fn question_about(definition: &Definition) -> String {
    if definition.in_the_sketch() {
        return format!("line {}", definition.line);
    }
    match (definition.kind, definition.owner.as_str()) {
        (peek::Kind::Macro, _) => format!("{}!", definition.name),
        (peek::Kind::Struct, _) => definition.name.clone(),
        (_, "") => definition.name.clone(),
        (_, owner) => format!("{owner}::{}", definition.name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_found_from_a_byte_and_a_byte_from_a_line() {
        let text = "one\ntwo\nthree\n";
        assert_eq!(line_of(text, 0), 1);
        assert_eq!(line_of(text, 3), 1);
        assert_eq!(line_of(text, 4), 2);
        assert_eq!(line_of(text, 999), 4);
        assert_eq!(start_of(text, 1), 0);
        assert_eq!(start_of(text, 3), 8);
        assert_eq!(&text[start_of(text, 2)..][..3], "two");
    }

    #[test]
    fn lia_is_asked_about_a_thing_in_the_words_she_knows_it_by() {
        let board = liyab_core::boards::find("esp32-c3-supermini").unwrap();
        let sketch = "use liyab::prelude::*;\nfn twice(x: u32) -> u32 { x * 2 }\nfn main() {\n    let mut board = Board::start();\n    board.led.toggle();\n    wait_ms(twice(5));\n    println!(\"hi\");\n}\n";
        let index = Index::of(sketch, board);
        let ask = |word: &str| {
            let found = peek::find(&index, peek::SKETCH, sketch.rfind(word).unwrap()).unwrap();
            question_about(&found.definitions[0])
        };
        assert_eq!(ask("toggle"), "Light::toggle");
        assert_eq!(ask("wait_ms"), "wait_ms");
        assert_eq!(ask("println"), "println!");
        assert_eq!(ask("twice"), "line 2");
        assert_eq!(ask("Board"), "Board");
    }
}
