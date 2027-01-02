//! The few controls Liyab is made of: a button, a row of a list, a small label.
//!
//! They are drawn here and not taken ready-made, so that every one of them looks the same
//! everywhere and the one to press next can be made to stand out.

use crate::icons::{self, Icon};
use crate::theme;
use egui::text::{LayoutJob, TextFormat};
use egui::{pos2, vec2, Align2, Color32, CursorIcon, FontId, Rect, Response, Sense, Stroke, Ui};
use liyab_core::runner::{Does, ShownLine};

/// How much a button asks to be pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The thing to do next. One on the screen at a time.
    Primary,
    /// An ordinary button.
    Quiet,
    /// A button that is only words until the pointer is on it.
    Bare,
}

pub fn text_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.fonts(|fonts| fonts.layout_no_wrap(text.to_owned(), font, Color32::WHITE))
        .size()
        .x
}

/// One line of text that ends in "…" where there is no room for the rest of it. Text
/// that is merely cut off looks like a mistake; text that ends in "…" says there is more.
pub fn one_line(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = in_one_line(width);
    ui.fonts(|fonts| fonts.layout_job(job))
}

fn in_one_line(width: f32) -> egui::text::TextWrapping {
    egui::text::TextWrapping {
        max_width: width.max(8.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    }
}

/// Paints one line of text with its left end at `left` and its middle at that height.
pub fn paint_line(
    ui: &Ui,
    left: egui::Pos2,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> f32 {
    let galley = one_line(ui, text, font, color, width);
    let size = galley.size();
    ui.painter()
        .galley(pos2(left.x, left.y - size.y / 2.0), galley, color);
    size.x
}

/// A title that takes more lines where one is too short for it, and ends in dots where `most` of them are.
pub fn in_lines(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32, most: usize) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, width.max(40.0));
    job.wrap.max_rows = most;
    ui.fonts(|fonts| fonts.layout_job(job))
}

/// The same for words with words of a program in them, each between backticks: see `words`.
pub fn paint_words(ui: &Ui, left: egui::Pos2, text: &str, font: FontId, color: Color32, width: f32) {
    let mut job = with_code(text, font, color);
    job.wrap = in_one_line(width);
    let galley = ui.fonts(|fonts| fonts.layout_job(job));
    let top = left.y - galley.size().y / 2.0;
    ui.painter().galley(pos2(left.x, top), galley, color);
}

/// How wide `button` draws a button with these words, with or without a picture before
/// them. A row that has to choose between words and pictures asks this first.
pub fn button_width(ui: &Ui, with_icon: bool, text: &str) -> f32 {
    let icon_room = if with_icon { 20.0 } else { 0.0 };
    let padding = if text.is_empty() { 8.0 } else { 12.0 };
    text_width(ui, text, theme::medium(12.5)) + icon_room + 2.0 * padding
        - if text.is_empty() && with_icon { 6.0 } else { 0.0 }
}

/// How wide `tag` draws a small word.
pub fn tag_width(ui: &Ui, text: &str) -> f32 {
    text_width(ui, text, theme::medium(10.5)) + 12.0
}

/// A button with an optional icon before its words.
pub fn button(ui: &mut Ui, icon: Option<Icon>, text: &str, look: Look, enabled: bool) -> Response {
    let font = theme::medium(12.5);
    let icon_room = if icon.is_some() { 20.0 } else { 0.0 };
    let padding = if text.is_empty() { 8.0 } else { 12.0 };
    let width = button_width(ui, icon.is_some(), text);
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, 30.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if ui.is_rect_visible(rect) {
        let hot = enabled && response.hovered();
        let (fill, ink) = match (look, enabled) {
            (_, false) => (theme::PANEL_RAISED, theme::TEXT_FAINT),
            (Look::Primary, _) => (
                if hot {
                    theme::mix(theme::EMBER, Color32::WHITE, 0.14)
                } else {
                    theme::EMBER
                },
                theme::CANVAS,
            ),
            (Look::Quiet, _) => (
                if hot {
                    theme::PANEL_HOVER
                } else {
                    theme::PANEL_RAISED
                },
                theme::TEXT,
            ),
            (Look::Bare, _) => (
                if hot {
                    theme::PANEL_HOVER
                } else {
                    Color32::TRANSPARENT
                },
                if hot { theme::TEXT } else { theme::TEXT_DIM },
            ),
        };
        let painter = ui.painter();
        let down = enabled && response.is_pointer_button_down_on();
        let fill = if down { theme::mix(fill, theme::EMBER, 0.13) } else { fill };
        painter.rect_filled(rect, theme::radius(8), fill);
        if hot || response.has_focus() {
            let outline = if down || response.has_focus() { theme::EMBER } else { theme::TEXT_DIM };
            painter.rect_stroke(rect, theme::radius(8), Stroke::new(1., theme::with_alpha(outline, 0.48)),
                egui::StrokeKind::Inside);
        }
        let mut x = rect.left() + padding;
        if let Some(icon) = icon {
            icons::paint(
                painter,
                Rect::from_center_size(pos2(x + 7.0, rect.center().y), vec2(14.0, 14.0)),
                icon,
                ink,
            );
            x += icon_room;
        }
        painter.text(
            pos2(x, rect.center().y),
            Align2::LEFT_CENTER,
            text,
            font,
            ink,
        );
    }
    if enabled {
        crate::studio::touched(&response, icon.unwrap_or(Icon::Button));
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// A line of a menu at the top, or of the menu of the right button: a picture, what the
/// line does, and at the right the keys that do the same.
pub struct MenuLine<'a> {
    pub icon: Option<Icon>,
    pub text: &'a str,
    pub beside: &'a str,
    pub enabled: bool,
    /// An arrow at the right: the line opens a list of its own.
    pub more: bool,
    /// The list it opens is open now: the line stays lit.
    pub open: bool,
    /// A line that takes something away for good is written in red.
    pub danger: bool,
}

impl<'a> MenuLine<'a> {
    pub fn new(icon: Option<Icon>, text: &'a str, beside: &'a str, enabled: bool) -> MenuLine<'a> {
        MenuLine {
            icon,
            text,
            beside,
            enabled,
            more: false,
            open: false,
            danger: false,
        }
    }
}

