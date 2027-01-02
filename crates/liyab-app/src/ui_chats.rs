//! Round 30: the chats with Lia, kept on this computer and shown again.
//!
//! What was asked and what she said stood in the window until the next question, and then it was gone. "She needs a feature to not lose her chat
//! histories", the owner, 1 January 2027. Now Ask has a page of them: by the day, with a search, each to be opened as it was, each to be deleted, and
//! all of them at once. The file is `liyab_core::chats`.

use crate::app::App;
use crate::icons::{self, Icon};
use crate::theme;
use crate::ui_lia::look_of_a_manner;
use crate::widgets::{self, Look};
use egui::{pos2, vec2, CursorIcon, Rect, Sense, Ui};
use liyab_core::chats::{Said, When};
use liyab_mascot::Pose;

/// How long a chat that was deleted can be brought back, in seconds.
const CAN_UNDO: f64 = 12.0;
/// So many rows stand on the page before somebody asks for more.
const ROWS: usize = 40;
const ROW_HEIGHT: f32 = 46.0;

/// What the page of the chats shows.
#[derive(Default)]
pub(crate) struct ChatPage {
    pub open: bool,
    /// Since when, for the rows that come in one after another.
    since: f64,
    pub search: String,
    /// How many times "Show more" was pressed.
    more: usize,
    /// The one that was deleted last, and when.
    gone: Option<(Said, f64)>,
    /// "Delete all" was pressed, and waits for a yes.
    asks_for_all: bool,
}

/// What was pressed on a row.
enum Pressed {
    Open(u64),
    Delete(u64),
}

/// The time of this computer, in milliseconds since 1970.
pub(crate) fn this_moment() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| u64::try_from(since.as_millis()).unwrap_or(0))
}

impl App {
    /// Writes down the question that was just answered, with its answer.
    pub(crate) fn keep_said(&mut self) {
        self.chat_at = None;
        let Some(reply) = self.studio.reply.as_ref().filter(|_| self.settings.keep_chats && !self.studio.asked.trim().is_empty()) else { return };
        let said = Said { at: this_moment(), board: self.board.id.to_string(), asked: self.studio.asked.clone(), answer: reply.kept(), helped: None };
        match self.chats.add(said) {
            Ok(at) => self.chat_at = Some(at),
            Err(problem) => self.note(format!("This chat could not be written down. {problem}")),
        }
    }

    pub(crate) fn open_chats(&mut self) {
        self.chat_page = ChatPage { open: true, since: self.now(), ..ChatPage::default() };
        self.side = crate::app::Side::Ask;
        let now = self.now();
        self.studio.fidget(Pose::Read, now, 2.6);
    }

    /// Shows a question of another day with its answer, as it was.
    pub(crate) fn open_said(&mut self, at: u64) {
        let Some(said) = self.chats.place_of(at).map(|place| self.chats.all()[place].clone()) else { return };
        self.start_fresh();
        self.studio.asked = said.asked.clone();
        self.studio.reply = Some(said.shown_again());
        self.chat_at = Some(at);
        self.chat_page.open = false;
    }

    /// The chat before the one that is shown, or behind it.
    fn beside_this_chat(&self, later: bool) -> Option<u64> {
        let all = self.chats.all();
        let place = match self.chat_at.and_then(|at| self.chats.place_of(at)) {
            Some(place) if later => place + 1,
            Some(place) => place.checked_sub(1)?,
            // Nothing is shown: the last one comes before that.
            None if later => return None,
            None => all.len().checked_sub(1)?,
        };
        all.get(place).map(|said| said.at)
    }

    pub(crate) fn step_through_chats(&mut self, later: bool) -> bool {
        let beside = self.beside_this_chat(later);
        if let Some(at) = beside {
            self.open_said(at);
        }
        beside.is_some()
    }

