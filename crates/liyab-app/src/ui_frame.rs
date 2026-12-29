//! The frame of the window: the bar at the top, the rail and its lists on the left, the
//! bar at the bottom that says what to do next.
//!
//! The arrangement is the one an Arduino user knows: Verify and Upload at the top left,
//! the board and the port beside them, the editor in the middle, what the compiler says
//! under it. What is added is on the edges: lessons on the left, Lia on the right, and
//! one sentence at the bottom that always says what the next step is.

use crate::app::{App, Last, Origin, Rail, Tab, Tone};
use crate::icons::{self, Icon};
use crate::studio::Shelf;
use crate::theme;
use crate::ui_find::Asking;
use crate::widgets::{self, Entry, GroupHead, Look, MenuLine, Picture, Row};
use egui::{pos2, vec2, Align2, Color32, CursorIcon, Rect, Sense, Ui};
use liyab_core::boards::{self, Standing};
use liyab_core::{examples, lessons, toolchain};
use std::path::PathBuf;

/// The bar at the top: the row of the menus, and under it the row of the buttons.
const TOP: f32 = 66.0;
const MENUS: f32 = 28.0;
const HINT: f32 = 28.0;
const RAIL: f32 = 64.0;
const LIST: f32 = 236.0;
const RIGHT: f32 = 320.0;
const BOTTOM: f32 = 166.0;

/// The least each part of the window is dragged to, and the least the editor keeps.
const LIST_LEAST: f32 = 184.0;
const LIA_LEAST: f32 = 268.0;
const OUTPUT_LEAST: f32 = 104.0;
const EDITOR_LEAST: f32 = 360.0;

/// A border between two parts of the window that can be dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Border {
    List,
    Lia,
    Output,
}

fn course_fill(width: f32, done: usize, total: usize) -> f32 {
    if total == 0 || done == 0 {
        return 0.0;
    }
    (width * done.min(total) as f32 / total as f32).max(1.0).min(width)
}

fn panel(fill: Color32, x: i8, y: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .inner_margin(egui::Margin::symmetric(x, y))
}

pub fn tone_colour(tone: Tone) -> Color32 {
    match tone {
        Tone::Plain => theme::TEXT,
        Tone::Dim => theme::TEXT_FAINT,
        Tone::Good => theme::GREEN,
        Tone::Bad => theme::RED,
        Tone::Warn => theme::AMBER,
        Tone::Ours => theme::EMBER,
    }
}

pub fn standing_colour(standing: Standing) -> Color32 {
    match standing {
        Standing::Builds => theme::GREEN,
        Standing::Written => theme::BLUE,
        Standing::Listed => theme::TEXT_DIM,
        Standing::NoRust => theme::RED,
    }
}

/// A word of the libraries as a sketch calls it, without the kinds of what it is handed
/// and of what it gives back: `light.color(red, green, blue)`. It is what is copied.
pub fn call_form(written: &str) -> String {
    let Some(open) = written.find('(') else {
        return written.split(" -> ").next().unwrap_or(written).trim().to_string();
    };
    let close = written.rfind(')').unwrap_or(written.len());
    let handed: Vec<&str> = written[open + 1..close]
        .split(',')
        .map(|one| one.split(':').next().unwrap_or("").trim())
        .filter(|name| !name.is_empty())
        .collect();
    format!("{}({})", &written[..open], handed.join(", "))
}

/// The words of a part of the libraries, in groups by what they are for, each a row
/// with a picture. Gives the word that was pressed, as a sketch calls it.
pub(crate) fn word_groups(ui: &mut Ui, title: &str, words: &[liyab_core::kit_guide::Word], calm: bool) -> Option<String> {
    use liyab_core::kit_guide::Kind;
    if words.is_empty() {
        return None;
    }
    let mut pressed = None;
    if !title.is_empty() {
        ui.add_space(8.0);
        widgets::words(ui, title, theme::heading(11.5), theme::TEXT);
    }
    let gives = |word: &liyab_core::kit_guide::Word| word.written.contains(" -> ");
    let groups: [(&str, Icon, Color32, &dyn Fn(&liyab_core::kit_guide::Word) -> bool); 6] = [
        ("Make one", Icon::Plus, theme::GREEN, &|word| word.kind == Kind::Makes),
        ("Tell it to", Icon::Play, theme::EMBER, &|word| word.kind == Kind::Does && !gives(word)),
        ("Ask it", Icon::Help, theme::BLUE, &|word| word.kind == Kind::Does && gives(word)),
        ("It holds", Icon::Pin, theme::VIOLET, &|word| word.kind == Kind::Holds),
        ("It can be", Icon::Symbols, theme::AMBER, &|word| word.kind == Kind::OneOf),
        ("Words that stand alone", Icon::Spark, theme::EMBER, &|word| word.kind == Kind::Alone),
    ];
    for (name, icon, tint, belongs) in groups {
        let of_this: Vec<&liyab_core::kit_guide::Word> = words.iter().filter(|word| belongs(word)).collect();
        if of_this.is_empty() {
            continue;
        }
        ui.add_space(7.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            let (dot, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
            icons::paint(ui.painter(), dot.shrink(1.5), icon, tint);
            widgets::words(ui, name, theme::medium(11.0), tint);
            widgets::words(ui, &of_this.len().to_string(), theme::mono(10.5), theme::TEXT_FAINT);
        });
        for word in of_this {
            let says = word.says.replace("\n\n", " ");
            if widgets::word_row(ui, &word.written, &word.name, &says, tint, calm)
                .on_hover_text(format!("{says}\n\nA click copies it as a sketch writes it."))
                .clicked()
            {
                pressed = Some(call_form(&word.written));
            }
        }
    }
    pressed
}

/// The color a family of boards is drawn in, in the lists.
pub fn family_colour(family: boards::Family) -> Color32 {
    use boards::Family;
    match family {
        Family::EspRiscv | Family::EspXtensa => theme::BLUE,
        Family::Rp => theme::GREEN,
        Family::Stm32 => theme::VIOLET,
        Family::Avr | Family::Pic32 => theme::AMBER,
        Family::Nrf => theme::mix(theme::BLUE, theme::GREEN, 0.5),
        Family::Other | Family::NoRust => theme::TEXT_DIM,
    }
}

/// A board in a list: its picture in the color of its family, its name, its chip, and
/// a mark where a real one has run a program Liyab built. `lit` is how bright the light
/// of the picture is, and `raised` whether the list is a menu.
pub fn board_entry(ui: &mut Ui, board: &boards::Board, chosen: bool, lit: f32, raised: bool, calm: bool) -> egui::Response {
    let colour = family_colour(board.family);
    let marks: Vec<(&str, Color32, Option<Icon>)> = if board.has_run() {
        vec![("ran on a real board", theme::GREEN, Some(Icon::Tick))]
    } else {
        Vec::new()
    };
    let entry = Entry {
        picture: Picture::Board(board.family, lit),
        tint: if board.can_build() {
            colour
        } else {
            theme::mix(colour, theme::TEXT_FAINT, 0.6)
        },
        title: board.name,
        under: board.chip,
        under_rows: 1,
        marks: &marks,
        selected: chosen,
        enabled: true,
        raised,
        right_room: 0.0,
        calm,
    };
    widgets::entry(ui, entry).on_hover_text(board.about)
}

/// The picture and the color of a group of examples, from what its name is about.
pub fn group_look(group: &str) -> (Icon, Color32) {
    let name = group.to_lowercase();
    let about = |words: &[&str]| words.iter().any(|word| name.contains(word));
    if about(&["first steps"]) {
        (Icon::Spark, theme::EMBER)
    } else if about(&["without"]) {
        (Icon::Code, theme::VIOLET)
    } else if about(&["internet"]) {
        (Icon::Wifi, theme::BLUE)
    } else if about(&["esp-now"]) {
        (Icon::Radio, theme::BLUE)
    } else if about(&["async"]) {
        (Icon::Tasks, theme::VIOLET)
    } else if about(&["display"]) {
        (Icon::Display, theme::BLUE)
    } else if about(&["motor"]) {
        (Icon::Motor, theme::AMBER)
    } else if about(&["lights and sound"]) {
        (Icon::Bulb, theme::AMBER)
    } else if about(&["button"]) {
        (Icon::Button, theme::GREEN)
    } else if about(&["analog"]) {
        (Icon::Dial, theme::GREEN)
    } else if about(&["temperature"]) {
        (Icon::Thermometer, theme::EMBER)
    } else if about(&["distance"]) {
        (Icon::Ruler, theme::GREEN)
    } else if about(&["weight"]) {
        (Icon::Scale, theme::AMBER)
    } else if about(&["light and color"]) {
        (Icon::Sun, theme::AMBER)
    } else if about(&["i2c", "spi"]) {
        (Icon::Link, theme::VIOLET)
    } else if about(&["serial"]) {
        (Icon::Terminal, theme::VIOLET)
    } else if about(&["time"]) {
        (Icon::Clock, theme::BLUE)
    } else if about(&["power"]) {
        (Icon::Moon, theme::VIOLET)
    } else if about(&["project"]) {
        (Icon::Crate, theme::EMBER)
    } else if about(&["sensor"]) {
        (Icon::Pulse, theme::GREEN)
    } else {
        (Icon::Examples, theme::TEXT_DIM)
    }
}

/// The picture of an example, from what its name says it is about.
pub fn example_icon(id: &str) -> Icon {
    let about = |words: &[&str]| words.iter().any(|word| id.contains(word));
    if about(&["empty"]) {
        Icon::Sketch
    } else if about(&["esp-now"]) {
        Icon::Radio
    } else if about(&["wifi", "http", "web", "mqtt", "udp", "sntp"]) {
        Icon::Wifi
    } else if about(&["sleep"]) {
        Icon::Moon
    } else if about(&["oled", "lcd", "tm1637", "matrix", "thermometer", "weather-station"]) {
        Icon::Display
    } else if about(&["servo", "motor", "stepper", "relay"]) {
        Icon::Motor
    } else if about(&["buzzer"]) {
        Icon::Voice
    } else if about(&["dht", "ds18", "sht", "aht", "bme", "lm75", "thermi", "thermo", "co2", "dust", "gas"]) {
        Icon::Thermometer
    } else if about(&["ultrasonic", "parking", "mpu", "compass", "gps", "pir"]) {
        Icon::Ruler
    } else if about(&["hx711", "ina219"]) {
        Icon::Scale
    } else if about(&["bh1750", "tcs", "night-light", "ldr"]) {
        Icon::Sun
    } else if about(&["knob", "potentiometer", "adc", "millivolt", "joystick", "soil", "ads1115", "plant"]) {
        Icon::Dial
    } else if about(&["clock", "ds3231", "ticker", "timeout"]) {
        Icon::Clock
    } else if about(&["i2c", "spi", "pcf", "shift", "rfid", "eeprom", "comparator"]) {
        Icon::Link
    } else if about(&["hello", "uart", "listen"]) {
        Icon::Terminal
    } else if about(&["button", "debounce", "keypad", "dice", "reaction", "switch", "ir-", "encoder"]) {
        Icon::Button
    } else if about(&["async", "task", "two-things"]) {
        Icon::Tasks
    } else {
        Icon::Bulb
    }
}