/// How high a line of a menu is.
pub const MENU_LINE: f32 = 27.0;

/// One of a few things to choose from: a row across, with a picture on a tile, its words over as
/// many lines as they need, and an arrow that says it leads somewhere. `begins` is how the thing
/// itself begins: it stands under its name in small letters, over two lines at the most.
pub fn pick_row(ui: &mut Ui, icon: Icon, tint: Color32, text: &str, begins: &str) -> Response {
    const LEFT: f32 = 40.0;
    const BETWEEN: f32 = 2.0;
    let width = ui.available_width();
    let room = (width - LEFT - 26.0).max(40.0);
    let galley = ui.fonts(|fonts| fonts.layout(text.to_owned(), theme::medium(12.5), theme::TEXT, room));
    let under = (!begins.is_empty()).then(|| {
        let mut job = egui::text::LayoutJob::simple(begins.to_owned(), theme::body(11.5), theme::TEXT_DIM, room);
        job.wrap.max_rows = 2;
        ui.fonts(|fonts| fonts.layout_job(job))
    });
    let high = galley.size().y + under.as_ref().map_or(0.0, |under| under.size().y + BETWEEN);
    let (rect, response) = ui.allocate_exact_size(vec2(width, (high + 16.0).max(36.0)), Sense::click());
    if ui.is_rect_visible(rect) {
        let hot = ui.ctx().animate_bool_with_time(response.id.with("hot"), response.hovered(), 0.1);
        let painter = ui.painter();
        let ground = theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hot);
        let edge = theme::mix(theme::BORDER, tint, 0.65 * hot);
        painter.rect(rect, theme::radius(9), ground, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
        let tile = Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(24.0, 24.0));
        painter.rect_filled(tile, theme::radius(7), theme::with_alpha(tint, 0.13 + 0.07 * hot));
        icons::paint(painter, tile.shrink(6.0), icon, tint);
        let top = rect.center().y - high / 2.0;
        let below = top + galley.size().y + BETWEEN;
        painter.galley(pos2(rect.left() + LEFT, top), galley, theme::TEXT);
        if let Some(under) = under {
            painter.galley(pos2(rect.left() + LEFT, below), under, theme::TEXT_DIM);
        }
        icons::paint(
            painter,
            Rect::from_center_size(pos2(rect.right() - 13.0 + 2.0 * hot, rect.center().y), vec2(11.0, 11.0)),
            Icon::ChevronRight,
            theme::mix(theme::TEXT_FAINT, tint, hot),
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// What a row of the panel at the right leads to, told at the left of the panel once the pointer rests on the row.
/// Told under the pointer, as egui does it, it lay over the rows below, which the pointer goes to next.
pub fn tell_beside(ui: &Ui, row: &Response, text: &str) {
    const WIDE: f32 = 340.0;
    const BETWEEN: f32 = 34.0;
    if text.is_empty() || !row.hovered() {
        return;
    }
    let rested = ui.input(|input| input.pointer.time_since_last_movement());
    let wait = ui.style().interaction.tooltip_delay;
    if rested < wait {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f32(wait - rested));
        return;
    }
    let left = row.rect.left() - WIDE - BETWEEN;
    let at = pos2(left.max(8.0), row.rect.top() - 4.0);
    egui::show_tooltip_at(ui.ctx(), ui.layer_id(), row.id.with("beside"), at, |ui| {
        ui.set_max_width(WIDE);
        ui.label(text);
    });
}

pub fn menu_line(ui: &mut Ui, line: MenuLine<'_>) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), MENU_LINE),
        if line.enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if ui.is_rect_visible(rect) {
        // The ground comes up under the pointer and goes again, quickly.
        let hot = ui.ctx().animate_bool_with_time(
            response.id.with("hot"),
            line.enabled && (response.hovered() || line.open),
            0.07,
        );
        if hot > 0.0 {
            ui.painter().rect_filled(
                rect,
                theme::radius(6),
                theme::with_alpha(theme::PANEL_HOVER, hot),
            );
        }
        let (ink, dim) = match (line.enabled, line.danger) {
            (false, _) => (theme::TEXT_FAINT, theme::TEXT_FAINT),
            (true, true) => (theme::RED, theme::RED),
            (true, false) => (theme::TEXT, theme::mix(theme::TEXT_DIM, theme::EMBER, hot * 0.85)),
        };
        if let Some(icon) = line.icon {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(14.0, 14.0)),
                icon,
                dim,
            );
        }
        let beside_font = theme::body(11.5);
        let beside_room = (rect.width() / 2.0 - 12.0).max(8.0);
        let beside_width = if line.more {
            14.0
        } else if line.beside.is_empty() {
            0.0
        } else {
            text_width(ui, line.beside, beside_font.clone()).min(beside_room)
        };
        let room = rect.width() - 33.0 - beside_width - 24.0;
        paint_line(
            ui,
            pos2(rect.left() + 33.0, rect.center().y),
            line.text,
            theme::medium(12.5),
            ink,
            room,
        );
        if line.more {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(pos2(rect.right() - 13.0, rect.center().y), vec2(11.0, 11.0)),
                Icon::ChevronRight,
                if line.enabled { theme::TEXT_DIM } else { theme::TEXT_FAINT },
            );
        } else if !line.beside.is_empty() {
            paint_line(
                ui,
                pos2(rect.right() - 11.0 - beside_width, rect.center().y),
                line.beside,
                beside_font,
                theme::TEXT_FAINT,
                beside_width + 1.0,
            );
        }
    }
    if line.enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// A thin line between two groups of a menu.
pub fn menu_gap(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(rect.left() + 6.0, rect.center().y),
            pos2(rect.right() - 6.0, rect.center().y),
        ],
        Stroke::new(1.0, theme::BORDER),
    );
}

/// The picture at the left of an entry of a list.
#[derive(Clone, Copy)]
pub enum Picture {
    Icon(Icon),
    /// A small picture of a board of a family, and how bright its light is: nought to one.
    Board(liyab_core::boards::Family, f32),
}

