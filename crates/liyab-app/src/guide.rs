//! The light and the pointer of a lesson.
//!
//! When Lia speaks of a part of the window, a box of light goes to that part, the rest of
//! the window steps back a little, and a pointer travels there from her. When a step does
//! something itself, as opening a list or bringing a tab forward, the pointer goes to the
//! control first, a ring opens where it presses, and only then does the thing happen:
//! nothing changes on the screen without the student seeing what was pressed.
//!
//! The manner is that of the lessons of Kislap: the light glides from one part to the
//! next, the pointer takes a little under a second to get anywhere, and the hands of a
//! lesson do nothing before her voice has said what they are about to do. What is added
//! here: two small lights run round the box, the pointer sets out from her picture and
//! draws a tail, and the key that does the same thing is shown beside the part.
//!
//! Research on learning from words and pictures calls this signaling: what matters is
//! marked at the moment it is spoken of (`docs/RESEARCH.md`, section 14).

use crate::script::Command;
use crate::theme;
use egui::{pos2, vec2, Color32, Pos2, Rect, Stroke};
use std::collections::{HashMap, VecDeque};

/// How long the light takes from one part to the next.
const LIGHT_GLIDE: f64 = 0.3;
/// How long the pointer takes to get anywhere.
const POINTER_GLIDE: f64 = 0.9;
/// How long the ring of a press is seen.
const RING: f64 = 0.5;
/// A step does nothing itself before this long, so that Lia has said what is coming.
const NOT_BEFORE: f64 = 1.3;
/// From one thing a step does to the next: the pointer has to get there first.
const BETWEEN: f64 = 1.15;
/// How long the rest of the window stays stepped back after the light has moved.
const HUSH: f64 = 2.2;
/// How long the light stays on the last thing a step did, when the step lights nothing
/// after it.
const LINGER: f64 = 1.6;

/// Every part of the window a lesson can light, by the name a lesson file uses. The
/// window says where each of them is as it draws it (`App::places`).
pub const PARTS: &[&str] = &[
    // The bar at the top.
    "logo",
    "file",
    // The menus at the top: their row, each word, the menu that is open, the list
    // beside it, and every line of every menu by its name (`menus.rs`).
    "menus",
    "menu.file",
    "menu.edit",
    "menu.sketch",
    "menu.tools",
    "menu.help",
    "menu.panel",
    "menu.beside",
    "m.new",
    "m.open",
    "m.sketchbook",
    "m.examples",
    "m.save",
    "m.save-as",
    "m.folder",
    "m.data-new",
    "m.data-folder",
    "m.close",
    "m.undo",
    "m.redo",
    "m.cut",
    "m.copy",
    "m.copy-markdown",
    "m.paste",
    "m.select-all",
    "m.go-to-line",
    "m.comment",
    "m.indent",
    "m.outdent",
    "m.format",
    "m.find",
    "m.find-next",
    "m.find-previous",
    "m.find-selection",
    "m.replace",
    "m.larger",
    "m.smaller",
    "m.verify",
    "m.upload",
    "m.step-through",
    "m.symbols",
    "m.libraries",
    "m.program",
    "m.project",
    "m.archive",
    "m.manage-libraries",
    "m.monitor",
    "m.plotter",
    "m.board",
    "m.port",
    "m.board-info",
    "m.installed",
    "m.motion",
    "m.opening",
    "m.voice",
    "m.first-lesson",
    "m.window-lessons",
    "m.menus-lesson",
    "m.keys-lesson",
    "m.ask",
    "m.intro",
    "m.about",
    "m.definition",
    "m.peek",
    "m.rename",
    "m.change-all",
    "m.format-selection",
    "m.ask-word",
    "m.run-to-line",
    "m.breakpoint",
    // The bar that finds, the small window that asks for one thing, and the way out of
    // a lesson.
    "find",
    "box",
    "offer",
    "lesson.leave",
    // Under an answer in Ask: its lines of a program, and the button that puts them
    // into the sketch.
    "answer.code",
    "answer.put",
    "verify",
    "upload",
    "debug",
    "board",
    "port",
    "focus",
    "sound",
    "window",
    // The rail at the left, and the list it opens.
    "rail",
    "rail.lessons",
    "rail.examples",
    "rail.libraries",
    "rail.sketches",
    "rail.boards",
    "rail.tools",
    "list",
    "list.search",
    // The editor, in it the lines a step is about, the word a script or a lesson has put
    // the pointer on, and the panel that looks inside a word.
    "editor",
    "lines",
    "word",
    "peek",
    "editor.name",
    "zoom",
    "save-copy",
    // The other files of a sketch: the plus that makes one, the row of their tabs, and the
    // strip over a file with the button that puts its line into the sketch.
    "data.new",
    "data.tabs",
    "data.strip",
    "data.put-in",
    // What is under the editor.
    "tabs",
    "tab.output",
    "tab.problems",
    "tab.serial",
    "tab.debug",
    "dock",
    "output",
    "output.copy",
    "serial",
    // The small buttons of the serial monitor, there as soon as a line has come, and the one of the
    // plotter, there with two names or more.
    "serial.hold",
    "serial.times",
    "serial.save",
    "serial.clear",
    "plot.scale",
    "flash",
    "bar",
    // The simulator, in the Debug tab.
    "sim.controls",
    "sim.restart",
    "sim.back",
    "sim.play",
    "sim.step",
    "sim.over",
    "sim.out",
    "sim.boot",
    "sim.now",
    "sim.values",
    "sim.tiles",
    // Lia's side.
    "lia",
    "lia.picture",
    "side.lia",
    "side.ask",
    "side.board",
    "ask.history",
    "explain",
    "step-through",
    "lesson.nav",
    "notification",
];

