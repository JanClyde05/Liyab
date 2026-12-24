//! The menus at the top of the window, and what their lines do.
//!
//! File, Edit, Sketch, Tools and Help stand in a row over the buttons, where the Arduino
//! IDE has them: somebody who comes from there finds Auto format under Tools and Find
//! under Edit, with the keys they know. The right button in the editor has a menu of its
//! own, with the same lines and a few more while the simulator runs.
//!
//! Every line has one name. A click on the line, its keys, a script (`do NAME`) and the
//! light of a lesson (`m.NAME`) all know it by that name, so a lesson can open a menu and
//! point at one line of it, and a test can hold each line to what it says it does.
//!
//! The menus at the top are drawn by Liyab itself and not by the window toolkit: a lesson
//! and a script open one without a click, and read what it says.

use crate::app::{App, FileWanted, Origin, Rail, Side, Tab};
use crate::icons::Icon;
use crate::theme;
use crate::ui_find::{Asking, Edit};
use crate::widgets::{self, MenuLine, Row};
use egui::{pos2, vec2, Align2, CursorIcon, Rect, Sense, Ui};
use liyab_core::boards::{self, Board, Standing};
use liyab_core::lessons;
use std::path::PathBuf;

/// The menus, in the order they stand in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Menu {
    File,
    Edit,
    Sketch,
    Tools,
    Help,
}

impl Menu {
    pub const ALL: [Menu; 5] = [Menu::File, Menu::Edit, Menu::Sketch, Menu::Tools, Menu::Help];

    pub fn title(self) -> &'static str {
        match self {
            Menu::File => "File",
            Menu::Edit => "Edit",
            Menu::Sketch => "Sketch",
            Menu::Tools => "Tools",
            Menu::Help => "Help",
        }
    }

    /// The name a lesson lights it by.
    pub fn place(self) -> &'static str {
        match self {
            Menu::File => "menu.file",
            Menu::Edit => "menu.edit",
            Menu::Sketch => "menu.sketch",
            Menu::Tools => "menu.tools",
            Menu::Help => "menu.help",
        }
    }

    pub fn named(name: &str) -> Option<Menu> {
        Menu::ALL
            .into_iter()
            .find(|menu| menu.title().eq_ignore_ascii_case(name))
    }

    /// What is under it, for the pointer that rests on its word.
    fn about(self) -> &'static str {
        match self {
            Menu::File => "File: a new sketch, open one from anywhere, save it, save it under another name",
            Menu::Edit => "Edit: undo, copy and paste, find and replace, comments, and tidying the sketch",
            Menu::Sketch => "Sketch: verify, upload, step through it, and the libraries it uses",
            Menu::Tools => "Tools: auto format, the serial monitor, the board, the port, and what is installed",
            Menu::Help => "Help: where to begin, the lessons about this window, and Lia",
        }
    }

    /// The lists a menu opens to the side, by the name of their line.
    pub fn cascades(self) -> &'static [&'static str] {
        match self {
            Menu::File => &["sketchbook"],
            Menu::Tools => &["board", "port"],
            _ => &[],
        }
    }
}

/// One line of a menu.
pub struct Line {
    /// The name a click, its keys, a script and a lesson know it by.
    pub key: &'static str,
    /// The part of the window it is, for the light of a lesson.
    pub place: &'static str,
    pub icon: Icon,
    pub text: &'static str,
    /// The keys that do the same.
    pub keys: &'static str,
    /// What it does, in a sentence, for the pointer that rests on it.
    pub hint: &'static str,
}

const fn line(key: &'static str, place: &'static str, icon: Icon, text: &'static str, keys: &'static str, hint: &'static str) -> Line {
    Line { key, place, icon, text, keys, hint }
}