/// An entry of a list at the left with a picture before it: an example, a board, a sketch.
pub struct Entry<'a> {
    pub picture: Picture,
    /// The color of its picture and of the tile it stands on.
    pub tint: Color32,
    pub title: &'a str,
    pub under: &'a str,
    /// How many lines of `under` are shown at most. What does not fit ends in three dots.
    pub under_rows: usize,
    /// Small marks under the words: a word, its color, and a picture before it.
    pub marks: &'a [(&'a str, Color32, Option<Icon>)],
    pub selected: bool,
    pub enabled: bool,
    /// Whether the list is on a raised ground, as in a menu.
    pub raised: bool,
    /// Room kept free at the right, for a button the caller draws there.
    pub right_room: f32,
    /// Nothing moves: the setting that reduces motion.
    pub calm: bool,
}

/// The side of the tile an entry of a list has its picture on, and where its words begin.
const TILE: f32 = 30.0;
const BESIDE_THE_TILE: f32 = 6.0 + TILE + 10.0;

/// Whether the small words of an entry fit on one line, with `right_room` kept free at its right.
pub fn fits_in_an_entry(ui: &Ui, under: &str, right_room: f32) -> bool {
    text_width(ui, under, theme::body(11.5)) + 1.0 <= ui.available_width() - BESIDE_THE_TILE - 8.0 - right_room
}

/// Lays out a few lines of words that end in three dots where there are more.
fn few_lines(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32, rows: usize) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, width.max(24.0));
    job.wrap.max_rows = rows.max(1);
    job.wrap.overflow_character = Some('…');
    ui.fonts(|fonts| fonts.layout_job(job))
}

pub fn entry(ui: &mut Ui, entry: Entry<'_>) -> Response {
    let width = ui.available_width();
    let left = BESIDE_THE_TILE;
    let wrap = (width - left - 8.0 - entry.right_room).max(40.0);
    let ink = if entry.enabled {
        theme::TEXT
    } else {
        theme::TEXT_FAINT
    };
    let title = few_lines(ui, entry.title, theme::medium(12.5), ink, wrap, 2);
    let under = (!entry.under.is_empty()).then(|| {
        few_lines(
            ui,
            entry.under,
            theme::body(11.5),
            if entry.enabled {
                theme::TEXT_DIM
            } else {
                theme::TEXT_FAINT
            },
            wrap,
            entry.under_rows,
        )
    });
    let marks_height = if entry.marks.is_empty() { 0.0 } else { 21.0 };
    let words = title.size().y + under.as_ref().map_or(0.0, |galley| galley.size().y + 1.0) + marks_height;
    let height = (words + 16.0).max(TILE + 14.0);
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, height),
        if entry.enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if ui.is_rect_visible(rect) {
        let hovered = entry.enabled && response.hovered();
        let hot = if entry.calm {
            f32::from(u8::from(hovered))
        } else {
            ui.ctx().animate_bool_with_time(response.id.with("hot"), hovered, 0.12)
        };
        let chosen = if entry.calm {
            f32::from(u8::from(entry.selected))
        } else {
            ui.ctx().animate_bool_with_time(response.id.with("chosen"), entry.selected, 0.18)
        };
        let painter = ui.painter();
        let ground = if entry.raised {
            theme::PANEL_HOVER
        } else {
            theme::PANEL_RAISED
        };
        if chosen > 0.0 {
            painter.rect_filled(
                rect,
                theme::radius(9),
                theme::with_alpha(theme::mix(ground, theme::EMBER, 0.09), chosen),
            );
            // A bar of ember down its left edge, that grows from the middle when it is chosen.
            let half = (rect.height() / 2.0 - 8.0) * chosen;
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(rect.left(), rect.center().y - half),
                    pos2(rect.left() + 3.0, rect.center().y + half),
                ),
                theme::radius(2),
                theme::EMBER,
            );
        }
        if hot > 0.0 && !entry.selected {
            painter.rect_filled(rect, theme::radius(9), theme::with_alpha(ground, 0.75 * hot));
        }
        // The picture, on a tile of its own color. It comes a little toward the words
        // under the pointer.
        let tile = Rect::from_min_size(
            pos2(rect.left() + 6.0 + 1.5 * hot, rect.top() + 7.0),
            vec2(TILE, TILE),
        );
        let lit = if entry.enabled { 0.55 + 0.45 * hot.max(chosen) } else { 0.35 };
        let colour = theme::mix(theme::TEXT_FAINT, entry.tint, lit);
        painter.rect_filled(
            tile,
            theme::radius(8),
            theme::with_alpha(entry.tint, if entry.enabled { 0.09 + 0.07 * hot + 0.05 * chosen } else { 0.05 }),
        );
        match entry.picture {
            Picture::Icon(icon) => icons::paint(painter, tile.shrink(7.5), icon, colour),
            Picture::Board(family, glow) => {
                icons::board(painter, tile.shrink(1.5), family, colour, theme::EMBER, glow)
            }
        }
        let mut y = rect.top() + ((height - words) / 2.0).min(8.0);
        let x = rect.left() + left;
        let title_height = title.size().y;
        painter.galley(pos2(x, y), title, ink);
        y += title_height + 1.0;
        if let Some(under) = under {
            let under_height = under.size().y;
            painter.galley(pos2(x, y), under, theme::TEXT_DIM);
            y += under_height + 1.0;
        }
        if !entry.marks.is_empty() {
            let mut at = x;
            let font = theme::medium(10.0);
            for (word, color, icon) in entry.marks {
                let icon_room = if icon.is_some() { 13.0 } else { 0.0 };
                let mark_width = text_width(ui, word, font.clone()) + 12.0 + icon_room;
                if at + mark_width > rect.right() - 4.0 - entry.right_room {
                    break;
                }
                let mark = Rect::from_min_size(pos2(at, y + 3.0), vec2(mark_width, 16.0));
                painter.rect_filled(mark, theme::radius(5), theme::with_alpha(*color, 0.14));
                if let Some(icon) = icon {
                    icons::paint(
                        painter,
                        Rect::from_center_size(pos2(mark.left() + 10.0, mark.center().y), vec2(10.0, 10.0)),
                        *icon,
                        *color,
                    );
                }
                painter.text(
                    pos2(mark.left() + 6.0 + icon_room, mark.center().y),
                    Align2::LEFT_CENTER,
                    *word,
                    font.clone(),
                    *color,
                );
                at += mark_width + 4.0;
            }
        }
    }
    if entry.enabled {
        let icon = match entry.picture {
            Picture::Icon(icon) => icon,
            Picture::Board(_, _) => Icon::Boards,
        };
        crate::studio::touched(&response, icon);
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// The heading of a group in a list: a picture, its name, how many it holds, and, where
/// the group opens and shuts, an arrow that says which it is.
pub struct GroupHead<'a> {
    pub icon: Icon,
    pub tint: Color32,
    pub title: &'a str,
    pub count: usize,
    /// Whether it is open, for a group that opens and shuts. None for one that is always open.
    pub open: Option<bool>,
}

