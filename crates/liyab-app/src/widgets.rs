//! The few controls Liyab is made of: a button, a row of a list, a small label.
//!
//! They are drawn here and not taken ready-made, so that every one of them looks the same
//! everywhere and the one to press next can be made to stand out.

use crate::icons::{self, Icon};
use crate::theme;
use egui::{pos2, vec2, Align2, Color32, CursorIcon, FontId, Rect, Response, Sense, Stroke, Ui};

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
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping {
        max_width: width.max(8.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.fonts(|fonts| fonts.layout_job(job))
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

/// A button with an optional icon before its words.
pub fn button(ui: &mut Ui, icon: Option<Icon>, text: &str, look: Look, enabled: bool) -> Response {
    let font = theme::medium(12.5);
    let icon_room = if icon.is_some() { 20.0 } else { 0.0 };
    let padding = if text.is_empty() { 8.0 } else { 12.0 };
    let width = text_width(ui, text, font.clone()) + icon_room + 2.0 * padding
        - if text.is_empty() && icon.is_some() {
            6.0
        } else {
            0.0
        };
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
        painter.rect_filled(rect, theme::radius(8), fill);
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
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// A line of a menu: what it does at the left, and at the right the keys that do the same,
/// or a word about it, such as the folder a file lies in.
pub fn menu_row(ui: &mut Ui, icon: Option<Icon>, text: &str, beside: &str, enabled: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), 30.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if ui.is_rect_visible(rect) {
        if enabled && response.hovered() {
            ui.painter()
                .rect_filled(rect, theme::radius(6), theme::PANEL_HOVER);
        }
        let (ink, dim) = if enabled {
            (theme::TEXT, theme::TEXT_DIM)
        } else {
            (theme::TEXT_FAINT, theme::TEXT_FAINT)
        };
        if let Some(icon) = icon {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(14.0, 14.0)),
                icon,
                dim,
            );
        }
        // What stands at the right keeps its room, up to half the line: a long name
        // at the left ends in three dots before it reaches it.
        let beside_font = theme::body(11.5);
        let beside_room = (rect.width() / 2.0 - 12.0).max(8.0);
        let beside_width = if beside.is_empty() {
            0.0
        } else {
            text_width(ui, beside, beside_font.clone()).min(beside_room)
        };
        let room = rect.width() - 34.0 - beside_width - 24.0;
        paint_line(
            ui,
            pos2(rect.left() + 34.0, rect.center().y),
            text,
            theme::medium(12.5),
            ink,
            room,
        );
        if !beside.is_empty() {
            paint_line(
                ui,
                pos2(rect.right() - 12.0 - beside_width, rect.center().y),
                beside,
                beside_font,
                theme::TEXT_FAINT,
                beside_width + 1.0,
            );
        }
    }
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// A small word on a tinted ground: the state of a board, the kind of a file.
pub fn tag(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let font = theme::medium(10.5);
    let width = text_width(ui, text, font.clone()) + 12.0;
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

/// Words that wrap inside the width there is, with some of them in another colour: the
/// words of a program that are marked in the editor, where Lia says them. A word is
/// coloured where it stands as a word of its own, and `on` is not coloured in `button`.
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

/// Words that wrap inside the width there is.
pub fn words(ui: &mut Ui, text: &str, font: FontId, color: Color32) -> Response {
    ui.add(
        egui::Label::new(egui::RichText::new(text).font(font).color(color))
            .wrap()
            .selectable(false),
    )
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

/// An even row of actions. Labels stay centred and every icon has a caption.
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
                if enabled { theme::EMBER } else { tint },
            );
        }
        draw.text(
            tile.center() + vec2(if icon_visible { 10.0 } else { 0.0 }, 0.0),
            Align2::CENTER_CENTER,
            label,
            font.clone(),
            tint,
        );
        if enabled && hit.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            choice = Some(index);
        }
    }
    choice
}