/// The part a step presses when it does something itself, in the words of a script. A
/// command that has none is not one a lesson may give: a lesson opens lists and tabs,
/// steps the simulator and lets a board be heard. It never builds, uploads or types.
pub fn place_of(command: &Command) -> Option<String> {
    Some(match command {
        Command::Rail(name) if name == "none" => "rail".to_string(),
        Command::Rail(name) => format!("rail.{name}"),
        Command::Tab(name) => format!("tab.{name}"),
        Command::Side(name) => format!("side.{name}"),
        Command::Zoom(_) => "zoom".to_string(),
        Command::Library(_) => "list".to_string(),
        Command::Filter(_) => "list.search".to_string(),
        Command::Debug => "debug".to_string(),
        Command::FileMenu => "file".to_string(),
        // A menu is pressed at its word. Putting them all away presses nothing of one.
        Command::Menu(name) => match crate::menus::Menu::named(name.split(' ').next().unwrap_or("")) {
            Some(menu) => menu.place().to_string(),
            None if name == "none" => "menus".to_string(),
            None => return None,
        },
        Command::Break(_) | Command::BreakAt(_) | Command::RunTo(_) | Command::Find(_) => "editor".to_string(),
        // The pointer of a lesson finds a word of the sketch, and then presses a button
        // of the mouse on it: the right one opens its menu.
        Command::Point(_) => "editor".to_string(),
        Command::Click(_) => "word".to_string(),
        Command::Group(_) => "list".to_string(),
        Command::Advance(_) => "sim.step".to_string(),
        Command::Boot => "sim.boot".to_string(),
        Command::Focus => "focus".to_string(),
        Command::Dock => "dock".to_string(),
        Command::Camera | Command::Pose(_) => "lia.picture".to_string(),
        Command::Ask(_) => "side.ask".to_string(),
        Command::Goto(_) | Command::Peek(_) | Command::PeekClose => "editor".to_string(),
        Command::Over => "sim.over".to_string(),
        Command::Out => "sim.out".to_string(),
        Command::Hear(_) => "tab.serial".to_string(),
        // Its small buttons, each at its place. A lesson writes no file.
        Command::Serial(what) => match what.as_str() {
            "hold" | "go" => "serial.hold".to_string(),
            "times" => "serial.times".to_string(),
            "scale" => "plot.scale".to_string(),
            "clear" => "serial.clear".to_string(),
            _ => return None,
        },
        _ => return None,
    })
}

/// One thing a step does itself, or the part it ends on.
#[derive(Clone, Debug, PartialEq)]
struct Beat {
    /// When, in seconds after the step was shown. Not used for the part it ends on.
    at: f64,
    /// The part the light and the pointer go to for it.
    part: String,
    /// What is done when the pointer has pressed.
    command: Option<Command>,
}