pub fn group_head(ui: &mut Ui, head: GroupHead<'_>) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), 32.0),
        if head.open.is_some() {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if ui.is_rect_visible(rect) {
        crate::studio::touched(&response, head.icon);
        let hot = head.open.is_some() && response.hovered();
        if hot {
            ui.painter()
                .rect_filled(rect, theme::radius(8), theme::PANEL_RAISED);
        }
        icons::paint(
            ui.painter(),
            Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(15.0, 15.0)),
            head.icon,
            head.tint,
        );
        let count = head.count.to_string();
        let count_font = theme::mono_medium(10.5);
        let count_width = text_width(ui, &count, count_font.clone()) + 12.0;
        let arrow_room = if head.open.is_some() { 20.0 } else { 2.0 };
        paint_line(
            ui,
            pos2(rect.left() + 30.0, rect.center().y),
            head.title,
            theme::heading(12.5),
            theme::TEXT,
            rect.width() - 30.0 - count_width - arrow_room - 8.0,
        );
        let pill = Rect::from_min_size(
            pos2(rect.right() - arrow_room - count_width - 2.0, rect.center().y - 8.5),
            vec2(count_width, 17.0),
        );
        ui.painter()
            .rect_filled(pill, theme::radius(8), theme::with_alpha(head.tint, 0.13));
        ui.painter().text(
            pill.center(),
            Align2::CENTER_CENTER,
            count,
            count_font,
            theme::mix(theme::TEXT_DIM, head.tint, 0.6),
        );
        if let Some(open) = head.open {
            // The arrow turns as the group opens.
            let turned = ui
                .ctx()
                .animate_bool_with_time(response.id.with("turned"), open, 0.12);
            let centre = pos2(rect.right() - 11.0, rect.center().y);
            let spin = egui::emath::Rot2::from_angle(turned * std::f32::consts::FRAC_PI_2);
            let points: Vec<egui::Pos2> = [(-2.2, -4.2), (2.2, 0.0), (-2.2, 4.2)]
                .into_iter()
                .map(|(x, y)| centre + spin * vec2(x, y))
                .collect();
            ui.painter().add(egui::Shape::line(
                points,
                Stroke::new(1.4, if hot { theme::TEXT } else { theme::TEXT_DIM }),
            ));
        }
    }
    if head.open.is_some() {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// A small word on a tinted ground with a picture before it: what a thing is, what it
/// needs. Wider than a `tag`, and read first.
pub fn mark(ui: &mut Ui, icon: Option<Icon>, text: &str, color: Color32) -> Response {
    let font = theme::medium(10.5);
    let icon_room = if icon.is_some() { 14.0 } else { 0.0 };
    let width = text_width(ui, text, font.clone()) + 14.0 + icon_room;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, theme::radius(6), theme::with_alpha(color, 0.15));
        if let Some(icon) = icon {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(11.0, 11.0)),
                icon,
                color,
            );
        }
        ui.painter().text(
            pos2(rect.left() + 7.0 + icon_room, rect.center().y),
            Align2::LEFT_CENTER,
            text,
            font,
            color,
        );
    }
    response
}

/// Where a menu, a list or a page has more than its room shows, its foot fades out and an arrow says so. What is merely cut
/// off looks like all there is: in a window 540 points high the Edit menu ended at "Find what is selected", with Replace and
/// the two sizes of text under it where nobody could know of them (seen on 21 December 2026).
///
/// The arrow stands in a narrow band of the ground of its own, and the lines go out above that band: drawn straight onto the
/// last line, it stood on the last letter of whatever that line said. And what is scrolled is drawn a few points beyond its
/// room. In the panel of Lia a strip of half letters shone under the fade for that (seen on 28 December), so the band covers
/// that strip as well.
pub fn more_below<R>(ui: &Ui, scrolled: &egui::scroll_area::ScrollAreaOutput<R>, ground: Color32) {
    let below = scrolled.content_size.y - scrolled.state.offset.y - scrolled.inner_rect.height();
    if below <= 8.0 {
        return;
    }
    const BAND: f32 = 13.0;
    const FADE: f32 = 20.0;
    let beyond = ui.visuals().clip_rect_margin;
    let edge = scrolled.inner_rect;
    let band = Rect::from_min_max(pos2(edge.left() - beyond, edge.bottom() - BAND), edge.max + vec2(beyond, beyond));
    let fade = Rect::from_min_max(pos2(band.left(), band.top() - FADE), band.right_top());
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(fade.left_top(), theme::with_alpha(ground, 0.0));
    mesh.colored_vertex(fade.right_top(), theme::with_alpha(ground, 0.0));
    mesh.colored_vertex(fade.left_bottom(), ground);
    mesh.colored_vertex(fade.right_bottom(), ground);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().rect_filled(band, 0.0, ground);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(band.center().x, edge.bottom() - BAND * 0.5), vec2(12.0, 12.0)),
        Icon::ChevronDown,
        theme::TEXT_DIM,
    );
}

