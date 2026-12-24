//! The other files of a sketch: a row of tabs over the editor, and the editor they are written
//! in.
//!
//! The owner asked on 15 December 2026 for "an easy option to generate a data folder for that
//! specific project, so users can make also other file types". What the folder is and how its
//! files get into a program is in `liyab_core::data`. Here is what a person sees of it: every
//! file has a tab beside the sketch, a new one begins with something in it that works, and one
//! button puts the line into the sketch that takes the file in.
//!
//! A sketch with no other files shows none of this but a small plus beside its name: most
//! sketches never need it.
//!
//! What is typed into a file is saved by itself, a moment after the typing stops, and before
//! anything reads it: a build, another file, another sketch. The sketch itself is saved when a
//! person says so. A file beside it has no window that asks, and must not lose anything either.

use crate::app::{App, Origin};
use crate::icons::{self, Icon};
use crate::theme;
use crate::ui_editor::{byte_of, indent_after};
use crate::ui_find::{Asking, Edit};
use crate::widgets::{self, Look, MenuLine};
use egui::text::{CCursor, CCursorRange};
use egui::{pos2, vec2, Align2, CursorIcon, Rect, Sense, Stroke, Ui};
use liyab_core::data::{self, DataFile, Files, Kind};
use liyab_core::edit;
use std::path::PathBuf;

/// How long after the last key a file is saved, in seconds.
const SAVED_AFTER: f64 = 1.0;
/// The height of the row of tabs, and of the strip over the text of a file.
const ROW: f32 = 32.0;
const STRIP: f32 = 34.0;

/// The name the editor of these files has for the window toolkit.
pub fn data_editor_id() -> egui::Id {
    egui::Id::new("data-text")
}

/// The file whose tab is in front, and what the folder holds.
#[derive(Default)]
pub struct Data {
    /// The name of the file that is in front of the sketch. Nothing: the sketch is.
    pub open: Option<String>,
    pub text: String,
    saved: String,
    /// The folder it is kept in. Nothing for a file that an example brought.
    folder: Option<PathBuf>,
    /// Why nothing can be written in it here: it is a picture, or longer than Liyab opens.
    pub closed_because: Option<String>,
    /// When a key was last pressed in it.
    typed_at: f64,
    /// The folder as it was last read, and when.
    read: std::cell::RefCell<Option<(f64, PathBuf, Vec<DataFile>)>>,
    /// The line the cursor is on, and how many letters in.
    pub caret: Option<(usize, usize)>,
}

impl Data {
    pub fn changed(&self) -> bool {
        self.open.is_some() && self.text != self.saved
    }
}

/// The picture of a kind of file.
fn icon_of(kind: Kind) -> Icon {
    match kind {
        Kind::Page => Icon::Code,
        Kind::Style => Icon::Format,
        Kind::Script => Icon::Play,
        Kind::Json => Icon::Symbols,
        Kind::Table => Icon::Pulse,
        Kind::Text => Icon::Sketch,
        Kind::Picture => Icon::Eye,
        Kind::Other => Icon::Archive,
    }
}

fn tint_of(kind: Kind) -> egui::Color32 {
    match kind {
        Kind::Page => theme::EMBER,
        Kind::Style => theme::BLUE,
        Kind::Script => theme::AMBER,
        Kind::Json => theme::VIOLET,
        Kind::Table => theme::GREEN,
        _ => theme::TEXT_DIM,
    }
}

/// How large a file is, for a person.
fn size_of(bytes: u64) -> String {
    match bytes {
        0..=1023 => format!("{bytes} bytes"),
        _ => format!("{:.1} KB", bytes as f64 / 1024.0),
    }
}

impl App {
    /// Where the other files of the program in the editor come from: the folder beside a
    /// sketch, or what an example brought along.
    pub(crate) fn other_files(&self) -> Files {
        match &self.buffer.origin {
            Origin::Sketch(path) => Files::In(data::folder_of(path)),
            Origin::Example(id) => liyab_core::examples::files_of(self.board.family, id),
            Origin::Lesson { lesson, program } => liyab_core::lessons::find(lesson)
                .map_or(Files::None, |lesson| lesson.files_of(program, self.board)),
        }
    }