impl App {
    /// Draws the whole window.
    pub fn draw(&mut self, ctx: &egui::Context) {
        let compact = ctx.screen_rect().width() < 1140.0;
        let shelf_width = if compact { 202.0 } else { LIST };
        let companion_width = if compact { 280.0 } else { RIGHT };
        let h = ctx.screen_rect().height();
        let console = if !self.workspace.dock_open {
            36.0
        } else if self.tab == Tab::Debug {
            // In a low window: the buttons, what the step did, the values and the whole
            // row of tiles. At 170 the row of tiles was cut through its middle.
            if h < 640.0 {
                180.0
            } else {
                200.0
            }
        } else if h < 640.0 {
            140.0
        } else {
            BOTTOM
        };
        // The list, Lia's panel and the output are as wide and as high as Liyab lays
        // them out until a border is dragged. Then they are as the student left them,
        // within what leaves the editor room to be an editor.
        let screen = ctx.screen_rect();
        let lists_open = !self.workspace.focus && self.rail.is_some();
        let sides_open = !self.workspace.focus;
        let lia_wanted = self.settings.lia_width.unwrap_or(companion_width);
        let list_most = (screen.width() - RAIL - lia_wanted - EDITOR_LEAST).clamp(LIST_LEAST, 440.0);
        let shelf_width = self
            .settings
            .list_width
            .map_or(shelf_width, |width| width.clamp(LIST_LEAST, list_most));
        let beside = if lists_open { shelf_width } else { 0.0 };
        let lia_most = (screen.width() - RAIL - beside - EDITOR_LEAST).clamp(LIA_LEAST, 460.0);
        let companion_width = self
            .settings
            .lia_width
            .map_or(companion_width, |width| width.clamp(LIA_LEAST, lia_most));
        let output_dragged = self.workspace.dock_open && self.tab != Tab::Debug;
        let output_most = (h - TOP - HINT - 190.0).max(OUTPUT_LEAST);
        let console = match self.settings.output_height {
            Some(height) if output_dragged => height.clamp(OUTPUT_LEAST, output_most),
            _ => console,
        };

        egui::TopBottomPanel::top("top")
            .exact_height(TOP)
            .frame(panel(theme::PANEL, 12, 0))
            .show(ctx, |ui| self.top_bar(ui));
        let hint = egui::TopBottomPanel::bottom("hint")
            .exact_height(HINT)
            .frame(panel(theme::PANEL, 12, 0))
            .show(ctx, |ui| self.hint_bar(ui));
        self.places.insert("bar", hint.response.rect);
        egui::SidePanel::left("rail")
            .exact_width(RAIL)
            .resizable(false)
            .frame(panel(theme::RAIL, 0, 6))
            .show(ctx, |ui| self.rail_buttons(ui));
        let mut borders = Vec::new();
        if sides_open {
            if let Some(rail) = self.rail {
                let shown = egui::SidePanel::left("list")
                    .exact_width(shelf_width)
                    .resizable(false)
                    .frame(panel(theme::PANEL, 10, 10))
                    .show(ctx, |ui| self.list(ui, rail));
                let at = shown.response.rect;
                self.places.insert("list", at);
                let strip = Rect::from_min_max(pos2(at.right() - 6.0, at.top()), at.right_bottom());
                borders.push((Border::List, strip, shelf_width, (LIST_LEAST, list_most), 1.0));
            }
            let shown = egui::SidePanel::right("lia")
                .exact_width(companion_width)
                .resizable(false)
                .frame(panel(theme::PANEL, 12, 10))
                .show(ctx, |ui| self.right_panel(ui));
            let at = shown.response.rect;
            let strip = Rect::from_min_max(at.left_top(), pos2(at.left() + 6.0, at.bottom()));
            borders.push((Border::Lia, strip, companion_width, (LIA_LEAST, lia_most), -1.0));
        }
        let shown = egui::TopBottomPanel::bottom("bottom")
            .exact_height(console)
            .frame(panel(theme::PANEL, 0, 0))
            .show(ctx, |ui| self.bottom(ui));
        if output_dragged {
            let at = shown.response.rect;
            let strip = Rect::from_min_max(at.left_top(), pos2(at.right(), at.top() + 5.0));
            borders.push((Border::Output, strip, console, (OUTPUT_LEAST, output_most), -1.0));
        }
        for (border, strip, size, range, sign) in borders {
            self.border(ctx, border, strip, size, range, sign);
        }
        egui::CentralPanel::default()
            .frame(panel(theme::CANVAS, 0, 0))
            .show(ctx, |ui| self.editor(ui));

        // The search box of a list says where it is by a note of its own, since it is
        // drawn by a function that has no way to the places.
        let noted = ctx.data(|data| data.get_temp::<(Rect, f64)>(egui::Id::new("list.search")));
        if let Some((rect, when)) = noted {
            if when == ctx.input(|input| input.time) {
                self.places.insert("list.search", rect);
            }
        }
        // A lesson lights the part of the window it speaks of, and does a thing itself now
        // and then: the pointer presses, and then it happens.
        let now = self.now();
        for command in self.guide.due(&self.places, now) {
            self.carry_out_for_a_lesson(ctx, command);
        }
        let calm = self.settings.reduced_motion;
        self.guide.draw(ctx, &self.places, now, calm);
    }