/// The light and the pointer of the step that is open.
#[derive(Default)]
pub struct Guide {
    beats: Vec<Beat>,
    /// How many of the things the step does itself are done.
    done: usize,
    begun: f64,
    last_done: f64,
    key: Option<String>,
    /// The part the light is on or going to, where it set out from, and when.
    lit: Option<String>,
    light_from: Option<Rect>,
    light_since: f64,
    /// Where the light was drawn last: it sets out from there when its part changes.
    light_now: Option<Rect>,
    pointer_from: Option<Pos2>,
    pointer_since: f64,
    pointer_now: Option<Pos2>,
    /// Where it pressed, and when.
    presses: Vec<(Pos2, f64)>,
    tail: VecDeque<Pos2>,
}

fn ease_out(share: f32) -> f32 {
    1.0 - (1.0 - share).powi(3)
}

fn ease_in_out(share: f32) -> f32 {
    if share < 0.5 {
        4.0 * share * share * share
    } else {
        1.0 - (-2.0 * share + 2.0).powi(3) / 2.0
    }
}

fn between(from: Pos2, to: Pos2, share: f32) -> Pos2 {
    from + (to - from) * share
}

/// Where in a part the pointer comes to rest. On a button its tip is under the words,
/// so that they can still be read: seen in the first pictures, the arrow stood on the
/// "e" of Verify. In a large panel it is the top right corner, where the least is written.
fn aim(rect: Rect) -> Pos2 {
    if rect.width() <= 230.0 && rect.height() <= 90.0 {
        pos2(rect.left() + rect.width() * 0.62, rect.bottom() - 5.0)
    } else {
        pos2(rect.right() - 44.0, rect.top() + 12.0)
    }
}

/// A point on the edge of a box, so far round it from its top left corner.
fn on_edge(rect: Rect, along: f32) -> Pos2 {
    let (w, h) = (rect.width(), rect.height());
    if along < w {
        pos2(rect.left() + along, rect.top())
    } else if along < w + h {
        pos2(rect.right(), rect.top() + along - w)
    } else if along < 2.0 * w + h {
        pos2(rect.right() - (along - w - h), rect.bottom())
    } else {
        pos2(rect.left(), rect.bottom() - (along - 2.0 * w - h))
    }
}

/// The pointer: the arrow every computer has drawn since the first mouse, in large
/// pixels like Lia's own. `#` is its edge and `o` its inside.
const ARROW: [&str; 17] = [
    "#           ",
    "##          ",
    "#o#         ",
    "#oo#        ",
    "#ooo#       ",
    "#oooo#      ",
    "#ooooo#     ",
    "#oooooo#    ",
    "#ooooooo#   ",
    "#oooooooo#  ",
    "#ooooo##### ",
    "#oo#oo#     ",
    "#o# #oo#    ",
    "##  #oo#    ",
    "#    #oo#   ",
    "     #oo#   ",
    "      ##    ",
];
/// How many points one pixel of the arrow is.
const GRAIN: f32 = 2.0;

fn arrow(painter: &egui::Painter, tip: Pos2, shown: f32) {
    let tip = pos2(tip.x.round(), tip.y.round());
    painter.circle_filled(
        tip + vec2(3.0, 4.0),
        10.0,
        theme::with_alpha(theme::EMBER, 0.2 * shown),
    );
    for (row, line) in ARROW.iter().enumerate() {
        for (column, cell) in line.bytes().enumerate() {
            let colour = match cell {
                b'#' => Color32::from_rgb(12, 12, 15),
                b'o' => Color32::from_rgb(255, 244, 232),
                _ => continue,
            };
            let at = tip + vec2(column as f32 * GRAIN, row as f32 * GRAIN);
            painter.rect_filled(
                Rect::from_min_size(at, vec2(GRAIN, GRAIN)),
                0,
                theme::with_alpha(colour, shown),
            );
        }
    }
}

