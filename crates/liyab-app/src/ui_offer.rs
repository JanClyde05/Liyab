//! The words the editor offers at the cursor as a sketch is typed.
//!
//! After a dot, the functions of the part before it. After two letters of a word that
//! stands alone, the names of the sketch, the words of the libraries and of Rust, and a
//! few whole shapes. Each with the sentence that says what it does. The arrows choose,
//! Tab or Enter puts the chosen one in, Esc puts the list away, and Ctrl+Space asks for
//! it where nothing was typed yet. What is offered is worked out in
//! `liyab_core::suggest`: this file is the list and its keys.

use crate::app::App;
use crate::icons::{self, Icon};
use crate::theme;
use crate::ui_find::Edit;
use crate::widgets;
use egui::text::CCursor;
use egui::{pos2, vec2, Align2, Color32, CursorIcon, Rect, Sense};
use liyab_core::suggest::{self, Kind, Suggested};

/// The list that is open at the cursor.
pub struct Offering {
    pub found: Suggested,
    /// Which of its words is the chosen one, counted from nought.
    pub chosen: usize,
    /// Where the cursor was when the list was made, in bytes: when the cursor is
    /// somewhere else, the list is of another place and is put away.
    cursor: usize,
}

impl Offering {
    /// What a script reads of it: whose words they are, and each word, the chosen one
    /// marked.
    pub fn says(&self) -> String {
        let words: Vec<String> = self
            .found
            .items
            .iter()
            .enumerate()
            .map(|(index, one)| {
                format!(
                    "{}{}{}",
                    if index == self.chosen { "> " } else { "" },
                    one.name,
                    if one.near { " (near)" } else { "" }
                )
            })
            .collect();
        format!(
            "{}{}",
            if self.found.of.is_empty() { String::new() } else { format!("of {}: ", self.found.of) },
            words.join(", ")
        )
    }
}

/// The picture and the color of a word that is offered, by what it is.
fn look_of(kind: Kind) -> (Icon, Color32, &'static str) {
    match kind {
        Kind::Does => (Icon::Play, theme::EMBER, "does"),
        Kind::Holds => (Icon::Pin, theme::VIOLET, "holds"),
        Kind::Makes => (Icon::Plus, theme::GREEN, "makes"),
        Kind::Alone => (Icon::Spark, theme::EMBER, "function"),
        Kind::Part => (Icon::Boards, theme::BLUE, "part"),
        Kind::Fixed => (Icon::Lock, theme::AMBER, "fixed value"),
        Kind::Name => (Icon::Sketch, theme::GREEN, "your name"),
        Kind::Word => (Icon::Code, theme::TEXT_DIM, "Rust"),
        Kind::Shape => (Icon::Symbols, theme::BLUE, "shape"),
    }
}

/// Where the word that is being typed stands, when the list still belongs to the text:
/// from a byte of it to a byte.
///
/// A list is made for the text as it stands, and is put away when the cursor moves. A
/// text that is changed from elsewhere while the list is open can leave the cursor where
/// it was, and then the two places kept with the list may lie past the end of the text
/// or inside a letter of more than one byte. Cutting a text there ends the program, so
/// they are held against the text first (the kept places were found to be trusted on 21
/// December 2026; no way to bring it about by hand was found).
fn still_there(text: &str, found: &Suggested) -> Option<(usize, usize)> {
    let (from, to) = (found.from, found.to);
    let whole = from <= to && to <= text.len() && text.is_char_boundary(from) && text.is_char_boundary(to);
    // What was typed of the word is letters, digits and `_`, and nothing else.
    let a_word = whole && text[from..to].bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    a_word.then_some((from, to))
}

impl App {
    /// Works out what can be written at the cursor, and opens the list when there is
    /// something. `asked` is whether the student asked for it with Ctrl+Space.
    pub(crate) fn offer_at(&mut self, byte: usize, asked: bool) {
        let index = self.take_index();
        let found = suggest::suggest(&index, byte, asked);
        self.keep_index(index);
        self.offering = found.map(|found| Offering { found, chosen: 0, cursor: byte });
        if asked && self.offering.is_none() {
            self.note("Nothing I know of can be written here. After a dot I offer the words of what stands before it.");
        }
    }