/// Lines of a program on a dark ground of their own, in the colors the editor gives
/// them. A line that is too long for the room is broken where a person would break it.
pub fn code_box(ui: &mut Ui, code: &str) -> Response {
    let width = ui.available_width();
    // As the letters are laid out: each of them on a whole point of the screen, which is a little wider than what the font says
    // of one. With that a line ran over by its last letter now and then, and went on at the very left.
    let letter = (text_width(ui, &"m".repeat(40), theme::mono(11.0)) / 40.0).max(1.0);
    let code = crate::fit_code::fitted(code, ((width - 18.0) / letter) as usize);
    let mut job = crate::highlight::job(&code, theme::mono(11.0), None, &[]);
    job.wrap.max_width = (width - 18.0).max(60.0);
    let galley = ui.fonts(|fonts| fonts.layout_job(job));
    let (rect, response) = ui.allocate_exact_size(vec2(width, galley.size().y + 14.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, theme::radius(8), theme::CANVAS);
        // A thin bar of ember down its left edge: this is a piece of a program.
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.top() + 6.0), pos2(rect.left() + 2.0, rect.bottom() - 6.0)),
            theme::radius(1),
            theme::with_alpha(theme::EMBER, 0.75),
        );
        ui.painter()
            .galley(pos2(rect.left() + 10.0, rect.top() + 7.0), galley, theme::TEXT);
    }
    response
}

/// The most lines of a change that are drawn. The others are counted.
const LINES_OF_A_CHANGE: usize = 8;

/// The lines a change touches, as the sketch has them now and as it will have them. What goes
/// is red and struck through, what comes is green, and a line between them that stays is dim.
/// Each has its number in the sketch before it.
pub fn changed_lines(ui: &mut Ui, lines: &[ShownLine]) -> Response {
    let (shown, others) = lines.split_at(lines.len().min(LINES_OF_A_CHANGE));
    let margin = margin_of(shown);
    let number_font = theme::mono(9.5);
    let number_width = |line: &ShownLine| text_width(ui, &line.number.to_string(), number_font.clone());
    // The bar, the number, the sign, and then the line itself.
    let sign_left = 10.0 + shown.iter().map(number_width).fold(0.0, f32::max) + 5.0;
    let code_left = sign_left + 12.0;
    let width = ui.available_width();
    let rows: Vec<_> = shown
        .iter()
        .map(|line| {
            let mut job = job_of(line, margin);
            job.wrap.max_width = (width - code_left - 8.0).max(60.0);
            ui.fonts(|fonts| fonts.layout_job(job))
        })
        .collect();
    let height_of = |row: &std::sync::Arc<egui::Galley>| row.size().y + 3.0;
    let foot = if others.is_empty() { 0.0 } else { 16.0 };
    let height = 12.0 + rows.iter().map(height_of).sum::<f32>() + foot;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let one_row = ui.fonts(|fonts| fonts.row_height(&theme::mono(11.0)));
    let painter = ui.painter();
    painter.rect_filled(rect, theme::radius(8), theme::CANVAS);
    let mut top = rect.top() + 6.0;
    for (place, (line, row)) in shown.iter().zip(rows).enumerate() {
        let height = height_of(&row);
        let ground = Rect::from_min_size(pos2(rect.left(), top), vec2(width, height));
        // The number and the sign stand beside the first row of a line that wraps.
        let beside = top + 1.5 + one_row / 2.0;
        if let Some(tint) = tint_of(line.does) {
            painter.rect_filled(ground, 0.0, theme::with_alpha(tint, 0.10));
            let bar = Rect::from_min_size(ground.min, vec2(2.5, height));
            painter.rect_filled(bar, 0.0, theme::with_alpha(tint, 0.85));
            // A line that only gets something more in it is no other line: it has no sign.
            let was_before = place > 0 && shown[place - 1].does == Does::Was;
            let sign = match line.does {
                Does::Was | Does::Goes => "\u{2212}",
                Does::Changes if !was_before => "",
                _ => "+",
            };
            painter.text(
                pos2(rect.left() + sign_left, beside),
                Align2::LEFT_CENTER,
                sign,
                theme::mono_medium(11.0),
                tint,
            );
        }
        painter.text(
            pos2(rect.left() + sign_left - 5.0, beside),
            Align2::RIGHT_CENTER,
            line.number.to_string(),
            number_font.clone(),
            theme::TEXT_FAINT,
        );
        painter.galley(pos2(rect.left() + code_left, top + 1.5), row, theme::TEXT);
        top += height;
    }
    if !others.is_empty() {
        let lines = if others.len() == 1 { "line" } else { "lines" };
        painter.text(
            pos2(rect.left() + code_left, top + 8.0),
            Align2::LEFT_CENTER,
            format!("and {} more {lines}", others.len()),
            theme::body(10.5),
            theme::TEXT_FAINT,
        );
    }
    response
}

/// Green for what comes, red for what goes, and nothing for what stays.
fn tint_of(does: Does) -> Option<Color32> {
    match does {
        Does::Stays => None,
        Does::Was | Does::Goes => Some(theme::RED),
        Does::Changes | Does::Comes => Some(theme::GREEN),
    }
}

/// How many letters of space every one of these lines begins with.
fn margin_of(lines: &[ShownLine]) -> usize {
    let margin = |line: &ShownLine| line.text.len() - line.text.trim_start_matches([' ', '\t']).len();
    lines
        .iter()
        .filter(|line| !line.text.trim().is_empty())
        .map(margin)
        .min()
        .unwrap_or(0)
}

/// One line of a change in the colors of the editor, without the margin it has in common with
/// the others. What changes in it stands on a ground of its own, unless that is all of it.
fn job_of(line: &ShownLine, margin: usize) -> LayoutJob {
    let code = line.text.get(margin..).unwrap_or("").trim_end();
    let marks: Vec<(usize, usize)> = line
        .lit
        .iter()
        .map(|part| (part.start.saturating_sub(margin), part.end.saturating_sub(margin)))
        .collect();
    let begins = code.len() - code.trim_start().len();
    let all_of_it = marks == [(begins, code.len())];
    let mut job = crate::highlight::job(code, theme::mono(11.0), None, if all_of_it { &[] } else { &marks });
    for section in &mut job.sections {
        let format = &mut section.format;
        let marked = format.background != Color32::TRANSPARENT;
        if let Some(tint) = tint_of(line.does).filter(|_| marked) {
            format.background = theme::with_alpha(tint, 0.32);
            format.underline = Stroke::NONE;
        }
        match line.does {
            Does::Stays => format.color = theme::mix(format.color, theme::CANVAS, 0.5),
            Does::Was | Does::Goes => {
                format.color = theme::mix(format.color, theme::CANVAS, 0.25);
                if marked || all_of_it || line.does == Does::Goes {
                    format.strikethrough = Stroke::new(1.0, theme::with_alpha(theme::RED, 0.9));
                }
            }
            Does::Changes | Does::Comes => {}
        }
    }
    job
}