/// Every line of every menu.
pub const LINES: &[Line] = &[
    // File.
    line("new", "m.new", Icon::Plus, "New sketch", "Ctrl+N", "A sketch of your own in the sketchbook. It begins as the bare frame: a place for what runs once, and one for what runs again and again."),
    line("open", "m.open", Icon::Folder, "Open\u{2026}", "Ctrl+O", "A sketch from anywhere on this computer: a memory stick, a folder of your class, your downloads."),
    line("sketchbook", "m.sketchbook", Icon::Sketch, "Sketchbook", "", "The sketches you have kept, to open one."),
    line("examples", "m.examples", Icon::Examples, "Examples", "", "Programs that already work, to start from. Opens their list at the left."),
    line("save", "m.save", Icon::Save, "Save", "Ctrl+S", "Writes what you changed into the file of this sketch. A program that came with Liyab is kept in your sketchbook, as a sketch of your own."),
    line("save-as", "m.save-as", Icon::Save, "Save as\u{2026}", "Ctrl+Shift+S", "Saves it under a name and in a folder you choose. From then on you work on that file."),
    line("folder", "m.folder", Icon::Search, "Show it in its folder", "", "Opens the folder of this sketch in File Explorer, with the sketch marked. For a program that came with Liyab, the sketchbook."),
    line("data-new", "m.data-new", Icon::Plus, "New data file\u{2026}", "", "Makes a file beside the sketch: a web page, a style, a script, a table. One line takes it into the program, and it goes to the board with it."),
    line("data-folder", "m.data-folder", Icon::Archive, "Show the data folder", "", "Opens the folder of those files in File Explorer. A picture, or a file you have already, is put there."),
    line("close", "m.close", Icon::Door, "Close Liyab", "Alt+F4", "Closes the window. Where the sketch has changes that are not saved, it asks first what becomes of them."),
    // Edit.
    line("undo", "m.undo", Icon::Undo, "Undo", "Ctrl+Z", "Takes back the last thing that was changed in the editor."),
    line("redo", "m.redo", Icon::Redo, "Redo", "Ctrl+Y", "Puts back what Undo took away."),
    line("cut", "m.cut", Icon::Cut, "Cut", "Ctrl+X", "Takes what is selected out of the sketch and keeps it, to be pasted somewhere."),
    line("copy", "m.copy", Icon::Copy, "Copy", "Ctrl+C", "Keeps a copy of what is selected, to be pasted somewhere."),
    line("copy-markdown", "m.copy-markdown", Icon::Copy, "Copy for a forum", "Ctrl+Shift+C", "Copies what is selected, or the whole sketch, between two fences that say it is Rust. A forum, a chat or a README that reads Markdown then keeps its lines and its spaces."),
    line("paste", "m.paste", Icon::Paste, "Paste", "Ctrl+V", "Puts in what was cut or copied last, where the cursor is."),
    line("select-all", "m.select-all", Icon::SelectAll, "Select all", "Ctrl+A", "Selects the whole sketch."),
    line("go-to-line", "m.go-to-line", Icon::GoToLine, "Go to line\u{2026}", "Ctrl+L", "Asks for the number of a line and puts the cursor there. The compiler names its errors by line."),
    line("comment", "m.comment", Icon::Comment, "Comment or uncomment", "Ctrl+/", "Puts // before the lines that are selected, so that Rust skips them, or takes it off again. A quick way to switch a line off and see what changes."),
    line("indent", "m.indent", Icon::IndentMore, "Indent more", "Tab", "Moves the lines that are selected four spaces in. Ctrl+] does the same."),
    line("outdent", "m.outdent", Icon::IndentLess, "Indent less", "Shift+Tab", "Moves the lines that are selected four spaces out. Ctrl+[ does the same."),
    line("format", "m.format", Icon::Format, "Auto format", "Ctrl+T", "Has rustfmt write the sketch the way most Rust is written: its spaces, its line breaks and how far in each line stands. What the sketch does is not changed."),
    line("find", "m.find", Icon::Search, "Find\u{2026}", "Ctrl+F", "Looks for a text in the sketch and marks every place it stands."),
    line("find-next", "m.find-next", Icon::ChevronDown, "Find next", "F3", "On to the next place the text stands. Ctrl+G does the same."),
    line("find-previous", "m.find-previous", Icon::ChevronUp, "Find previous", "Shift+F3", "Back to the place before. Ctrl+Shift+G does the same."),
    line("find-selection", "m.find-selection", Icon::Target, "Find what is selected", "Ctrl+E", "Looks for the text that is selected, or for the word the cursor is on."),
    line("replace", "m.replace", Icon::Replace, "Replace\u{2026}", "Ctrl+H", "Looks for a text and writes another in its place: one place at a time, or all at once."),
    line("larger", "m.larger", Icon::Plus, "Larger text", "Ctrl+Plus", "Makes the text of the editor larger. Ctrl and the wheel of the mouse does the same."),
    line("smaller", "m.smaller", Icon::Minus, "Smaller text", "Ctrl+Minus", "Makes the text of the editor smaller. Ctrl+0 puts it back to its ordinary size."),
    // Sketch.
    line("verify", "m.verify", Icon::Verify, "Verify", "Ctrl+R", "Builds the sketch without touching the board. The compiler says what it finds wrong."),
    line("upload", "m.upload", Icon::Upload, "Upload", "Ctrl+U", "Builds the sketch, then replaces the program on the board with it."),
    line("step-through", "m.step-through", Icon::Debug, "Step through it", "F10", "Runs the sketch on this computer, a step at a time, with every value in view. No board is touched."),
    line("symbols", "m.symbols", Icon::Symbols, "Go to a part of the sketch\u{2026}", "Ctrl+Shift+O", "Lists the functions and the fixed values of the sketch, to go to one."),
    line("libraries", "m.libraries", Icon::Crate, "Add a library\u{2026}", "Ctrl+Shift+I", "Opens the list of libraries at the left: the Liyab libraries, and crates from crates.io."),
    line("program", "m.program", Icon::Boards, "Show the built program", "", "Opens the folder with the file Verify made: the program as the chip takes it."),
    line("project", "m.project", Icon::Folder, "Show the project", "", "Opens the Cargo project Liyab writes around the sketch. It is a normal project: cargo builds it without Liyab."),
    // Tools. Auto format stands here as well, where the Arduino IDE has it.
    line("archive", "m.archive", Icon::Archive, "Archive the sketch", "", "Packs the sketch, and the project Liyab writes around it, into one ZIP file beside the sketch: to hand in, to send, or to keep as it is today."),
    line("manage-libraries", "m.manage-libraries", Icon::Crate, "Manage libraries", "Ctrl+Shift+I", "Opens the list of libraries at the left: which this sketch uses, and which there are."),
    line("monitor", "m.monitor", Icon::Terminal, "Serial monitor", "Ctrl+Shift+M", "Opens the Serial tab under the editor and listens to the board: what it writes with println! appears there."),
    line("plotter", "m.plotter", Icon::Pulse, "Serial plotter", "", "Draws the numbers the board writes as lines over time, wide, beside what it says. A line such as t=24.5 h=61 gives two lines, named t and h."),
    line("board", "m.board", Icon::Boards, "Board", "", "The board the sketch is built for."),
    line("port", "m.port", Icon::Plug, "Port", "", "The port the board is plugged into."),
    line("board-info", "m.board-info", Icon::Info, "Get board info", "", "Says what Windows knows of the board on the chosen port, without opening the port: the numbers of its maker, its own number, and which board Liyab takes it for."),
    line("installed", "m.installed", Icon::Tools, "What is installed", "", "Opens the list of what Liyab found on this computer: which Rust, and which tools."),
    line("motion", "m.motion", Icon::Tick, "Reduce motion", "", "Stills what moves: the pointer of a lesson, the glow of a list, Lia's fidgeting."),
    line("opening", "m.opening", Icon::Tick, "Skip the opening", "", "Starts Liyab without its opening."),
    line("voice", "m.voice", Icon::Voice, "Lia's voice", "", "Whether Lia speaks. The button with the loudspeaker at the top does the same."),
    // Help.
    line("first-lesson", "m.first-lesson", Icon::Lessons, "The first lesson", "", "Begins the course at its beginning: what Liyab is, in four minutes."),
    line("window-lessons", "m.window-lessons", Icon::Spark, "Lessons about this window", "", "Opens the shelf of lessons that go through Liyab itself, part by part."),
    line("menus-lesson", "m.menus-lesson", Icon::Help, "The menus, line by line", "", "The lesson that goes through these menus."),
    line("keys-lesson", "m.keys-lesson", Icon::Keys, "The keys of Liyab", "", "The lesson on the keys that do things without the mouse."),
    line("ask", "m.ask", Icon::Chat, "Ask Lia", "", "Opens Ask at the right, where a question is typed in your own words."),
    line("intro", "m.intro", Icon::Play, "Play the opening", "", "Plays the opening of Liyab again."),
    line("about", "m.about", Icon::Info, "About Liyab IDE", "", "What this is, which version, and who made it."),
    // The right button in the editor.
    line("definition", "m.definition", Icon::Target, "Go to definition", "F12", "Goes to where this word is written, when that is in the sketch. Alt and the left arrow comes back."),
    line("peek", "m.peek", Icon::Eye, "Peek: look inside it", "Alt+F12", "Opens what this word stands for under its line: in your sketch, or in the Liyab libraries."),
    line("rename", "m.rename", Icon::Rename, "Rename\u{2026}", "F2", "Gives this name another name, in every place it stands."),
    line("change-all", "m.change-all", Icon::Replace, "Change all occurrences\u{2026}", "Ctrl+F2", "Changes this word in every place it stands in the sketch, also in what comments say and inside strings."),
    line("format-selection", "m.format-selection", Icon::Format, "Format the selection", "", "Has rustfmt tidy only the lines that are selected. The rest of the sketch stays as you wrote it."),
    line("ask-word", "m.ask-word", Icon::Chat, "Ask Lia about it", "", "Asks Lia what this word is, in Ask at the right."),
    line("run-to-line", "m.run-to-line", Icon::RunTo, "Run to this line", "Ctrl+F10", "Runs the simulator on from where it is until the program comes to this line, and stops there."),
    line("breakpoint", "m.breakpoint", Icon::Breakpoint, "Break here", "F9", "Marks this line with a red dot: Play stops when the program comes to it. The same again takes the mark off."),
];