    /// The arrows, Tab, Enter and Esc while the list is open. Whether a key was taken:
    /// the editor must not see it too.
    pub(crate) fn offering_keys(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let Some(offering) = &mut self.offering else {
            return;
        };
        let count = offering.found.items.len();
        if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowDown)) {
            offering.chosen = (offering.chosen + 1) % count;
        }
        if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowUp)) {
            offering.chosen = (offering.chosen + count - 1) % count;
        }
        let take = ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Tab))
            || ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter));
        if take {
            self.take_offered(None);
        }
    }

    /// Puts a word of the list into the sketch: the chosen one, or the one that is named.
    pub(crate) fn take_offered(&mut self, name: Option<&str>) {
        let Some(offering) = self.offering.take() else {
            self.note("No list of words is open at the cursor.");
            return;
        };
        let chosen = match name {
            Some(name) => offering.found.items.iter().find(|one| one.name == name),
            None => offering.found.items.get(offering.chosen),
        };
        let Some(chosen) = chosen else {
            self.note(format!("{} is not among the words that are offered here.", name.unwrap_or("That")));
            return;
        };
        let text = &self.buffer.text;
        let Some((from, to)) = still_there(text, &offering.found) else {
            self.note("The sketch changed while the list was open. Ctrl+Space opens it again.");
            return;
        };
        let (put, cursor) = suggest::put_in(text, from, chosen);
        let new_text = format!("{}{}{}", &text[..from], put, &text[to..]);
        let at = from + cursor;
        let say = if chosen.near {
            format!("{} is what the libraries call it. I put that in.", chosen.name)
        } else {
            String::new()
        };
        self.edits.push(Edit::Put { text: new_text, select: (at, at), say });
    }

    /// Draws the list under the word that is being typed, and takes a click on it.
    pub(crate) fn offering_list(&mut self, ui: &egui::Ui, galley: &egui::Galley, origin: egui::Pos2, view: Rect, row_height: f32) {
        // The list belongs to one place: with the cursor elsewhere, it is put away.
        let (from, to) = self.workspace.selection;
        if self.offering.as_ref().is_some_and(|offering| from != to || to != offering.cursor) {
            self.offering = None;
        }
        // And to one text: where that changed under it, its place is no place any more.
        if self.offering.as_ref().is_some_and(|offering| still_there(&self.buffer.text, &offering.found).is_none()) {
            self.offering = None;
        }
        let Some(offering) = &self.offering else {
            return;
        };
        let text = &self.buffer.text;
        let letters = text[..offering.found.from].chars().count();
        let at = galley.pos_from_ccursor(CCursor::new(letters)).translate(origin.to_vec2());
        if at.bottom() < view.top() || at.top() > view.bottom() {
            return;
        }
        const ROW: f32 = 24.0;
        const SHOWN: usize = 8;
        let count = offering.found.items.len();
        let first = offering.chosen.saturating_sub(SHOWN - 1).min(count.saturating_sub(SHOWN));
        let shown = count.min(SHOWN);
        let screen = ui.ctx().screen_rect();
        let width = 352.0_f32.min(screen.width() - 24.0);
        let chosen = &offering.found.items[offering.chosen];
        let says = ui.fonts(|fonts| {
            let mut job = egui::text::LayoutJob::simple(
                chosen.says.clone(),
                theme::body(11.5),
                theme::TEXT_DIM,
                width - 24.0,
            );
            job.wrap.max_rows = 3;
            job.wrap.overflow_character = Some('\u{2026}');
            fonts.layout_job(job)
        });
        let head = if offering.found.of.is_empty() { 0.0 } else { 22.0 };
        let foot = says.size().y + 30.0;
        let height = head + shown as f32 * ROW + foot + 12.0;
        let left = at.left().min(screen.right() - width - 12.0).max(screen.left() + 8.0);
        // Under the word, or over it where there is no room under.
        let top = if at.bottom() + 4.0 + height <= screen.bottom() - 8.0 {
            at.bottom() + 4.0
        } else {
            at.top() - 4.0 - height
        };
        let typed = text[offering.found.from..offering.found.to].to_string();
        let of = offering.found.of.clone();
        let items: Vec<(usize, suggest::Suggestion)> = offering
            .found
            .items
            .iter()
            .cloned()
            .enumerate()
            .skip(first)
            .take(shown)
            .collect();
        let chosen_index = offering.chosen;
        let more = count - shown;
        let mut hovered: Option<usize> = None;
        let mut clicked: Option<usize> = None;
        let _ = row_height;
        let drawn = egui::Area::new(egui::Id::new("offering"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(left, top))
            .default_size(vec2(width, height))
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect.translate(vec2(0.0, 4.0)).expand(2.0), theme::radius(12), Color32::from_black_alpha(90));
                painter.rect_filled(rect, theme::radius(10), theme::PANEL_RAISED);
                painter.rect_stroke(rect, theme::radius(10), egui::Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
                let mut y = rect.top() + 6.0;
                if !of.is_empty() {
                    // Whose words these are: "an Option", "a list".
                    let article = if of.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
                    painter.text(
                        pos2(rect.left() + 12.0, y + 9.0),
                        Align2::LEFT_CENTER,
                        format!("What {article} {of} can be told and asked"),
                        theme::medium(10.5),
                        theme::TEXT_FAINT,
                    );
                    y += head;
                }
                for (index, one) in &items {
                    let row = Rect::from_min_size(pos2(rect.left() + 5.0, y), vec2(width - 10.0, ROW));
                    let response = ui.interact(row, ui.id().with(("offered", *index)), Sense::click());
                    if response.hovered() && ui.input(|input| input.pointer.delta() != egui::Vec2::ZERO) {
                        hovered = Some(*index);
                    }
                    if response.clicked() {
                        clicked = Some(*index);
                    }
                    response.on_hover_cursor(CursorIcon::PointingHand);
                    let lit = *index == chosen_index;
                    if lit {
                        painter.rect_filled(row, theme::radius(6), theme::mix(theme::PANEL_HOVER, theme::EMBER, 0.14));
                    }
                    let (icon, tint, what) = look_of(one.kind);
                    icons::paint(
                        painter,
                        Rect::from_center_size(pos2(row.left() + 12.0, row.center().y), vec2(12.0, 12.0)),
                        icon,
                        tint,
                    );
                    // The name, with what was typed of it in ember.
                    let mut job = egui::text::LayoutJob::default();
                    let bright = egui::text::TextFormat {
                        font_id: theme::mono_medium(12.0),
                        color: theme::TEXT,
                        ..Default::default()
                    };
                    let begun = one.name.len().min(typed.len());
                    if !one.near && one.name.is_char_boundary(begun) && one.name[..begun].eq_ignore_ascii_case(&typed) {
                        job.append(
                            &one.name[..begun],
                            0.0,
                            egui::text::TextFormat { color: theme::EMBER, ..bright.clone() },
                        );
                        job.append(&one.name[begun..], 0.0, bright);
                    } else {
                        job.append(&one.name, 0.0, bright);
                    }
                    let name = ui.fonts(|fonts| fonts.layout_job(job));
                    let name_width = name.size().x;
                    painter.galley(pos2(row.left() + 26.0, row.center().y - name.size().y / 2.0), name, theme::TEXT);
                    // Beside it: what it is handed, or what kind of word it is.
                    let beside = if one.near {
                        "did you mean this?".to_string()
                    } else if let Some(open) = one.written.find('(') {
                        one.written[open..].to_string()
                    } else if one.kind == Kind::Shape {
                        one.written.clone()
                    } else {
                        String::new()
                    };
                    let what_width = widgets::text_width(ui, what, theme::body(10.5));
                    let room = row.width() - 26.0 - name_width - what_width - 26.0;
                    if !beside.is_empty() && room > 30.0 {
                        widgets::paint_line(
                            ui,
                            pos2(row.left() + 26.0 + name_width + 6.0, row.center().y),
                            &beside,
                            theme::mono(10.5),
                            if one.near { theme::AMBER } else { theme::TEXT_FAINT },
                            room,
                        );
                    }
                    painter.text(
                        pos2(row.right() - 8.0, row.center().y),
                        Align2::RIGHT_CENTER,
                        what,
                        theme::body(10.5),
                        theme::mix(theme::TEXT_FAINT, tint, 0.5),
                    );
                    y += ROW;
                }
                // What the chosen one does, and the keys.
                let line = y + 5.0;
                painter.line_segment(
                    [pos2(rect.left() + 8.0, line), pos2(rect.right() - 8.0, line)],
                    egui::Stroke::new(1.0, theme::BORDER),
                );
                let says_height = says.size().y;
                painter.galley(pos2(rect.left() + 12.0, line + 6.0), says, theme::TEXT_DIM);
                painter.text(
                    pos2(rect.left() + 12.0, line + 12.0 + says_height + 5.0),
                    Align2::LEFT_CENTER,
                    if more > 0 {
                        format!("Tab puts it in \u{b7} the arrows choose \u{b7} {more} more")
                    } else {
                        "Tab puts it in \u{b7} the arrows choose \u{b7} Esc puts the list away".to_string()
                    },
                    theme::body(10.5),
                    theme::TEXT_FAINT,
                );
            });
        self.places.insert("offer", drawn.response.rect);
        if let (Some(index), Some(offering)) = (hovered, &mut self.offering) {
            offering.chosen = index;
        }
        if let Some(index) = clicked {
            if let Some(offering) = &mut self.offering {
                offering.chosen = index;
            }
            self.take_offered(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(from: usize, to: usize) -> Suggested {
        Suggested { from, to, of: String::new(), items: Vec::new() }
    }

    #[test]
    fn a_list_made_for_another_text_is_known_as_one() {
        let text = "    board.led.to\n    wa\n";
        let typed = text.find("to\n").unwrap();
        // The word that is being typed, and the place after a dot where nothing is yet.
        assert_eq!(still_there(text, &list(typed, typed + 2)), Some((typed, typed + 2)));
        assert_eq!(still_there(text, &list(typed, typed)), Some((typed, typed)));
        assert_eq!(still_there(text, &list(text.len(), text.len())), Some((text.len(), text.len())));
        // The text grew shorter under the list, or is another text altogether.
        assert_eq!(still_there("    wa", &list(typed, typed + 2)), None);
        assert_eq!(still_there("", &list(2, 4)), None);
        assert_eq!(still_there(text, &list(typed + 2, typed)), None);
        // Where the word stood there is now something that is no word.
        assert_eq!(still_there(text, &list(typed - 1, typed + 2)), None);
        // A letter of two bytes, and one of four: no place inside them is a place.
        let other = "// ni\u{f1}o \u{1f525} wa";
        for from in 0..other.len() + 4 {
            for to in from..other.len() + 4 {
                if let Some((from, to)) = still_there(other, &list(from, to)) {
                    assert!(other[from..to].bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'));
                }
            }
        }
        assert_eq!(still_there(other, &list(6, 7)), None, "inside the letter");
    }
}