    /// A border that is dragged to make a part of the window larger or smaller. A
    /// double click puts the part back the way Liyab lays it out. `sign` is which way a
    /// drag to the right, or downward, changes the size.
    fn border(
        &mut self,
        ctx: &egui::Context,
        border: Border,
        strip: Rect,
        size: f32,
        range: (f32, f32),
        sign: f32,
    ) {
        let across = strip.width() < strip.height();
        let response = egui::Area::new(egui::Id::new(("border", border)))
            .order(egui::Order::Middle)
            .fixed_pos(strip.min)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(strip.size(), Sense::click_and_drag());
                if response.hovered() || response.dragged() {
                    // The line it is dragged by lights up, on the edge it belongs to.
                    let line = match border {
                        Border::List => Rect::from_min_max(pos2(rect.right() - 2.0, rect.top()), rect.max),
                        Border::Lia => Rect::from_min_max(rect.min, pos2(rect.left() + 2.0, rect.bottom())),
                        Border::Output => Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 2.0)),
                    };
                    let strength = if response.dragged() { 0.95 } else { 0.55 };
                    ui.painter()
                        .rect_filled(line, 0, theme::with_alpha(theme::EMBER, strength));
                }
                response
            })
            .inner;
        let cursor = if across {
            CursorIcon::ResizeHorizontal
        } else {
            CursorIcon::ResizeVertical
        };
        let response = response
            .on_hover_cursor(cursor)
            .on_hover_text("Drag to make this larger or smaller. Double click to put it back.");
        if response.dragged() {
            ctx.set_cursor_icon(cursor);
        }
        let kept = match border {
            Border::List => &mut self.settings.list_width,
            Border::Lia => &mut self.settings.lia_width,
            Border::Output => &mut self.settings.output_height,
        };
        if response.double_clicked() {
            *kept = None;
        } else if response.dragged() {
            let delta = response.drag_delta();
            let moved = if across { delta.x } else { delta.y } * sign;
            if moved != 0.0 {
                *kept = Some((size + moved).clamp(range.0, range.1.max(range.0)));
            }
        }
    }

    /// The window's own three buttons. Filling the whole screen, it gets none from
    /// Windows: these put it away, step it down into a window and back, and close it.
    fn window_buttons(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let spacing = ui.spacing().item_spacing.x;
        ui.spacing_mut().item_spacing.x = 2.0;
        let close = Self::window_button(ui, Icon::Cross, "Close Liyab. Alt+F4", true);
        let mut all = close.rect;
        if close.clicked() {
            self.leave(&ctx);
        }
        let (icon, hint) = if self.full_screen {
            (Icon::Windowed, "Step down into a window. F11")
        } else {
            (Icon::FullScreen, "Fill the whole screen. F11")
        };
        let fill = Self::window_button(ui, icon, hint, false);
        all = all.union(fill.rect);
        if fill.clicked() {
            let on = !self.full_screen;
            self.set_full_screen(&ctx, on);
        }
        let away = Self::window_button(ui, Icon::Minimise, "Put the window away on the taskbar", false);
        all = all.union(away.rect);
        if away.clicked() {
            self.minimise(&ctx);
        }
        self.places.insert("window", all);
        ui.spacing_mut().item_spacing.x = spacing;
    }

    fn window_button(ui: &mut Ui, icon: Icon, hint: &str, closes: bool) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(vec2(30.0, 22.0), Sense::click());
        if ui.is_rect_visible(rect) {
            let hot = response.hovered();
            let fill = match (hot, closes) {
                (true, true) => theme::RED,
                (true, false) => theme::PANEL_HOVER,
                _ => Color32::TRANSPARENT,
            };
            ui.painter().rect_filled(rect, theme::radius(6), fill);
            icons::paint(
                ui.painter(),
                Rect::from_center_size(rect.center(), vec2(12.0, 12.0)),
                icon,
                if hot { theme::TEXT } else { theme::TEXT_DIM },
            );
        }
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(hint)
    }

    fn top_bar(&mut self, ui: &mut Ui) {
        // Two rows, as in the Arduino IDE: the menus over the buttons. The mark stands at
        // the left of both. How much the buttons say in words depends on how wide the
        // window is: under 1000 points Focus is its picture alone, and the name of a
        // board ends in three dots sooner.
        let wide = ui.ctx().screen_rect().width();
        let focus_in_words = wide >= 1000.0;
        let whole = ui.max_rect();
        let ctx = ui.ctx().clone();
        let mark = Rect::from_min_size(pos2(whole.left(), whole.center().y - 16.0), vec2(32.0, 32.0));
        let identity = ui.interact(mark, egui::Id::new("the-mark"), Sense::click());
        // The opening ends with its mark coming to rest here, and is this one after.
        // The closing takes it from here.
        if self.studio.intro.is_none() && self.leaving.is_none() {
            icons::logo(ui.painter(), mark);
        }
        self.places.insert("logo", mark);
        let identity = identity
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Liyab IDE, by Jan Clyde T. Talosig. Click to play the opening again.");
        if identity.clicked() {
            self.open_intro(true);
        }
        let left = mark.right() + 10.0;
        let menus = Rect::from_min_max(pos2(left, whole.top() + 4.0), pos2(whole.right(), whole.top() + MENUS));
        let buttons = Rect::from_min_max(pos2(left, whole.top() + MENUS), pos2(whole.right(), whole.bottom() - 3.0));

        // The first row: the name, the menus, and at the right the window's own buttons.
        let mut row = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(menus)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        row.spacing_mut().item_spacing.x = 2.0;
        let mut name = egui::text::LayoutJob::default();
        name.append(
            liyab_core::NAME,
            0.0,
            egui::TextFormat {
                font_id: theme::bold(13.5),
                color: theme::TEXT,
                ..Default::default()
            },
        );
        name.append(
            liyab_core::KIND,
            4.0,
            egui::TextFormat {
                font_id: theme::body(13.5),
                color: theme::TEXT_DIM,
                ..Default::default()
            },
        );
        row.add(egui::Label::new(name).selectable(false));
        row.add_space(10.0);
        self.menu_words(&mut row);
        row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            self.window_buttons(ui);
        });

        // The second row: what is pressed most, the board and its port.
        let mut row = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(buttons)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        row.spacing_mut().item_spacing.x = 8.0;
        let ui = &mut row;
        let building = self.building();
        let built = matches!(self.last, Last::Built { .. } | Last::Uploaded { .. })
            && !self.buffer_changed_since_build();
        let can_upload = built
            && self.board.can_upload()
            && (!self.port.is_empty() || self.takes_a_file());
        let verify = self
            .job_button(ui, false, !can_upload && !building)
            .on_hover_text(if building {
                "Stop verification"
            } else {
                "Check the sketch without writing to the board. Ctrl+R"
            });
        self.places.insert("verify", verify.rect);
        if verify.clicked() {
            if building {
                self.stop();
            } else {
                self.verify(false);
            }
        }
        let upload = self
            .job_button(ui, true, can_upload && !building)
            .on_hover_text("Build, then replace the program on the board. Ctrl+U");
        self.places.insert("upload", upload.rect);
        if upload.clicked() {
            self.verify(true);
        }
        let debug = widgets::button(ui, Some(Icon::Debug), "Debug", Look::Quiet, !self.buffer.is_nothing())
            .on_hover_text("Step through this sketch in the simulator. Never touches a board. F10");
        self.places.insert("debug", debug.rect);
        if debug.clicked() {
            self.start_debug();
        }
        ui.add_space(4.0);
        let (separator, _) = ui.allocate_exact_size(vec2(1.0, 22.0), Sense::hover());
        ui.painter().rect_filled(separator, 0, theme::BORDER);
        ui.add_space(4.0);
        self.board_picker(ui);
        self.port_picker(ui);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let sound = widgets::button(
                ui,
                Some(if self.settings.muted {
                    Icon::Silent
                } else {
                    Icon::Voice
                }),
                "",
                Look::Quiet,
                true,
            )
            .on_hover_text(if self.settings.muted {
                "Turn Lia's voice on"
            } else {
                "Mute Lia"
            });
            self.places.insert("sound", sound.rect);
            if sound.clicked() {
                self.toggle_voice();
            }
            let focus = self.workspace.focus;
            let icon = if focus { Icon::Restore } else { Icon::Expand };
            let label = match (focus_in_words, focus) {
                (false, _) => "",
                (_, true) => "Exit focus",
                _ => "Focus",
            };
            let alone = widgets::button(
                ui,
                Some(icon),
                label,
                if focus { Look::Primary } else { Look::Quiet },
                true,
            )
            .on_hover_text("Show the editor alone, or bring the lists and Lia back. Shift+F11");
            self.places.insert("focus", alone.rect);
            if alone.clicked() {
                self.toggle_focus();
            }
        });
        // The menu that is open hangs under its word, over everything else.
        self.menu_panels(&ctx);
    }

    /// Whether the editor was changed after the program was last built.
    fn buffer_changed_since_build(&self) -> bool {
        self.built_text.as_deref() != Some(self.buffer.text.as_str())
    }

    /// A control that shows a choice and opens a list of the others.
    fn picker(
        ui: &mut Ui,
        label: &str,
        value: &str,
        value_colour: Color32,
        max_width: f32,
    ) -> egui::Response {
        let font = theme::medium(12.5);
        let value_width = widgets::text_width(ui, value, font.clone()).min(max_width);
        let (rect, response) = ui.allocate_exact_size(vec2(value_width + 65., 32.), Sense::click());
        let painter = ui.painter();
        let fill = if response.hovered() {
            theme::PANEL_HOVER
        } else {
            theme::PANEL_RAISED
        };
        painter.rect_filled(rect, theme::radius(8), fill);
        let (symbol, tint) = if label == "Board" {
            (Icon::Boards, theme::BLUE)
        } else {
            (
                Icon::Plug,
                if value_colour == theme::TEXT {
                    theme::GREEN
                } else {
                    theme::TEXT_DIM
                },
            )
        };
        icons::paint(
            painter,
            Rect::from_center_size(rect.left_center() + vec2(17., 0.), vec2(15., 15.)),
            symbol,
            tint,
        );
        widgets::paint_line(
            ui,
            rect.left_center() + vec2(31., 0.),
            value,
            font,
            value_colour,
            value_width + 1.,
        );
        icons::paint(
            painter,
            Rect::from_center_size(rect.right_center() - vec2(15., 0.), vec2(11., 11.)),
            Icon::ChevronDown,
            theme::TEXT_DIM,
        );
        crate::studio::touched(&response, symbol);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }

    fn board_picker(&mut self, ui: &mut Ui) {
        let response = Self::picker(
            ui,
            "Board",
            self.board.name,
            theme::TEXT,
            // A long name ends in three dots where the bar is short of room: see `top_bar`.
            match ui.ctx().screen_rect().width() {
                width if width < 1000.0 => 186.0,
                _ => 215.0,
            },
        );
        let response =
            response.on_hover_text(format!("Board: {} · {}", self.board.name, self.board.chip));
        self.places.insert("board", response.rect);
        let popup = ui.make_persistent_id("board-list");
        if response.clicked() {
            ui.memory_mut(|memory| memory.toggle_popup(popup));
        }
        let mut chosen = None;
        egui::popup_below_widget(
            ui,
            popup,
            &response,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_min_width(330.0);
                egui::ScrollArea::vertical()
                    .max_height(440.0)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        for standing in [
                            Standing::Builds,
                            Standing::Written,
                            Standing::Listed,
                            Standing::NoRust,
                        ] {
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
                                if board_entry(ui, board, current, 0.0, true, self.settings.reduced_motion).clicked() {
                                    chosen = Some(board);
                                }
                            }
                        }
                    });
            },
        );
        if let Some(board) = chosen {
            ui.memory_mut(|memory| memory.close_popup());
            self.choose_board(board);
        }
    }

    fn port_picker(&mut self, ui: &mut Ui) {
        let current = self.ports.iter().find(|p| p.name == self.port);
        let locked: Vec<&str> = self
            .ports
            .iter()
            .filter(|port| port.locked_by(&self.settings.locked_ports))
            .map(|port| port.name.as_str())
            .collect();
        let (value, hint, colour) = match current {
            Some(port) => (
                port.name.as_str(),
                format!("Selected port: {}", port.label()),
                theme::TEXT,
            ),
            None if !locked.is_empty() => (
                "No port",
                format!("{} is locked, and Liyab does not use it. Open the list to choose a port, or to take the lock off.", locked.join(" and ")),
                theme::TEXT_DIM,
            ),
            None => (
                "No port",
                "Select a serial port".to_owned(),
                theme::TEXT_DIM,
            ),
        };
        let response = Self::picker(ui, "Port", value, colour, 100.).on_hover_text(hint);
        self.places.insert("port", response.rect);
        let popup = ui.make_persistent_id("port-list");
        if response.clicked() {
            ui.memory_mut(|memory| memory.toggle_popup(popup));
        }
        if std::mem::take(&mut self.open_port_list) {
            ui.memory_mut(|memory| memory.open_popup(popup));
        }
        let mut chosen: Option<String> = None;
        let mut lock_pressed: Option<String> = None;
        egui::popup_below_widget(
            ui,
            popup,
            &response,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_min_width(360.0);
                ui.spacing_mut().item_spacing.y = 1.0;
                if self.ports.is_empty() {
                    widgets::words(
                    ui,
                    "Nothing is plugged in that a program could be sent to. Plug the board in with a USB cable that carries data: some cables only charge.",
                    theme::body(12.5),
                    theme::TEXT_DIM,
                );
                }
                for port in &self.ports {
                    let is_locked = port.locked_by(&self.settings.locked_ports);
                    let under = if is_locked {
                        "Locked: Liyab does not open it or send to it.".to_string()
                    } else if port.boards.is_empty() {
                        String::new()
                    } else {
                        let names: Vec<&str> = port
                            .boards
                            .iter()
                            .filter_map(|id| boards::find(id))
                            .map(|board| board.name)
                            .take(3)
                            .collect();
                        format!("May be: {}", names.join(", "))
                    };
                    let label = port.label();
                    let row = Row {
                        title: &label,
                        under: &under,
                        selected: port.name == self.port,
                        enabled: !is_locked,
                        mark: None,
                        raised: true,
                    };
                    // The row leaves room at its end for a padlock. A port that is
                    // locked is never opened: it is for a board that is busy with
                    // something else.
                    let whole = ui.available_width();
                    let row = ui
                        .scope(|ui| {
                            ui.set_max_width(whole - 38.0);
                            widgets::row(ui, row)
                        })
                        .inner;
                    let lock = Rect::from_center_size(
                        pos2(row.rect.right() + 19.0, row.rect.center().y),
                        vec2(28.0, 28.0),
                    );
                    let pressed = ui.interact(
                        lock,
                        ui.id().with(("port-lock", port.name.as_str())),
                        Sense::click(),
                    );
                    if pressed.hovered() {
                        ui.painter()
                            .rect_filled(lock, theme::radius(6), theme::PANEL_RAISED);
                    }
                    icons::paint(
                        ui.painter(),
                        lock.shrink(6.0),
                        if is_locked { Icon::Lock } else { Icon::Unlock },
                        if is_locked {
                            theme::AMBER
                        } else if pressed.hovered() {
                            theme::TEXT
                        } else {
                            theme::TEXT_DIM
                        },
                    );
                    let says = if is_locked {
                        "Take the lock off: Liyab may use this port again"
                    } else {
                        "Lock this port: Liyab will never open it or send a program to it"
                    };
                    if pressed
                        .on_hover_text(says)
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        lock_pressed = Some(port.name.clone());
                    } else if row.clicked() {
                        chosen = Some(port.name.clone());
                    }
                }
            },
        );
        if let Some(port) = lock_pressed {
            self.toggle_port_lock(&port);
        }
        if let Some(port) = chosen {
            ui.memory_mut(|memory| memory.close_popup());
            self.port = port;
        }
    }

    fn hint_bar(&mut self, ui: &mut Ui) {
        let (text, tone) = self.hint();
        let rect = ui.max_rect();
        let painter = ui.painter();
        let colour = tone_colour(tone);
        painter.circle_filled(pos2(rect.left() + 4.0, rect.center().y), 3.5, colour);
        // Which Rust builds for this board: its number, and its name when it is not the usual one.
        let rust = match self.found.toolchain(self.board.channel) {
            Some(toolchain) if toolchain.channel() == "stable" => {
                format!("Rust {}", toolchain.rust())
            }
            Some(toolchain) => format!("Rust {} ({})", toolchain.rust(), toolchain.channel()),
            None => String::new(),
        };
        let rust = if let Some((line, column)) = self.workspace.caret {
            format!("Ln {line}, Col {column}     |     {rust}")
        } else {
            rust
        };
        let rust_width = widgets::text_width(ui, &rust, theme::body(11.5));
        painter.text(
            pos2(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            &rust,
            theme::body(11.5),
            theme::TEXT_FAINT,
        );
        let ink = if tone == Tone::Plain {
            theme::TEXT_DIM
        } else {
            theme::TEXT
        };
        let badge = widgets::tag_at(
            ui,
            pos2(rect.right() - rust_width - 14., rect.center().y),
            if self.building() { "Working" } else { "Local" },
            if self.building() {
                theme::EMBER
            } else {
                theme::GREEN
            },
        );
        let room = (rect.width() - 52.0 - rust_width - badge).max(0.0);
        widgets::paint_line(
            ui,
            pos2(rect.left() + 16.0, rect.center().y),
            &text,
            theme::body(12.5),
            ink,
            room,
        );
    }

    fn rail_buttons(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 2.0;
        let top = ui.cursor().top();
        for rail in Rail::ALL {
            if rail == Rail::Tools {
                ui.add_space((ui.available_height() - 55.).max(0.));
            }
            let (rect, response) = ui.allocate_exact_size(vec2(RAIL, 54.0), Sense::click());
            self.places.insert(
                match rail {
                    Rail::Sketches => "rail.sketches",
                    Rail::Examples => "rail.examples",
                    Rail::Lessons => "rail.lessons",
                    Rail::Boards => "rail.boards",
                    Rail::Tools => "rail.tools",
                    Rail::Libraries => "rail.libraries",
                },
                rect,
            );
            let selected = self.rail == Some(rail) && !self.workspace.focus;
            let ink = if selected {
                theme::TEXT
            } else if response.hovered() {
                theme::TEXT
            } else {
                theme::TEXT_DIM
            };
            let painter = ui.painter();
            let amount = if self.settings.reduced_motion {
                f32::from(u8::from(selected))
            } else {
                ui.ctx().animate_bool_with_time(response.id.with("rail-active"), selected, 0.14)
            };
            if amount > 0.0 {
                let tile = rect.shrink2(vec2(5.0, 2.0));
                painter.rect_filled(
                    tile,
                    theme::radius(12),
                    theme::mix(theme::RAIL, theme::EMBER, 0.14 * amount),
                );
                painter.rect_filled(
                    Rect::from_center_size(rect.left_center() + vec2(1.5, 0.), vec2(3., 25. * amount)),
                    2,
                    theme::EMBER,
                );
            } else if response.hovered() {
                painter.rect_filled(
                    rect.shrink2(vec2(7.0, 2.0)),
                    theme::radius(9),
                    theme::with_alpha(theme::PANEL_RAISED, 0.6),
                );
            }
            let icon = match rail {
                Rail::Sketches => Icon::Sketch,
                Rail::Examples => Icon::Examples,
                Rail::Lessons => Icon::Lessons,
                Rail::Boards => Icon::Boards,
                Rail::Tools => Icon::Tools,
                Rail::Libraries => Icon::Crate,
            };
            icons::paint(
                painter,
                Rect::from_center_size(
                    pos2(rect.center().x, rect.top() + 20.0 - amount),
                    vec2(18.0, 18.0) * (1.0 + 0.09 * amount),
                ),
                icon,
                theme::mix(ink, theme::EMBER, amount),
            );
            painter.text(
                pos2(rect.center().x, rect.bottom() - 12.0),
                Align2::CENTER_CENTER,
                rail.title(),
                theme::medium(10.5),
                ink,
            );
            crate::studio::touched(&response, icon);
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.workspace.focus = false;
                self.rail = if selected { None } else { Some(rail) };
            }
        }
        let bottom = ui.cursor().top();
        self.places.insert(
            "rail",
            Rect::from_min_max(pos2(0.0, top), pos2(RAIL, bottom)),
        );
    }

    fn search_box(ui: &mut Ui, filter: &mut String, hint: &str) {
        let (field, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.), Sense::hover());
        // Where it is, and in which frame: a lesson can point at it (see `App::draw`).
        let frame = ui.input(|input| input.time);
        ui.data_mut(|data| data.insert_temp(egui::Id::new("list.search"), (field, frame)));
        let edit = Rect::from_min_max(field.min + vec2(29., 6.), field.max - vec2(24., 3.));
        let id = ui.id().with(hint);
        let focused = ui.memory(|m| m.has_focus(id));
        ui.painter()
            .rect_filled(field, theme::radius(8), theme::CANVAS);
        ui.painter().rect_stroke(
            field,
            theme::radius(8),
            egui::Stroke::new(1., if focused { theme::EMBER } else { theme::BORDER }),
            egui::StrokeKind::Inside,
        );
        icons::paint(
            ui.painter(),
            Rect::from_center_size(field.left_center() + vec2(15., 0.), vec2(14., 14.)),
            Icon::Search,
            theme::TEXT_DIM,
        );
        ui.put(
            edit,
            egui::TextEdit::singleline(filter)
                .id(id)
                .hint_text(hint)
                .font(theme::body(12.))
                .desired_width(edit.width())
                .margin(egui::Margin::ZERO)
                .frame(false),
        );
        if !filter.is_empty() {
            let clear =
                Rect::from_center_size(field.right_center() - vec2(14., 0.), vec2(22., 22.));
            let hit = ui.interact(clear, id.with("clear"), Sense::click());
            icons::paint(
                ui.painter(),
                clear.shrink(5.),
                Icon::Cross,
                if hit.hovered() {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                },
            );
            if hit
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text("Clear search")
                .clicked()
                || (focused && ui.input(|i| i.key_pressed(egui::Key::Escape)))
            {
                filter.clear();
            }
        }
    }

    fn list(&mut self, ui: &mut Ui, rail: Rail) {
        ui.label(
            egui::RichText::new(rail.title())
                .font(theme::heading(14.5))
                .color(theme::TEXT),
        );
        if rail == Rail::Lessons {
            Self::search_box(ui, &mut self.workspace.lesson_filter, "Find a lesson");
        } else if rail == Rail::Examples {
            Self::search_box(ui, &mut self.example_filter, "Find an example");
        } else if rail == Rail::Libraries {
            use liyab_core::project::{KIT_LIBRARIES, LIBRARIES};
            Self::search_box(ui, &mut self.studio.search, "Find a library or a part");
            let used = KIT_LIBRARIES
                .iter()
                .filter(|library| library.used(&self.buffer.text))
                .count()
                + LIBRARIES
                    .iter()
                    .filter(|lib| lib.selected(&self.buffer.text))
                    .count();
            let current = self.studio.shelf;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                // Three parts of one list, side by side however narrow the list is.
                let width = ((ui.available_width() - 6.0) / 3.0).floor();
                let font = theme::medium(if width < 62.0 { 11.0 } else { 12.0 });
                for (shelf, title, about) in [
                    (
                        Shelf::Liyab,
                        format!("Liyab {}", KIT_LIBRARIES.len()),
                        "Short words for the board and the parts on it. They come with Liyab.",
                    ),
                    (
                        Shelf::Crates,
                        format!("Crates {}", LIBRARIES.len()),
                        "Crates from crates.io, each at a version that builds here.",
                    ),
                    (
                        Shelf::InUse,
                        format!("In use {used}"),
                        "What this sketch uses, of both kinds.",
                    ),
                ] {
                    let (cell, response) =
                        ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
                    let chosen = shelf == current;
                    let hot = response.hovered();
                    if chosen || hot {
                        ui.painter().rect_filled(
                            cell,
                            theme::radius(8),
                            if chosen {
                                theme::PANEL_RAISED
                            } else {
                                theme::PANEL_HOVER
                            },
                        );
                    }
                    ui.painter().text(
                        cell.center(),
                        Align2::CENTER_CENTER,
                        &title,
                        font.clone(),
                        if chosen || hot {
                            theme::TEXT
                        } else {
                            theme::TEXT_DIM
                        },
                    );
                    if response
                        .on_hover_text(about)
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.studio.shelf = shelf;
                    }
                }
            });
        }
        if rail == Rail::Tools {
            ui.checkbox(&mut self.settings.reduced_motion, "Reduce motion");
            ui.checkbox(&mut self.settings.skip_intro, "Skip intro");
            ui.add_space(5.0);
        }
        ui.add_space(4.0);
        // The handle runs in the margin of the panel, short of the strip that makes the panel wider.
        ui.spacing_mut().scroll.bar_outer_margin = -4.0;
        let scrolled = egui::ScrollArea::vertical()
            .id_salt((
                rail.title(),
                rail == Rail::Lessons && !self.workspace.lesson_filter.is_empty(),
            ))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                match rail {
                    Rail::Lessons => self.lesson_list(ui),
                    Rail::Examples => self.example_list(ui),
                    Rail::Sketches => self.sketch_list(ui),
                    Rail::Boards => self.board_list(ui),
                    Rail::Tools => self.tool_list(ui),
                    Rail::Libraries => self.library_shelf(ui),
                }
            });
        widgets::more_below(ui, &scrolled, theme::PANEL);
    }

    fn lesson_list(&mut self, ui: &mut Ui) {
        let (written, total) = lessons::count();
        let done = lessons::all()
            .iter()
            .filter(|l| self.settings.is_done(&l.id))
            .count();
        let query = self.workspace.lesson_filter.trim().to_lowercase();
        if query.is_empty() {
            let (progress, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 42.), Sense::hover());
            let painter = ui.painter();
            painter.text(
                progress.left_top() + vec2(2., 0.),
                Align2::LEFT_TOP,
                "Course progress",
                theme::medium(11.5),
                theme::TEXT_DIM,
            );
            painter.text(
                progress.right_top() - vec2(2., 0.),
                Align2::RIGHT_TOP,
                format!("{done} / {written}"),
                theme::mono_medium(11.),
                theme::TEXT,
            );
            // One segment per lesson went negative as soon as the course
            // grew wider than the shelf. Keep a single, truthful progress bar.
            let track = Rect::from_min_size(
                progress.left_top() + vec2(1., 23.),
                vec2((progress.width() - 2.).max(0.), 5.),
            );
            painter.rect_filled(track, 3, theme::PANEL_HOVER);
            let earned = course_fill(track.width(), done, written);
            if earned > 0.0 {
                painter.rect_filled(
                    Rect::from_min_size(track.min, vec2(earned, track.height())),
                    3,
                    theme::GREEN,
                );
            }
        }
        let mut open = None;
        let active = self.lesson.as_ref().map(|r| r.lesson.id.as_str());
        let mut shown = false;
        for shelf in lessons::shelves() {
            let shelf_match = shelf.title.to_lowercase().contains(&query);
            let ready: Vec<_> = lessons::on_shelf(&shelf.id)
                .enumerate()
                .filter(|(_, lesson)| {
                    shelf_match
                        || lesson.title.to_lowercase().contains(&query)
                        || lesson.about.to_lowercase().contains(&query)
                })
                .collect();
            let planned: Vec<_> = shelf
                .planned
                .iter()
                .filter(|name| {
                    self.studio.show_plan && (shelf_match || name.to_lowercase().contains(&query))
                })
                .collect();
            if ready.is_empty() && planned.is_empty() {
                continue;
            }
            shown = true;
            let expanded = !query.is_empty() || self.open_shelves.contains(&shelf.id);
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
            let painter = ui.painter();
            let (symbol, title, ink) = match shelf.id.as_str() {
                "start" => (Icon::Lessons, "Start here", theme::EMBER),
                "rust" => (Icon::Code, "Rust basics", theme::VIOLET),
                "chip" => (Icon::Boards, "Inside the chip", theme::GREEN),
                "esp" => (Icon::Wifi, "ESP32 & IoT", theme::BLUE),
                "window" => (Icon::Windowed, "Explore the IDE", theme::BLUE),
                "libraries" => (Icon::Crate, "Liyab libraries", theme::AMBER),
                "parts" => (Icon::Breadboard, "Pins, buses & parts", theme::AMBER),
                "async" => (Icon::Tasks, "Async & Embassy", theme::VIOLET),
                "boards" => (Icon::Boards, "Board guides", theme::GREEN),
                "tools" => (Icon::Debug, "Tools & debugging", theme::EMBER),
                "drivers" => (Icon::Tools, "Driver design", theme::BLUE),
                "mastery" => (Icon::Target, "Mastery", theme::VIOLET),
                _ => (Icon::Lessons, shelf.title.as_str(), theme::TEXT_DIM),
            };
            if response.hovered() || expanded {
                let fill = if response.hovered() { theme::PANEL_RAISED }
                    else { theme::mix(theme::PANEL, ink, 0.055) };
                painter.rect_filled(rect, theme::radius(8), fill);
            }
            icons::paint(
                painter,
                Rect::from_center_size(rect.left_center() + vec2(13.0, 0.0), vec2(16.0, 16.0)),
                symbol,
                ink,
            );
            widgets::paint_line(
                ui,
                rect.left_center() + vec2(29.0, 0.0),
                title,
                theme::heading(12.5),
                theme::TEXT,
                rect.width() - 77.0,
            );
            painter.text(
                rect.right_center() - vec2(29.0, 0.0),
                Align2::RIGHT_CENTER,
                ready.len().to_string(),
                theme::mono(11.5),
                theme::TEXT_DIM,
            );
            icons::paint(
                painter,
                Rect::from_center_size(rect.right_center() - vec2(13.0, 0.0), vec2(12.0, 12.0)),
                if expanded {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                },
                theme::TEXT_DIM,
            );
            crate::studio::touched(&response, symbol);
            if response
                .on_hover_text(&shelf.about)
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
                && query.is_empty()
                && !self.open_shelves.remove(&shelf.id)
            {
                self.open_shelves.insert(shelf.id.clone());
            }
            if !expanded {
                continue;
            }
            let ready_count = ready.len();
            for (i, lesson) in ready {
                let fits = lesson.fits(self.board.family);
                let selected = active == Some(&lesson.id);
                let completed = self.settings.is_done(&lesson.id);
                // A title that is too long for one line has two, and its row is so much higher. Of the lessons on a
                // shelf two in three were cut off before the word that tells them apart.
                let ink = if fits { theme::TEXT } else { theme::TEXT_FAINT };
                let title = widgets::in_two_lines(ui, &lesson.title, theme::medium(12.5), ink, ui.available_width() - 39.0);
                let more = if title.rows.len() > 1 { title.size().y / 2.0 } else { 0.0 };
                let (rect, response) = ui.allocate_exact_size(
                    vec2(ui.available_width(), 48.0 + more),
                    if fits { Sense::click() } else { Sense::hover() },
                );
                let painter = ui.painter();
                if selected || response.hovered() {
                    let fill = if selected {
                        theme::mix(theme::PANEL, theme::EMBER, 0.085)
                    } else {
                        theme::PANEL_RAISED
                    };
                    painter.rect_filled(rect, theme::radius(9), fill);
                }
                let center = rect.left_center() + vec2(16.0, 0.0);
                if query.is_empty() {
                    for (show, sign) in [(i > 0, -1.0_f32), (i + 1 < ready_count, 1.0)] {
                        if show {
                            painter.line_segment(
                                [center + vec2(0., 13. * sign), center + vec2(0., (28. + more / 2.) * sign)],
                                egui::Stroke::new(1.0, if completed { theme::GREEN } else { theme::BORDER }),
                            );
                        }
                    }
                }
                let tint = if completed {
                    theme::GREEN
                } else if selected {
                    theme::EMBER
                } else {
                    theme::TEXT_DIM
                };
                painter.circle_filled(center, 11.0, theme::with_alpha(tint, 0.10));
                if completed || selected {
                    icons::paint(
                        painter,
                        Rect::from_center_size(center, vec2(13.0, 13.0)),
                        if completed { Icon::Tick } else { Icon::Play },
                        tint,
                    );
                } else {
                    painter.text(
                        center,
                        Align2::CENTER_CENTER,
                        format!("{:02}", i + 1),
                        theme::mono(10.0),
                        tint,
                    );
                }
                let one_line = title.size().y - more;
                painter.galley(rect.left_top() + vec2(36.0, 15.0 - one_line / 2.0), title, ink);
                let under = 33.0 + more;
                icons::paint(
                    painter,
                    Rect::from_center_size(rect.left_top() + vec2(42.0, under), vec2(11.5, 11.5)),
                    Icon::Clock,
                    theme::TEXT_FAINT,
                );
                painter.text(
                    rect.left_top() + vec2(52.0, under),
                    Align2::LEFT_CENTER,
                    format!("{} min", lesson.minutes),
                    theme::body(11.0),
                    theme::TEXT_DIM,
                );
                let has_audio = lesson.steps.iter().enumerate().all(|(i, _)| {
                    crate::voice::seconds(&format!("{}/{i}", lesson.id)).is_some()
                });
                if has_audio {
                    icons::paint(
                        painter,
                        Rect::from_center_size(rect.left_top() + vec2(98.0, under), vec2(11.5, 11.5)),
                        Icon::Voice,
                        theme::TEXT_DIM,
                    );
                }
                if lesson.is_workshop() {
                    let kind = if !lesson.code.is_empty() { "Rust model" }
                        else if has_audio { "Workshop" } else { "Read" };
                    widgets::paint_line(ui, rect.left_top() + vec2(111.0, under), kind,
                        theme::medium(11.0), theme::AMBER, (rect.width() - 114.0).max(0.0));
                }
                if response
                    .on_hover_text(&lesson.about)
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    open = Some(lesson.id.clone());
                }
            }
            if self.studio.show_plan {
                for name in planned {
                    let (row, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::hover());
                    widgets::paint_line(
                        ui,
                        row.left_center() + vec2(21.0, 0.0),
                        name,
                        theme::body(11.5),
                        theme::TEXT_FAINT,
                        row.width() - 23.0,
                    );
                    response.on_hover_text(format!("{name} (planned)"));
                }
            }
            ui.add_space(6.0);
        }
        ui.add_space(10.0);
        if !shown && !query.is_empty() {
            widgets::words(
                ui,
                "No matching lessons. Try another topic or include the course outline.",
                theme::body(12.),
                theme::TEXT_DIM,
            );
        }
        let toggle = if self.studio.show_plan {
            "Hide outline".to_string()
        } else {
            format!("Course outline · {total}")
        };
        if widgets::button(ui, Some(Icon::Examples), &toggle, Look::Bare, true)
            .on_hover_text("Include titles still being written")
            .clicked()
        {
            self.studio.show_plan = !self.studio.show_plan;
        }
        if let Some(id) = open {
            self.open_lesson(&id);
        }
    }

    fn library_shelf(&mut self, ui: &mut Ui) {
        let query = self.studio.search.trim().to_ascii_lowercase();
        let shelf = self.studio.shelf;
        let only_used = shelf == Shelf::InUse;
        // A search looks through both kinds, whichever of them is on show.
        let searching = !query.is_empty();
        let mut matches = 0;
        if shelf != Shelf::Crates || searching {
            matches += self.kit_shelf(ui, &query, only_used);
        }
        if shelf != Shelf::Liyab || searching {
            matches += self.crate_shelf(ui, &query, only_used, matches > 0);
        }
        if matches == 0 {
            widgets::words(
                ui,
                if only_used && !searching {
                    "This sketch uses nothing from these lists yet. Liyab and Crates show all there is."
                } else {
                    "Nothing by that name."
                },
                theme::body(12.0),
                theme::TEXT_DIM,
            );
        }
    }

    /// The Liyab libraries, a row each: the short words for the board and the parts on
    /// it. They are the kit, and one line at the top of a sketch brings all of it in.
    /// Gives how many rows it showed.
    fn kit_shelf(&mut self, ui: &mut Ui, query: &str, only_used: bool) -> usize {
        use liyab_core::project::{self, KIT_LIBRARIES, KIT_LINE};
        let with_line = project::uses_kit(&self.buffer.text);
        let has_kit = project::has_kit(self.board);
        let idle = !self.building();
        let calm = self.settings.reduced_motion;
        if query.is_empty() && !only_used {
            // What they are, and the one line they need, said once at the top.
            widgets::card(ui, Some(theme::EMBER), |ui| {
                widgets::words(
                    ui,
                    "Short words for the board and the parts on it. One line at the top of a sketch brings them all in:",
                    theme::body(11.5),
                    theme::TEXT_DIM,
                );
                widgets::words(ui, KIT_LINE, theme::mono(11.5), theme::TEXT);
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if widgets::button(ui, None, "Copy the line", Look::Quiet, true).clicked() {
                        ui.ctx().copy_text(KIT_LINE.to_owned());
                        self.note("The line is copied. It goes at the top of a sketch.");
                    }
                    if with_line {
                        widgets::tag(ui, "this sketch has it", theme::GREEN);
                    } else {
                        widgets::tag(ui, "not in this sketch", theme::TEXT_DIM);
                    }
                });
            });
        }
        let mut shown = 0;
        let mut group = "";
        let mut wanted_example = None;
        for (index, library) in KIT_LIBRARIES.iter().enumerate() {
            if !library.found_by(query) {
                continue;
            }
            let used = library.used(&self.buffer.text);
            if only_used && !used {
                continue;
            }
            if library.group != group {
                group = library.group;
                widgets::section(ui, group);
            }
            shown += 1;
            let open = self.studio.chosen_kit == Some(index);
            let (row, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 49.0), Sense::click());
            let painter = ui.painter();
            if open || response.hovered() {
                painter.rect_filled(row, theme::radius(9), theme::PANEL_RAISED);
            }
            icons::paint(
                painter,
                Rect::from_center_size(row.left_center() + vec2(15.0, 0.0), vec2(17.0, 17.0)),
                if used { Icon::Tick } else { Icon::Spark },
                if used { theme::GREEN } else { theme::EMBER },
            );
            widgets::paint_line(
                ui,
                row.left_top() + vec2(31.0, 15.0),
                library.name,
                theme::heading(12.5),
                theme::TEXT,
                row.width() - 45.0,
            );
            widgets::paint_line(
                ui,
                row.left_top() + vec2(31.0, 33.0),
                library.blurb,
                theme::body(11.5),
                theme::TEXT_DIM,
                row.width() - 34.0,
            );
            if open && self.studio.bring_kit_into_view {
                // It was opened from elsewhere, and the list comes to it.
                response.scroll_to_me(Some(egui::Align::Min));
                self.studio.bring_kit_into_view = false;
            }
            if response
                .on_hover_text(library.blurb)
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                if open {
                    self.studio.chosen_kit = None;
                } else {
                    self.show_kit_library(index);
                }
            }
            if open {
                let example = examples::find(self.board.family, library.example);
                let mut put_in = false;
                let mut copied: Option<String> = None;
                widgets::card(ui, None, |ui| {
                    // What it is and what it needs, as two marks with a picture each.
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                        widgets::mark(ui, Some(Icon::Spark), "comes with Liyab", theme::EMBER);
                        widgets::mark(ui, Some(Icon::Pin), library.wires, theme::BLUE);
                    });
                    ui.add_space(3.0);
                    // The lines that use it, in the colors the editor gives them.
                    widgets::code_box(ui, library.sample);
                    ui.add_space(5.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                        if widgets::button(
                            ui,
                            Some(Icon::Examples),
                            "Open example",
                            Look::Primary,
                            example.is_some() && idle,
                        )
                        .on_hover_text("A whole sketch that uses it, with its wiring at the top")
                        .clicked()
                        {
                            wanted_example = Some(library.example);
                        }
                        if widgets::button(ui, Some(Icon::IndentMore), "Put in", Look::Quiet, has_kit)
                            .on_hover_text("Puts these lines into your sketch, under the line the cursor is on. Click in the sketch first, inside main.")
                            .clicked()
                        {
                            put_in = true;
                        }
                        if widgets::button(ui, Some(Icon::Copy), "", Look::Quiet, true)
                            .on_hover_text("Copy these lines, for inside main")
                            .clicked()
                        {
                            copied = Some(library.sample.to_owned());
                        }
                    });
                    ui.horizontal(|ui| {
                        let (dot, _) = ui.allocate_exact_size(vec2(14.0, 16.0), Sense::hover());
                        let (icon, tint) = if !has_kit {
                            (Icon::Warning, theme::AMBER)
                        } else if with_line {
                            (Icon::Tick, theme::GREEN)
                        } else {
                            (Icon::Info, theme::BLUE)
                        };
                        icons::paint(ui.painter(), Rect::from_center_size(dot.center(), vec2(11.0, 11.0)), icon, tint);
                        widgets::words(
                            ui,
                            if !has_kit {
                                "For a board with an ESP32, an RP2040 or an STM32."
                            } else if with_line {
                                "This sketch has the line at the top. These lines go inside main."
                            } else {
                                "These lines need the line at the top of the sketch. The example has it."
                            },
                            theme::body(11.0),
                            theme::TEXT_DIM,
                        );
                    });
                    // Every word of the library, with the sentence its source has over
                    // it: the ones that make the part, the ones that tell it to do
                    // something, and the ones that ask it something, each kind together.
                    let words = liyab_core::kit_guide::words_of(library);
                    if let Some(call) = word_groups(ui, "", words, calm) {
                        copied = Some(call);
                    }
                    for given in liyab_core::kit_guide::given_by(library) {
                        let title = format!("What a {} holds", given.name);
                        if let Some(call) = word_groups(ui, &title, &given.words, calm) {
                            copied = Some(call);
                        }
                    }
                });
                if put_in {
                    self.put_lines_in(library.sample);
                }
                if let Some(lines) = copied {
                    let one_line = !lines.contains('\n');
                    if self.scripted {
                        self.copied = Some(lines.clone());
                    } else {
                        ui.ctx().copy_text(lines.clone());
                    }
                    self.note(if one_line {
                        format!("Copied {lines}. Paste it into your sketch, and give it its values.")
                    } else {
                        "The lines are copied. They go inside main.".to_string()
                    });
                }
            }
        }
        if let Some(id) = wanted_example {
            self.show_example(id);
        }
        shown
    }

    /// The crates from crates.io that Liyab knows a version of, a row each. Gives how
    /// many rows it showed.
    fn crate_shelf(&mut self, ui: &mut Ui, query: &str, only_used: bool, heading: bool) -> usize {
        use liyab_core::project::LIBRARIES;
        let mut toggle = None;
        let can_add = self.board.can_build() && !self.buffer.is_nothing() && !self.building();
        let mut matches = 0;
        for (i, lib) in LIBRARIES.iter().enumerate() {
            if !format!("{} {}", lib.name, lib.blurb)
                .to_ascii_lowercase()
                .contains(query)
            {
                continue;
            }
            let selected = lib.selected(&self.buffer.text);
            if only_used && !selected {
                continue;
            }
            if heading && matches == 0 {
                widgets::section(ui, "Crates");
            }
            matches += 1;
            let open = self.studio.chosen == Some(i);
            let (row, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 49.0), Sense::click());
            let painter = ui.painter();
            if open || response.hovered() {
                painter.rect_filled(row, theme::radius(9), theme::PANEL_RAISED);
            }
            icons::paint(
                painter,
                Rect::from_center_size(row.left_center() + vec2(15.0, 0.0), vec2(17.0, 17.0)),
                if selected { Icon::Tick } else { Icon::Crate },
                if selected { theme::GREEN } else { theme::EMBER },
            );
            widgets::paint_line(
                ui,
                row.left_top() + vec2(31.0, 15.0),
                lib.name,
                theme::heading(12.5),
                theme::TEXT,
                row.width() - 45.0,
            );
            widgets::paint_line(
                ui,
                row.left_top() + vec2(31.0, 33.0),
                lib.blurb,
                theme::body(11.5),
                theme::TEXT_DIM,
                row.width() - 34.0,
            );
            if response
                .on_hover_text(lib.blurb)
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                self.studio.chosen = (!open).then_some(i);
            }
            if open {
                widgets::card(ui, None, |ui| {
                    widgets::tag(ui, &format!("v{}  ·  no_std", lib.version), theme::BLUE);
                    widgets::words(ui, lib.sample, theme::mono(11.0), theme::TEXT);
                    ui.add_space(5.0);
                    let added = lib.added(&self.buffer.text);
                    let label = if added {
                        "Remove"
                    } else if selected {
                        "In use"
                    } else {
                        "Add"
                    };
                    ui.horizontal_wrapped(|ui| {
                        if widgets::button(
                            ui,
                            None,
                            label,
                            Look::Primary,
                            can_add && (!selected || added),
                        )
                        .clicked()
                        {
                            toggle = Some(i);
                        }
                        if widgets::button(ui, None, "Copy", Look::Quiet, true)
                            .on_hover_text("Copy the example for use inside main")
                            .clicked()
                        {
                            ui.ctx().copy_text(lib.sample.to_owned());
                            self.note("Snippet copied for main().");
                        }
                    });
                    widgets::words(
                        ui,
                        if !can_add {
                            "Choose a supported board and an idle sketch."
                        } else if added {
                            "Removes only Lia's import. Your code stays."
                        } else {
                            "Verify fetches this crate once."
                        },
                        theme::body(11.0),
                        theme::TEXT_DIM,
                    );
                });
            }
        }
        if let Some(i) = toggle {
            self.toggle_lib(i);
        }
        matches
    }

    pub fn toggle_lib(&mut self, index: usize) {
        let Some(lib) = liyab_core::project::LIBRARIES.get(index) else {
            return;
        };
        if self.building() || !self.board.can_build() || self.buffer.is_nothing() {
            return;
        }
        self.buffer.text = lib.toggle(&self.buffer.text);
        self.forget_the_build();
        self.studio.chosen = Some(index);
        if self.studio.shelf == Shelf::Liyab {
            self.studio.shelf = Shelf::Crates;
        }
        // The import is written into the sketch: she carries the crate and shows where.
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Crate, now, 2.5);
        self.studio.present(now + 2.8, false);
        self.note(if lib.selected(&self.buffer.text) {
            format!("{} selected. Verify to build.", lib.name)
        } else {
            format!("Removed the {} import.", lib.name)
        });
    }

    fn example_list(&mut self, ui: &mut Ui) {
        let all = examples::for_family(self.board.family);
        if all.is_empty() {
            widgets::words(
                ui,
                &format!(
                    "There are no examples for the {} yet. {}",
                    self.board.name,
                    self.board.standing_sentence()
                ),
                theme::body(12.5),
                theme::TEXT_DIM,
            );
            return;
        }
        let current = match &self.buffer.origin {
            Origin::Example(id) => Some(id.clone()),
            _ => None,
        };
        let query = self.example_filter.trim().to_lowercase();
        let calm = self.settings.reduced_motion;
        let mut to_open = None;
        let mut shown = 0;
        for (group, members) in examples::groups(self.board.family) {
            let of_the_group = group.to_lowercase().contains(&query);
            let members: Vec<_> = members
                .into_iter()
                .filter(|example| {
                    query.is_empty()
                        || of_the_group
                        || example.title.to_lowercase().contains(&query)
                        || example.about.to_lowercase().contains(&query)
                        || example.id.contains(&query)
                })
                .collect();
            if members.is_empty() {
                continue;
            }
            shown += members.len();
            // A search opens every group that has something in it.
            let open = !query.is_empty() || self.open_groups.contains(group);
            let (icon, tint) = group_look(group);
            let head = widgets::group_head(
                ui,
                GroupHead {
                    icon,
                    tint,
                    title: group,
                    count: members.len(),
                    open: Some(open),
                },
            );
            if head.clicked() && query.is_empty() && !self.open_groups.remove(group) {
                self.open_groups.insert(group.to_string());
            }
            if !open {
                continue;
            }
            for example in members {
                // What an example needs besides the board is marked: nobody should open
                // one and find out at the upload that parts are missing.
                let mut marks: Vec<(&str, Color32, Option<Icon>)> = Vec::new();
                if example.wiring() {
                    marks.push(("parts to wire", theme::AMBER, Some(Icon::Breadboard)));
                }
                if example.radio {
                    marks.push(("radio", theme::BLUE, Some(Icon::Wifi)));
                }
                let entry = Entry {
                    picture: Picture::Icon(example_icon(example.id)),
                    tint,
                    title: example.title,
                    under: example.about,
                    under_rows: 3,
                    marks: &marks,
                    selected: current.as_deref() == Some(example.id),
                    enabled: true,
                    raised: false,
                    right_room: 0.0,
                    calm,
                };
                let needs = match (example.wiring(), example.radio) {
                    (true, true) => " It wants parts wired to the board, and the radio of the chip.",
                    (true, false) => " It wants parts wired to the board: what is written over the program says where each wire goes.",
                    (false, true) => " It uses the radio of the chip, and no parts.",
                    (false, false) => " It runs on the board alone.",
                };
                if widgets::entry(ui, entry)
                    .on_hover_text(format!("{}{needs}", example.about))
                    .clicked()
                {
                    to_open = Some(example.id);
                }
            }
            ui.add_space(4.0);
        }
        if shown == 0 {
            ui.add_space(6.0);
            widgets::words(
                ui,
                "No example has that in its name or in what it does. Try the name of a part, such as servo or OLED.",
                theme::body(12.0),
                theme::TEXT_DIM,
            );
        }
        if let Some(id) = to_open {
            self.show_example(id);
        }
    }

    /// The lines of the menu of a sketch in the Sketches list. Gives the one that was
    /// pressed, by its name.
    fn sketch_menu(&mut self, ui: &mut Ui) -> Option<&'static str> {
        ui.set_width(236.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        self.menus.lines.clear();
        let mut chosen = None;
        for (key, icon, text, hint) in [
            ("open", Icon::Sketch, "Open", "Puts this sketch in the editor."),
            ("rename", Icon::Rename, "Rename\u{2026}", "Gives the sketch and its file another name."),
            ("duplicate", Icon::Copy, "Duplicate", "Makes a copy of it beside it, to try something in without losing this one."),
            ("data-new", Icon::Plus, "New data file\u{2026}", "Makes a file beside this sketch: a web page, a style, a table. One line takes it into the program."),
            ("folder", Icon::Search, "Show in its folder", "Opens the sketchbook in File Explorer, with this sketch marked."),
            ("", Icon::Minus, "", ""),
            ("delete", Icon::Trash, "Delete\u{2026}", "Puts it in the Recycle Bin of Windows, after asking, with the files beside it. It can be taken back from there."),
        ] {
            if key.is_empty() {
                widgets::menu_gap(ui);
                continue;
            }
            self.menus.lines.push(text.to_string());
            let line = MenuLine {
                danger: key == "delete",
                ..MenuLine::new(Some(icon), text, "", true)
            };
            if widgets::menu_line(ui, line).on_hover_text(hint).clicked() {
                chosen = Some(key);
            }
        }
        chosen
    }

    fn sketch_list(&mut self, ui: &mut Ui) {
        // The two ways a sketch comes to be here: a new one, and one from anywhere on
        // the computer. Side by side where the list is wide enough for both.
        let mut starts_as = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            let new = widgets::button(ui, Some(Icon::Plus), "New sketch", Look::Quiet, true)
                .on_hover_text("A sketch of your own, and what it begins as. Ctrl+N begins one as the bare frame.");
            let kinds = ui.make_persistent_id("new-sketch-kinds");
            if new.clicked() {
                ui.memory_mut(|memory| memory.toggle_popup(kinds));
            }
            egui::popup_below_widget(ui, kinds, &new, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                ui.set_min_width(286.0);
                ui.spacing_mut().item_spacing.y = 1.0;
                widgets::section(ui, "A new sketch begins as");
                for (kind, icon, text, hint) in [
                    ("frame", Icon::Sketch, "The bare frame: no program yet", "A place for what runs once, and a place for what runs again and again. Nothing else. Ctrl+N"),
                    ("blink", Icon::Bulb, "Blink: the light of the board", "The light goes on and off. A program to change into your own."),
                    ("hello", Icon::Terminal, "Hello: a line to the serial monitor", "The board writes a line to this computer every second."),
                ] {
                    if widgets::menu_line(ui, MenuLine::new(Some(icon), text, "", true))
                        .on_hover_text(hint)
                        .clicked()
                    {
                        starts_as = Some(kind);
                    }
                }
            });
            if widgets::button(ui, Some(Icon::Folder), "Open\u{2026}", Look::Quiet, true)
                .on_hover_text("A sketch from anywhere on this computer. Ctrl+O")
                .clicked()
            {
                self.file_wanted = Some(crate::app::FileWanted::Open);
            }
        });
        if let Some(kind) = starts_as {
            ui.memory_mut(|memory| memory.close_popup());
            self.new_sketch_as(kind);
        }
        ui.add_space(8.0);
        let rows = self.sketch_rows();
        if rows.is_empty() {
            widgets::words(
                ui,
                "You have no sketches yet. Start a new one, or open an example, change it and press Ctrl+S: it is then kept here as yours.",
                theme::body(12.5),
                theme::TEXT_DIM,
            );
        }
        let current = match &self.buffer.origin {
            Origin::Sketch(path) => Some(path.clone()),
            _ => None,
        };
        // A sketch that was opened from somewhere else is not on this list: it says
        // where it is, so that nobody looks for it here.
        if let Some(path) = current.as_ref().filter(|path| !rows.iter().any(|row| row.path == **path)) {
            widgets::words(
                ui,
                &format!(
                    "Open now: {}, which is kept in {}",
                    path.file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    path.parent()
                        .map(|folder| folder.display().to_string())
                        .unwrap_or_default()
                ),
                theme::body(11.5),
                theme::TEXT_DIM,
            );
            ui.add_space(8.0);
        }
        let calm = self.settings.reduced_motion;
        let today = std::time::SystemTime::now();
        // What was chosen for which sketch: opening it, or a line of its menu.
        let mut wanted: Option<(&'static str, PathBuf)> = None;
        self.sketch_places.clear();
        for row in &rows {
            let name = crate::ui_find::sketch_name(&row.path);
            let open = current.as_ref() == Some(&row.path);
            let saved = row
                .saved
                .and_then(|saved| today.duration_since(saved).ok())
                .map(|since| format!(" \u{b7} {}", crate::ui_find::ago(since.as_secs())))
                .unwrap_or_default();
            let lines = if row.lines == 1 { "1 line".to_string() } else { format!("{} lines", row.lines) };
            // In a narrow list "ago" goes before a part of the number does.
            let whole = format!("{lines}{saved}");
            let under = if widgets::fits_in_an_entry(ui, &whole, 28.0) {
                whole
            } else {
                whole.trim_end_matches(" ago").to_string()
            };
            let beside = match row.files {
                0 => String::new(),
                1 => "1 data file".to_string(),
                more => format!("{more} data files"),
            };
            let mut marks: Vec<(&str, Color32, Option<Icon>)> = Vec::new();
            if open && self.buffer.changed() {
                marks.push(("not saved yet", theme::EMBER, None));
            }
            if row.files > 0 {
                marks.push((beside.as_str(), theme::BLUE, Some(Icon::Archive)));
            }
            let entry = Entry {
                picture: Picture::Icon(Icon::Sketch),
                tint: if open { theme::EMBER } else { theme::BLUE },
                title: &name,
                under: &under,
                under_rows: 1,
                marks: &marks,
                selected: open,
                enabled: true,
                raised: false,
                right_room: 28.0,
                calm,
            };
            let response = widgets::entry(ui, entry);
            self.sketch_places.push((row.path.clone(), response.rect));
            // Three dots at its right end open the same menu as the right button.
            let more = Rect::from_center_size(
                pos2(response.rect.right() - 16.0, response.rect.center().y),
                vec2(24.0, 24.0),
            );
            let dots = ui.interact(more, ui.id().with(("sketch-more", name.as_str())), Sense::click());
            let menu = ui.make_persistent_id(("sketch-menu", name.as_str()));
            let menu_open = ui.memory(|memory| memory.is_popup_open(menu));
            if response.hovered() || dots.hovered() || open || menu_open {
                if dots.hovered() || menu_open {
                    ui.painter().rect_filled(more, theme::radius(6), theme::PANEL_HOVER);
                }
                icons::paint(
                    ui.painter(),
                    more.shrink(5.0),
                    Icon::More,
                    if dots.hovered() || menu_open { theme::TEXT } else { theme::TEXT_DIM },
                );
            }
            let dots = dots
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text("Rename, duplicate, delete: what can be done with this sketch. The right button opens the same menu.");
            if dots.clicked() {
                ui.memory_mut(|memory| memory.toggle_popup(menu));
            }
            let mut picked = None;
            egui::popup_below_widget(ui, menu, &dots, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                picked = self.sketch_menu(ui);
            });
            if picked.is_some() {
                ui.memory_mut(|memory| memory.close_popup());
            }
            response.context_menu(|ui| {
                if let Some(key) = self.sketch_menu(ui) {
                    picked = Some(key);
                    ui.close_menu();
                }
            });
            if let Some(key) = picked {
                wanted = Some((key, row.path.clone()));
            } else if response.clicked() {
                wanted = Some(("open", row.path.clone()));
            }
        }
        if let Some((key, path)) = wanted {
            match key {
                "rename" => self.ask(Asking::SketchName {
                    typed: crate::ui_find::sketch_name(&path),
                    path,
                }),
                "delete" => self.ask(Asking::SketchDelete { path }),
                "duplicate" => {
                    if let Err(error) = self.sketch_duplicate(&path) {
                        self.warn(error);
                    }
                }
                "data-new" => {
                    let is_open = |app: &App| matches!(&app.buffer.origin, Origin::Sketch(open) if *open == path);
                    if !is_open(self) {
                        self.open_sketch_asked(&path);
                    }
                    if is_open(self) {
                        self.data_new();
                    }
                }
                "folder" => {
                    if self.scripted {
                        self.note("A script does not open File Explorer.");
                    } else if let Err(error) = crate::files::show_in_its_folder(&path) {
                        self.warn(error);
                    }
                }
                _ => self.open_sketch_asked(&path),
            }
        }
        ui.add_space(10.0);
        widgets::words(
            ui,
            &format!("Kept in {}", self.paths.sketchbook().display()),
            theme::body(11.0),
            theme::TEXT_FAINT,
        );
    }

    fn board_list(&mut self, ui: &mut Ui) {
        let mut chosen = None;
        let calm = self.settings.reduced_motion;
        // The light of the board that is chosen glows and fades, slowly, as a board
        // that is alive does.
        let glow = if calm {
            1.0
        } else {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(90));
            (0.5 + 0.5 * (self.now() * 2.2).sin()) as f32
        };
        for standing in [
            Standing::Builds,
            Standing::Written,
            Standing::Listed,
            Standing::NoRust,
        ] {
            let of_this: Vec<_> = boards::all()
                .iter()
                .filter(|board| board.standing == standing)
                .collect();
            if of_this.is_empty() {
                continue;
            }
            let (icon, tint) = match standing {
                Standing::Builds => (Icon::Tick, theme::GREEN),
                Standing::Written => (Icon::Clock, theme::BLUE),
                Standing::Listed => (Icon::Clock, theme::TEXT_DIM),
                Standing::NoRust => (Icon::Cross, theme::RED),
            };
            widgets::group_head(
                ui,
                GroupHead {
                    icon,
                    tint,
                    title: standing.word(),
                    count: of_this.len(),
                    open: None,
                },
            )
            .on_hover_text(standing.of_the_group());
            for board in of_this {
                let current = std::ptr::eq(board, self.board);
                let lit = if current { 0.3 + 0.7 * glow } else { 0.0 };
                if board_entry(ui, board, current, lit, false, calm).clicked() {
                    chosen = Some(board);
                }
            }
            ui.add_space(8.0);
        }
        if let Some(board) = chosen {
            self.choose_board(board);
            self.side = crate::app::Side::Board;
        }
    }

    fn tool_list(&mut self, ui: &mut Ui) {
        let calm = self.settings.reduced_motion;
        let needs = toolchain::needs(self.board, &self.found);
        let missing = needs.iter().filter(|need| !need.met).count();
        // What the board that is chosen needs, each thing with a mark that says whether
        // it is here, and the command that gets it when it is not.
        widgets::group_head(
            ui,
            GroupHead {
                icon: Icon::Boards,
                tint: family_colour(self.board.family),
                title: &format!("For the {}", self.board.name),
                count: needs.len(),
                open: None,
            },
        );
        if !self.board.can_build() {
            widgets::words(
                ui,
                &format!("{} {}", self.board.standing_sentence(), self.board.lacks),
                theme::body(12.0),
                theme::TEXT_DIM,
            );
        }
        if !needs.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                if missing == 0 {
                    widgets::mark(ui, Some(Icon::Tick), "everything it needs is here", theme::GREEN);
                } else {
                    let words = if missing == 1 { "1 thing is missing".to_string() } else { format!("{missing} things are missing") };
                    widgets::mark(ui, Some(Icon::Warning), &words, theme::AMBER);
                }
            });
            ui.add_space(3.0);
        }
        // What is missing, Get ready can fetch: its card comes before the list.
        self.get_ready_card(ui);
        // The folder of whoever uses this computer carries their name, and is long. What
        // was found inside it is said from there on, as "your user folder": shorter to
        // read, and a picture of this list then shows nobody's name. The whole of it is
        // in the note of the pointer.
        let home = std::env::var("USERPROFILE").unwrap_or_default();
        let from_home = |words: &str| -> String {
            if home.len() > 3 {
                words.replace(&format!("{home}\\"), "your user folder\\")
            } else {
                words.to_string()
            }
        };
        let mut copied: Option<String> = None;
        for need in &needs {
            let detail = from_home(&need.detail);
            let marks: [(&str, Color32, Option<Icon>); 1] = if need.met {
                [("here", theme::GREEN, Some(Icon::Tick))]
            } else {
                [("missing", theme::RED, Some(Icon::Cross))]
            };
            widgets::entry(
                ui,
                Entry {
                    picture: Picture::Icon(if need.met { Icon::Tick } else { Icon::Warning }),
                    tint: if need.met { theme::GREEN } else { theme::RED },
                    title: &need.what,
                    under: &detail,
                    under_rows: 3,
                    marks: &marks,
                    selected: false,
                    enabled: true,
                    raised: false,
                    right_room: 0.0,
                    calm,
                },
            )
            .on_hover_text(&need.detail);
            if let Some(mend) = &need.mend {
                // The command that gets it, as it is typed into a terminal, and a
                // button that copies it.
                widgets::code_box(ui, mend);
                ui.add_space(3.0);
                if widgets::button(ui, Some(Icon::Copy), "Copy the command", Look::Quiet, true)
                    .on_hover_text("Paste it into a terminal, as PowerShell is, and press Enter. Then press Look again here.")
                    .clicked()
                {
                    copied = Some(mend.clone());
                }
                ui.add_space(4.0);
            }
        }
        if let Some(command) = copied {
            ui.ctx().copy_text(command);
            self.note("The command is copied. Paste it into a terminal, and press Look again when it is done.");
        }

        ui.add_space(6.0);
        widgets::group_head(
            ui,
            GroupHead {
                icon: Icon::Code,
                tint: theme::EMBER,
                title: "Rust on this computer",
                count: self.found.toolchains.len(),
                open: None,
            },
        );
        if self.found.toolchains.is_empty() {
            widgets::words(
                ui,
                "Rust was not found. Get ready fetches it, into a folder of Liyab's own.",
                theme::body(12.0),
                theme::AMBER,
            );
        }
        for toolchain in &self.found.toolchains {
            let used = toolchain.channel() == self.board.channel && self.board.can_build();
            let marks: Vec<(&str, Color32, Option<Icon>)> = if used {
                vec![("used for this board", theme::GREEN, Some(Icon::Tick))]
            } else {
                Vec::new()
            };
            let title = format!("{} \u{b7} Rust {}", toolchain.channel(), toolchain.rust());
            widgets::entry(
                ui,
                Entry {
                    picture: Picture::Icon(Icon::Code),
                    tint: if used { theme::EMBER } else { theme::TEXT_DIM },
                    title: &title,
                    under: &toolchain.builds_for(),
                    under_rows: 2,
                    marks: &marks,
                    selected: false,
                    enabled: true,
                    raised: false,
                    right_room: 0.0,
                    calm,
                },
            )
            .on_hover_text(format!("{}\n{}", toolchain.name, toolchain.version));
        }

        ui.add_space(6.0);
        widgets::group_head(
            ui,
            GroupHead {
                icon: Icon::Tools,
                tint: theme::BLUE,
                title: "Tools",
                count: self.found.tools.len(),
                open: None,
            },
        );
        for tool in &self.found.tools {
            widgets::entry(
                ui,
                Entry {
                    picture: Picture::Icon(Icon::Tools),
                    tint: theme::BLUE,
                    title: &tool.name,
                    under: tool.from,
                    under_rows: 2,
                    marks: &[],
                    selected: false,
                    enabled: true,
                    raised: false,
                    right_room: 0.0,
                    calm,
                },
            )
            .on_hover_text(tool.path.display().to_string());
        }
        ui.add_space(10.0);
        if widgets::button(ui, None, "Look again", Look::Quiet, true)
            .on_hover_text("Looks at what is installed again, after you installed something.")
            .clicked()
        {
            self.found = toolchain::look(&self.paths);
            self.note("Looked again at what is installed.");
        }
        ui.add_space(6.0);
        let project = self
            .paths
            .build_dir(self.board.id, &self.buffer.project_name());
        let there = project.is_dir();
        let show = widgets::button(ui, None, "Show the project Liyab wrote", Look::Quiet, there)
            .on_hover_text("Opens the folder of the Cargo project Liyab writes around this sketch. It is a normal project: cargo builds it without Liyab.");
        if show.clicked() {
            let _ = std::process::Command::new("explorer").arg(&project).spawn();
        }
        if !there {
            widgets::words(
                ui,
                "The project is written when you first press Verify.",
                theme::body(11.0),
                theme::TEXT_FAINT,
            );
        }
    }
}

#[cfg(test)]
mod course_tests {
    use super::course_fill;

    #[test]
    fn even_a_course_with_more_steps_than_pixels_keeps_a_visible_first_step() {
        for width in [160.,180.,210.,436.] {
            assert_eq!(course_fill(width,0,0),0.);
            assert_eq!(course_fill(width,0,401),0.);
            assert!(course_fill(width,1,401)>=1.0);
            assert_eq!(course_fill(width,200,400),width*0.5);
            assert_eq!(course_fill(width,401,401),width);
            assert_eq!(course_fill(width,500,401),width);
        }
    }
}