/// What is done in the window with a button that is no line of a menu, by the name a step of a
/// lesson asks for it with `did:chose`: a file made beside the sketch, and its line put in.
#[cfg(test)]
pub const ALSO_DONE: &[&str] = &["data-made", "data-put-in"];

/// A line by its name.
pub fn line_named(key: &str) -> Option<&'static Line> {
    LINES.iter().find(|line| line.key == key)
}

/// The lines of each menu at the top, in the order they stand in. An empty name is the
/// thin line between two groups.
pub fn lines_of(menu: Menu) -> &'static [&'static str] {
    match menu {
        Menu::File => &[
            "new", "open", "sketchbook", "examples", "", "save", "save-as", "recent", "", "data-new", "data-folder", "",
            "folder", "close",
        ],
        Menu::Edit => &[
            "undo", "redo", "", "cut", "copy", "copy-markdown", "paste", "select-all", "", "go-to-line", "comment",
            "indent", "outdent", "format", "", "find", "find-next", "find-previous", "find-selection", "replace", "",
            "larger", "smaller",
        ],
        Menu::Sketch => &["verify", "upload", "step-through", "", "symbols", "libraries", "", "program", "project"],
        Menu::Tools => &[
            "format", "archive", "manage-libraries", "monitor", "plotter", "", "board", "port", "board-info", "",
            "installed", "", "motion", "opening", "voice",
        ],
        Menu::Help => &["first-lesson", "window-lessons", "menus-lesson", "keys-lesson", "ask", "", "intro", "about"],
    }
}

/// What was chosen in a menu.
enum Chosen {
    Line(&'static str),
    Recent(PathBuf),
    Sketch(PathBuf),
    Board(&'static Board),
    Port(String),
}

/// The menus at the top, from frame to frame.
#[derive(Default)]
pub struct Menus {
    pub open: Option<Menu>,
    /// The list that is open beside the menu, by the name of its line.
    pub cascade: Option<&'static str>,
    cascade_row: Option<Rect>,
    /// When the menu was opened: it comes in over a tenth of a second.
    since: f64,
    /// Since when the pointer has been on another line than the one whose list is open.
    away_since: Option<f64>,
    /// What the open menu says, a line each. A script reads it.
    pub lines: Vec<String>,
    words: [Option<Rect>; 5],
    panel: Option<Rect>,
    cascade_panel: Option<Rect>,
    /// What a script or a step of a lesson asked for: a menu to open, with the list
    /// beside it or without, or every menu to be put away.
    pub wanted: Option<Option<(Menu, Option<&'static str>)>>,
    /// Where the menu of the right button was opened: the byte of the sketch, when a
    /// word stands there, and the line.
    pub target: Option<(Option<usize>, usize)>,
}

impl Menus {
    pub fn close(&mut self) {
        self.open = None;
        self.cascade = None;
        self.cascade_row = None;
        self.panel = None;
        self.cascade_panel = None;
        self.away_since = None;
    }

    /// What a script reads of it: which menu is open, and every line of it.
    pub fn says(&self) -> String {
        match self.open {
            Some(menu) => format!(
                "{}{}\n{}",
                menu.title(),
                self.cascade.map(|name| format!(" > {name}")).unwrap_or_default(),
                self.lines.join("\n")
            ),
            None => "closed".to_string(),
        }
    }
}

/// Where a menu has more lines than its room shows, its foot fades out and an arrow says
/// so. A menu that is merely cut off looks like all there is: in a window 540 points high
/// the Edit menu ended at "Find what is selected", with Replace and the two sizes of text
/// under it where nobody could know of them, and the list of boards ended at its eighth
/// (seen on 21 December 2026). The wheel and the touchpad move it, as they did.
///
/// The arrow stands in a narrow band of the ground of its own, and the lines go out
/// above that band: drawn straight onto the last line, it stood on the last letter of
/// whatever that line said.
fn more_below<R>(ui: &Ui, scrolled: &egui::scroll_area::ScrollAreaOutput<R>) {
    let below = scrolled.content_size.y - scrolled.state.offset.y - scrolled.inner_rect.height();
    if below <= 8.0 {
        return;
    }
    const BAND: f32 = 13.0;
    const FADE: f32 = 20.0;
    let ground = ui.visuals().window_fill();
    let edge = scrolled.inner_rect;
    let band = egui::Rect::from_min_max(pos2(edge.left(), edge.bottom() - BAND), edge.max);
    let fade = egui::Rect::from_min_max(pos2(edge.left(), band.top() - FADE), band.right_top());
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(fade.left_top(), theme::with_alpha(ground, 0.0));
    mesh.colored_vertex(fade.right_top(), theme::with_alpha(ground, 0.0));
    mesh.colored_vertex(fade.left_bottom(), ground);
    mesh.colored_vertex(fade.right_bottom(), ground);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().rect_filled(band, 0.0, ground);
    crate::icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(band.center(), vec2(12.0, 12.0)),
        Icon::ChevronDown,
        theme::TEXT_DIM,
    );
}

impl App {
    fn open_menu(&mut self, menu: Menu, cascade: Option<&'static str>) {
        if self.menus.open != Some(menu) {
            self.menus.since = self.now();
        }
        self.menus.open = Some(menu);
        self.menus.cascade = cascade;
        self.menus.cascade_row = None;
        self.menus.cascade_panel = None;
        self.menus.away_since = None;
    }

    /// The words of the menus, in their row at the top.
    pub(crate) fn menu_words(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let moving = ctx.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
        let mut all: Option<Rect> = None;
        for menu in Menu::ALL {
            let font = theme::medium(12.5);
            let width = widgets::text_width(ui, menu.title(), font.clone()) + 18.0;
            let (rect, response) = ui.allocate_exact_size(vec2(width, 22.0), Sense::click());
            let open = self.menus.open == Some(menu);
            let hot = response.hovered();
            if ui.is_rect_visible(rect) {
                let lit = ctx.animate_bool_with_time(response.id.with("lit"), open || hot, 0.08);
                if lit > 0.0 {
                    let ground = if open { theme::PANEL_HOVER } else { theme::PANEL_RAISED };
                    ui.painter()
                        .rect_filled(rect, theme::radius(6), theme::with_alpha(ground, lit));
                }
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    menu.title(),
                    font,
                    if open || hot { theme::TEXT } else { theme::TEXT_DIM },
                );
            }
            self.places.insert(menu.place(), rect);
            if menu == Menu::File {
                // The name the first lessons light it by, from when it was a button.
                self.places.insert("file", rect);
            }
            self.menus.words[menu as usize] = Some(rect);
            all = Some(all.map_or(rect, |all| all.union(rect)));
            let response = response.on_hover_cursor(CursorIcon::PointingHand);
            crate::studio::touched(&response, match menu {
                Menu::File => Icon::Folder,
                Menu::Edit => Icon::Rename,
                Menu::Sketch => Icon::Code,
                Menu::Tools => Icon::Tools,
                Menu::Help => Icon::Help,
            });
            if response.clicked() {
                if open {
                    self.menus.close();
                } else {
                    self.open_menu(menu, None);
                }
            } else if hot && moving && self.menus.open.is_some() && !open {
                // With one menu open, the pointer on the word of another opens that one.
                self.open_menu(menu, None);
            }
            if self.menus.open.is_none() {
                response.on_hover_text(menu.about());
            }
        }
        if let Some(all) = all {
            self.places.insert("menus", all);
        }
    }

    /// The menu that is open, under its word, and the list beside it.
    pub(crate) fn menu_panels(&mut self, ctx: &egui::Context) {
        if let Some(wanted) = self.menus.wanted.take() {
            match wanted {
                Some((menu, cascade)) => self.open_menu(menu, cascade),
                None => self.menus.close(),
            }
        }
        let Some(menu) = self.menus.open else {
            return;
        };
        // A press anywhere else puts it away.
        let pressed = ctx.input(|input| {
            if input.pointer.any_pressed() {
                input.pointer.interact_pos()
            } else {
                None
            }
        });
        if let Some(at) = pressed {
            let inside = self.menus.panel.is_some_and(|panel| panel.contains(at))
                || self.menus.cascade_panel.is_some_and(|panel| panel.contains(at))
                || self.menus.words.iter().flatten().any(|word| word.contains(at));
            if !inside {
                self.menus.close();
                return;
            }
        }
        let Some(word) = self.menus.words[menu as usize] else {
            return;
        };
        let screen = ctx.screen_rect();
        let now = self.now();
        let shown = if self.settings.reduced_motion {
            1.0
        } else {
            (((now - self.menus.since) / 0.11) as f32).clamp(0.0, 1.0)
        };
        let eased = 1.0 - (1.0 - shown).powi(3);
        let width = 296.0;
        let at = pos2(
            word.left().min(screen.right() - width - 22.0).max(screen.left() + 4.0),
            word.bottom() + 5.0 - (1.0 - eased) * 6.0,
        );
        let room = (screen.bottom() - word.bottom() - 34.0).max(120.0);
        self.menus.lines.clear();
        let mut chosen: Option<Chosen> = None;
        // The window toolkit gives a part that floats 400 points of height unless it is
        // told otherwise, and remembers how high it was: the menu is told each time how
        // much room there is under its word, and scrolls only when that is too little.
        let drawn = egui::Area::new(egui::Id::new(("menu-panel", menu)))
            .order(egui::Order::Foreground)
            .fixed_pos(at)
            .default_size(vec2(width + 14.0, room + 14.0))
            .show(ctx, |ui| {
                ui.set_opacity(eased);
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(width);
                    ui.set_max_height(room);
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let scrolled = egui::ScrollArea::vertical().max_height(room).show(ui, |ui| {
                        chosen = self.menu_lines(ui, menu);
                    });
                    more_below(ui, &scrolled);
                });
            });
        let panel = drawn.response.rect;
        self.menus.panel = Some(panel);
        self.places.insert("menu.panel", panel);