/// Darkens the window but for the parts that are to stay bright.
fn hush(painter: &egui::Painter, screen: Rect, bright: &[Rect], strength: f32) {
    if strength <= 0.01 {
        return;
    }
    let mut across = vec![screen.left(), screen.right()];
    let mut down = vec![screen.top(), screen.bottom()];
    for rect in bright {
        across.push(rect.left().clamp(screen.left(), screen.right()));
        across.push(rect.right().clamp(screen.left(), screen.right()));
        down.push(rect.top().clamp(screen.top(), screen.bottom()));
        down.push(rect.bottom().clamp(screen.top(), screen.bottom()));
    }
    across.sort_by(f32::total_cmp);
    down.sort_by(f32::total_cmp);
    let shade = Color32::from_black_alpha((strength.clamp(0.0, 1.0) * 255.0) as u8);
    // One mesh, so that the pieces meet without a seam.
    let mut mesh = egui::Mesh::default();
    for row in down.windows(2) {
        for column in across.windows(2) {
            let cell = Rect::from_min_max(pos2(column[0], row[0]), pos2(column[1], row[1]));
            if cell.width() < 0.5 || cell.height() < 0.5 {
                continue;
            }
            if bright.iter().any(|rect| rect.contains(cell.center())) {
                continue;
            }
            mesh.add_colored_rect(cell, shade);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

impl Guide {
    /// A step begins: the part it lights, what it does itself, the key it shows, and how
    /// many seconds Lia takes to say it.
    pub fn begin(
        &mut self,
        show: Option<&str>,
        acts: Vec<Command>,
        key: Option<&str>,
        spoken: f64,
        now: f64,
    ) {
        self.beats.clear();
        self.done = 0;
        self.begun = now;
        self.last_done = now;
        self.key = key.map(str::to_string);
        self.presses.clear();
        // Her hands do nothing until she has said what they are about to do: a third of
        // the way into her words, and never sooner than a moment.
        let mut at = NOT_BEFORE.max(spoken / 3.0);
        for command in acts {
            if let Some(part) = place_of(&command) {
                self.beats.push(Beat {
                    at,
                    part,
                    command: Some(command),
                });
                at += BETWEEN;
            }
        }
        // A name that is no part of the window lights nothing. A test holds every
        // lesson to the list, so this is for a lesson somebody writes by hand.
        if let Some(part) = show.filter(|part| PARTS.contains(part)) {
            self.beats.push(Beat {
                at: 0.0,
                part: part.to_string(),
                command: None,
            });
        }
    }

    /// Nothing is pointed at any more.
    pub fn end(&mut self) {
        self.beats.clear();
        self.done = 0;
        self.key = None;
        self.presses.clear();
    }

    /// The part the light is on now: the next thing the step does itself, then the part
    /// the step is about.
    pub fn part(&self, now: f64) -> Option<&str> {
        match self.beats.get(self.done) {
            Some(beat) => Some(beat.part.as_str()),
            // Everything is done and the step lights nothing after it: the light stays
            // on the last thing for a moment, and goes.
            None => self
                .beats
                .last()
                .filter(|_| now - self.last_done < LINGER)
                .map(|beat| beat.part.as_str()),
        }
    }

    /// What the step does itself whose moment has come. Each thing is given once.
    pub fn due(&mut self, places: &HashMap<&'static str, Rect>, now: f64) -> Vec<Command> {
        let mut due = Vec::new();
        while let Some(beat) = self.beats.get(self.done) {
            let Some(command) = &beat.command else {
                break;
            };
            if now - self.begun < beat.at {
                break;
            }
            if let Some(rect) = places.get(beat.part.as_str()) {
                self.presses.push((aim(*rect), now));
            }
            due.push(command.clone());
            self.done += 1;
            self.last_done = now;
        }
        due
    }

    /// What a script reads to hold the light to its place: the part, and whether the
    /// window has drawn that part.
    pub fn says(&self, places: &HashMap<&'static str, Rect>, now: f64) -> String {
        match self.part(now) {
            None => "nothing".to_string(),
            Some(part) if places.contains_key(part) => format!("{part}, on the screen"),
            Some(part) => format!("{part}, not on the screen"),
        }
    }

    /// Draws the light and the pointer over the window. `calm` is the setting that
    /// reduces motion: everything is then where it belongs at once, and nothing runs.
    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        places: &HashMap<&'static str, Rect>,
        now: f64,
        calm: bool,
    ) {
        let part = self.part(now).map(str::to_string);
        if part != self.lit {
            // The light and the pointer set out from where they are. A pointer that was
            // not there sets out from Lia: it is she who points.
            self.light_from = self.light_now;
            self.light_since = now;
            self.pointer_from = self
                .pointer_now
                .or_else(|| places.get("lia.picture").map(|rect| rect.center()));
            self.pointer_since = now;
            self.lit = part.clone();
        }
        let Some(name) = part else {
            self.light_now = None;
            self.pointer_now = None;
            self.tail.clear();
            return;
        };
        // A part that is not on the screen this frame, as a list that opens in the next,
        // is waited for: the light stays where it was and is not drawn.
        let Some(place) = places.get(name.as_str()).copied() else {
            return;
        };
        let screen = ctx.screen_rect();
        let target = place.expand(4.0).intersect(screen.shrink(2.0));
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("lesson-light"),
        ));

        // The light.
        let since = now - self.light_since;
        let glide = if calm {
            1.0
        } else {
            ease_out((since / LIGHT_GLIDE).clamp(0.0, 1.0) as f32)
        };
        // A light that was not there grows out of the middle of its part, and fades in.
        let (from, shown) = match self.light_from {
            Some(from) => (from, 1.0),
            None => (
                Rect::from_center_size(target.center(), target.size() * 0.7),
                if calm { 1.0 } else { (since / 0.25).clamp(0.0, 1.0) as f32 },
            ),
        };
        let light = Rect::from_min_max(
            between(from.min, target.min, glide),
            between(from.max, target.max, glide),
        );
        self.light_now = Some(light);

        // The rest of the window steps back, and comes forward again after a while, so
        // that it can be worked in. Lia's own panel stays bright: her words are there.
        // Round lines of the program, or the editor itself, the window comes all the way
        // forward again: the step is about a program the student is about to work on.
        let rest = if name == "lines" || name == "editor" { 0.0 } else { 0.14 };
        let strength = if calm {
            rest
        } else if since < HUSH {
            0.32
        } else {
            0.32 - (0.32 - rest) * ease_out(((since - HUSH) / 0.8).clamp(0.0, 1.0) as f32)
        };
        let mut bright = vec![light];
        if let Some(lia) = places.get("lia") {
            bright.push(*lia);
        }
        // The lines a step is about are read with the lines round them: the whole editor
        // stays bright, and in it the box, the band and the marked words say where.
        if name == "lines" {
            if let Some(editor) = places.get("editor") {
                bright.push(*editor);
            }
        }
        hush(&painter, screen, &bright, strength * shown);

        // The box, and the two lights that run round it.
        let breath = if calm {
            0.9
        } else {
            0.78 + 0.22 * ((now * 2.4).sin() as f32 * 0.5 + 0.5)
        };
        for (grow, width, alpha) in [(0.0, 2.0, breath), (3.0, 3.0, 0.2), (7.0, 4.0, 0.07)] {
            painter.rect_stroke(
                light.expand(grow),
                theme::radius(10 + grow as u8),
                Stroke::new(width, theme::with_alpha(theme::EMBER, alpha * shown)),
                egui::StrokeKind::Outside,
            );
        }
        if !calm {
            let around = 2.0 * (light.width() + light.height());
            for half in [0.0, 0.5] {
                let head = (now as f32 * 150.0 + half * around).rem_euclid(around);
                for back in 0..12 {
                    let fade = 1.0 - back as f32 / 12.0;
                    let at = on_edge(light, (head - back as f32 * 4.0).rem_euclid(around));
                    painter.circle_filled(
                        at,
                        2.4 * (0.45 + 0.55 * fade),
                        theme::with_alpha(
                            theme::mix(theme::EMBER, Color32::WHITE, 0.55 * fade),
                            fade * fade * shown,
                        ),
                    );
                }
            }
        }

        // The key that does the same thing, as a key: under the part, or over it where
        // there is no room under. In the simulator what a part shows is right under it,
        // so there the key stands beside the part.
        if let Some(key) = &self.key {
            let words = painter.layout_no_wrap(key.clone(), theme::mono_medium(11.5), theme::TEXT);
            let size = words.size() + vec2(18.0, 9.0);
            let beside = name.starts_with("sim.")
                && light.right() + 12.0 + size.x < screen.right() - 6.0;
            // The buttons of the simulator stand in a row, with more buttons beside them
            // and what they show under them: there the key stands over its button.
            let in_the_row = matches!(
                name.as_str(),
                "sim.controls" | "sim.restart" | "sim.back" | "sim.play" | "sim.step" | "sim.over" | "sim.out" | "sim.boot"
            );
            // Lines of the program have more lines under them, which are to be read: the
            // key stands past their end.
            let past_the_lines = name == "lines" && light.right() + 12.0 + size.x < screen.right() - 6.0;
            // A line of a menu has the next line right under it, which is to be read
            // too: the key stands beside the menu, on the side that has the room.
            let a_line_of_a_menu = name.starts_with("m.");
            let mut at = if in_the_row {
                pos2(light.center().x - size.x / 2.0, light.top() - 10.0 - size.y)
            } else if a_line_of_a_menu && light.right() + 12.0 + size.x >= screen.right() - 6.0 {
                pos2(light.left() - 12.0 - size.x, light.center().y - size.y / 2.0)
            } else if beside || past_the_lines || a_line_of_a_menu {
                pos2(light.right() + 12.0, light.center().y - size.y / 2.0)
            } else {
                pos2(light.center().x - size.x / 2.0, light.bottom() + 10.0)
            };
            if at.y + size.y > screen.bottom() - 6.0 {
                at.y = light.top() - 10.0 - size.y;
            }
            at.x = at.x.clamp(screen.left() + 6.0, (screen.right() - size.x - 6.0).max(6.0));
            let cap = Rect::from_min_size(at, size);
            painter.rect_filled(
                cap.translate(vec2(0.0, 2.5)),
                theme::radius(6),
                Color32::from_black_alpha((150.0 * shown) as u8),
            );
            painter.rect_filled(cap, theme::radius(6), theme::with_alpha(theme::PANEL_HOVER, shown));
            painter.rect_stroke(
                cap,
                theme::radius(6),
                Stroke::new(1.0, theme::with_alpha(theme::EMBER, 0.75 * shown)),
                egui::StrokeKind::Inside,
            );
            painter.galley(cap.min + vec2(9.0, 4.5), words, theme::TEXT);
        }

        // The pointer: a bowed path to its place, a tail while it travels. For lines of
        // the program the editor says where it comes to rest: past the end of the first.
        let to = match places.get("lines.tip").filter(|_| name == "lines") {
            Some(tip) => tip.center(),
            None => aim(place),
        };
        let from = self.pointer_from.unwrap_or(to + vec2(70.0, 46.0));
        let travelled = if calm {
            1.0
        } else {
            ((now - self.pointer_since) / POINTER_GLIDE).clamp(0.0, 1.0) as f32
        };
        let eased = ease_in_out(travelled);
        let line = to - from;
        let bow = if line.length() > 1.0 {
            vec2(-line.y, line.x).normalized()
                * (line.length() * 0.14).min(46.0)
                * (std::f32::consts::PI * eased).sin()
        } else {
            egui::Vec2::ZERO
        };
        let mut at = from + line * eased + bow;
        if travelled < 1.0 {
            self.tail.push_back(at);
            if self.tail.len() > 14 {
                self.tail.pop_front();
            }
        } else {
            self.tail.pop_front();
            if !calm {
                // At rest it breathes a little, so that it is seen to be hers.
                at.y += (now * 2.2).sin() as f32 * 1.5;
            }
        }
        self.pointer_now = Some(from + line * eased + bow);
        let length = self.tail.len().max(1) as f32;
        for (index, spot) in self.tail.iter().enumerate() {
            let share = (index + 1) as f32 / length;
            painter.circle_filled(
                *spot + vec2(4.0, 5.0),
                1.2 + 2.4 * share,
                theme::with_alpha(theme::EMBER, (0.05 + 0.3 * share * share) * shown),
            );
        }

        // A press: a ring opens where it pressed, and the pointer dips.
        self.presses.retain(|(_, when)| now - when < RING);
        let mut dip = 0.0;
        for (spot, when) in &self.presses {
            let age = ((now - when) / RING) as f32;
            painter.circle_stroke(
                *spot,
                6.0 + 24.0 * ease_out(age),
                Stroke::new(
                    0.4 + 2.6 * (1.0 - age),
                    theme::with_alpha(theme::EMBER, 1.0 - age),
                ),
            );
            painter.circle_filled(
                *spot,
                5.0 * (1.0 - age),
                theme::with_alpha(Color32::WHITE, 0.5 * (1.0 - age)),
            );
            if age < 0.3 {
                dip = 2.0;
            }
        }
        arrow(&painter, at + vec2(dip, dip), shown);
        ctx.request_repaint_after(std::time::Duration::from_millis(if calm { 250 } else { 33 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script;
    use liyab_core::lessons;

    fn places(names: &[&'static str]) -> HashMap<&'static str, Rect> {
        names
            .iter()
            .map(|name| (*name, Rect::from_min_size(pos2(10.0, 10.0), vec2(80.0, 30.0))))
            .collect()
    }

    #[test]
    fn a_part_has_one_name_and_every_name_is_plain() {
        for (index, part) in PARTS.iter().enumerate() {
            assert!(!PARTS[..index].contains(part), "{part} is there twice");
            assert!(
                part.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'.' || byte == b'-'),
                "{part}"
            );
        }
    }

    #[test]
    fn what_a_lesson_presses_is_a_part_of_the_window() {
        for line in [
            "rail libraries",
            "rail none",
            "tab serial",
            "side board",
            "zoom in",
            "library Servo",
            "filter servo",
            "debug",
            "advance 3",
            "boot",
            "focus",
            "dock",
            "camera",
            "pose Wave",
            "ask which pin is the light on?",
            "goto 12",
            "hear t=24.5 h=61",
            "peek toggle",
            "peek close",
            "over",
            "out",
            "file",
            "menu tools",
            "menu tools board",
            "menu file sketchbook",
            "menu none",
            "break 12",
            "break-at 12",
            "run-to 12",
            "find loop",
            "group Sensors",
            "point toggle",
            "click right",
        ] {
            let command = script::parse_line(line).unwrap().unwrap();
            let part = place_of(&command).unwrap_or_else(|| panic!("`{line}` presses nothing"));
            assert!(PARTS.contains(&part.as_str()), "`{line}` presses {part}, which is no part");
        }
        // What a lesson must never do by itself has no part to press: it does not
        // build, type, rename, delete, or do a line of a menu for the student.
        for line in [
            "verify",
            "quit",
            "type x",
            "replace a => b",
            "example blink",
            "lesson x",
            "intro",
            "do format",
            "do close",
            "menu view",
            "box 12",
            "box-enter",
            "select all",
            "replace-with x",
            "sketch delete blink",
            "new-sketch blink",
            "box-other",
            "ask-to-save",
        ] {
            let command = script::parse_line(line).unwrap().unwrap();
            assert_eq!(place_of(&command), None, "{line}");
        }
    }

    #[test]
    fn her_hands_wait_for_her_words_and_do_each_thing_once() {
        let mut guide = Guide::default();
        let acts = script::parse("rail libraries; library Servo").unwrap();
        // Nine seconds of words: the first thing is done a third of the way in.
        guide.begin(Some("list"), acts, Some("Ctrl+L"), 9.0, 100.0);
        let seen = places(&["rail.libraries", "list"]);
        assert_eq!(guide.part(100.0), Some("rail.libraries"));
        assert!(guide.due(&seen, 102.9).is_empty());
        assert_eq!(guide.due(&seen, 103.0), vec![Command::Rail("libraries".to_string())]);
        assert!(guide.due(&seen, 103.5).is_empty(), "the same thing was done twice");
        // The pointer has to get to the next one first.
        assert_eq!(guide.part(103.5), Some("list"));
        assert_eq!(guide.due(&seen, 103.0 + BETWEEN), vec![Command::Library("Servo".to_string())]);
        // Then the light is on the part the step is about, and stays.
        assert_eq!(guide.part(500.0), Some("list"));
        assert_eq!(guide.says(&seen, 500.0), "list, on the screen");
        assert_eq!(guide.says(&places(&[]), 500.0), "list, not on the screen");

        // Few words: never sooner than a moment.
        guide.begin(None, script::parse("tab serial").unwrap(), None, 1.5, 10.0);
        assert!(guide.due(&seen, 10.0 + NOT_BEFORE - 0.05).is_empty());
        assert_eq!(guide.due(&seen, 10.0 + NOT_BEFORE).len(), 1);
        // A step that lights nothing after what it did keeps the light there a moment.
        assert_eq!(guide.part(10.0 + NOT_BEFORE + 1.0), Some("tab.serial"));
        assert_eq!(guide.part(10.0 + NOT_BEFORE + LINGER + 0.1), None);
        guide.end();
        assert_eq!(guide.says(&seen, 20.0), "nothing");
    }

    #[test]
    fn every_lesson_lights_parts_that_exist_and_does_only_what_a_lesson_may() {
        let mut lit = 0;
        let mut done = 0;
        for lesson in lessons::all() {
            for (index, step) in lesson.steps.iter().enumerate() {
                let which = format!("{}, step {}", lesson.id, index + 1);
                if let Some(part) = &step.show {
                    assert!(PARTS.contains(&part.as_str()), "{which} lights `{part}`, which is no part of the window");
                    lit += 1;
                }
                if let Some(act) = &step.act {
                    let commands = script::parse(act).unwrap_or_else(|problem| panic!("{which}: {problem}"));
                    assert!(!commands.is_empty(), "{which} does nothing");
                    for command in &commands {
                        assert!(place_of(command).is_some(), "{which} does `{command:?}`, which a lesson may not do itself");
                    }
                    done += 1;
                }
            }
        }
        assert!(lit >= 50, "only {lit} steps light a part of the window");
        let _ = done;
    }

    #[test]
    fn what_a_lesson_asks_to_be_chosen_is_a_line_of_a_menu() {
        let mut asked = 0;
        for lesson in lessons::all() {
            for (index, step) in lesson.steps.iter().enumerate() {
                let Some(lessons::Check::Did(what)) = step.checked_by() else {
                    continue;
                };
                let which = format!("{}, step {}", lesson.id, index + 1);
                let (doing, rest) = what.split_once(' ').unwrap_or((what.as_str(), ""));
                match doing {
                    "chose" => {
                        let is_known = crate::menus::line_named(rest).is_some() || crate::menus::ALSO_DONE.contains(&rest);
                        assert!(is_known, "{which} asks for `{rest}`, which is no line of a menu");
                        asked += 1;
                    }
                    "menu" => {
                        assert!(crate::menus::Menu::named(rest).is_some(), "{which} asks for the menu `{rest}`, and there is none");
                        asked += 1;
                    }
                    _ => {}
                }
            }
        }
        assert!(asked >= 3, "only {asked} steps ask for a menu or a line of one");
    }

    #[test]
    fn a_step_about_lines_of_the_program_lights_those_lines() {
        assert!(PARTS.contains(&"lines"));
        let mut guide = Guide::default();
        guide.begin(Some("lines"), Vec::new(), None, 6.0, 10.0);
        // The editor says where the lit lines are, and where the pointer rests by them.
        let mut seen = places(&["editor", "lia"]);
        assert_eq!(guide.says(&seen, 10.5), "lines, not on the screen");
        seen.insert("lines", Rect::from_min_size(pos2(60.0, 200.0), vec2(400.0, 54.0)));
        assert_eq!(guide.says(&seen, 10.5), "lines, on the screen");
        // It stays on them for as long as the step is open: there is nothing after them.
        assert_eq!(guide.part(500.0), Some("lines"));
    }

    #[test]
    fn the_light_goes_round_its_box_and_comes_back() {
        let rect = Rect::from_min_size(pos2(100.0, 50.0), vec2(40.0, 20.0));
        assert_eq!(on_edge(rect, 0.0), pos2(100.0, 50.0));
        assert_eq!(on_edge(rect, 40.0), pos2(140.0, 50.0));
        assert_eq!(on_edge(rect, 60.0), pos2(140.0, 70.0));
        assert_eq!(on_edge(rect, 100.0), pos2(100.0, 70.0));
        assert_eq!(on_edge(rect, 119.0), pos2(100.0, 51.0));
        // A button is pointed at under its words, a large panel in its top right corner.
        assert!((aim(rect) - pos2(124.8, 65.0)).length() < 0.01);
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0));
        assert_eq!(aim(panel), pos2(856.0, 12.0));
    }
}