    pub(crate) fn delete_chat(&mut self, at: u64) {
        match self.chats.remove(at) {
            Ok(Some(said)) => {
                self.forget_unanswered(Some(&said.asked));
                if self.chat_at == Some(at) {
                    self.start_fresh();
                }
                let now = self.now();
                self.chat_page.gone = Some((said, now));
                self.studio.fidget(Pose::Bye, now, 1.6);
            }
            Ok(None) => {}
            Err(problem) => self.note(format!("This chat could not be deleted. {problem}")),
        }
    }

    pub(crate) fn bring_chat_back(&mut self) {
        let Some((said, _)) = self.chat_page.gone.take() else { return };
        if let Err(problem) = self.chats.put_back(said) {
            self.note(format!("The chat could not be brought back. {problem}"));
        }
    }

    pub(crate) fn delete_all_chats(&mut self) {
        self.chat_page.asks_for_all = false;
        self.chat_page.gone = None;
        match self.chats.remove_all() {
            Ok(()) => {
                self.forget_unanswered(None);
                self.start_fresh();
                self.note("All chats are deleted from this computer.");
                let now = self.now();
                self.studio.fidget(Pose::Bye, now, 2.0);
            }
            Err(problem) => self.note(format!("The chats could not be deleted. {problem}")),
        }
    }

    /// The list of questions she had no note for holds what was asked as well, and goes with the chats.
    fn forget_unanswered(&self, asked: Option<&str>) {
        let file = self.paths.home.join("unanswered.txt");
        let Ok(text) = std::fs::read_to_string(&file) else { return };
        let left: Vec<&str> = text.lines().filter(|line| asked.is_some_and(|asked| *line != asked)).collect();
        let _ = if left.is_empty() { std::fs::remove_file(&file) } else { std::fs::write(&file, left.join("\n") + "\n") };
    }

    /// Writes a copy where the student says: text to read, or lines for a program.
    pub(crate) fn save_chats(&mut self) {
        let folder = self.paths.sketchbook();
        let _ = std::fs::create_dir_all(&folder);
        const NAME: &str = "My chats with Lia.txt";
        let chosen = if self.scripted { Some(self.paths.home.join(NAME)) } else { crate::files::choose_to_keep_chats(&folder, NAME) };
        let Some(file) = chosen else { return };
        match self.chats.copy_to(&file, os::minutes_ahead()) {
            Ok(()) => self.note(format!("Your chats are saved as {}.", file.file_name().unwrap_or_default().to_string_lossy())),
            Err(problem) => self.note(format!("The copy could not be written. {problem}")),
        }
    }

    /// Whether the answer that is shown helped. It is written down with it, on this computer.
    pub(crate) fn mark_chat(&mut self, helped: bool) {
        let Some(at) = self.chat_at else { return };
        if let Err(problem) = self.chats.mark(at, Some(helped)) {
            self.note(format!("That could not be written down. {problem}"));
            return;
        }
        let now = self.now();
        if helped {
            self.studio.gesture(Pose::Thumb, now, 1.8);
        } else {
            self.studio.gesture(Pose::Note, now, 1.8);
            self.note("Noted on this computer. Ask it in other words, or press Report to tell Liyab's maker.");
        }
    }

    /// "It helped" and "Not this", under an answer. What was pressed stands there from then on.
    pub(crate) fn whether_it_helped(&mut self, ui: &mut Ui) {
        let Some(said) = self.chat_at.and_then(|at| self.chats.place_of(at)).map(|place| &self.chats.all()[place]) else { return };
        match said.helped {
            Some(true) => {
                widgets::mark(ui, Some(Icon::ThumbUp), "It helped", theme::GREEN);
            }
            Some(false) => {
                widgets::mark(ui, Some(Icon::ThumbDown), "Not this", theme::AMBER);
            }
            None => {
                let up = widgets::button(ui, Some(Icon::ThumbUp), "", Look::Bare, true).on_hover_text("It helped");
                let down = widgets::button(ui, Some(Icon::ThumbDown), "", Look::Bare, true).on_hover_text("Not what I asked");
                self.places.insert("answer.helped", up.rect);
                self.places.insert("answer.not-this", down.rect);
                if up.clicked() || down.clicked() {
                    self.mark_chat(up.clicked());
                }
            }
        }
    }