        // The list beside it: the boards, the ports, the sketches of the sketchbook.
        self.menus.cascade_panel = None;
        if let (Some(name), Some(row)) = (self.menus.cascade, self.menus.cascade_row) {
            let wide = if name == "sketchbook" { 250.0 } else { 318.0 };
            let left = if panel.right() + wide + 18.0 <= screen.right() {
                panel.right() + 3.0
            } else {
                (panel.left() - wide - 17.0).max(screen.left() + 4.0)
            };
            let high = (screen.bottom() - 70.0).min(452.0);
            let top = (row.top() - 7.0).min(screen.bottom() - high - 30.0).max(word.bottom() + 5.0);
            let beside = egui::Area::new(egui::Id::new(("menu-cascade", name)))
                .order(egui::Order::Foreground)
                .fixed_pos(pos2(left, top))
                .default_size(vec2(wide + 14.0, high + 14.0))
                .show(ctx, |ui| {
                    ui.set_opacity(eased);
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width(wide);
                        ui.set_max_height(high);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        let scrolled = egui::ScrollArea::vertical().max_height(high).show(ui, |ui| {
                            let picked = match name {
                                "board" => self.board_cascade(ui),
                                "port" => self.port_cascade(ui),
                                _ => self.sketchbook_cascade(ui),
                            };
                            if picked.is_some() {
                                chosen = picked;
                            }
                        });
                        more_below(ui, &scrolled);
                    });
                });
            self.menus.cascade_panel = Some(beside.response.rect);
            self.places.insert("menu.beside", beside.response.rect);
        }
        if shown < 1.0 {
            ctx.request_repaint();
        }
        let Some(chosen) = chosen else {
            return;
        };
        self.menus.close();
        match chosen {
            Chosen::Line(key) => {
                self.act(ctx, key);
            }
            Chosen::Recent(path) => self.open_from(&path),
            Chosen::Sketch(path) => self.open_sketch_asked(&path),
            Chosen::Board(board) => self.choose_board(board),
            Chosen::Port(name) => {
                if self.is_locked(&name) {
                    self.note(Self::locked_words(&name));
                } else {
                    self.port = name;
                }
            }
        }
    }

    /// The lines of a menu at the top. Gives the one that was pressed.
    fn menu_lines(&mut self, ui: &mut Ui, menu: Menu) -> Option<Chosen> {
        let mut chosen = None;
        for key in lines_of(menu) {
            match *key {
                "" => widgets::menu_gap(ui),
                // The files of last time, newest first. One that is gone says so when it
                // is asked for, and leaves the list.
                "recent" => {
                    let recent: Vec<PathBuf> = self
                        .settings
                        .recent
                        .iter()
                        .take(crate::files::SHOWN)
                        .map(PathBuf::from)
                        .collect();
                    if recent.is_empty() {
                        continue;
                    }
                    widgets::menu_gap(ui);
                    widgets::section(ui, "Recent");
                    for path in recent {
                        let name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().to_string())
                            .unwrap_or_default();
                        let folder = crate::files::short_folder(&path);
                        self.menus.lines.push(format!("Recent: {name}"));
                        let line = MenuLine::new(Some(Icon::Sketch), &name, &folder, true);
                        if widgets::menu_line(ui, line)
                            .on_hover_text(path.display().to_string())
                            .clicked()
                        {
                            chosen = Some(Chosen::Recent(path));
                        }
                    }
                }
                key => {
                    if self.line(ui, key) {
                        chosen = Some(Chosen::Line(key));
                    }
                }
            }
        }
        chosen
    }

    /// Draws one line of a menu by its name. Whether it was pressed.
    pub(crate) fn line(&mut self, ui: &mut Ui, key: &'static str) -> bool {
        let Some(line) = line_named(key) else {
            return false;
        };
        let ctx = ui.ctx().clone();
        let enabled = self.can(&ctx, key);
        let text = self.line_text(key).unwrap_or_else(|| line.text.to_string());
        let ticked = self.ticked(key);
        let more = matches!(key, "sketchbook" | "board" | "port");
        let icon = match ticked {
            Some(true) => Some(Icon::Tick),
            Some(false) => None,
            None => Some(line.icon),
        };
        let response = widgets::menu_line(
            ui,
            MenuLine {
                icon,
                text: &text,
                beside: line.keys,
                enabled,
                more,
                open: more && self.menus.cascade == Some(key),
                danger: false,
            },
        );
        self.places.insert(line.place, response.rect);
        self.menus.lines.push(format!(
            "{text}{}{}{}",
            if line.keys.is_empty() { String::new() } else { format!(" [{}]", line.keys) },
            match ticked {
                Some(true) => " (on)",
                Some(false) => " (off)",
                None => "",
            },
            if enabled { "" } else { " (not now)" }
        ));
        if more && self.menus.cascade == Some(key) {
            self.menus.cascade_row = Some(response.rect);
        }
        let moving = ctx.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
        if response.hovered() {
            let now = self.now();
            if more && enabled {
                if moving || response.clicked() {
                    self.menus.cascade = Some(key);
                    self.menus.cascade_row = Some(response.rect);
                }
                self.menus.away_since = None;
            } else if self.menus.cascade.is_some() && self.menus.panel.is_some_and(|panel| panel.contains(response.rect.center())) {
                // The list beside the menu is put away once the pointer has stayed on
                // another line: on its way to the list it crosses others.
                match self.menus.away_since {
                    Some(since) if now - since > 0.3 => {
                        self.menus.cascade = None;
                        self.menus.cascade_row = None;
                        self.menus.away_since = None;
                    }
                    Some(_) => ctx.request_repaint(),
                    None => self.menus.away_since = Some(now),
                }
            }
        }
        let response = if line.hint.is_empty() {
            response
        } else {
            response.on_hover_text(line.hint)
        };
        response.clicked() && !more
    }

    /// What a line says when that depends on how things stand.
    fn line_text(&self, key: &str) -> Option<String> {
        let is_sketch = matches!(self.buffer.origin, Origin::Sketch(_));
        Some(match key {
            "save" if !is_sketch => "Save copy".to_string(),
            "folder" if !is_sketch => "Open the sketchbook folder".to_string(),
            "verify" if self.building() => "Stop the build".to_string(),
            "board" => format!("Board: {}", self.board.name),
            "port" if self.port.is_empty() => "Port: none".to_string(),
            "port" => format!("Port: {}", self.port),
            "plotter" if self.workspace.plot_wide => "Serial plotter, narrow again".to_string(),
            "breakpoint" => {
                let line = self.target_line()?;
                if self.studio.debug.stops.contains(&line) {
                    format!("Take the breakpoint off line {line}")
                } else {
                    format!("Break at line {line}")
                }
            }
            "run-to-line" => format!("Run to line {}", self.target_line()?),
            _ => return None,
        })
    }

    /// Whether a line is one that is on or off, and which it is.
    fn ticked(&self, key: &str) -> Option<bool> {
        match key {
            "motion" => Some(self.settings.reduced_motion),
            "opening" => Some(self.settings.skip_intro),
            "voice" => Some(!self.settings.muted),
            _ => None,
        }
    }

    /// The line the menu of the right button was opened on, or the one the cursor is on.
    pub(crate) fn target_line(&self) -> Option<usize> {
        match self.menus.target {
            Some((_, line)) => Some(line),
            None => self.workspace.caret.map(|(line, _)| line),
        }
    }

    /// The byte of the sketch the menu of the right button was opened on, when a word
    /// stands there. Without that menu: where what is selected begins, or where the
    /// cursor is. A cursor that stands just behind a word is on that word, as it is in
    /// every editor: that is where it is left after the word was typed.
    pub(crate) fn target_byte(&self) -> Option<usize> {
        if let Some((byte, _)) = self.menus.target {
            return byte;
        }
        let text = &self.buffer.text;
        let (from, to) = self.workspace.selection;
        let at = if from != to { from } else { self.byte_at_the_cursor()? };
        if liyab_core::peek::word_at(text, at).is_some() {
            return Some(at);
        }
        let before = text[..at.min(text.len())].char_indices().next_back().map(|(byte, _)| byte)?;
        liyab_core::peek::word_at(text, before).map(|_| before)
    }

    /// Puts away the menu of the right button, whichever is open. The window toolkit
    /// keeps what it knows of that menu under a name of its own. The toolkit is held
    /// at one version (`Cargo.toml`), and a script sees that a menu put away so is away.
    pub(crate) fn close_right_button_menu(ctx: &egui::Context) {
        egui::menu::BarState::default().store(ctx, egui::Id::new("__egui::context_menu"));
    }

    /// Whether a line can be pressed now.
    pub(crate) fn can(&self, ctx: &egui::Context, key: &str) -> bool {
        let something = !self.buffer.is_nothing();
        let is_sketch = matches!(self.buffer.origin, Origin::Sketch(_));
        let word_there = || {
            self.target_byte()
                .and_then(|byte| liyab_core::peek::word_at(&self.buffer.text, byte))
                .is_some()
        };
        match key {
            "save" => something && (!is_sketch || self.buffer.changed() || self.data.changed()),
            "data-new" | "data-folder" => something,
            "undo" | "redo" | "cut" | "copy" if self.data.open.is_some() => true,
            "save-as" | "select-all" | "go-to-line" | "comment" | "indent" | "outdent" | "format" | "find"
            | "replace" | "copy-markdown" | "paste" | "symbols" | "step-through" | "verify" | "upload"
            | "archive" => something,
            "undo" | "redo" | "cut" | "copy" | "format-selection" => something && self.editor_can(ctx, key),
            "find-next" | "find-previous" => something && !self.find.query.is_empty(),
            "find-selection" => something,
            "program" => self.program_built().is_some(),
            "project" => self
                .paths
                .build_dir(self.board.id, &self.buffer.project_name())
                .is_dir(),
            "definition" | "peek" | "rename" | "change-all" | "ask-word" => something && word_there(),
            "run-to-line" | "breakpoint" => something && self.target_line().is_some(),
            "sketchbook" => !self.sketches().is_empty(),
            _ => true,
        }
    }

    /// Does what a line of a menu does, by its name: for a click, for its keys and for a
    /// script. False when there is no such line.
    pub fn act(&mut self, ctx: &egui::Context, key: &str) -> bool {
        let Some(line) = line_named(key) else { return false; };
        if !self.can(ctx, key) {
            // Its keys were pressed, or a script named it, when it cannot be done.
            if let Some(why) = self.why_not(key) {
                self.warn(why);
            }
            return true;
        }
        self.studio.touch(line.icon, self.now());
        // What is about the sketch puts the sketch in front.
        if self.data.open.is_some() && Self::about_the_sketch(key) {
            self.data_close();
        }
        match key {
            "new" => self.new_sketch(),
            "open" => self.file_wanted = Some(FileWanted::Open),
            "sketchbook" => self.rail = Some(Rail::Sketches),
            "examples" => {
                self.workspace.focus = false;
                self.rail = Some(Rail::Examples);
            }
            "save" => self.save_and_say(),
            "save-as" => self.file_wanted = Some(FileWanted::SaveAs),
            "folder" => self.show_where_it_is_kept(),
            "data-new" => self.data_new(),
            "data-folder" => self.data_show_folder(),
            "close" => self.leave(ctx),
            "undo" => self.edits.push(Edit::Undo),
            "redo" => self.edits.push(Edit::Redo),
            "cut" => self.edits.push(Edit::Cut),
            "copy" => self.edits.push(Edit::Copy),
            "copy-markdown" => self.edits.push(Edit::CopyForAForum),
            "paste" => self.paste(ctx),
            "select-all" => self.edits.push(Edit::SelectAll),
            "go-to-line" => self.ask(Asking::Line { typed: String::new() }),
            "comment" => self.edits.push(Edit::Comment),
            "indent" => self.edits.push(Edit::Indent(true)),
            "outdent" => self.edits.push(Edit::Indent(false)),
            "format" => self.format(ctx, false),
            "format-selection" => self.format(ctx, true),
            "find" => self.open_find(ctx, false),
            "replace" => self.open_find(ctx, true),
            "find-next" => self.find_step(1),
            "find-previous" => self.find_step(-1),
            "find-selection" => self.find_what_is_selected(ctx),
            "larger" => self.zoom_by(0.1),
            "smaller" => self.zoom_by(-0.1),
            "verify" => {
                if self.building() {
                    self.stop();
                } else {
                    self.verify(false);
                }
            }
            "upload" => self.verify(true),
            "step-through" => self.start_debug(),
            "symbols" => self.ask(Asking::Symbols { filter: String::new(), chosen: 0 }),
            "libraries" | "manage-libraries" => {
                self.workspace.focus = false;
                self.rail = Some(Rail::Libraries);
            }
            "program" => self.show_the_program(),
            "project" => self.show_the_project(),
            "archive" => self.archive(),
            "monitor" => {
                self.open_tab(Tab::Serial);
                // A person who asks for the monitor wants it to listen. A script opens
                // a port only in a run that may: see `Command::Monitor`.
                if !self.scripted && self.monitor.is_none() && !self.port.is_empty() {
                    self.open_monitor();
                }
            }
            "plotter" => {
                self.workspace.plot_wide = !self.workspace.plot_wide;
                self.open_tab(Tab::Serial);
                self.note(if self.workspace.plot_wide {
                    "The plotter has the wide part of the Serial tab now. It draws every number the board writes."
                } else {
                    "The plotter is narrow again, beside what the board writes."
                });
            }
            "board" | "port" => {
                self.menus.wanted = Some(Some((Menu::Tools, line_named(key).map(|line| line.key))));
            }
            "board-info" => self.board_info(),
            "installed" => {
                self.workspace.focus = false;
                self.rail = Some(Rail::Tools);
            }
            "motion" => self.settings.reduced_motion = !self.settings.reduced_motion,
            "opening" => self.settings.skip_intro = !self.settings.skip_intro,
            "voice" => self.toggle_voice(),
            "first-lesson" => {
                if let Some(first) = lessons::all().first() {
                    self.open_lesson(&first.id);
                }
            }
            "window-lessons" => {
                self.workspace.focus = false;
                self.workspace.lesson_filter.clear();
                self.rail = Some(Rail::Lessons);
                self.open_shelves.insert("window".to_string());
                self.note("The lessons about this window are open in the list at the left.");
            }
            "menus-lesson" => self.open_lesson("the-menus"),
            "keys-lesson" => self.open_lesson("tools-and-keys"),
            "ask" => {
                self.workspace.focus = false;
                self.side = Side::Ask;
            }
            "intro" => self.open_intro(true),
            "about" => self.ask(Asking::About),
            "definition" | "peek" => match self.target_byte() {
                Some(byte) => self.look_into(byte, key == "definition"),
                None => self.note("Click on a word in the editor first."),
            },
            "rename" | "change-all" => match self.target_byte() {
                Some(byte) => self.begin_rename(byte, key == "change-all"),
                None => self.note("Click on a name in the editor first."),
            },
            "ask-word" => {
                if let Some(byte) = self.target_byte() {
                    self.ask_about(byte);
                }
            }
            "run-to-line" => {
                if let Some(line) = self.target_line() {
                    self.debug_run_to(line);
                }
            }
            "breakpoint" => {
                if let Some(line) = self.target_line() {
                    self.toggle_stop(line);
                }
            }
            _ => return false,
        }
        // A step of a lesson that asks for this line sees that it was done.
        *self.chosen.entry(key.to_string()).or_default() += 1;
        true
    }

    /// Why a line cannot be done now, when its keys were pressed all the same.
    fn why_not(&self, key: &str) -> Option<String> {
        Some(match key {
            "cut" | "copy" => "Nothing is selected. Drag over some text first, or hold Shift and use the arrows.".to_string(),
            "format-selection" => "Nothing is selected. Auto format, Ctrl+T, tidies the whole sketch.".to_string(),
            "undo" => "There is nothing to take back.".to_string(),
            "redo" => "There is nothing to put back.".to_string(),
            "save" => "Nothing was changed since it was saved.".to_string(),
            "find-next" | "find-previous" => "Nothing is being looked for yet. Ctrl+F asks for a text to find.".to_string(),
            "program" => "There is no built program yet. Verify builds one.".to_string(),
            "project" => "The project is written when you first press Verify.".to_string(),
            "definition" | "peek" | "rename" | "change-all" | "ask-word" => {
                "Put the cursor on a word first.".to_string()
            }
            "sketchbook" => "You have no sketches yet. File, New sketch starts one.".to_string(),
            "breakpoint" | "run-to-line" => "Click on a line in the editor first.".to_string(),
            _ => return None,
        })
    }

    /// Lia's voice, on or off: the button with the loudspeaker, and the line of Tools.
    pub(crate) fn toggle_voice(&mut self) {
        self.settings.muted = !self.settings.muted;
        let now = self.now();
        if self.settings.muted {
            self.studio.voice.stop();
            // A finger to her lips.
            self.studio.gesture(liyab_mascot::Pose::Hush, now, 1.8);
        } else {
            self.studio.gesture(liyab_mascot::Pose::Sing, now, 1.8);
            if self.lesson.is_some() {
                self.narrate();
            } else if !self.scripted {
                let key = self.greeting();
                self.studio.voice.play(key);
            }
        }
    }

    /// Opens the folder of the program the last build made.
    fn show_the_program(&mut self) {
        if self.scripted {
            self.note("A script does not open File Explorer.");
            return;
        }
        if let Some(program) = self.program_built() {
            if let Err(error) = crate::files::show_in_its_folder(&program) {
                self.warn(error);
            }
        }
    }

    /// Opens the folder of the Cargo project Liyab writes around the sketch.
    pub(crate) fn show_the_project(&mut self) {
        if self.scripted {
            self.note("A script does not open File Explorer.");
            return;
        }
        let project = self.paths.build_dir(self.board.id, &self.buffer.project_name());
        if let Err(error) = crate::files::open_folder(&project) {
            self.warn(error);
        }
    }

    /// Packs the sketch and the project around it into one ZIP file beside the sketch.
    fn archive(&mut self) {
        let name = liyab_core::paths::file_name(&self.buffer.name);
        let folder = match &self.buffer.origin {
            Origin::Sketch(path) => path
                .parent()
                .map(|folder| folder.to_path_buf())
                .unwrap_or_else(|| self.paths.sketchbook()),
            _ => self.paths.sketchbook(),
        };
        let mut files: Vec<(String, Vec<u8>)> = vec![(
            format!("{name}/{name}.rs"),
            self.buffer.text.as_bytes().to_vec(),
        )];
        // The files beside the sketch, in the folder a sketch looks for them in.
        self.data_save();
        let beside = self.other_files();
        for (file, holds) in liyab_core::data::read_all(&beside) {
            files.push((format!("{name}/{name}-data/{file}"), holds.clone()));
            files.push((format!("{name}/project-for-{}/data/{file}", self.board.id), holds));
        }
        // The project is the one Verify builds, written for the board that is chosen.
        let with_project = match liyab_core::project::write_with(
            &self.paths,
            self.board,
            &self.buffer.project_name(),
            &self.buffer.text,
            &beside,
            &self.found,
        ) {
            Ok(project) => {
                for (file, text) in &project.files {
                    files.push((
                        format!("{name}/project-for-{}/{file}", self.board.id),
                        text.as_bytes().to_vec(),
                    ));
                }
                true
            }
            Err(_) => false,
        };
        let now = liyab_core::edit::local_now();
        let packed = liyab_core::edit::zip(&files, now);
        let dated = format!("{name}-{:04}-{:02}-{:02}", now[0], now[1], now[2]);
        let mut number = 1;
        let path = loop {
            let file = if number == 1 {
                format!("{dated}.zip")
            } else {
                format!("{dated}-{number}.zip")
            };
            let path = folder.join(file);
            if !path.exists() {
                break path;
            }
            number += 1;
        };
        let written = std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(&path, packed));
        if let Err(error) = written {
            self.warn(format!("The archive could not be written: {}: {error}", path.display()));
            return;
        }
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        self.note(format!("Archived as {file}, in {}.", folder.display()));
        self.say(if with_project {
            format!(
                "{file} holds the sketch and the project I write around it for the {}: {} files in one. Whoever has Rust can build it with cargo, without me. It is in {}.",
                self.board.name,
                files.len(),
                folder.display()
            )
        } else {
            format!("{file} holds the sketch. It is in {}.", folder.display())
        });
        self.archived = Some(path);
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Crate, now, 2.2);
    }

    /// Says in the Output tab what is known of the board on the port that is chosen.
    /// Nothing is sent to the board and its port is not opened: these are the numbers
    /// Windows read from it when it was plugged in.
    fn board_info(&mut self) {
        use crate::app::Tone;
        self.ports = liyab_core::ports::list();
        self.open_tab(Tab::Output);
        self.push(Tone::Ours, "Board info");
        let Some(port) = self.ports.iter().find(|port| port.name == self.port).cloned() else {
            self.push(
                Tone::Warn,
                "No port is chosen. Plug the board in with a cable that carries data, and choose its port at the top.",
            );
            self.note("No port is chosen, so there is no board to say anything about.");
            return;
        };
        self.push(Tone::Plain, format!("  Port: {}", port.name));
        if !port.what.is_empty() {
            self.push(Tone::Plain, format!("  What it is: {}", port.what));
        }
        match port.usb {
            Some((vid, pid)) => self.push(
                Tone::Plain,
                format!("  The numbers of its maker and of its kind (VID:PID): {vid:04X}:{pid:04X}"),
            ),
            None => self.push(Tone::Plain, "  It is not a USB device, so it has no numbers of its maker."),
        }
        match port.serial.as_deref().filter(|serial| !serial.is_empty()) {
            Some(serial) => self.push(Tone::Plain, format!("  Its own number: {serial}")),
            None => self.push(Tone::Plain, "  It has no number of its own."),
        }
        let may_be: Vec<&str> = port
            .boards
            .iter()
            .filter_map(|id| boards::find(id))
            .map(|board| board.name)
            .collect();
        if may_be.is_empty() {
            self.push(
                Tone::Plain,
                "  Liyab does not know which board has these numbers. An adapter between the computer and a chip looks like this.",
            );
        } else {
            self.push(Tone::Plain, format!("  A board with these numbers may be: {}", may_be.join(", ")));
        }
        let chosen = self.board;
        let fits = if liyab_core::ports::is_another_board(&port, chosen.id) {
            (Tone::Warn, format!("  The board chosen at the top is the {}, and this is not one. Choose the board that is plugged in before an upload.", chosen.name))
        } else if may_be.is_empty() {
            (Tone::Plain, format!("  The board chosen at the top is the {}. Whether this is one cannot be told from its numbers.", chosen.name))
        } else {
            (Tone::Good, format!("  The board chosen at the top is the {}, and this can be one.", chosen.name))
        };
        self.push(fits.0, fits.1);
        if port.locked_by(&self.settings.locked_ports) {
            self.push(Tone::Warn, "  This port is locked: Liyab does not open it or send a program to it.");
        }
        self.push(Tone::Dim, "  Nothing was sent to the board, and its port was not opened.");
        self.note(format!("What is known of the board on {} is in the Output tab.", port.name));
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Chip, now, 2.0);
    }

    /// The boards, in the list beside the Tools menu.
    fn board_cascade(&mut self, ui: &mut Ui) -> Option<Chosen> {
        let mut chosen = None;
        for standing in [Standing::Builds, Standing::Written, Standing::Listed, Standing::NoRust] {
            let of_this: Vec<_> = boards::all()
                .iter()
                .filter(|board| board.standing == standing)
                .collect();
            if of_this.is_empty() {
                continue;
            }
            widgets::section(ui, standing.word());
            for board in of_this {
                let current = std::ptr::eq(board, self.board);
                self.menus.lines.push(format!("{}{}", board.name, if current { " (chosen)" } else { "" }));
                if crate::ui_frame::board_entry(ui, board, current, 0.0, true, self.settings.reduced_motion).clicked() {
                    chosen = Some(Chosen::Board(board));
                }
            }
        }
        chosen
    }

    /// The ports, in the list beside the Tools menu.
    fn port_cascade(&mut self, ui: &mut Ui) -> Option<Chosen> {
        let mut chosen = None;
        if self.ports.is_empty() {
            self.menus.lines.push("no port".to_string());
            ui.add_space(4.0);
            widgets::words(
                ui,
                "Nothing is plugged in that a program could be sent to. Plug the board in with a USB cable that carries data: some cables only charge.",
                theme::body(12.0),
                theme::TEXT_DIM,
            );
            ui.add_space(4.0);
        }
        for port in self.ports.clone() {
            let locked = port.locked_by(&self.settings.locked_ports);
            let current = port.name == self.port;
            let under = if locked {
                "Locked: Liyab does not open it or send to it.".to_string()
            } else {
                port.what.clone()
            };
            self.menus.lines.push(format!(
                "{}{}{}",
                port.name,
                if current { " (chosen)" } else { "" },
                if locked { " (locked)" } else { "" }
            ));
            let row = Row {
                title: &port.name,
                under: &under,
                selected: current,
                enabled: !locked,
                mark: None,
                raised: true,
            };
            if widgets::row(ui, row).clicked() {
                chosen = Some(Chosen::Port(port.name.clone()));
            }
        }
        ui.add_space(3.0);
        widgets::words(
            ui,
            "The padlocks are in the list of ports at the top of the window.",
            theme::body(11.0),
            theme::TEXT_FAINT,
        );
        chosen
    }

    /// The sketches of the sketchbook, in the list beside the File menu.
    fn sketchbook_cascade(&mut self, ui: &mut Ui) -> Option<Chosen> {
        let mut chosen = None;
        let current = match &self.buffer.origin {
            Origin::Sketch(path) => Some(path.clone()),
            _ => None,
        };
        for path in self.sketches() {
            let name = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default();
            let open = current.as_ref() == Some(&path);
            self.menus.lines.push(format!("{name}{}", if open { " (open)" } else { "" }));
            let line = MenuLine::new(Some(if open { Icon::Tick } else { Icon::Sketch }), &name, "", true);
            if widgets::menu_line(ui, line).clicked() {
                chosen = Some(Chosen::Sketch(path));
            }
        }
        chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_has_one_name_and_a_place_of_its_own() {
        for (index, line) in LINES.iter().enumerate() {
            assert_eq!(line.place, format!("m.{}", line.key), "{}", line.key);
            assert!(!line.text.is_empty() && !line.text.ends_with('.'), "{}", line.key);
            assert!(
                LINES[..index].iter().all(|other| other.key != line.key),
                "{} is there twice",
                line.key
            );
            assert!(
                crate::guide::PARTS.contains(&line.place),
                "{} is not a part a lesson can light",
                line.place
            );
            // What a line does is said in whole sentences, with no long dash in them.
            assert!(line.hint.is_empty() || line.hint.ends_with('.'), "{}", line.key);
            assert!(!line.hint.contains('\u{2014}') && !line.hint.contains('\u{2013}'), "{}", line.key);
        }
    }

    #[test]
    fn every_line_of_every_menu_is_a_line_there_is() {
        let mut in_a_menu = 0;
        for menu in Menu::ALL {
            assert_eq!(Menu::named(menu.title()), Some(menu));
            assert_eq!(Menu::named(&menu.title().to_lowercase()), Some(menu));
            assert!(crate::guide::PARTS.contains(&menu.place()));
            let lines = lines_of(menu);
            assert!(!lines.first().unwrap().is_empty() && !lines.last().unwrap().is_empty());
            for key in lines.iter().filter(|key| !key.is_empty() && **key != "recent") {
                assert!(line_named(key).is_some(), "{key} of {} is no line", menu.title());
                in_a_menu += 1;
            }
            for name in menu.cascades() {
                assert!(lines.contains(name), "{name} is no line of {}", menu.title());
            }
        }
        // Auto format stands in two menus, as it does in the Arduino IDE.
        assert!(lines_of(Menu::Edit).contains(&"format") && lines_of(Menu::Tools).contains(&"format"));
        assert!(in_a_menu >= 50, "{in_a_menu}");
        assert!(Menu::named("view").is_none());
    }

    #[test]
    fn the_keys_of_two_lines_are_never_the_same() {
        let with_keys: Vec<&Line> = LINES.iter().filter(|line| !line.keys.is_empty()).collect();
        for (index, line) in with_keys.iter().enumerate() {
            for other in &with_keys[..index] {
                // The two lines that open the list of libraries share their keys.
                let both_libraries = line.key.contains("libraries") && other.key.contains("libraries");
                assert!(line.keys != other.keys || both_libraries, "{} and {}", line.key, other.key);
            }
        }
    }
}