/// A word of the libraries as a row of its own: its name bright, what it is handed and
/// what it gives back dimmer beside it, and under them the sentence that says what it
/// does. A bar in the color of its kind stands at its left, and comes up under the
/// pointer.
pub fn word_row(ui: &mut Ui, written: &str, name: &str, says: &str, tint: Color32, calm: bool) -> Response {
    let width = ui.available_width();
    let font = theme::mono(10.5);
    let dim = egui::text::TextFormat {
        font_id: font.clone(),
        color: theme::TEXT_DIM,
        ..Default::default()
    };
    let bright = egui::text::TextFormat {
        font_id: theme::mono_medium(11.0),
        color: theme::TEXT,
        ..Default::default()
    };
    let kind = egui::text::TextFormat {
        font_id: font,
        color: theme::mix(theme::BLUE, theme::TEXT, 0.25),
        ..Default::default()
    };
    // The name where it stands as the word that is called: before a bracket, or last.
    let at = written
        .match_indices(name)
        .map(|(at, _)| at)
        .find(|at| {
            let after = &written[at + name.len()..];
            after.is_empty() || after.starts_with('(') || after.starts_with(' ')
        });
    let mut job = egui::text::LayoutJob::default();
    match at {
        Some(at) if !name.is_empty() => {
            let rest = &written[at + name.len()..];
            let (handed, gives) = match rest.split_once(" -> ") {
                Some((handed, gives)) => (handed, Some(gives)),
                None => (rest, None),
            };
            job.append(&written[..at], 0.0, dim.clone());
            job.append(name, 0.0, bright);
            job.append(handed, 0.0, dim.clone());
            if let Some(gives) = gives {
                job.append(" \u{2192} ", 0.0, dim);
                job.append(gives, 0.0, kind);
            }
        }
        _ => job.append(written, 0.0, bright),
    }
    job.wrap.max_width = (width - 16.0).max(60.0);
    let head = ui.fonts(|fonts| fonts.layout_job(job));
    let under = ui.fonts(|fonts| {
        fonts.layout(says.to_owned(), theme::body(11.0), theme::TEXT_DIM, (width - 16.0).max(60.0))
    });
    let height = head.size().y + under.size().y + 11.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let hot = if calm {
            f32::from(u8::from(hovered))
        } else {
            ui.ctx().animate_bool_with_time(response.id.with("hot"), hovered, 0.1)
        };
        let painter = ui.painter();
        if hot > 0.0 {
            painter.rect_filled(rect, theme::radius(6), theme::with_alpha(theme::PANEL_HOVER, 0.8 * hot));
        }
        painter.rect_filled(
            Rect::from_min_max(pos2(rect.left() + 2.0, rect.top() + 5.0), pos2(rect.left() + 4.0, rect.bottom() - 5.0)),
            theme::radius(1),
            theme::with_alpha(tint, 0.35 + 0.65 * hot),
        );
        let head_height = head.size().y;
        painter.galley(pos2(rect.left() + 11.0, rect.top() + 4.0), head, theme::TEXT);
        painter.galley(
            pos2(rect.left() + 11.0, rect.top() + 5.0 + head_height),
            under,
            theme::TEXT_DIM,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// A small word on a tinted ground: the state of a board, the kind of a file.
pub fn tag(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let font = theme::medium(10.5);
    let width = tag_width(ui, text);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, theme::radius(5), theme::with_alpha(color, 0.16));
        ui.painter()
            .text(rect.center(), Align2::CENTER_CENTER, text, font, color);
    }
    response
}

/// The same small word, drawn at a place instead of laid out. Gives its width.
pub fn tag_at(ui: &Ui, right_middle: egui::Pos2, text: &str, color: Color32) -> f32 {
    let font = theme::medium(10.5);
    let width = text_width(ui, text, font.clone()) + 12.0;
    let rect = Rect::from_min_size(
        pos2(right_middle.x - width, right_middle.y - 9.0),
        vec2(width, 18.0),
    );
    ui.painter()
        .rect_filled(rect, theme::radius(5), theme::with_alpha(color, 0.16));
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, color);
    width
}

/// A heading over a group in a list: small, dim, in capitals of its own.
pub fn section(ui: &mut Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(text)
            .font(theme::medium(11.0))
            .color(theme::TEXT_FAINT),
    );
    ui.add_space(1.0);
}