    /// The question over its answer, when it was asked, and the way to the ones before and behind it.
    pub(crate) fn asked_line(&mut self, ui: &mut Ui) {
        let said = self.chat_at.and_then(|at| self.chats.place_of(at)).map(|place| &self.chats.all()[place]);
        let (before, behind) = (self.beside_this_chat(false), self.beside_this_chat(true));
        let ahead = os::minutes_ahead();
        let (now, then) = (When::of(this_moment(), ahead), said.map(|said| When::of(said.at, ahead)));
        // The newest one was asked just now, and needs no hour.
        let when = match then.filter(|_| behind.is_some() || said.is_some_and(|said| this_moment().saturating_sub(said.at) > 10 * 60_000)) {
            Some(then) if then.day == now.day => format!(" at {}", then.clock()),
            Some(then) if then.day + 1 == now.day => " yesterday".to_string(),
            Some(then) => format!(" on {}", then.date()),
            None => String::new(),
        };
        let other_board = said.filter(|said| said.board != self.board.id).and_then(|said| liyab_core::boards::find(&said.board)).map_or(String::new(), |board| format!(", for the {}", board.name));
        let question = format!("You asked{when}{other_board}: {}", self.studio.asked);
        let has_steps = before.is_some() || behind.is_some();
        let room = if has_steps { 50.0 } else { 0.0 };
        let (width, mut step) = (ui.available_width(), None);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.vertical(|ui| {
                ui.set_width(width - room);
                if self.studio.reply.as_ref().is_some_and(|reply| reply.can_revise()) && width < 276.0 {
                    let (rect, full) = ui.allocate_exact_size(vec2(width - room, 17.0), Sense::hover());
                    widgets::paint_line(ui, rect.left_center(), &question, theme::body(12.0), theme::TEXT_DIM, rect.width());
                    full.on_hover_text(&question);
                } else {
                    widgets::words(ui, &question, theme::body(12.0), theme::TEXT_DIM);
                }
            });
            if has_steps {
                for (later, icon, there, tells, place) in [
                    (false, Icon::ChevronRight, before.is_some(), "The chat before this one", "answer.earlier"),
                    (true, Icon::ChevronRight, behind.is_some(), "The next chat", "answer.later"),
                ] {
                    let (rect, hit) = ui.allocate_exact_size(vec2(25.0, 20.0), if there { Sense::click() } else { Sense::hover() });
                    let ink = if !there { theme::with_alpha(theme::TEXT_FAINT, 0.35) } else if hit.hovered() { theme::EMBER } else { theme::TEXT_DIM };
                    if there && hit.hovered() {
                        ui.painter().rect_filled(rect.shrink2(vec2(2.0, 0.0)), 6, theme::PANEL_HOVER);
                    }
                    let inside = Rect::from_center_size(rect.center(), vec2(12.0, 12.0));
                    // The same arrow, and turned over for the one before.
                    if later {
                        icons::paint(ui.painter(), inside, icon, ink);
                    } else {
                        let half = vec2(2.6, 4.6);
                        let (x, y) = (inside.center().x, inside.center().y);
                        ui.painter().add(egui::Shape::line(vec![pos2(x + half.x, y - half.y), pos2(x - half.x, y), pos2(x + half.x, y + half.y)], egui::Stroke::new(1.5, ink)));
                    }
                    self.places.insert(place, rect);
                    if there && hit.on_hover_text(tells).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        step = Some(later);
                    }
                }
            }
        });
        if let Some(later) = step {
            self.step_through_chats(later);
        }
    }

    /// The last questions, where nothing has been asked yet since Liyab was opened.
    pub(crate) fn where_it_was_left(&mut self, ui: &mut Ui) {
        const LAST: usize = 2;
        let ahead = os::minutes_ahead();
        let now = When::of(this_moment(), ahead);
        let last: Vec<Said> = self.chats.all().iter().rev().take(LAST).cloned().collect();
        if last.is_empty() {
            return;
        }
        ui.horizontal(|ui| {
            widgets::words(ui, "Where you left off", theme::medium(11.5), theme::TEXT_DIM);
        });
        let mut pressed = None;
        for said in &last {
            pressed = self.chat_row(ui, said, &now, ahead, 0.0, false).or(pressed);
        }
        ui.add_space(8.0);
        if let Some(Pressed::Open(at)) = pressed {
            self.open_said(at);
        }
    }

    /// One chat: its question, the title of its answer and when it was, and a bin.
    fn chat_row(&mut self, ui: &mut Ui, said: &Said, now: &When, ahead: i32, aside: f32, has_a_bin: bool) -> Option<Pressed> {
        let (bar, hit) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
        let bin_place = Rect::from_center_size(bar.right_center() - vec2(17.0, 0.0), vec2(26.0, 30.0));
        let bin = has_a_bin.then(|| ui.interact(bin_place, ui.id().with(("the bin of a chat", said.at)), Sense::click()));
        if !ui.is_rect_visible(bar) {
            return None;
        }
        let over_the_bin = bin.as_ref().is_some_and(|bin| bin.hovered());
        let is_shown = self.chat_at == Some(said.at);
        let lit = hit.hovered() && !over_the_bin;
        let drawn = bar.translate(vec2(aside, 0.0));
        let painter = ui.painter();
        painter.rect_filled(drawn, 8, if lit { theme::PANEL_HOVER } else { theme::PANEL_RAISED });
        if is_shown {
            painter.rect_filled(Rect::from_min_size(drawn.min, vec2(3.0, drawn.height())), 2, theme::EMBER);
        }
        let (icon, tint) = look_of_a_manner(said.answer.manner);
        let icon = match said.helped {
            Some(true) => Icon::ThumbUp,
            Some(false) => Icon::ThumbDown,
            None => icon,
        };
        icons::paint(painter, Rect::from_center_size(drawn.left_center() + vec2(18.0, 0.0), vec2(15.0, 15.0)), icon, tint);
        let room = drawn.width() - 36.0 - if has_a_bin { 32.0 } else { 10.0 };
        widgets::paint_line(ui, pos2(drawn.left() + 36.0, drawn.top() + 16.0), &said.asked, theme::medium(12.5), theme::TEXT, room);
        let when = When::of(said.at, ahead);
        let when = if has_a_bin || when.day == now.day { when.clock() } else { when.day_said(now) };
        let under = format!("{when}  \u{b7}  {}", said.answer.title);
        widgets::paint_line(ui, pos2(drawn.left() + 36.0, drawn.top() + 32.0), &under, theme::body(11.0), theme::TEXT_FAINT, room);
        let mut pressed = None;
        if let Some(bin) = bin {
            if over_the_bin {
                ui.painter().rect_filled(bin_place, 6, theme::PANEL_HOVER);
            }
            icons::paint(ui.painter(), Rect::from_center_size(bin_place.center(), vec2(14.0, 14.0)), Icon::Trash, if over_the_bin { theme::RED } else { theme::TEXT_FAINT });
            if bin.on_hover_text("Delete this chat").on_hover_cursor(CursorIcon::PointingHand).clicked() {
                pressed = Some(Pressed::Delete(said.at));
            }
        }
        if pressed.is_none() && !over_the_bin && hit.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            pressed = Some(Pressed::Open(said.at));
        }
        ui.add_space(-2.0);
        pressed
    }

    /// What a script reads of it: how many there are, the newest first, and the one that was deleted a moment ago.
    pub(crate) fn chats_say(&self) -> String {
        let asked: Vec<&str> = self.chats.all().iter().rev().map(|said| said.asked.as_str()).collect();
        let gone = self.chat_page.gone.as_ref().map_or(String::new(), |(said, _)| format!("; deleted: {}", said.asked));
        format!("{} kept, the page is {}: {}{gone}", asked.len(), if self.chat_page.open { "open" } else { "shut" }, asked.join(" | "))
    }

    /// The page of the chats, in the place of the question and its answer.
    pub(crate) fn chats_page(&mut self, ui: &mut Ui) {
        let clock = self.now();
        let many = self.chats.all().len();
        ui.horizontal(|ui| {
            let back = widgets::button(ui, Some(Icon::Back), "Back", Look::Quiet, true).on_hover_text("Back to your question");
            self.places.insert("chats.back", back.rect);
            if back.clicked() {
                self.chat_page.open = false;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let all = widgets::button(ui, Some(Icon::Trash), "Delete all", Look::Bare, many > 0);
                self.places.insert("chats.delete-all", all.rect);
                if all.clicked() {
                    self.chat_page.asks_for_all = true;
                }
            });
        });
        ui.add_space(6.0);
        if self.chat_page.asks_for_all {
            let mut answer = None;
            widgets::card(ui, Some(theme::RED), |ui| {
                let all = if many == 1 { "Delete this one chat?".to_string() } else { format!("Delete all {many} chats?") };
                widgets::words(ui, &all, theme::medium(13.0), theme::TEXT);
                widgets::words(ui, "They are gone from this computer then, and cannot be brought back.", theme::body(12.0), theme::TEXT_DIM);
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    let yes = widgets::button(ui, Some(Icon::Trash), "Delete", Look::Primary, true);
                    let no = widgets::button(ui, None, "Keep them", Look::Quiet, true);
                    self.places.insert("chats.yes", yes.rect);
                    self.places.insert("chats.no", no.rect);
                    if yes.clicked() || no.clicked() {
                        answer = Some(yes.clicked());
                    }
                });
            });
            ui.add_space(8.0);
            match answer {
                Some(true) => {
                    self.delete_all_chats();
                    return;
                }
                Some(false) => self.chat_page.asks_for_all = false,
                None => {}
            }
        }
        if self.chat_page.gone.as_ref().is_some_and(|(_, since)| clock - since > CAN_UNDO) {
            self.chat_page.gone = None;
        }
        if let Some((said, _)) = &self.chat_page.gone {
            let (told, mut undo) = (format!("Deleted: {}", said.asked), false);
            ui.horizontal(|ui| {
                let button = widgets::button(ui, Some(Icon::Undo), "Undo", Look::Quiet, true);
                self.places.insert("chats.undo", button.rect);
                undo = button.clicked();
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
                widgets::paint_line(ui, rect.left_center(), &told, theme::body(12.0), theme::TEXT_DIM, rect.width());
            });
            ui.add_space(6.0);
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            if undo {
                self.bring_chat_back();
            }
        }
        if many > 0 {
            let field = ui.add_sized(
                [ui.available_width(), 30.0],
                egui::TextEdit::singleline(&mut self.chat_page.search)
                    .vertical_align(egui::Align::Center)
                    .char_limit(80)
                    .hint_text(egui::RichText::new("Find in your chats").font(theme::body(13.0)).color(theme::TEXT_FAINT)),
            );
            self.places.insert("chats.find", field.rect);
            ui.add_space(8.0);
        }
        let ahead = os::minutes_ahead();
        let now = When::of(this_moment(), ahead);
        let most = ROWS * (self.chat_page.more + 1);
        let found: Vec<Said> = self.chats.found(&self.chat_page.search).into_iter().take(most + 1).cloned().collect();
        let (mut pressed, mut day) = (None, None);
        for (at, said) in found.iter().take(most).enumerate() {
            let when = When::of(said.at, ahead);
            if day != Some(when.day) {
                if day.is_some() {
                    ui.add_space(6.0);
                }
                widgets::words(ui, &when.day_said(&now), theme::medium(11.5), theme::TEXT_DIM);
                day = Some(when.day);
            }
            // The rows come in one after another, from the side, in a third of a second.
            let arrived = (((clock - self.chat_page.since) as f32 - at.min(9) as f32 * 0.035) / 0.22).clamp(0.0, 1.0);
            let aside = if self.settings.reduced_motion { 0.0 } else { (1.0 - arrived).powi(3) * 22.0 };
            if aside > 0.0 {
                ui.ctx().request_repaint();
            }
            let row = self.chat_row(ui, said, &now, ahead, aside, true);
            if at == 0 {
                self.places.insert("chats.first", Rect::from_min_size(ui.min_rect().left_bottom() - vec2(0.0, ROW_HEIGHT), vec2(ui.available_width(), ROW_HEIGHT)));
            }
            pressed = row.or(pressed);
        }
        if found.len() > most && widgets::button(ui, Some(Icon::ChevronDown), "Show more", Look::Quiet, true).clicked() {
            self.chat_page.more += 1;
        }
        if found.is_empty() {
            let (title, rest) = match (many, self.settings.keep_chats) {
                (0, true) => ("No chats yet", "Ask me something. Every question and its answer is kept here, so that you find it again."),
                (0, false) => ("Chats are not kept", "Switch it on below, and every question is kept here with its answer."),
                _ => ("Nothing found", "No chat has all of these words."),
            };
            ui.add_space(8.0);
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                icons::paint(ui.painter(), rect.shrink(4.0), Icon::Chat, theme::TEXT_FAINT);
                widgets::words(ui, title, theme::medium(13.0), theme::TEXT);
                widgets::words(ui, rest, theme::body(12.0), theme::TEXT_DIM);
            });
        }
        ui.add_space(10.0);
        let keep = ui.checkbox(&mut self.settings.keep_chats, "Keep my chats");
        self.places.insert("chats.keep", keep.rect);
        if keep.changed() {
            let told = if self.settings.keep_chats { "From now on your chats are kept on this computer." } else { "New chats are not kept. Those that are here stay until you delete them." };
            self.note(told);
        }
        widgets::words(ui, "They stay on this computer, and nobody else gets them.", theme::body(11.5), theme::TEXT_FAINT);
        if many > 0 {
            ui.add_space(5.0);
            let copy = widgets::button(ui, Some(Icon::Save), "Save a copy", Look::Quiet, true).on_hover_text("Write all of them into a file, to read or to give to somebody");
            self.places.insert("chats.copy", copy.rect);
            if copy.clicked() {
                self.save_chats();
            }
        }
        match pressed {
            Some(Pressed::Open(at)) => self.open_said(at),
            Some(Pressed::Delete(at)) => self.delete_chat(at),
            None => {}
        }
    }
}