    /// The folder for the files of the sketch in the editor. Nothing while the program is not
    /// a sketch of the person's own: it has no place beside it yet.
    pub(crate) fn data_folder(&self) -> Option<PathBuf> {
        match &self.buffer.origin {
            Origin::Sketch(path) => Some(data::folder_of(path)),
            _ => None,
        }
    }

    /// The other files of the program in the editor. A folder is read at most twice a second,
    /// and at once after Liyab itself changed something in it.
    pub(crate) fn data_list(&self) -> Vec<DataFile> {
        let folder = match self.other_files() {
            Files::None => return Vec::new(),
            Files::With(files) => {
                return files
                    .into_iter()
                    .map(|(name, holds)| DataFile {
                        kind: Kind::of(&name),
                        bytes: holds.len() as u64,
                        name,
                    })
                    .collect()
            }
            Files::In(folder) => folder,
        };
        let now = self.now();
        if let Some((read, of, files)) = self.data.read.borrow().as_ref() {
            if now - read < 0.5 && *of == folder {
                return files.clone();
            }
        }
        let files = data::list(&folder);
        *self.data.read.borrow_mut() = Some((now, folder, files.clone()));
        files
    }

    /// Liyab changed something in the folder: it is read again at once, and so is the list of
    /// the sketches, which says how many files each has.
    fn data_changed(&self) {
        *self.data.read.borrow_mut() = None;
        self.sketches_changed();
    }

    /// Puts the sketch back in front. What was typed into the file is kept.
    pub(crate) fn data_close(&mut self) {
        self.data_save();
        self.data.open = None;
        self.data.text.clear();
        self.data.saved.clear();
        self.data.closed_because = None;
        self.data.caret = None;
    }

    /// Writes what was typed into the file that is open. Whether all is well.
    pub(crate) fn data_save(&mut self) -> bool {
        if !self.data.changed() {
            return true;
        }
        let (Some(folder), Some(name)) = (self.data.folder.clone(), self.data.open.clone()) else {
            return true;
        };
        match std::fs::write(data::path_of(&folder, &name), &self.data.text) {
            Ok(()) => {
                self.data.saved = self.data.text.clone();
                self.data_changed();
                true
            }
            Err(error) => {
                self.warn(format!("{name} could not be saved: {error}"));
                false
            }
        }
    }

    /// Puts a file of the program in front of the sketch, to be read and written in.
    pub(crate) fn data_open(&mut self, name: &str) {
        self.data_close();
        let files = self.other_files();
        let (folder, read) = match &files {
            Files::None => (None, Err("This program has no other files.".to_string())),
            Files::With(files) => {
                let holds = files.iter().find(|(file, _)| file == name).map(|(_, holds)| holds.clone());
                (None, holds.ok_or_else(|| format!("{name} is not among the files of this program.")))
            }
            Files::In(folder) => {
                let path = data::path_of(folder, name);
                let read = if Kind::of(name).is_text() {
                    data::text_of(&path)
                } else if path.is_file() {
                    Err(Kind::of(name).about().to_string())
                } else {
                    self.warn(format!("{name} is not there any more."));
                    self.data_changed();
                    return;
                };
                (Some(folder.clone()), read)
            }
        };
        self.data.folder = folder;
        self.data.open = Some(name.to_string());
        match read {
            // The line ends of Windows would be two letters to the editor, one of them unseen.
            Ok(text) => {
                self.data.text = text.replace("\r\n", "\n");
                self.data.saved = self.data.text.clone();
            }
            Err(why) => self.data.closed_because = Some(why),
        }
        self.offering = None;
        self.looking.peek = None;
    }

    /// Asks for a new file: what it is, and its name. A program that is no sketch of the
    /// person's own becomes one first, because the file needs a place beside it.
    pub(crate) fn data_new(&mut self) {
        if self.buffer.is_nothing() {
            return;
        }
        if self.data_folder().is_none() {
            if let Err(error) = self.save() {
                self.warn(error);
                return;
            }
        }
        // What is offered is what is not there yet: a page, then its style, then a script.
        let files = self.data_list();
        let is_there = |kind: &Kind| files.iter().any(|file| file.name == kind.first_name());
        let kind = Kind::TO_BEGIN.into_iter().find(|kind| !is_there(kind)).unwrap_or(Kind::Text);
        self.ask(Asking::DataNew { kind, typed: kind.first_name().to_string() });
    }