/// A quiet button whose words go on to the next line when one line is not room enough.
/// The plain `button` is as wide as its words, and a long name in a narrow place, such
/// as the title of a lesson in a card of Lia's panel, pushed the card out past the edge
/// of the window. This one is never wider than the room it is given.
pub fn button_that_wraps(ui: &mut Ui, icon: Option<Icon>, text: &str) -> Response {
    let icon_room = if icon.is_some() { 20.0 } else { 0.0 };
    let padding = 12.0;
    let room = (ui.available_width() - icon_room - 2.0 * padding).max(40.0);
    let galley =
        ui.fonts(|fonts| fonts.layout(text.to_owned(), theme::medium(12.5), theme::TEXT, room));
    let size = vec2(
        galley.size().x + icon_room + 2.0 * padding,
        (galley.size().y + 14.0).max(30.0),
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if response.hovered() {
            theme::PANEL_HOVER
        } else {
            theme::PANEL_RAISED
        };
        let painter = ui.painter();
        painter.rect_filled(rect, theme::radius(8), fill);
        let mut x = rect.left() + padding;
        if let Some(icon) = icon {
            // Beside the first line, where it is on a button of one line.
            icons::paint(
                painter,
                Rect::from_center_size(pos2(x + 7.0, rect.top() + 15.0), vec2(14.0, 14.0)),
                icon,
                theme::TEXT,
            );
            x += icon_room;
        }
        painter.galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            theme::TEXT,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Words that wrap inside the width there is, with some of them in another color: the
/// words of a program that are marked in the editor, where Lia says them. A word is
/// colored where it stands as a word of its own, and `on` is not colored in `button`.
pub fn words_marked(ui: &mut Ui, text: &str, font: FontId, color: Color32, marked: &[&str], ink: Color32) -> Response {
    if marked.is_empty() {
        return words(ui, text, font, color);
    }
    let wordy = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    // Where each marked word stands, in order, none inside another.
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for word in marked.iter().filter(|word| !word.is_empty()) {
        for (at, _) in text.match_indices(word) {
            let before = text[..at].chars().next_back();
            let after = text[at + word.len()..].chars().next();
            if !before.is_some_and(wordy) && !after.is_some_and(wordy) {
                spans.push((at, at + word.len()));
            }
        }
    }
    spans.sort();
    let mut job = egui::text::LayoutJob::default();
    let plain = egui::text::TextFormat {
        font_id: font.clone(),
        color,
        ..Default::default()
    };
    let bright = egui::text::TextFormat {
        font_id: font,
        color: ink,
        ..Default::default()
    };
    let mut at = 0;
    for (from, to) in spans {
        if from < at {
            continue;
        }
        job.append(&text[at..from], 0.0, plain.clone());
        job.append(&text[from..to], 0.0, bright.clone());
        at = to;
    }
    job.append(&text[at..], 0.0, plain);
    ui.add(egui::Label::new(job).wrap().selectable(false))
}

/// Words that wrap inside the width there is. A word of a program stands between backticks in
/// them, and is shown as the editor shows it.
pub fn words(ui: &mut Ui, text: &str, font: FontId, color: Color32) -> Response {
    if text.contains('`') {
        return ui.add(egui::Label::new(with_code(text, font, color)).wrap().selectable(false));
    }
    ui.add(
        egui::Label::new(egui::RichText::new(text).font(font).color(color))
            .wrap()
            .selectable(false),
    )
}

/// Remarks that stand below each other, as what each line of a program does: a paragraph for each, with a little room between
/// them. In one piece they ran together, and every one but the first began a little to the right.
pub fn paragraphs(ui: &mut Ui, text: &str, font: FontId, color: Color32) {
    for (at, piece) in pieces_of(text).enumerate() {
        if at > 0 {
            ui.add_space(3.0);
        }
        words(ui, piece, font.clone(), color);
    }
}

fn pieces_of(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').map(str::trim_end).filter(|piece| !piece.is_empty())
}

/// Words with every piece between two backticks in the letters of the editor, on a faint
/// ground and without the marks. A mark that is never closed stays what it is.
fn with_code(text: &str, font: FontId, color: Color32) -> LayoutJob {
    let code = TextFormat {
        font_id: theme::mono(font.size * 0.92),
        color: theme::mix(color, Color32::WHITE, 0.3),
        background: theme::with_alpha(theme::TEXT, 0.10),
        ..Default::default()
    };
    let plain = TextFormat {
        font_id: font,
        color,
        ..Default::default()
    };
    // The ground reaches a little past its letters, so what is beside it stands off a little.
    let beside = |words: &str| match words.chars().next() {
        Some(sign) if sign.is_whitespace() => 3.0,
        _ => 1.5,
    };
    let mut job = LayoutJob::default();
    let mut add = |words: &str, space: f32, format: &TextFormat| {
        if !words.is_empty() {
            let space = if job.text.is_empty() { 0.0 } else { space };
            job.append(words, space, format.clone());
        }
    };
    let mut rest = text;
    while let Some((before, (inside, after))) = rest
        .split_once('`')
        .and_then(|(before, behind)| Some((before, behind.split_once('`')?)))
    {
        add(before, beside(before), &plain);
        add(inside, 3.0, &code);
        rest = after;
    }
    add(rest, beside(rest), &plain);
    job
}

/// A row of a list, the full width: a title, a second line under it, and something small
/// at the right. Gives the response and the rectangle, so the caller can add to it.
pub struct Row<'a> {
    pub title: &'a str,
    pub under: &'a str,
    pub selected: bool,
    pub enabled: bool,
    /// A dot before the title: done, current, or none.
    pub mark: Option<Color32>,
    /// Whether the list is on a raised ground, as in a menu: its rows are then a step
    /// lighter, so they still show.
    pub raised: bool,
}

pub fn row(ui: &mut Ui, row: Row<'_>) -> Response {
    let title_font = theme::medium(12.5);
    let under_font = theme::body(11.5);
    let width = ui.available_width();
    let left = if row.mark.is_some() { 24.0 } else { 10.0 };
    let wrap = (width - left - 10.0).max(40.0);
    let ink = if row.enabled {
        theme::TEXT
    } else {
        theme::TEXT_FAINT
    };
    let title = ui.fonts(|fonts| fonts.layout(row.title.to_owned(), title_font, ink, wrap));
    let under = (!row.under.is_empty()).then(|| {
        ui.fonts(|fonts| {
            fonts.layout(
                row.under.to_owned(),
                under_font,
                if row.enabled {
                    theme::TEXT_DIM
                } else {
                    theme::TEXT_FAINT
                },
                wrap,
            )
        })
    });
    let height = 7.0
        + title.size().y
        + under
            .as_ref()
            .map(|galley| galley.size().y + 1.0)
            .unwrap_or(0.0)
        + 7.0;
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, height),
        if row.enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let ground = if row.raised {
            theme::PANEL_HOVER
        } else {
            theme::PANEL_RAISED
        };
        if row.selected {
            painter.rect_filled(
                rect,
                theme::radius(8),
                theme::mix(ground, theme::EMBER, 0.075),
            );
        } else if row.enabled && response.hovered() {
            painter.rect_filled(rect, theme::radius(7), theme::with_alpha(ground, 0.7));
        }
        if let Some(color) = row.mark {
            painter.circle_filled(
                pos2(rect.left() + 13.0, rect.top() + 7.0 + title.size().y / 2.0),
                3.5,
                color,
            );
        }
        let title_height = title.size().y;
        painter.galley(pos2(rect.left() + left, rect.top() + 7.0), title, ink);
        if let Some(under) = under {
            painter.galley(
                pos2(rect.left() + left, rect.top() + 7.0 + title_height + 1.0),
                under,
                theme::TEXT_DIM,
            );
        }
    }
    if row.enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// A card: a raised ground with room around what is put in it.