#[cfg(windows)]
mod os {
    #[repr(C)]
    struct Zone {
        bias: i32,
        standard_name: [u16; 32],
        standard_date: [u16; 8],
        standard_bias: i32,
        daylight_name: [u16; 32],
        daylight_date: [u16; 8],
        daylight_bias: i32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetTimeZoneInformation(zone: *mut Zone) -> u32;
    }

    /// How many minutes the clock on the wall is ahead of Greenwich: 480 in the Philippines.
    pub fn minutes_ahead() -> i32 {
        let mut zone = Zone { bias: 0, standard_name: [0; 32], standard_date: [0; 8], standard_bias: 0, daylight_name: [0; 32], daylight_date: [0; 8], daylight_bias: 0 };
        // SAFETY: Windows fills in the structure it is handed, which has the layout of TIME_ZONE_INFORMATION.
        let season = unsafe { GetTimeZoneInformation(&mut zone) };
        match season {
            2 => -(zone.bias + zone.daylight_bias),
            0 | 1 => -(zone.bias + if season == 1 { zone.standard_bias } else { 0 }),
            _ => 0,
        }
    }

    #[cfg(test)]
    pub fn size_of_a_zone() -> usize {
        std::mem::size_of::<Zone>()
    }
}

#[cfg(not(windows))]
mod os {
    pub fn minutes_ahead() -> i32 {
        0
    }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn windows_is_handed_a_time_zone_of_its_own_size() {
        // TIME_ZONE_INFORMATION has 172 bytes.
        assert_eq!(super::os::size_of_a_zone(), 172);
        assert!((-14 * 60..=14 * 60).contains(&super::os::minutes_ahead()));
    }
}