    /// Why a file of the folder cannot have this name, or nothing when it can. `old` is the name
    /// it has, for one that is to be named anew.
    pub(crate) fn data_name_problem(&self, typed: &str, kind: Kind, old: Option<&str>) -> Option<String> {
        if let Some(why) = data::why_not_named(typed) {
            return Some(why);
        }
        // One that has a name keeps the end that is typed, or has none: what a file is does not
        // change with its name.
        let name = match old {
            Some(old) => data::beside(old, typed),
            None => data::with_its_ending(typed, kind),
        };
        let is_there = self.data_list().iter().any(|file| file.name.eq_ignore_ascii_case(&name));
        let is_itself = old.is_some_and(|old| old.eq_ignore_ascii_case(&name));
        (is_there && !is_itself).then(|| format!("There is a {name} beside this sketch already."))
    }

    /// The kinds a file can begin as, each with its picture. The name follows the kind for as
    /// long as nobody has typed one.
    pub(crate) fn data_kinds(&self, ui: &mut Ui, chosen: &mut Kind, typed: &mut String) {
        const ACROSS: usize = 3;
        let gap = 6.0;
        let wide = (ui.available_width() - gap * (ACROSS - 1) as f32) / ACROSS as f32;
        for row in Kind::TO_BEGIN.chunks(ACROSS) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for kind in row {
                    let (rect, response) = ui.allocate_exact_size(vec2(wide, 54.0), Sense::click());
                    let is_chosen = kind == chosen;
                    let ground = match (is_chosen, response.hovered()) {
                        (true, _) => theme::mix(theme::PANEL_RAISED, tint_of(*kind), 0.18),
                        (false, true) => theme::PANEL_HOVER,
                        (false, false) => theme::PANEL_RAISED,
                    };
                    let edge = if is_chosen { tint_of(*kind) } else { theme::BORDER };
                    ui.painter().rect(rect, theme::radius(8), ground, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                    icons::paint(
                        ui.painter(),
                        Rect::from_center_size(rect.center() - vec2(0.0, 9.0), vec2(15.0, 15.0)),
                        icon_of(*kind),
                        tint_of(*kind),
                    );
                    ui.painter().text(
                        rect.center() + vec2(0.0, 14.0),
                        Align2::CENTER_CENTER,
                        kind.title(),
                        theme::medium(11.5),
                        if is_chosen { theme::TEXT } else { theme::TEXT_DIM },
                    );
                    if response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(kind.about()).clicked() {
                        let is_offered = typed.trim().is_empty() || Kind::TO_BEGIN.iter().any(|kind| kind.first_name() == typed.trim());
                        *chosen = *kind;
                        if is_offered {
                            *typed = kind.first_name().to_string();
                        }
                    }
                }
            });
        }
    }

    /// Makes a file beside the sketch and opens it.
    pub(crate) fn data_make(&mut self, name: &str, kind: Kind) {
        let Some(folder) = self.data_folder() else { return };
        let name = data::with_its_ending(name, kind);
        match data::create(&folder, &name, kind.begins_as()) {
            Ok(_) => {
                self.data_changed();
                self.data_open(&name);
                *self.chosen.entry("data-made".to_string()).or_default() += 1;
                self.note(format!("{name} is kept beside the sketch, in {}.", folder_name(&folder)));
                self.say(format!(
                    "{name} is ready to be written in. One line in the sketch takes it into the program: press Put it into the sketch."
                ));
                let now = self.now();
                self.studio.fidget(liyab_mascot::Pose::Paper, now, 1.8);
            }
            Err(error) => self.warn(error),
        }
    }

    pub(crate) fn data_rename(&mut self, old: &str, new: &str) {
        let Some(folder) = self.data_folder() else { return };
        let was_open = self.data.open.as_deref() == Some(old);
        if was_open {
            self.data_close();
        }
        match data::rename(&folder, old, new) {
            Ok(new) => {
                self.data_changed();
                if was_open {
                    self.data_open(&new);
                }
                // The sketch asks for the file by its name, so its line is changed along with it.
                // Undo in the sketch takes that back, like any other change.
                match data::named_anew(&self.buffer.text, old, &new) {
                    Some((text, lines)) => {
                        self.buffer.text = text;
                        self.note(format!("{old} is called {new} now, and line {} of the sketch says so too.", lines[0]));
                    }
                    None => self.note(format!("{old} is called {new} now.")),
                }
            }
            Err(error) => {
                if was_open {
                    self.data_open(old);
                }
                self.warn(error);
            }
        }
    }

    pub(crate) fn data_delete(&mut self, name: &str) {
        let Some(folder) = self.data_folder() else { return };
        if self.data.open.as_deref() == Some(name) {
            self.data_close();
        }
        let path = data::path_of(&folder, name);
        // A run worked by a script does not fill the Recycle Bin of whoever sits here.
        let done = if self.scripted {
            std::fs::remove_file(&path).map_err(|error| format!("{name} could not be deleted: {error}"))
        } else {
            crate::files::recycle(&path)
        };
        match done {
            Ok(()) => {
                self.data_changed();
                self.note(if self.scripted {
                    format!("{name} was deleted.")
                } else {
                    format!("{name} is in the Recycle Bin of Windows. It can be taken back from there.")
                });
            }
            Err(error) => self.warn(error),
        }
    }

    /// Puts the line into the sketch that takes a file in, and shows it.
    pub(crate) fn data_put_in(&mut self, name: &str) {
        match data::put_into(&self.buffer.text, name) {
            Some((text, line)) => {
                self.data_close();
                let from = edit::line_start(&text, line);
                let to = from + data::line_for(name).len();
                *self.chosen.entry("data-put-in".to_string()).or_default() += 1;
                self.edits.push(Edit::Put {
                    text,
                    // From its end to its beginning: the cursor stands where the line begins, and
                    // a narrow editor shows that part of it.
                    select: (to, from),
                    say: format!("Line {line} takes {name} into the program, as {}.", data::constant_of(name)),
                });
                let now = self.now();
                self.studio.fidget(liyab_mascot::Pose::Yes, now, 1.6);
            }
            None => {
                let line = data::taken_in(&self.buffer.text)
                    .into_iter()
                    .find(|(taken, _)| taken == name)
                    .map(|(_, line)| line);
                self.data_close();
                self.jump_to = line;
            }
        }
    }

    /// Opens the folder in File Explorer, for the pictures and the files that come from
    /// somewhere else.
    pub(crate) fn data_show_folder(&mut self) {
        let Some(folder) = self.data_folder() else {
            self.note("Keep this program as a sketch of your own first: Ctrl+S. Then it has a place for files beside it.");
            return;
        };
        if self.scripted {
            self.note("A script does not open File Explorer.");
            return;
        }
        let made = std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()));
        if let Err(error) = made.and_then(|()| crate::files::open_folder(&folder)) {
            self.warn(error);
        }
    }

    /// A moment after the last key, the file is saved. Called once a frame.
    pub(crate) fn data_keep(&mut self, ctx: &egui::Context) {
        if !self.data.changed() {
            return;
        }
        let waited = self.now() - self.data.typed_at;
        if waited >= SAVED_AFTER {
            self.data_save();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(SAVED_AFTER - waited));
        }
    }

    /// The small plus beside the name of the sketch.
    pub(crate) fn data_plus(&mut self, ui: &mut Ui, place: Rect) {
        self.places.insert("data.new", place);
        let response = ui.interact(place, egui::Id::new("data-plus"), Sense::click());
        let hot = response.hovered();
        if hot {
            ui.painter().rect_filled(place, theme::radius(6), theme::PANEL_HOVER);
        }
        icons::paint(
            ui.painter(),
            Rect::from_center_size(place.center(), vec2(11.0, 11.0)),
            Icon::Plus,
            if hot { theme::TEXT } else { theme::TEXT_DIM },
        );
        let response = response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("A file beside the sketch: a web page, a style, a table of numbers. It goes into the program with one line.");
        if response.clicked() {
            self.act(ui.ctx(), "data-new");
        }
    }

    /// The files of the program side by side, the sketch first. Nothing is drawn for a program
    /// that has no other files.
    pub(crate) fn data_tabs(&mut self, ui: &mut Ui) {
        let files = self.data_list();
        if files.is_empty() && self.data.open.is_none() {
            return;
        }
        let own = self.data_folder().is_some();
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        ui.painter().rect_filled(rect, 0, theme::PANEL);
        ui.painter()
            .line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, theme::BORDER));
        self.places.insert("data.tabs", rect);
        let mut chosen: Option<Option<String>> = None;
        let mut asked: Option<(&'static str, String)> = None;
        let sketch = format!("{}.rs", self.buffer.name);
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(8.0, 0.0))));
        egui::ScrollArea::horizontal()
            .id_salt("data-tabs")
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(&mut row, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let front = self.data.open.clone();
                    if Self::data_tab(ui, Icon::Code, theme::EMBER, &sketch, front.is_none(), false)
                        .on_hover_text("The sketch itself.")
                        .clicked()
                    {
                        chosen = Some(None);
                    }
                    for file in &files {
                        let is_front = front.as_deref() == Some(file.name.as_str());
                        let changed = is_front && self.data.changed();
                        let tab = Self::data_tab(ui, icon_of(file.kind), tint_of(file.kind), &file.name, is_front, changed);
                        let tab = tab.on_hover_text(format!("{}, {}. The right button has more.", file.kind.title(), size_of(file.bytes)));
                        if tab.clicked() {
                            chosen = Some(Some(file.name.clone()));
                        }
                        tab.context_menu(|ui| {
                            if let Some(key) = self.data_menu(ui, own) {
                                asked = Some((key, file.name.clone()));
                                ui.close_menu();
                            }
                        });
                    }
                    let (plus, _) = ui.allocate_exact_size(vec2(26.0, ROW - 4.0), Sense::hover());
                    self.data_plus(ui, plus.shrink2(vec2(1.0, 2.0)));
                });
            });
        match asked {
            Some(("put-in", name)) => self.data_put_in(&name),
            Some(("rename", name)) => self.ask(Asking::DataName { typed: data::last_of(&name).to_string(), old: name }),
            Some(("delete", name)) => self.ask(Asking::DataDelete { name }),
            Some(("folder", _)) => self.data_show_folder(),
            _ => {}
        }
        match chosen {
            Some(Some(name)) if self.data.open.as_deref() != Some(name.as_str()) => self.data_open(&name),
            Some(None) => self.data_close(),
            _ => {}
        }
    }

    /// One tab of the row.
    fn data_tab(ui: &mut Ui, icon: Icon, tint: egui::Color32, name: &str, front: bool, changed: bool) -> egui::Response {
        let font = if front { theme::medium(12.5) } else { theme::body(12.5) };
        let long = widgets::text_width(ui, name, font.clone()).min(220.0);
        let (rect, response) = ui.allocate_exact_size(vec2(long + if changed { 46.0 } else { 36.0 }, ROW - 4.0), Sense::click());
        let hot = response.hovered();
        if front || hot {
            ui.painter().rect_filled(
                rect.shrink2(vec2(0.0, 1.0)),
                theme::radius(6),
                if front { theme::CANVAS } else { theme::PANEL_HOVER },
            );
        }
        if front {
            let under = Rect::from_min_max(pos2(rect.left() + 8.0, rect.bottom() - 2.5), pos2(rect.right() - 8.0, rect.bottom() - 0.5));
            ui.painter().rect_filled(under, 1, theme::EMBER);
        }
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.left_center() + vec2(15.0, 0.0), vec2(12.0, 12.0)),
            icon,
            if front || hot { tint } else { theme::mix(tint, theme::PANEL, 0.35) },
        );
        let ink = if front || hot { theme::TEXT } else { theme::TEXT_DIM };
        widgets::paint_line(ui, rect.left_center() + vec2(26.0, 0.0), name, font, ink, long + 1.0);
        if changed {
            ui.painter().circle_filled(rect.right_center() - vec2(10.0, 0.0), 3.0, theme::EMBER);
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }

    /// The lines of the menu of one of these files. Gives the one that was pressed.
    fn data_menu(&mut self, ui: &mut Ui, own: bool) -> Option<&'static str> {
        ui.set_width(236.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        self.menus.lines.clear();
        let mut chosen = None;
        for (key, icon, text, hint, may) in [
            ("put-in", Icon::Link, "Put it into the sketch", "Writes the line that takes this file into the program, below the use lines.", true),
            ("rename", Icon::Rename, "Rename\u{2026}", "Gives the file another name.", own),
            ("folder", Icon::Search, "Show its folder", "Opens the folder in File Explorer. A picture or any other file can be put there.", own),
            ("", Icon::Minus, "", "", false),
            ("delete", Icon::Trash, "Delete\u{2026}", "Puts it in the Recycle Bin of Windows, after asking.", own),
        ] {
            if key.is_empty() {
                widgets::menu_gap(ui);
                continue;
            }
            self.menus.lines.push(text.to_string());
            let line = MenuLine { danger: key == "delete", ..MenuLine::new(Some(icon), text, "", may) };
            if widgets::menu_line(ui, line).on_hover_text(hint).clicked() && may {
                chosen = Some(key);
            }
        }
        chosen
    }

    /// Does what the menus asked to have done to the text, while a file is in front.
    fn data_edits(&mut self, ctx: &egui::Context) {
        if self.edits.is_empty() {
            return;
        }
        let id = data_editor_id();
        let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        for wanted in std::mem::take(&mut self.edits) {
            let range = state.cursor.char_range().unwrap_or_default();
            let [first, last] = range.sorted();
            let (from, to) = (byte_of(&self.data.text, first.index), byte_of(&self.data.text, last.index));
            let letters = |text: &str, byte: usize| text[..edit::settled(text, byte)].chars().count();
            let put = match wanted {
                Edit::Undo | Edit::Redo => {
                    let mut undoer = state.undoer();
                    let now = (range, self.data.text.clone());
                    let step = if matches!(wanted, Edit::Undo) {
                        undoer.undo(&now).cloned()
                    } else {
                        undoer.redo(&now).cloned()
                    };
                    state.set_undoer(undoer);
                    if let Some((range, text)) = step {
                        self.data.text = text;
                        state.cursor.set_char_range(Some(range));
                    }
                    continue;
                }
                Edit::SelectAll => {
                    let all = self.data.text.chars().count();
                    state
                        .cursor
                        .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(all))));
                    continue;
                }
                Edit::Copy | Edit::Cut => {
                    if from == to {
                        self.note("Nothing is selected. Drag over some text first, or hold Shift and use the arrows.");
                        continue;
                    }
                    let chosen = self.data.text[from..to].to_string();
                    self.to_clipboard(ctx, chosen);
                    if matches!(wanted, Edit::Copy) {
                        self.note("Copied. Ctrl+V puts it in where the cursor is.");
                        continue;
                    }
                    (format!("{}{}", &self.data.text[..from], &self.data.text[to..]), (from, from))
                }
                Edit::Insert(text) => {
                    let after = from + text.len();
                    (format!("{}{text}{}", &self.data.text[..from], &self.data.text[to..]), (after, after))
                }
                Edit::Indent(more) => {
                    let change = edit::indent(&self.data.text, from, to, more);
                    (change.text, (change.from, change.to))
                }
                // What is about the sketch puts the sketch in front first: see `about_the_sketch`.
                _ => continue,
            };
            let (text, select) = put;
            if text == self.data.text {
                continue;
            }
            let after = CCursorRange::two(
                CCursor::new(letters(&text, select.0)),
                CCursor::new(letters(&text, select.1)),
            );
            let mut undoer = state.undoer();
            undoer.add_undo(&(range, self.data.text.clone()));
            self.data.text = text;
            undoer.add_undo(&(after, self.data.text.clone()));
            state.set_undoer(undoer);
            state.cursor.set_char_range(Some(after));
            self.data.typed_at = self.now();
        }
        state.store(ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
    }

    /// The strip over a file: the line that takes it in, and the button that writes it.
    fn data_strip(&mut self, ui: &mut Ui, name: &str) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), STRIP), Sense::hover());
        ui.painter().rect_filled(rect, 0, theme::mix(theme::CANVAS, theme::PANEL_RAISED, 0.55));
        self.places.insert("data.strip", rect);
        let taken = data::taken_in(&self.buffer.text)
            .into_iter()
            .find(|(taken, _)| taken == name)
            .map(|(_, line)| line);
        let (label, icon, look) = match taken {
            Some(_) => ("Show the line", Icon::GoToLine, Look::Bare),
            None => ("Put it into the sketch", Icon::Link, Look::Primary),
        };
        let wide = widgets::button_width(ui, true, label);
        let place = Rect::from_min_size(pos2(rect.right() - wide - 8.0, rect.top() + 3.0), vec2(wide, STRIP - 6.0));
        self.places.insert("data.put-in", place);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(place));
        let pressed = widgets::button(&mut child, Some(icon), label, look, true)
            .on_hover_text("The sketch takes the file in with one line. The compiler reads the file then, and it goes to the board with the program.")
            .clicked();
        let words = match taken {
            Some(line) => format!("Line {line} of the sketch takes it in as {}.", data::constant_of(name)),
            None => data::line_for(name),
        };
        let font = if taken.is_some() { theme::body(12.0) } else { theme::mono(11.5) };
        let room = (place.left() - rect.left() - 40.0).max(20.0);
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.left_center() + vec2(18.0, 0.0), vec2(12.0, 12.0)),
            if taken.is_some() { Icon::Tick } else { Icon::Info },
            if taken.is_some() { theme::GREEN } else { theme::TEXT_DIM },
        );
        widgets::paint_line(ui, rect.left_center() + vec2(32.0, 0.0), &words, font, theme::TEXT_DIM, room);
        if pressed {
            self.data_put_in(name);
        }
    }

    /// The editor of the file that is in front.
    pub(crate) fn data_editor(&mut self, ui: &mut Ui) {
        let Some(name) = self.data.open.clone() else { return };
        self.data_strip(ui, &name);
        if self.data.open.is_none() {
            return;
        }
        self.data_edits(ui.ctx());
        let area = ui.available_rect_before_wrap();
        self.places.insert("editor", area);
        let kind = Kind::of(&name);
        if let Some(why) = self.data.closed_because.clone() {
            self.data_not_shown(ui, area, &name, kind, &why);
            return;
        }
        let is_theirs = self.data.folder.is_none();
        let zoom = self.settings.zoom;
        let font = theme::mono((13.0 * zoom * 2.0).round() / 2.0);
        let gutter = (48.0 * zoom.clamp(0.85, 2.2)).round();
        let number_font = theme::mono((11.0 * zoom).clamp(9.0, 26.0));
        let row_height = ui.fonts(|fonts| fonts.row_height(&font));
        let rows = ((area.height() - 16.0) / row_height).floor().max(4.0) as usize;
        let id = data_editor_id();
        egui::ScrollArea::both()
            .id_salt(("data-scroll", name.as_str()))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(gutter);
                    let mut layouter = |ui: &Ui, text: &str, _wrap: f32| {
                        let job = crate::highlight_web::job(kind, text, font.clone());
                        ui.fonts(|fonts| fonts.layout_job(job))
                    };
                    let mut output = egui::TextEdit::multiline(&mut self.data.text)
                        .id(id)
                        .font(font.clone())
                        .code_editor()
                        .frame(false)
                        .interactive(!is_theirs)
                        .margin(egui::Margin::ZERO)
                        .desired_width(f32::INFINITY)
                        .desired_rows(rows)
                        .lock_focus(true)
                        .layouter(&mut layouter)
                        .show(ui);
                    if output.response.changed() {
                        self.data.typed_at = self.now();
                        let now = self.now();
                        self.studio.typed(now);
                        let cursor = output
                            .cursor_range
                            .filter(|range| range.is_empty())
                            .map(|range| range.primary.ccursor.index);
                        if let Some(cursor) = cursor {
                            let mut moved = cursor;
                            if self.data.text.contains('\t') {
                                let before = self.data.text.chars().take(cursor).filter(|letter| *letter == '\t').count();
                                self.data.text = self.data.text.replace('\t', "    ");
                                moved += 3 * before;
                            } else if ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                                let indent = indent_after(&self.data.text, cursor);
                                let at = byte_of(&self.data.text, cursor);
                                self.data.text.insert_str(at, &indent);
                                moved += indent.len();
                            }
                            if moved != cursor {
                                output.state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(moved))));
                                output.state.clone().store(ui.ctx(), id);
                            }
                        }
                    }
                    self.data.caret = output
                        .cursor_range
                        .map(|range| (range.primary.pcursor.paragraph + 1, range.primary.pcursor.offset + 1));
                    let left = output.galley_pos.x - 14.0;
                    let view = ui.clip_rect();
                    for (line, row) in output.galley.rows.iter().enumerate() {
                        let y = output.galley_pos.y + row.rect.center().y;
                        if y < view.top() - row_height || y > view.bottom() + row_height {
                            continue;
                        }
                        let here = self.data.caret.is_some_and(|(caret, _)| caret == line + 1);
                        ui.painter().text(
                            pos2(left, y),
                            Align2::RIGHT_CENTER,
                            line + 1,
                            number_font.clone(),
                            if here { theme::TEXT_DIM } else { theme::TEXT_FAINT },
                        );
                    }
                });
                ui.add_space(24.0);
            });
        if is_theirs {
            self.data_is_theirs(ui, area);
        }
    }

    /// A line at the foot of a file that came with an example: how to make it one's own.
    fn data_is_theirs(&mut self, ui: &mut Ui, area: Rect) {
        let words = "This file came with the program. Press Save copy above, and the program and its files are yours to change.";
        let place = Rect::from_min_max(pos2(area.left(), area.bottom() - 30.0), area.right_bottom());
        ui.painter().rect_filled(place, 0, theme::PANEL_RAISED);
        widgets::paint_line(
            ui,
            place.left_center() + vec2(16.0, 0.0),
            words,
            theme::body(12.0),
            theme::TEXT_DIM,
            place.width() - 32.0,
        );
    }

    /// What is shown for a file that nobody writes in here.
    fn data_not_shown(&mut self, ui: &mut Ui, area: Rect, name: &str, kind: Kind, why: &str) {
        let place = Rect::from_center_size(area.center() - vec2(0.0, 24.0), vec2((area.width() - 60.0).clamp(180.0, 420.0), 150.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(place)
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );
        let (tile, _) = child.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        child
            .painter()
            .rect_filled(tile, theme::radius(10), theme::with_alpha(tint_of(kind), 0.14));
        icons::paint(child.painter(), tile.shrink(10.0), icon_of(kind), tint_of(kind));
        child.add_space(8.0);
        let bytes = self
            .data_list()
            .into_iter()
            .find(|file| file.name == name)
            .map_or(String::new(), |file| format!(", {}", size_of(file.bytes)));
        widgets::words(&mut child, &format!("{name}{bytes}"), theme::heading(14.0), theme::TEXT);
        child.add_space(4.0);
        widgets::words(&mut child, why, theme::body(12.5), theme::TEXT_DIM);
    }

    /// Whether a line of a menu is about the sketch: the sketch is put in front for it when
    /// one of its files is.
    pub(crate) fn about_the_sketch(key: &str) -> bool {
        matches!(
            key,
            "find" | "replace" | "find-next" | "find-previous" | "find-selection" | "go-to-line" | "comment"
                | "format" | "format-selection" | "symbols" | "step-through" | "definition" | "peek" | "rename"
                | "change-all" | "ask-word" | "run-to-line" | "breakpoint" | "copy-markdown" | "libraries"
                | "manage-libraries"
        )
    }

    /// Types a text at the end of the file in front, for a script. `\n` in it is a new line.
    pub(crate) fn data_type(&mut self, text: &str) {
        if self.data.open.is_none() || self.data.closed_because.is_some() || self.data.folder.is_none() {
            self.warn("No file is in front that can be written in.");
            return;
        }
        self.data.text.push_str(&text.replace("\\n", "\n"));
        self.data.typed_at = self.now();
    }

    /// What a script reads of the files: the tabs, the one in front, and its text.
    pub(crate) fn data_says(&self) -> String {
        let names: Vec<String> = self
            .data_list()
            .into_iter()
            .map(|file| format!("{} ({})", file.name, size_of(file.bytes)))
            .collect();
        let front = match &self.data.open {
            None => "the sketch is in front".to_string(),
            Some(name) => format!(
                "{name} is in front{}{}:\n{}",
                if self.data.changed() { ", changed" } else { "" },
                if self.data.folder.is_none() { ", and came with the program" } else { "" },
                self.data.closed_because.as_deref().unwrap_or(&self.data.text)
            ),
        };
        format!("{} files: {}. {front}", names.len(), names.join(", "))
    }
}

/// The name of a folder, for the bar.
fn folder_name(folder: &std::path::Path) -> String {
    folder.file_name().unwrap_or_default().to_string_lossy().to_string()
}