pub fn card<R>(ui: &mut Ui, tint: Option<Color32>, add: impl FnOnce(&mut Ui) -> R) -> R {
    let fill = match tint {
        Some(color) => theme::mix(theme::PANEL_RAISED, color, 0.07),
        None => theme::PANEL_RAISED,
    };
    let stroke = match tint {
        Some(color) => Stroke::new(1.0, theme::with_alpha(color, 0.35)),
        None => Stroke::NONE,
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(theme::radius(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// An even row of actions. Labels stay centered and every icon has a caption.
pub fn action_row(ui: &mut Ui, items: &[(Icon, &str)], enabled: bool) -> Option<usize> {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let span = (row.width() + 6.0) / items.len() as f32;
    let font = theme::medium(12.0);
    let mut choice = None;
    for (index, &(icon, label)) in items.iter().enumerate() {
        let tile = Rect::from_min_size(
            row.min + vec2(span * index as f32, 0.0),
            vec2(span - 6.0, row.height()),
        );
        let hit = ui.interact(
            tile,
            ui.id().with(("action", label)),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let width = text_width(ui, label, font.clone());
        let icon_visible = tile.width() > width + 32.0;
        let draw = ui.painter();
        draw.rect_filled(
            tile,
            8,
            if enabled && hit.hovered() {
                theme::PANEL_HOVER
            } else {
                theme::PANEL_RAISED
            },
        );
        let tint = if enabled {
            theme::TEXT
        } else {
            theme::TEXT_FAINT
        };
        if icon_visible {
            let at = tile.center() - vec2(width * 0.5 + 3.0, 0.0);
            icons::paint(
                draw,
                Rect::from_center_size(at, vec2(15.0, 15.0)),
                icon,
                if !enabled { tint } else { match icon {
                    Icon::Code | Icon::Crate => theme::VIOLET,
                    Icon::Pin | Icon::Boards => theme::BLUE,
                    Icon::Debug | Icon::Step => theme::EMBER,
                    _ => theme::mix(theme::EMBER, theme::TEXT, 0.2),
                } },
            );
        }
        draw.text(
            tile.center() + vec2(if icon_visible { 10.0 } else { 0.0 }, 0.0),
            Align2::CENTER_CENTER,
            label,
            font.clone(),
            tint,
        );
        crate::studio::touched(&hit, icon);
        if enabled && hit.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            choice = Some(index);
        }
    }
    choice
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(does: Does, text: &str, lit: &[std::ops::Range<usize>]) -> ShownLine {
        ShownLine {
            number: 1,
            text: text.to_string(),
            does,
            lit: lit.to_vec(),
        }
    }

    /// The pieces of a line that are struck through, and those on a ground of their own.
    fn marked(job: &LayoutJob) -> (String, String) {
        let of = |wanted: &dyn Fn(&TextFormat) -> bool| {
            job.sections
                .iter()
                .filter(|section| wanted(&section.format))
                .map(|section| &job.text[section.byte_range.clone()])
                .collect::<String>()
        };
        (
            of(&|format| format.strikethrough != Stroke::NONE),
            of(&|format| format.background != Color32::TRANSPARENT),
        )
    }

    #[test]
    fn what_goes_of_a_line_is_struck_through_and_what_comes_is_lit() {
        let was = job_of(&line(Does::Was, "    board.led.togle();", &[14..19]), 4);
        assert_eq!(was.text, "board.led.togle();");
        assert_eq!(marked(&was), ("togle".to_string(), "togle".to_string()));
        let will_be = job_of(&line(Does::Changes, "    board.led.toggle();", &[14..20]), 4);
        assert_eq!(marked(&will_be), (String::new(), "toggle".to_string()));
        // Where all of it is new, the ground of the row says so, and no letter stands out.
        let other = job_of(&line(Does::Changes, "    board.led.on();", &[4..19]), 4);
        assert_eq!(marked(&other), (String::new(), String::new()));
        let goes = job_of(&line(Does::Goes, "    int x = 5;", &[]), 4);
        assert_eq!(marked(&goes).0, "int x = 5;");
        let stays = job_of(&line(Does::Stays, "loop {", &[]), 0);
        assert_eq!(marked(&stays), (String::new(), String::new()));
    }

    #[test]
    fn the_margin_all_lines_have_is_taken_off() {
        let lines = ["        if x {", "            y();", "        }"].map(|text| line(Does::Comes, text, &[]));
        assert_eq!(margin_of(&lines), 8);
        assert_eq!(job_of(&lines[1], 8).text, "    y();");
        assert_eq!(margin_of(&[]), 0);
        // A line with nothing in it has no margin to look at.
        let lines = ["    a();", ""].map(|text| line(Does::Goes, text, &[]));
        assert_eq!(margin_of(&lines), 4);
        assert_eq!(job_of(&lines[1], 4).text, "");
    }

    #[test]
    fn remarks_below_each_other_are_paragraphs() {
        let told = "`let mut ldr` keeps a pin.\n`loop` does it again.\n\nAnd so on. ";
        assert_eq!(pieces_of(told).collect::<Vec<_>>(), ["`let mut ldr` keeps a pin.", "`loop` does it again.", "And so on."]);
        assert_eq!(pieces_of("one line").count(), 1);
    }

    #[test]
    fn a_word_of_a_program_loses_its_backticks_and_is_written_as_in_the_editor() {
        let job = with_code("Write `let` or `const` there.", theme::body(12.0), theme::TEXT);
        assert_eq!(job.text, "Write let or const there.");
        assert_eq!(marked(&job).1, "letconst");
        let job = with_code("One ` alone, and `two`.", theme::body(12.0), theme::TEXT);
        assert_eq!(marked(&job).1, " alone, and ");
        assert_eq!(job.text, "One  alone, and two`.");
        let job = with_code("None closed ` here", theme::body(12.0), theme::TEXT);
        assert_eq!(job.text, "None closed ` here");
        assert_eq!(marked(&job).1, "");
    }
}
