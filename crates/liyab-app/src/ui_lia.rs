//! The panel on the right: Lia and what she is teaching, or the board and its pins.
//!
//! Lia says one thing at a time, next to the program it is about. Under her words is
//! what the student does about them: a task that ticks itself when it is done, a question
//! with a reason for its answer, and Next. When a build fails she explains the error in
//! plain words before the compiler's own are read.

use crate::app::{App, Side};
use crate::icons::{self, Icon};
use crate::studio;
use crate::theme;
use crate::ui_frame::standing_colour;
use crate::widgets::{self, Look};
use egui::{pos2, vec2, Align2, Color32, CursorIcon, Rect, Sense, Stroke, Ui};
use liyab_core::answers::{self, Manner};
use liyab_core::boards::{Pin, PinKind, Upload};
use liyab_core::lessons;
use liyab_core::runner::{By, Diagnostic, Does, Fix, Level};

/// How high the foot of the panel is while a lesson is open: Back, Skip and Next.
const NAV_HEIGHT: f32 = 46.0;
/// From this height of panel up, Lia stands above what scrolls and is never scrolled
/// out of sight. A lower panel needs the room, and she scrolls with the rest.
const STAGE_PINNED_FROM: f32 = 460.0;

fn who_proposes(fix: &Fix) -> &'static str {
    match fix.by {
        By::Lia => "Lia proposes",
        By::Compiler => "The compiler proposes",
    }
}

fn what_is_said_of(fix: &Fix) -> String {
    match fix.by {
        By::Lia => fix.says.clone(),
        By::Compiler => format!("The compiler says: {}.", fix.says.trim_end_matches('.')),
    }
}

/// The change the card offers, as a scene reads it: who proposes it, each line as it will
/// stand, and what is said of it. Nothing when the card offers none.
pub(crate) fn proposed_in_words(fix: &Fix, sketch: &str) -> String {
    let lines = fix.lines(sketch);
    if lines.is_empty() {
        return String::new();
    }
    let mut words = format!("\n{}", who_proposes(fix));
    for line in lines.iter().filter(|line| line.does != Does::Was) {
        let goes = if line.does == Does::Goes { "without " } else { "" };
        words.push_str(&format!("\n{goes}{}: {}", line.number, line.text.trim()));
    }
    words.push('\n');
    words.push_str(&what_is_said_of(fix));
    words
}

/// How high the panel has to be for the notes that are offered to show how they begin.
const ROOM_TO_BEGIN: f32 = 430.0;
/// Under this height her words fill the panel, and what is nearest to a question stands before them:
/// Round 28 found the row of a lesson below the edge of the smallest window, where nobody sees it.
const ROOM_FOR_HER_WORDS: f32 = 300.0;

/// The first sentence of what a note says. One that only names the thing, "A relay.", brings the next with it.
fn how_it_begins(says: &str) -> &str {
    const SHORT: usize = 24;
    let ends = says.match_indices(['.', ':', '?']).map(|(at, mark)| at + mark.len());
    // A point inside 3.3 ends no sentence.
    let ends = ends.filter(|end| says[*end..].chars().next().is_none_or(char::is_whitespace));
    ends.into_iter().find(|end| *end > SHORT).map_or(says, |end| &says[..end])
}

/// The picture that stands before a note where a few are offered, and its color: what kind of
/// thing it is about.
fn look_of_a_note(note: Option<&answers::Note>) -> (Icon, Color32) {
    note.map_or((Icon::Chat, theme::TEXT_DIM), |note| look_of_a_manner(note.manner))
}

/// The same for an answer that was given, on the page of the chats.
pub(crate) fn look_of_a_manner(manner: Manner) -> (Icon, Color32) {
    match manner {
        Manner::Idea => (Icon::Bulb, theme::AMBER),
        Manner::Code => (Icon::Code, theme::EMBER),
        Manner::Chip => (Icon::Boards, theme::BLUE),
        Manner::Wire => (Icon::Breadboard, theme::GREEN),
        Manner::Radio => (Icon::Wifi, theme::BLUE),
        Manner::Tool => (Icon::Tools, theme::VIOLET),
        Manner::Fix => (Icon::Debug, theme::GREEN),
        Manner::Count => (Icon::Symbols, theme::VIOLET),
        Manner::Time => (Icon::Clock, theme::GREEN),
        Manner::Warn => (Icon::Warning, theme::AMBER),
        Manner::Crate => (Icon::Crate, theme::EMBER),
        Manner::Look | Manner::Choose | Manner::Unknown | Manner::Hello | Manner::Glad | Manner::Care | Manner::Play => (Icon::Chat, theme::TEXT_DIM),
    }
}

fn pin_colour(kind: PinKind) -> Color32 {
    match kind {
        PinKind::Power => theme::RED,
        PinKind::Ground => theme::TEXT_DIM,
        PinKind::Io => theme::GREEN,
        PinKind::InputOnly => theme::BLUE,
        PinKind::Careful => theme::AMBER,
        PinKind::Taken => theme::TEXT_FAINT,
        PinKind::Control => theme::VIOLET,
        PinKind::NotConnected => theme::TEXT_FAINT,
    }
}

fn pin_words(kind: PinKind) -> &'static str {
    match kind {
        PinKind::Power => "Power.",
        PinKind::Ground => "Ground: the 0 V every circuit shares.",
        PinKind::Io => "An ordinary pin. Free to use.",
        PinKind::InputOnly => "Reads only: it cannot drive anything.",
        PinKind::Careful => "Usable, with something to know first.",
        PinKind::Taken => "Taken by something on the board.",
        PinKind::Control => "Controls the chip, not a pin for a program.",
        PinKind::NotConnected => "Not connected to anything.",
    }
}

fn upload_words(upload: Upload) -> &'static str {
    match upload {
        Upload::Espflash => "its USB cable, with espflash",
        Upload::Ravedude(_) => "its USB cable, with ravedude",
        Upload::Avrdude { .. } => "a programmer, with avrdude",
        Upload::Uf2 => "holding a button: the board becomes a drive, and a file is copied onto it",
        Upload::ProbeRs(_) => "a debug probe, with probe-rs",
        Upload::Hex => "a HEX file and the maker's programmer",
        Upload::None => "no way Liyab knows",
    }
}

impl App {
    pub fn right_panel(&mut self, ui: &mut Ui) {
        self.places
            .insert("lia", ui.max_rect().expand2(vec2(8.0, 6.0)));
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 35.0), Sense::hover());
        let in_lesson = self.lesson.is_some() && self.side == Side::Lia;
        let compact_quiz = in_lesson && ui.available_height() - 4.0 < 512.0
            && self.lesson.as_ref().is_some_and(|run| run.current().quiz.is_some());
        let track = Rect::from_min_max(
            bar.min,
            bar.max - vec2(if in_lesson { 34.0 } else { 0.0 }, 0.0),
        );
        let draw = ui.painter();
        draw.rect_filled(track, 10, theme::CANVAS);
        let track = track.shrink(3.0);
        let segment = track.width() / 3.0;
        let current = match self.side {
            Side::Lia => 0.0,
            Side::Ask => 1.0,
            Side::Board => 2.0,
        };
        let active = if self.settings.reduced_motion {
            current
        } else {
            ui.ctx()
                .animate_value_with_time(egui::Id::new("companion-pill"), current, 0.14)
        };
        draw.rect_filled(
            Rect::from_min_size(
                track.min + vec2(segment * active, 0.0),
                vec2(segment, track.height()),
            ),
            8,
            theme::PANEL_HOVER,
        );
        for (index, (tab, title, icon)) in [
            (Side::Lia, "Lia", Icon::Spark),
            (Side::Ask, "Ask", Icon::Chat),
            (Side::Board, "Board", Icon::Boards),
        ]
        .into_iter()
        .enumerate()
        {
            let rect = Rect::from_min_size(
                track.min + vec2(index as f32 * segment, 0.0),
                vec2(segment, track.height()),
            );
            let response = ui.interact(rect, egui::Id::new(("side", title)), Sense::click());
            self.places.insert(
                match tab {
                    Side::Lia => "side.lia",
                    Side::Ask => "side.ask",
                    Side::Board => "side.board",
                },
                rect,
            );
            let selected = tab == self.side;
            let ink = if selected || response.hovered() {
                theme::TEXT
            } else {
                theme::TEXT_DIM
            };
            let font = theme::medium(12.0);
            let width = widgets::text_width(ui, title, font.clone());
            let symbol = rect.center() - vec2(width * 0.5 + 3.0, 0.0);
            if tab == Side::Lia && (self.side == Side::Board || compact_quiz) {
                let face = Rect::from_center_size(symbol - vec2(2., 0.), vec2(23., 23.));
                self.small_lia(draw, face);
            } else {
                icons::paint(
                    draw,
                    Rect::from_center_size(symbol, vec2(15.0, 15.0)),
                    icon,
                    if selected { theme::EMBER } else { ink },
                );
            }
            draw.text(
                rect.center() + vec2(10.0, 0.0),
                Align2::CENTER_CENTER,
                title,
                font,
                ink,
            );
            studio::touched(&response, icon);
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.side = tab;
            }
        }
        if in_lesson {
            let close =
                Rect::from_center_size(bar.right_center() - vec2(13.0, 0.0), vec2(26.0, 26.0));
            let hit = ui.interact(close, egui::Id::new("leave-lesson"), Sense::click());
            if hit.hovered() {
                draw.rect_filled(close, 7, theme::PANEL_HOVER);
            }
            icons::paint(draw, close.shrink(7.0), Icon::Cross, theme::TEXT_DIM);
            if hit
                .on_hover_text("Leave this lesson. What was in the editor before it is put back.")
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                self.close_lesson();
            }
        }
        ui.add_space(4.0);
        let page = self.lesson.as_ref().map(|r| (r.lesson.id.clone(), r.step));
        // Two things stand at the foot of the panel and are not moved by what is above
        // them: the way on through a lesson, which is then always in the same place, and
        // Lia's notification while it shows. The rest gives them room and scrolls, so
        // nothing is ever covered.
        let whole = ui.available_rect_before_wrap();
        // Lia is who the student looks at when something happens. A long step, or the
        // answer to her question, must not push her out of the picture.
        let pinned = !compact_quiz && self.side != Side::Board && whole.height() >= STAGE_PINNED_FROM;
        let mut top = whole.top();
        let mut head_pinned = false;
        if pinned {
            let mut stage = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("lia-stage")
                    .max_rect(whole),
            );
            if self.side == Side::Ask {
                self.ask_portrait(&mut stage);
            } else {
                self.workbench(&mut stage);
                if self.lesson.is_some() {
                    // Which lesson this is and how far along it is stay with her. A
                    // long answer scrolls under them and never carries them off.
                    self.lesson_head(&mut stage);
                    head_pinned = true;
                }
            }
            top = stage.min_rect().bottom() + if head_pinned { 10.0 } else { 5.0 };
        }
        // A lesson that has brought another tab forward still says its step, and still
        // has its way on, at the foot of the panel. Her words are never out of sight, and
        // nobody is left without a Next.
        let away = self.lesson.is_some() && self.side != Side::Lia;
        let said = self.lesson.as_ref().filter(|_| away).map(|run| {
            let step = run.current();
            let mut text = step.say.clone();
            if let Some(task) = &step.task {
                text += "\n\nYour turn: ";
                text += task;
            }
            (text, run.step + 1, run.lesson.steps.len())
        });
        let said_height = said.as_ref().map_or(0.0, |(text, _, _)| {
            let wide = whole.width() - 24.0;
            let words = ui.fonts(|fonts| fonts.layout(text.clone(), theme::body(12.0), theme::TEXT, wide));
            words.size().y + 44.0
        });
        let foot = if in_lesson || away { NAV_HEIGHT } else { 0.0 } + said_height;
        let gap = if in_lesson || away { 7.0 } else { 1.0 };
        let notice = Rect::from_min_size(
            pos2(
                whole.left(),
                whole.bottom() - foot - gap - studio::POPUP_HEIGHT,
            ),
            vec2(whole.width(), studio::POPUP_HEIGHT),
        );
        self.places.insert("notification", notice);
        let room = (studio::POPUP_HEIGHT + gap + 8.0) * self.popup_shown();
        let body = Rect::from_min_max(
            pos2(whole.left(), top),
            pos2(
                whole.right(),
                (whole.bottom() - foot - room).max(top + 40.0),
            ),
        );
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(body));
        // The handle of the scroll bar runs in the margin of the panel, and not over the last letters of a line.
        inner.spacing_mut().scroll.bar_outer_margin = -6.0;
        let scrolled = egui::ScrollArea::vertical()
            .id_salt(("right", self.side as usize, page))
            .auto_shrink([false, false])
            // As high as `body`, which may be 40 points, and not the 64 a list that
            // scrolls takes by itself: the rest of it would lie under the card below.
            .min_scrolled_height(0.0)
            .show(&mut inner, |ui| {
                // Keep the question and all short choices together on a small monitor.
                // The studio returns on the next regular step. Captions and audio stay.
                if self.side != Side::Board && !pinned && !compact_quiz {
                    if self.side == Side::Ask {
                        self.ask_portrait(ui);
                    } else {
                        self.workbench(ui);
                    }
                    ui.add_space(5.0);
                }
                match self.side {
                    Side::Board => self.board_view(ui),
                    Side::Lia => self.lia(ui, head_pinned),
                    Side::Ask => self.ask_panel(ui),
                }
            });
        // What has gone up under the part that stays put fades into it. Cut off
        // sharp, the top of a card looks like a fault in the window.
        let above = scrolled.state.offset.y;
        if above > 1.0 {
            let edge = scrolled.inner_rect;
            // What is scrolled is drawn a few points beyond its room, and that strip goes as well.
            let beyond = ui.visuals().clip_rect_margin;
            ui.painter().rect_filled(Rect::from_min_max(edge.min - vec2(beyond, beyond), edge.right_top() + vec2(beyond, 0.0)), 0.0, theme::PANEL);
            let fade = Rect::from_min_max(
                edge.min,
                pos2(edge.right(), edge.top() + above.min(18.0)),
            );
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(fade.left_top(), theme::PANEL);
            mesh.colored_vertex(fade.right_top(), theme::PANEL);
            mesh.colored_vertex(fade.left_bottom(), theme::with_alpha(theme::PANEL, 0.0));
            mesh.colored_vertex(fade.right_bottom(), theme::with_alpha(theme::PANEL, 0.0));
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(1, 2, 3);
            ui.painter().add(egui::Shape::mesh(mesh));
        }
        widgets::more_below(ui, &scrolled, theme::PANEL);
        if in_lesson || away {
            let place = Rect::from_min_max(
                pos2(whole.left(), whole.bottom() - NAV_HEIGHT),
                whole.max,
            );
            if let Some((text, step, steps)) = &said {
                let card = Rect::from_min_max(
                    pos2(whole.left(), whole.bottom() - foot),
                    pos2(whole.right(), place.top() - 6.0),
                );
                ui.painter()
                    .rect_filled(card, theme::radius(10), theme::PANEL_RAISED);
                ui.painter().rect_stroke(
                    card,
                    theme::radius(10),
                    Stroke::new(1.0, theme::with_alpha(theme::EMBER, 0.5)),
                    egui::StrokeKind::Inside,
                );
                let mut inside = ui.new_child(
                    egui::UiBuilder::new().max_rect(card.shrink2(vec2(12.0, 8.0))),
                );
                widgets::words(
                    &mut inside,
                    &format!("Lia, step {step} of {steps}"),
                    theme::medium(11.0),
                    theme::EMBER,
                );
                widgets::words(&mut inside, text, theme::body(12.0), theme::TEXT);
            }
            self.lesson_nav(ui, place);
        }
        ui.advance_cursor_after_rect(whole);
    }

    /// The name of the lesson, the step it is at, her voice, and how far along it is.
    fn lesson_head(&mut self, ui: &mut Ui) {
        let Some(run) = &self.lesson else {
            return;
        };
        let id = format!("{}/{}", run.lesson.id, run.step);
        let title = run.lesson.title.clone();
        let step = run.step;
        let count = run.lesson.steps.len();
        self.listen_row(ui, &title, &id, true);
        let (progress, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
        let unit = (progress.width() + 3.0) / count as f32;
        for i in 0..count {
            let color = if i < step {
                theme::GREEN
            } else if i == step {
                theme::EMBER
            } else {
                theme::PANEL_HOVER
            };
            let segment = Rect::from_min_size(
                progress.left_top() + vec2(unit * i as f32, 0.0),
                vec2(unit - 3.0, 4.0),
            );
            ui.painter().rect_filled(segment, theme::radius(2), color);
        }
    }

    /// What Lia has to say. `head_pinned` is whether the head of the lesson is
    /// already drawn above, out of the part that scrolls.
    fn lia(&mut self, ui: &mut Ui, head_pinned: bool) {
        if let Some(run) = &self.lesson {
            let id = format!("{}/{}", run.lesson.id, run.step);
            let text = crate::voice::words(&id).unwrap_or(&run.current().say).to_owned();
            let phase = run.lesson.is_workshop().then_some(match run.step {
                0 if !run.lesson.code.is_empty() => "Model · calculation only",
                0 => "Workshop · concept",
                1 => "Worked example",
                2 => "Predict the result",
                _ => "Try it yourself",
            });
            if !head_pinned {
                self.lesson_head(ui);
                ui.add_space(4.0);
            }
            if let Some(phase) = phase {
                widgets::words(ui, phase, theme::medium(11.5), theme::EMBER);
                ui.add_space(2.0);
            }
            self.caption(ui, &text, &id);
            ui.add_space(4.0);
            // What went wrong is said right under what she was saying, where it is seen
            // without scrolling, and before what the step asks for.
            if self.trouble.is_some() {
                self.trouble_card(ui);
            }
            self.lesson_controls(ui);
        } else if self.trouble.is_none() {
            if self.debug_visible() && !self.studio.debug.trace.frames.is_empty() {
                self.trace_card(ui);
            } else {
                if self.said.starts_with("Hello, I am Lia.") {
                    self.listen_row(ui, "Hi, I'm Lia!", "hello", false);
                    let greeting = crate::voice::words("hello").unwrap_or(&self.said);
                    widgets::words(
                        ui,
                        greeting.trim_start_matches("Hi, I'm Lia! "),
                        theme::body(13.0),
                        theme::TEXT,
                    );
                } else {
                    self.caption(ui, &self.said.clone(), "");
                }
                ui.add_space(4.0);
                if !self.buffer.is_nothing() {
                    // Where the two buttons will be, so that a lesson can point at each.
                    let row = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 34.0));
                    let half = (row.width() + 6.0) / 2.0;
                    let size = vec2(half - 6.0, row.height());
                    self.places.insert("explain", Rect::from_min_size(row.min, size));
                    self.places
                        .insert("step-through", Rect::from_min_size(row.min + vec2(half, 0.0), size));
                    match widgets::action_row(
                        ui,
                        &[(Icon::Code, "Explain code"), (Icon::Debug, "Step through")],
                        true,
                    ) {
                        Some(0) => self.ask_lia("Explain this sketch"),
                        Some(1) => self.start_debug(),
                        _ => {}
                    }
                }
                ui.add_space(if ui.ctx().screen_rect().height() < 620.0 { 1.0 } else { 8.0 });
                self.next_card(ui);
            }
        }
        if self.lesson.is_none() && self.trouble.is_some() {
            self.trouble_card(ui);
        }
    }

    fn listen_row(&mut self, ui: &mut Ui, title: &str, key: &str, lesson: bool) {
        let player = &mut self.studio.voice;
        let playing = player.active() && player.key == key;
        let paused = playing && player.paused();
        // An answer may be called by a whole question, or by a pin and the board it is on: it has two
        // lines, so that nobody misses which board that is. So has the title of a lesson, in letters small
        // enough that the row grows no higher: two of three were cut off here until 28 December 2026. What a program does stands in its
        // title, with every part it has, and that takes a third line.
        let room = (ui.available_width() - if lesson { 118.0 } else { 66.0 }).max(40.0);
        let laid_out = |size: f32| widgets::in_lines(ui, title, theme::heading(size), theme::TEXT, room, if lesson { 2 } else { 3 });
        let mut title = laid_out(14.0);
        if lesson && title.rows.len() > 1 {
            title = laid_out(12.0);
        }
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), (title.size().y + 4.0).max(34.0)), Sense::hover());
        ui.painter().galley(pos2(bar.left(), bar.center().y - title.size().y / 2.0), title, theme::TEXT);
        // The step and how many there are, over a step of a lesson: an answer in Ask has
        // no step, though a lesson may be open behind it.
        if let Some(run) = self.lesson.as_ref().filter(|_| lesson) {
            ui.painter().text(
                bar.right_center() - vec2(75.0, 0.0),
                Align2::RIGHT_CENTER,
                format!("{}/{}", run.step + 1, run.lesson.steps.len()),
                theme::mono(11.0),
                theme::TEXT_DIM,
            );
        }
        if crate::voice::seconds(key).is_none() {
            ui.painter().text(
                bar.right_center() - vec2(6.0, 0.0),
                Align2::RIGHT_CENTER,
                "Read",
                theme::medium(11.0),
                theme::AMBER,
            );
            return;
        }
        let btn = Rect::from_center_size(bar.right_center() - vec2(15.0, 0.0), vec2(28.0, 28.0));
        let listen = ui.interact(btn, egui::Id::new(("voice", key)), Sense::click());
        let ink = if self.settings.muted {
            theme::TEXT_DIM
        } else {
            theme::EMBER
        };
        ui.painter().circle_filled(
            btn.center(),
            14.0,
            theme::with_alpha(ink, if listen.hovered() { 0.26 } else { 0.12 }),
        );
        let icon = if playing && !paused {
            Icon::Pause
        } else if self.settings.muted {
            Icon::Silent
        } else {
            Icon::Play
        };
        icons::paint(ui.painter(), btn.shrink(6.5), icon, ink);
        studio::touched(&listen, icon);
        if listen
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(if playing && !paused {
                "Pause"
            } else {
                "Listen to Lia"
            })
            .clicked()
            && !self.scripted
        {
            if playing {
                player.pause();
            } else {
                self.settings.muted = false;
                player.play(key);
                self.studio.page = 0;
            }
        }
        let now = self.now() as f32;
        let player = &self.studio.voice;
        let animated = playing && !paused && !self.settings.reduced_motion;
        for i in 0..5 {
            let x = bar.right() - 56.0 + 4.0 * i as f32;
            let base = [5.0, 11.0, 17.0, 10.0, 6.0][i];
            let h = if animated {
                base * (0.53 + 0.41 * (now * 9.0 + i as f32).cos()) + 3.0
            } else {
                base * 0.72
            };
            ui.painter().rect_filled(
                Rect::from_center_size(pos2(x, bar.center().y), vec2(2.5, h)),
                theme::radius(1),
                ink,
            );
        }
        if player.failed() {
            widgets::words(
                ui,
                "No sound. Check your audio output or read below.",
                theme::body(11.0),
                theme::AMBER,
            );
        }
    }

    fn caption(&mut self, ui: &mut Ui, text: &str, key: &str) {
        // What is spelled for her voice is drawn as a reader knows it: F10, ESP32, board.led.
        let text = &*crate::for_the_eye::for_the_eye(text);
        let pages = caption_pages(text);
        if pages.is_empty() {
            return;
        }
        let voice = &self.studio.voice;
        if !key.is_empty() && voice.active() && !voice.paused() && voice.key == key {
            let through = (voice.position() * text.len() as f32) as usize;
            let mut sum = 0;
            let i = pages
                .iter()
                .position(|s| {
                    sum += s.len() + 1;
                    sum > through
                })
                .unwrap_or(pages.len() - 1);
            self.studio.page = i;
        }
        let index = self.studio.page.min(pages.len() - 1);
        // In a step of a lesson, the words of the program that are marked in the editor
        // are in ember here too, where she says them: the same word, the same color.
        let lesson_key = self
            .lesson
            .as_ref()
            .map(|run| format!("{}/{}", run.lesson.id, run.step));
        let marked: Vec<String> = if lesson_key.as_deref() == Some(key) {
            self.lit_marks()
                .into_iter()
                .filter_map(|(from, to)| self.buffer.text.get(from..to).map(str::to_string))
                .collect()
        } else {
            Vec::new()
        };
        let marked: Vec<&str> = marked.iter().map(String::as_str).collect();
        egui::Frame::new()
            .fill(theme::PANEL_RAISED)
            .corner_radius(theme::radius(12))
            .inner_margin(egui::Margin::symmetric(13, 11))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                widgets::words_marked(
                    ui,
                    if self.studio.expanded {
                        text
                    } else {
                        pages[index]
                    },
                    theme::body(13.0),
                    theme::TEXT,
                    &marked,
                    theme::mix(theme::EMBER, Color32::WHITE, 0.25),
                );
                if pages.len() < 2 {
                    return;
                }
                ui.add_space(2.0);
                let (foot, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 23.0), Sense::hover());
                let painter = ui.painter();
                let pos = foot.left_center();
                let toggle = Rect::from_min_size(foot.left_top(), vec2(95.0, 23.0));
                let hot = ui.interact(toggle, egui::Id::new(("read-all", key)), Sense::click());
                let title = if self.studio.expanded {
                    "Short view".to_string()
                } else {
                    format!("Read all  ·  {}/{}", index + 1, pages.len())
                };
                painter.text(
                    pos,
                    Align2::LEFT_CENTER,
                    title,
                    theme::medium(11.0),
                    if hot.hovered() {
                        theme::EMBER
                    } else {
                        theme::TEXT_DIM
                    },
                );
                if hot.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.studio.expanded = !self.studio.expanded;
                }
                if self.studio.expanded {
                    return;
                }
                for (i, icon) in [(0, Icon::Back), (1, Icon::Step)] {
                    let btn = Rect::from_center_size(
                        foot.right_center() - vec2(41.0 - 29.0 * i as f32, 0.0),
                        vec2(23.0, 23.0),
                    );
                    let btn_response =
                        ui.interact(btn, egui::Id::new(("caption", key, i)), Sense::click());
                    let enabled = if i == 0 {
                        index > 0
                    } else {
                        index + 1 < pages.len()
                    };
                    icons::paint(
                        painter,
                        btn.shrink(5.0),
                        icon,
                        if enabled {
                            theme::EMBER
                        } else {
                            theme::TEXT_FAINT
                        },
                    );
                    if enabled
                        && btn_response
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(if i == 0 {
                                "Previous caption"
                            } else {
                                "Next caption"
                            })
                            .clicked()
                    {
                        if self.studio.voice.active() && !self.studio.voice.paused() {
                            self.studio.voice.pause();
                        }
                        self.studio.page = if i == 0 { index - 1 } else { index + 1 };
                    }
                }
            });
    }

    fn ask_panel(&mut self, ui: &mut Ui) {
        use crate::app::Rail;
        use liyab_core::project::LIBRARIES;

        // What she answers with is read once, beside the window, as soon as there is a box to ask in.
        static READ: std::sync::Once = std::sync::Once::new();
        let board = self.board;
        READ.call_once(|| {
            std::thread::spawn(move || liyab_core::tutor::make_ready(board));
        });

        ui.horizontal(|ui| {
            let title = if self.chat_page.open { "Chat history" } else { "Ask Lia" };
            widgets::words(ui, title, theme::heading(14.0), theme::TEXT);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.chat_page.open {
                    // Round 30: every question and its answer is kept, and stands behind this button.
                    let history = widgets::button(ui, Some(Icon::Clock), "History", Look::Quiet, true).on_hover_text("Your chats with me: find one again, or delete it");
                    self.places.insert("ask.history", history.rect);
                    if history.clicked() {
                        self.open_chats();
                    }
                }
                widgets::tag(ui, "Offline", theme::GREEN)
                    .on_hover_text("Search the lessons and notes on this computer");
            });
        });
        ui.add_space(4.0);
        if self.chat_page.open {
            self.chats_page(ui);
            return;
        }
        let revisable = self.lesson.is_none() && self.studio.reply.as_ref().is_some_and(|r| r.can_revise());
        let hint = self.studio.reply.as_ref().and_then(|r| r.clarification_hint());
        let has_question = self.lesson.is_none() && hint.is_some();
        let prompt = if has_question {
            hint.unwrap_or_default()
        } else if revisable {
            "Try: report every second"
        } else {
            "Type your question here"
        };
        let mut submit = None;
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 38.0).max(90.0);
            // Only the student types in this box. What it says while it is empty is a
            // placeholder, faint, and gone at the first key: nothing has to be rubbed out.
            let entry = ui.add_sized(
                [width, 30.0],
                egui::TextEdit::singleline(&mut self.studio.question)
                    .vertical_align(egui::Align::Center)
                    .char_limit(240)
                    .hint_text(
                        egui::RichText::new(prompt)
                            .font(theme::body(13.0))
                            .color(theme::TEXT_FAINT),
                    ),
            );
            let enter = entry.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            if enter {
                // The box is emptied when the question is asked, and stays ready for the
                // next one.
                entry.request_focus();
            }
            let send = widgets::button(
                ui,
                Some(Icon::Upload),
                "",
                Look::Primary,
                !self.studio.question.trim().is_empty(),
            )
            .on_hover_text("Ask about the current sketch");
            if send.clicked() || enter {
                submit = Some(self.studio.question.clone());
            }
        });
        ui.add_space(5.0);
        let context = if self.trouble.is_some() {
            (Icon::Warning, "Error", "Explain the error")
        } else if self.lesson.is_some() {
            (Icon::Spark, "Hint", "Hint for this step")
        } else {
            (Icon::Pin, "LED pin", "Which LED pin?")
        };
        let suggestions = [
            (context.0, context.1),
            (Icon::Debug, "Trace"),
            (Icon::Crate, "Crates"),
        ];
        // In a low window these three give way to an answer: with them, "Put it in the sketch" lay under the fold of a laptop
        // with 768 rows. The error that is open and the hint of a step stay.
        let gives_way = self.studio.reply.is_some() && self.trouble.is_none() && self.lesson.is_none() && ui.ctx().screen_rect().height() < 800.0;
        if revisable {
            ui.horizontal_wrapped(|ui| {
                widgets::mark(ui, Some(Icon::Pulse), "Sensor plan", theme::GREEN)
                    .on_hover_text("Change one setting in my last proposal. Your own edits are not part of the plan.");
                if widgets::button(ui, Some(Icon::Reset), "Start fresh", Look::Bare, true)
                    .on_hover_text("Forget the proposal, not the open sketch")
                    .clicked()
                {
                    self.start_fresh();
                }
            });
        } else if gives_way {
            ui.add_space(-5.0);
        } else if let Some(index) = widgets::action_row(ui, &suggestions, true) {
            submit = Some([context.2, "Explain this sketch", "Add a library"][index].to_owned());
        }
        if let Some(text) = submit {
            self.ask_lia(&text);
        }
        ui.add_space(9.0);
        if self.studio.thinking(self.now()) {
            // She is thinking: three dots that rise one after another, and no answer yet.
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
            let painter = ui.painter();
            painter.text(
                row.left_center(),
                Align2::LEFT_CENTER,
                "Lia is thinking",
                theme::body(13.0),
                theme::TEXT_DIM,
            );
            let clock = if self.settings.reduced_motion { 0.0 } else { self.now() as f32 };
            for dot in 0..3 {
                let lift = ((clock * 7.0 - dot as f32 * 0.9).sin().max(0.0)) * 4.0;
                painter.circle_filled(
                    pos2(row.left() + 104.0 + dot as f32 * 9.0, row.center().y + 3.0 - lift),
                    2.2,
                    theme::EMBER,
                );
            }
            if !self.settings.reduced_motion { ui.ctx().request_repaint(); }
            return;
        }
        let Some(reply) = self.studio.reply.clone() else {
            self.where_it_was_left(ui);
            // The questions are actions, not text put into the student's field.
            widgets::words(ui, "Try a question", theme::medium(11.5), theme::TEXT_DIM);
            for (icon, question) in [
                (Icon::Clock, "How can I blink faster?"),
                (Icon::Code, "What is borrowing?"),
                (Icon::Debug, "What does E0382 mean?"),
            ] {
                let (bar, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                if icon == Icon::Code && ui.clip_rect().contains(bar.center()) {
                    self.places.insert("lia.borrow", bar);
                }
                let ink = if hit.hovered() { theme::EMBER } else { theme::TEXT_DIM };
                let draw = ui.painter();
                draw.rect_filled(bar, 8, if hit.hovered() { theme::PANEL_HOVER } else { theme::PANEL_RAISED });
                icons::paint(draw, Rect::from_center_size(bar.left_center() + vec2(16., 0.), vec2(14., 14.)), icon, ink);
                widgets::paint_line(ui, bar.left_center() + vec2(31., 0.), question, theme::body(12.), theme::TEXT, bar.width() - 55.);
                icons::paint(draw, Rect::from_center_size(bar.right_center() - vec2(15., 0.), vec2(12., 12.)), Icon::ChevronRight, ink);
                if hit.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.ask_lia(question);
                    break;
                }
            }
            ui.add_space(4.0);
            widgets::words(ui, "Your sketch and questions stay on this computer.", theme::body(11.5), theme::TEXT_FAINT);
            return;
        };
        // The question stands over its answer, since the box no longer holds it.
        if !self.studio.asked.is_empty() {
            self.asked_line(ui);
            // Round 25: "can I use two" was read as going on from the servo. Whoever meant something else sees it.
            if let Some(before) = &reply.goes_on_from {
                let (rect, seen) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
                icons::paint(ui.painter(), Rect::from_center_size(rect.left_center() + vec2(6.0, 0.0), vec2(10.0, 10.0)), Icon::Link, theme::TEXT_FAINT);
                widgets::paint_line(ui, rect.left_center() + vec2(16.0, 0.0), before, theme::body(11.5), theme::TEXT_FAINT, rect.width() - 16.0);
                self.places.insert("answer.goes-on", rect);
                seen.on_hover_text("I took your question to go on from this one. Name the part in it when you mean something else.");
            }
            ui.add_space(3.0);
        }
        // Round 25: a note that is more probable than not is shown at once, and says what it is.
        if reply.guess {
            let (rect, seen) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
            icons::paint(ui.painter(), Rect::from_center_size(rect.left_center() + vec2(7.0, 0.0), vec2(13.0, 13.0)), Icon::Info, theme::AMBER);
            widgets::paint_line(ui, rect.left_center() + vec2(19.0, 0.0), "My best guess", theme::medium(12.0), theme::AMBER, rect.width() - 19.0);
            self.places.insert("answer.guess", rect);
            seen.on_hover_text("I am not sure that this is what you mean. What else came near stands below it.");
            ui.add_space(2.0);
        }
        // What she says, with the button that says it again. The caption follows her
        // voice, as it does in a lesson.
        let voice = reply
            .voice
            .clone()
            .filter(|key| crate::voice::seconds(key).is_some());
        match &voice {
            Some(key) => self.listen_row(ui, &reply.title, key, false),
            None => {
                widgets::words(ui, &reply.title, theme::heading(13.5), theme::TEXT);
                ui.add_space(3.0);
            }
        }
        if reply.clarification_hint().is_some() {
            // Make the missing slot and its choices visible before the generic
            // recorded caption, even when the panel is short. Use normal Ask,
            // never the editor, and never send a stale answer on another board.
            widgets::paragraphs(ui, &reply.also, theme::medium(12.5), theme::TEXT);
            ui.add_space(3.0);
            let mut chosen = None;
            ui.horizontal_wrapped(|ui| {
                for (label, request) in &reply.related {
                    let look = if label == "Cancel" { Look::Bare } else { Look::Quiet };
                    let choice = widgets::button(ui, None, label, look, has_question && self.studio.question.is_empty());
                    if label == "Report" && ui.clip_rect().contains(choice.rect.center()) {
                        self.places.insert("lia.report", choice.rect);
                    }
                    if choice.clicked() {
                        chosen = Some(request.as_str());
                    }
                }
            });
            if let Some(text) = chosen {
                self.ask_lia(text);
                return;
            }
            ui.add_space(6.0);
            self.caption(ui, &reply.text, voice.as_deref().unwrap_or(""));
            return;
        }
        if let Some(change) = &reply.change {
            widgets::words(ui, change, theme::medium(13.0), theme::AMBER)
                .on_hover_text("Compared with the preceding proposal. Other settings are unchanged.");
            ui.add_space(4.0);
        }
        if let Some(draft) = &reply.practice {
            let same_board = self.board.id == draft.board_id;
            let opened = same_board && self.buffer.text == draft.code;
            let available = same_board && self.lesson.is_none() && !opened;
            let caption = if !same_board {
                "Board changed. Ask again."
            } else if self.lesson.is_some() {
                "Leave the lesson to start a sketch."
            } else {
                "Review, then Verify"
            };
            ui.horizontal_wrapped(|ui| {
                if opened {
                    widgets::mark(ui, Some(Icon::Code), "In editor", theme::BLUE);
                } else {
                    let button = widgets::button(ui, Some(Icon::Plus), "New sketch", Look::Primary, available)
                        .on_hover_text("Create a separate file from my proposal. No upload or edits to this sketch.");
                    self.places.insert("answer.sketch", button.rect);
                    if available && button.clicked() {
                        self.open_coached_sketch(draft.clone());
                    }
                }
                widgets::words(ui, caption, theme::body(11.5), theme::TEXT_DIM);
            });
            ui.add_space(4.0);
        }
        // Round 30: where a whole program stands in the Examples list and no lines are shown, it is one press away.
        let example = reply.example.and_then(|id| liyab_core::examples::find(self.board.family, id));
        let is_all_there_is = reply.practice.is_none() && reply.more.is_empty();
        if let Some(example) = example.filter(|_| is_all_there_is) {
            ui.horizontal_wrapped(|ui| {
                let open = widgets::button(ui, Some(Icon::Examples), "Open the example", Look::Primary, self.lesson.is_none() && !self.building())
                    .on_hover_text("The whole program for this, ready to Verify. Your own sketch stays as it is.");
                self.places.insert("answer.example", open.rect);
                if open.clicked() {
                    self.show_example(example.id);
                }
                widgets::words(ui, example.title, theme::body(11.5), theme::TEXT_DIM);
            });
            ui.add_space(4.0);
        }
        if let Some(show) = &reply.on_a_strip {
            // Round 28: what a strip will do is seen before anything is read about it.
            let drawn = crate::strip_show::draw(ui, show, self.settings.reduced_motion);
            self.places.insert("answer.strip", drawn);
            ui.add_space(7.0);
        }
        let has_lines_first = reply.lines_first && !reply.more.is_empty();
        if has_lines_first {
            self.answer_lines(ui, &reply);
            ui.add_space(8.0);
        }
        // Which of these is meant? They stand right under the question and above her words, so that
        // all of them are seen on a short screen. What is only near to it comes after her words, for
        // those say that she has no note.
        if reply.manner == Manner::Choose && self.notes_to_pick(ui, &reply) {
            return;
        }
        // Lessons that speak of it stand first where they are the answer.
        if !matches!(reply.manner, Manner::Choose | Manner::Unknown) && self.lessons_to_open(ui, &reply) {
            return;
        }
        let has_near = reply.manner == Manner::Unknown && !(reply.related.is_empty() && reply.lessons.is_empty());
        // Round 27: "how to use an IGBT with ESP32" has no note, and what an IGBT is stands in her own list. That comes before what
        // is only near to the question, and is no longer looked for below it.
        let is_of_the_part = reply.manner == Manner::Unknown && !reply.rows.is_empty();
        let is_near_first = has_near && !is_of_the_part && ui.clip_rect().height() < ROOM_FOR_HER_WORDS;
        if is_near_first {
            if self.nearest_to_it(ui, &reply) {
                return;
            }
            ui.add_space(8.0);
        }
        self.caption(ui, &reply.text, voice.as_deref().unwrap_or(""));
        if is_of_the_part {
            self.answer_table(ui, &reply);
        }
        if has_near && !is_near_first {
            ui.add_space(8.0);
            if self.nearest_to_it(ui, &reply) {
                return;
            }
        }
        if !reply.also.is_empty() {
            ui.add_space(6.0);
            widgets::paragraphs(ui, &reply.also, theme::body(12.5), theme::TEXT);
        }
        if !reply.rows.is_empty() && !is_of_the_part {
            self.answer_table(ui, &reply);
        }
        if let Some((title, words)) = &reply.noted {
            self.notebook_page(ui, title, words);
        }
        if !reply.wires.is_empty() {
            // Round 22: each leg of the part with its wire, and the pin it goes to.
            ui.add_space(8.0);
            let drawn = crate::wiring::draw(ui, &reply.wires, self.settings.reduced_motion);
            self.places.insert("answer.wires", drawn);
        }
        if !reply.pins.is_empty() && self.board.has_pin_map() {
            // The pins she speaks of, lit on the drawing of the board.
            ui.add_space(8.0);
            self.pin_map(ui, &reply.pins);
        }
        if !reply.more.is_empty() && !has_lines_first {
            // Lines of a program, or the words of a part: shown, and never spoken.
            ui.add_space(6.0);
            self.answer_lines(ui, &reply);
        }
        ui.add_space(6.0);
        let mut asked_of_it = None;
        ui.horizontal_wrapped(|ui| {
            // Round 25: what each line does, and all of it in one sketch, for one press.
            for &(label, asks) in &reply.may_be_asked {
                let is_each_line = label == "Line by line";
                let button = widgets::button(ui, Some(if is_each_line { Icon::Code } else { Icon::Plus }), label, Look::Quiet, true);
                self.places.insert(if is_each_line { "answer.each-line" } else { "answer.whole" }, button.rect);
                if button.clicked() {
                    asked_of_it = Some(asks);
                }
            }
            if let Some(line) = reply.line {
                let label = format!("Line {line}");
                if widgets::button(ui, Some(Icon::Link), &label, Look::Quiet, true).clicked() {
                    self.jump_to = Some(line);
                }
            }
            if reply.simulate
                && widgets::button(ui, Some(Icon::Debug), "Debug", Look::Quiet, true).clicked()
            {
                self.start_debug();
                if let Some(line) = reply.line {
                    let dbg = &mut self.studio.debug;
                    dbg.index = dbg
                        .trace
                        .frames
                        .iter()
                        .position(|f| f.line == line)
                        .unwrap_or(0);
                    self.jump_to = dbg.line();
                }
            }
            if reply.show_board
                && widgets::button(ui, Some(Icon::Pin), "Board", Look::Quiet, true).clicked()
            {
                self.side = Side::Board;
            }
            if (reply.library.is_some() || reply.title == "Rust libraries")
                && widgets::button(ui, Some(Icon::Crate), "Libraries", Look::Quiet, true).clicked()
            {
                self.rail = Some(Rail::Libraries);
                // A crate that was named is shown among the crates. A question about
                // libraries as such opens the Liyab libraries, which come first.
                self.studio.shelf = if reply.library.is_some() {
                    studio::Shelf::Crates
                } else {
                    studio::Shelf::Liyab
                };
                self.studio.chosen = reply.library;
                self.studio.search = reply
                    .library
                    .map(|index| LIBRARIES[index].name.to_owned())
                    .unwrap_or_default();
            }
            if let Some(index) = reply.kit {
                if widgets::button(ui, Some(Icon::Spark), "Its card", Look::Quiet, true)
                    .on_hover_text("Open it in the Libraries list, with its example")
                    .clicked()
                {
                    self.show_kit_library(index);
                    self.studio.bring_kit_into_view = true;
                }
            }
            if let Some(lesson) = reply
                .lesson
                .and_then(lessons::find)
                .filter(|l| l.fits(self.board.family))
            {
                if widgets::button(
                    ui,
                    Some(Icon::Expand),
                    "Lesson",
                    Look::Quiet,
                    !self.building(),
                )
                .on_hover_text(&lesson.title)
                .clicked()
                {
                    self.open_lesson(&lesson.id);
                }
            }
            if let Some(example) = example.filter(|_| !is_all_there_is) {
                let open = widgets::button(ui, Some(Icon::Examples), "Example", Look::Quiet, self.lesson.is_none() && !self.building())
                    .on_hover_text(format!("Open \u{201C}{}\u{201D}, a whole program for it. Your own sketch stays as it is.", example.title));
                self.places.insert("answer.example", open.rect);
                if open.clicked() {
                    self.show_example(example.id);
                }
            }
            // An answer can be wrong, or answer another question: the student can say so.
            let report = widgets::button(ui, Some(Icon::Info), "Report", Look::Bare, true)
                .on_hover_text("Is this answer wrong, or not what you asked? This opens a page in your browser to tell Liyab's maker, with your question and the answer filled in. Nothing is sent unless you send it there.");
            self.places.insert("answer.report", report.rect);
            if report.clicked() {
                self.report_answer(&reply);
            }
            self.whether_it_helped(ui);
        });
        if let Some(asks) = asked_of_it {
            self.ask_lia(asks);
            return;
        }
        // Not that? What else came near, or none of it.
        if reply.guess {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(if reply.related.is_empty() { "Not that?" } else { "Or did you mean" }).font(theme::medium(11.0)).color(theme::TEXT_FAINT));
            self.notes_to_pick(ui, &reply);
            return;
        }
        // What stands beside this answer: each is a question, asked by a press.
        if !reply.related.is_empty() && !matches!(reply.manner, Manner::Choose | Manner::Unknown) {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Ask next").font(theme::medium(11.0)).color(theme::TEXT_FAINT));
            let mut next = None;
            ui.horizontal_wrapped(|ui| {
                for (label, asks) in &reply.related {
                    if widgets::button(ui, None, label, Look::Quiet, true).clicked() {
                        next = Some(asks.clone());
                    }
                }
            });
            if let Some(asks) = next {
                self.ask_lia(&asks);
            }
        }
    }

    /// Round 22: what a chip has, or a calculation: the number first, then the way to it.
    fn answer_table(&mut self, ui: &mut Ui, reply: &liyab_core::tutor::Answer) {
        ui.add_space(8.0);
        let drawn = crate::table::draw(ui, &reply.rows, &reply.bands, self.settings.reduced_motion);
        self.places.insert("answer.rows", drawn);
    }

    /// Round 29: what her notebook has on the very question, below a note that is on the thing in general. A page of its own, so
    /// that it is seen where one stops and the other begins.
    fn notebook_page(&mut self, ui: &mut Ui, title: &str, words: &str) {
        ui.add_space(9.0);
        let page = egui::Frame::new()
            .fill(theme::with_alpha(theme::BLUE, 0.08))
            .stroke(Stroke::new(1.0, theme::with_alpha(theme::BLUE, 0.35)))
            .corner_radius(theme::radius(9))
            .inner_margin(egui::Margin::symmetric(11, 9))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let (dot, _) = ui.allocate_exact_size(vec2(15.0, 17.0), Sense::hover());
                    icons::paint(ui.painter(), Rect::from_center_size(dot.center(), vec2(13.0, 13.0)), Icon::Lessons, theme::BLUE);
                    widgets::words(ui, &format!("In my notebook: {title}"), theme::heading(12.5), theme::BLUE);
                });
                ui.add_space(4.0);
                widgets::words(ui, words, theme::body(12.5), theme::TEXT);
            });
        self.places.insert("answer.noted", page.response.rect);
    }

    /// The lessons and the notes that come nearest to a question she has no note on. Says whether one
    /// of them was pressed.
    fn nearest_to_it(&mut self, ui: &mut Ui, reply: &liyab_core::tutor::Answer) -> bool {
        ui.label(egui::RichText::new("Nearest to it").font(theme::medium(11.0)).color(theme::TEXT_FAINT));
        self.lessons_to_open(ui, reply) || self.notes_to_pick(ui, reply)
    }

    /// Where a script finds a row or a button. What is scrolled out of sight has no place: a click
    /// there would go to whatever is seen instead.
    fn place_if_seen(&mut self, ui: &Ui, name: &'static str, rect: Rect) {
        if ui.clip_rect().contains(rect.center()) {
            self.places.insert(name, rect);
        }
    }

    /// What she is not sure of, or has only something near to: each note as a row that says by its
    /// picture what kind of thing it is about, and how it begins. The whole of it is read by resting the
    /// pointer on the row. Says whether one of them was pressed.
    fn notes_to_pick(&mut self, ui: &mut Ui, reply: &liyab_core::tutor::Answer) -> bool {
        let is_a_choice = reply.manner == Manner::Choose || reply.guess;
        // In a low window the names alone stand there, so that all of them are seen at once.
        let is_low = ui.clip_rect().height() < ROOM_TO_BEGIN;
        let mut next = None;
        for (at, (label, asks)) in reply.related.iter().enumerate() {
            let note = answers::all().iter().find(|note| note.title == *label);
            let (icon, tint) = look_of_a_note(note);
            let says = note.map_or("", |note| note.say.as_str());
            let begins = if is_low { "" } else { how_it_begins(says) };
            let row = widgets::pick_row(ui, icon, tint, label, begins);
            widgets::tell_beside(ui, &row, says);
            if at == 0 {
                self.place_if_seen(ui, "lia.choice", row.rect);
            }
            if row.clicked() {
                next = Some(asks.clone());
            }
            ui.add_space(1.0);
        }
        // A lesson on it is one more thing to choose, under the notes.
        if is_a_choice && self.lessons_to_open(ui, reply) {
            return true;
        }
        let mut is_none = false;
        if is_a_choice {
            let none = widgets::button(ui, Some(Icon::Cross), "None of these", Look::Bare, true)
                .on_hover_text("Then I have no note on it. The question is kept on this computer, so that one can be written.");
            self.place_if_seen(ui, "lia.none", none.rect);
            is_none = none.clicked();
            // A short window shows all there is to choose from as soon as she asks.
            if !reply.guess && self.studio.has_just_answered(self.now()) {
                // A little further than its edge: the panel fades out at its foot.
                ui.scroll_to_rect(none.rect.translate(vec2(0.0, 24.0)), Some(egui::Align::BOTTOM));
            }
        }
        if let Some(asks) = &next {
            self.ask_lia(asks);
        } else if is_none {
            self.none_of_these();
        }
        next.is_some() || is_none
    }

    /// The lessons that speak of what was asked, a row for each. A press opens the lesson at the step
    /// that does. Says whether one was opened.
    fn lessons_to_open(&mut self, ui: &mut Ui, reply: &liyab_core::tutor::Answer) -> bool {
        let mut opens = None;
        let here = self.board.family;
        for (at, one) in reply.lessons.iter().filter(|one| one.lesson.fits(here)).enumerate() {
            let lesson = one.lesson;
            let row = widgets::pick_row(ui, Icon::Lessons, theme::VIOLET, &format!("Lesson: {}", lesson.title), "");
            let tells = format!(
                "{}\n\nOpens at step {} of {}. The whole lesson takes about {} minutes.",
                lesson.about,
                one.step + 1,
                lesson.steps.len(),
                lesson.minutes
            );
            widgets::tell_beside(ui, &row, &tells);
            if at == 0 {
                self.place_if_seen(ui, "lia.lesson", row.rect);
            }
            if row.clicked() {
                opens = Some((lesson.id.as_str(), one.step));
            }
            ui.add_space(1.0);
        }
        let Some((id, step)) = opens else {
            return false;
        };
        if self.building() {
            self.note("A build is running. The lesson can be opened when it is done.");
            return false;
        }
        self.open_lesson_at(id, step);
        true
    }

    /// Opens a page to report an answer, as an issue on GitHub, with the question, the
    /// board and the answer filled in. Nothing is sent: the student reads it in the browser
    /// and sends it there, or not.
    fn report_answer(&mut self, reply: &liyab_core::tutor::Answer) {
        let url = report_url(&self.studio.asked, self.board.name, reply);
        if self.scripted {
            self.copied = Some(url);
        } else {
            let _ = std::process::Command::new("explorer").arg(&url).spawn();
        }
        self.note("A page to report this answer is open in your browser. Nothing was sent: send it there if you wish.");
    }

    /// What stands under an answer and is not said. Lines of a program stand in the
    /// colors the editor gives them, with a button that puts them into the sketch where
    /// they are whole, and one that copies them. The words of a part of the libraries
    /// are a row each, and so are the steps the simulator took.
    fn answer_lines(&mut self, ui: &mut Ui, reply: &liyab_core::tutor::Answer) {
        use liyab_core::project::{self, KIT_LIBRARIES};
        let calm = self.settings.reduced_motion;
        let has_kit = project::has_kit(self.board);
        let mut put: Option<String> = None;
        let mut copy: Option<String> = None;
        let part = reply.kit.filter(|_| reply.title.ends_with("a Liyab library"));
        if reply.simulate {
            // What the simulator did, a row for each step: its line, and what happened
            // there. A press goes to the line.
            for row in reply.more.lines() {
                let Some((number, effect)) = row.strip_prefix("Line ").and_then(|rest| rest.split_once(": ")) else {
                    widgets::words(ui, row, theme::body(12.0), theme::TEXT_DIM);
                    continue;
                };
                let pressed = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        let chip = widgets::mark(ui, Some(Icon::Link), number, theme::EMBER)
                            .on_hover_text(format!("Go to line {number}"))
                            .on_hover_cursor(CursorIcon::PointingHand);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(effect).font(theme::body(12.0)).color(theme::TEXT),
                            )
                            .wrap(),
                        );
                        chip.interact(Sense::click()).clicked()
                    })
                    .inner;
                if pressed {
                    self.jump_to = number.parse().ok();
                }
                ui.add_space(2.0);
            }
            return;
        }
        if let Some(index) = part {
            // A part of the libraries: the lines that use it, and its words by what
            // they are for, as its card in the Libraries list has them.
            let library = &KIT_LIBRARIES[index];
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                widgets::mark(ui, Some(Icon::Spark), "comes with Liyab", theme::EMBER);
                widgets::mark(ui, Some(Icon::Pin), library.wires, theme::BLUE);
            });
            ui.add_space(3.0);
            let shown = widgets::code_box(ui, library.sample);
            self.places.insert("answer.code", shown.rect);
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                let button = widgets::button(ui, Some(Icon::IndentMore), "Put it in the sketch", Look::Primary, has_kit)
                    .on_hover_text("Puts these lines into your sketch, under the line the cursor is on. Click in the sketch first, inside main.");
                self.places.insert("answer.put", button.rect);
                if button.clicked() {
                    put = Some(library.sample.to_owned());
                }
                if widgets::button(ui, Some(Icon::Copy), "Copy", Look::Quiet, true)
                    .on_hover_text("Copy these lines, for inside main")
                    .clicked()
                {
                    copy = Some(library.sample.to_owned());
                }
            });
            let words = liyab_core::kit_guide::words_of(library);
            if let Some(call) = crate::ui_frame::word_groups(ui, "Its words", words, calm) {
                copy = Some(call);
            }
        } else if reply.title.contains(" · a word of ") {
            // A word of the libraries: how it is written, and under it every other part
            // that has a word of the same name.
            let mut pieces = reply.more.split("\n\n");
            let written = pieces.next().unwrap_or("");
            let shown = widgets::code_box(ui, written);
            self.places.insert("answer.code", shown.rect);
            ui.add_space(5.0);
            if widgets::button(ui, Some(Icon::Copy), "Copy it as a sketch writes it", Look::Quiet, true)
                .on_hover_text(crate::ui_frame::call_form(written))
                .clicked()
            {
                copy = Some(crate::ui_frame::call_form(written));
            }
            for other in pieces {
                let (written, says) = other.split_once('\n').unwrap_or((other, ""));
                let name = written
                    .split('(')
                    .next()
                    .unwrap_or(written)
                    .rsplit(['.', ':'])
                    .next()
                    .unwrap_or(written);
                if widgets::word_row(ui, written, name, says, theme::EMBER, calm)
                    .on_hover_text("A click copies it as a sketch writes it.")
                    .clicked()
                {
                    copy = Some(crate::ui_frame::call_form(written));
                }
            }
        } else {
            // "Give me the full code": the sketch stands there from its first line, as New sketch makes it.
            let is_whole = reply.voice.as_deref() == Some("ask/whole-sketch");
            let whole = reply.practice.as_ref().filter(|_| is_whole).map(|practice| practice.code.trim_matches('\n'));
            let lines = whole.unwrap_or_else(|| reply.more.trim_matches('\n'));
            let shown = widgets::code_box(ui, lines);
            self.places.insert("answer.code", shown.rect);
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                if reply.put && whole.is_none() {
                    // Lines that are whole: they stand in a sketch as they are.
                    let button = widgets::button(ui, Some(Icon::IndentMore), "Put it in the sketch", Look::Primary, has_kit)
                        .on_hover_text("Puts these lines into your sketch, under the line the cursor is on. Click in the sketch first, inside main.");
                    self.places.insert("answer.put", button.rect);
                    if button.clicked() {
                        put = Some(lines.to_owned());
                    }
                }
                if widgets::button(ui, Some(Icon::Copy), "Copy", Look::Quiet, true)
                    .on_hover_text("Copy these lines")
                    .clicked()
                {
                    copy = Some(lines.to_owned());
                }
            });
            if reply.put && has_kit && !project::uses_kit(&self.buffer.text) {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(vec2(14.0, 16.0), Sense::hover());
                    icons::paint(ui.painter(), Rect::from_center_size(dot.center(), vec2(11.0, 11.0)), Icon::Info, theme::BLUE);
                    widgets::words(
                        ui,
                        "These lines need the line of the Liyab libraries at the top of the sketch. A new sketch has it.",
                        theme::body(11.0),
                        theme::TEXT_DIM,
                    );
                });
            }
        }
        if let Some(lines) = put {
            self.put_lines_in(&lines);
        }
        if let Some(lines) = copy {
            let one_line = !lines.contains('\n');
            if self.scripted {
                self.copied = Some(lines.clone());
            } else {
                ui.ctx().copy_text(lines.clone());
            }
            self.note(if one_line {
                format!("Copied {lines}. Paste it into your sketch.")
            } else {
                "The lines are copied. Paste them into your sketch, inside main.".to_string()
            });
        }
    }

    fn lesson_controls(&mut self, ui: &mut Ui) {
        let Some(run) = &self.lesson else {
            return;
        };
        let step = run.current();
        let picked = run.picked;
        let done = self.task_done();

        if step.task.is_some() && done && self.trouble.is_some() {
            // There is an error to read, and what was asked is done: a tick says so. The
            // room goes to the error.
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 8.0, theme::GREEN);
                icons::paint(ui.painter(), rect.shrink(4.0), Icon::Tick, theme::CANVAS);
                ui.label(
                    egui::RichText::new("Done")
                        .font(theme::medium(12.0))
                        .color(theme::GREEN),
                );
            });
            ui.add_space(6.0);
        } else if let Some(task) = &step.task {
            widgets::card(
                ui,
                Some(if done { theme::GREEN } else { theme::EMBER }),
                |ui| {
                    ui.horizontal_top(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                        if done {
                            ui.painter().circle_filled(rect.center(), 8.0, theme::GREEN);
                            icons::paint(ui.painter(), rect.shrink(4.0), Icon::Tick, theme::CANVAS);
                        } else {
                            ui.painter().circle_stroke(
                                rect.center(),
                                7.5,
                                Stroke::new(1.5, theme::EMBER),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(if done { "Done" } else { "Your turn" })
                                    .font(theme::medium(11.0))
                                    .color(if done { theme::GREEN } else { theme::EMBER }),
                            );
                            widgets::words(ui, task, theme::body(12.5), theme::TEXT);
                        });
                    });
                },
            );
            ui.add_space(8.0);
        }

        let mut answered: Option<usize> = None;
        if let Some(quiz) = &step.quiz {
            if quiz.ask != step.say {
                widgets::words(ui, &quiz.ask, theme::medium(13.0), theme::TEXT);
            }
            ui.add_space(2.0);
            for (index, choice) in quiz.choices.iter().enumerate() {
                let chosen = picked == Some(index);
                let right = index == quiz.right;
                let colour = match (chosen, right) {
                    (true, true) => Some(theme::GREEN),
                    (true, false) => Some(theme::RED),
                    _ => None,
                };
                let width = ui.available_width();
                let galley = ui.fonts(|fonts| {
                    fonts.layout(choice.clone(), theme::body(12.5), theme::TEXT, width - 44.0)
                });
                let (rect, response) =
                    ui.allocate_exact_size(vec2(width, galley.size().y + 16.0), Sense::click());
                let fill = match colour {
                    Some(colour) => theme::mix(theme::PANEL_RAISED, colour, 0.16),
                    None if response.hovered() => theme::PANEL_HOVER,
                    None => theme::PANEL_RAISED,
                };
                let painter = ui.painter();
                painter.rect_filled(rect, theme::radius(9), fill);
                let knob = pos2(rect.left() + 16.0, rect.center().y);
                match colour {
                    Some(colour) => {
                        painter.circle_filled(knob, 7.0, colour);
                        icons::paint(
                            painter,
                            Rect::from_center_size(knob, vec2(8.0, 8.0)),
                            if right { Icon::Tick } else { Icon::Cross },
                            theme::CANVAS,
                        );
                    }
                    None => {
                        painter.circle_stroke(knob, 6.5, Stroke::new(1.3, theme::TEXT_FAINT));
                    }
                }
                painter.galley(
                    pos2(rect.left() + 32.0, rect.top() + 8.0),
                    galley,
                    theme::TEXT,
                );
                if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    answered = Some(index);
                }
            }
            let said_from = ui.cursor().top();
            match picked {
                Some(choice) if choice == quiz.right => {
                    ui.add_space(2.0);
                    widgets::card(ui, Some(theme::GREEN), |ui| {
                        widgets::words(
                            ui,
                            &format!("Right. {}", quiz.why),
                            theme::body(12.5),
                            theme::TEXT,
                        )
                    });
                }
                Some(_) => {
                    ui.add_space(2.0);
                    widgets::words(
                        ui,
                        "Not that one. Read the step again and pick another.",
                        theme::body(12.5),
                        theme::AMBER,
                    );
                }
                None => {}
            }
            ui.add_space(4.0);
            // What she says about an answer is brought into view when the answer is
            // given: on a short window it is below what shows.
            if picked.is_some() && self.workspace.reveal_answer {
                self.workspace.reveal_answer = false;
                let said = Rect::from_min_max(
                    pos2(ui.min_rect().left(), said_from),
                    pos2(ui.min_rect().right(), ui.cursor().top()),
                );
                ui.scroll_to_rect(said, Some(egui::Align::BOTTOM));
            }
        }

        ui.add_space(4.0);
        if let Some(choice) = answered {
            self.answer(choice);
        }
    }

    /// Back, Skip and Next, at the foot of the panel. They are in the same place at
    /// every step, however much the step says, so a lesson can be gone through without
    /// looking for the button each time.
    fn lesson_nav(&mut self, ui: &mut Ui, place: Rect) {
        self.places.insert("lesson.nav", place);
        let Some(run) = &self.lesson else {
            return;
        };
        let first = run.step == 0;
        let last = run.is_last();
        let may = self.may_go_on();
        ui.painter().line_segment(
            [place.left_top(), place.right_top()],
            Stroke::new(1.0, theme::BORDER),
        );
        let row = Rect::from_min_max(place.min + vec2(0.0, 9.0), place.max);
        let mut go: Option<i32> = None;
        let mut foot = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(row)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        foot.set_height(row.height());
        foot.spacing_mut().item_spacing.x = 4.0;
        // The way out of a lesson stands with the way on through it, and says what it
        // is: in words where the panel has the room, and as a door where it has not.
        let label = if last { "Finish the lesson" } else { "Next" };
        let font = theme::medium(12.5);
        let needed = widgets::text_width(&foot, label, font.clone())
            + widgets::text_width(&foot, "Back", font.clone())
            + widgets::text_width(&foot, "Leave", font.clone())
            + if may { 0.0 } else { widgets::text_width(&foot, "Skip", font) + 28.0 }
            + 116.0;
        let in_words = row.width() >= needed;
        let leave = widgets::button(
            &mut foot,
            Some(Icon::Door),
            if in_words { "Leave" } else { "" },
            Look::Bare,
            true,
        )
        .on_hover_text("Leave this lesson. What was in the editor before it is put back, and the lesson stays in the list for another time.");
        self.places.insert("lesson.leave", leave.rect);
        let leaves = leave.clicked();
        if widgets::button(&mut foot, None, "Back", Look::Bare, !first).clicked() {
            go = Some(-1);
        }
        foot.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if last { "Finish the lesson" } else { "Next" };
            let look = if may { Look::Primary } else { Look::Quiet };
            if widgets::button(ui, None, label, look, may).clicked() {
                go = Some(1);
            }
            if !may
                && widgets::button(ui, None, "Skip", Look::Bare, true)
                    .on_hover_text(
                        "Goes on without doing what this step asks. Nothing is lost: you can come back.",
                    )
                    .clicked()
            {
                go = Some(1);
            }
        });
        if leaves {
            self.close_lesson();
            return;
        }
        match go {
            Some(1) => self.next_step(),
            Some(_) => self.back_step(),
            None => {}
        }
    }

    /// What went wrong, in plain words first.
    fn trouble_card(&mut self, ui: &mut Ui) {
        // A card about placeholders has done its work when they are filled in.
        if self.trouble.as_ref().is_some_and(|trouble| trouble.before.is_some())
            && liyab_core::placeholders::find(&self.buffer.text).is_empty()
        {
            self.trouble = None;
        }
        let Some(trouble) = &self.trouble else {
            return;
        };
        let mut go_to: Option<usize> = None;
        let mut open: Option<String> = None;
        let mut close = false;
        let mut mend = false;
        let current_lesson = self.lesson.as_ref().map(|run| run.lesson.id.clone());
        // In a lesson the card says what it means and no more, until more is asked for:
        // the step and the way on stay in view. The lesson itself goes on to say what to
        // do about it.
        let key = match &trouble.diagnostic {
            Some(error) => format!("{}:{}", error.line, error.message),
            None => String::new(),
        };
        let in_lesson = current_lesson.is_some();
        let whole = !in_lesson || self.workspace.trouble_whole.as_deref() == Some(key.as_str());
        let mut turn: Option<bool> = None;
        let warning = trouble
            .diagnostic
            .as_ref()
            .is_some_and(|error| error.level == Level::Warning);
        // Something the student still has to write is no failure either.
        let before = trouble.before;
        let tint = if warning || before.is_some() { theme::AMBER } else { theme::RED };
        let after_upload = matches!(self.last, crate::app::Last::UploadFailed);
        widgets::card(ui, Some(tint), |ui| {
            ui.horizontal(|ui| {
                let place = match &trouble.diagnostic {
                    Some(error) if error.in_sketch && error.line > 0 => format!("Line {}", error.line),
                    Some(_) => "Outside the sketch".to_string(),
                    None if before.is_some() => "Before you upload".to_string(),
                    None => "It did not work".to_string(),
                };
                ui.label(egui::RichText::new(place).font(theme::medium(12.0)).color(tint));
                if trouble.diagnostic.as_ref().is_some_and(Diagnostic::is_a_tip) {
                    // Nothing failed: this is said before the board shows it.
                    widgets::tag(ui, "it builds", theme::GREEN)
                        .on_hover_text("The compiler has nothing against this sketch. What is below would go wrong on the board.");
                }
                if let Some(code) = trouble.diagnostic.as_ref().and_then(|error| error.code.as_deref()) {
                    widgets::tag(ui, code, tint).on_hover_text("The number the Rust compiler gives this kind of error. Searching for it finds the compiler's own explanation.");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (rect, response) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                    icons::paint(ui.painter(), rect.shrink(4.5), Icon::Cross, theme::TEXT_DIM);
                    if response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Put this away.").clicked() {
                        close = true;
                    }
                    if in_lesson {
                        let words = if whole { "Less" } else { "More" };
                        let font = theme::medium(11.5);
                        let width = widgets::text_width(ui, words, font.clone());
                        let (row, more) =
                            ui.allocate_exact_size(vec2(width + 16.0, 18.0), Sense::click());
                        let ink = if more.hovered() {
                            theme::TEXT
                        } else {
                            theme::TEXT_DIM
                        };
                        ui.painter()
                            .text(row.left_center(), Align2::LEFT_CENTER, words, font, ink);
                        icons::paint(
                            ui.painter(),
                            Rect::from_center_size(
                                row.right_center() - vec2(5.0, 0.0),
                                vec2(10.0, 10.0),
                            ),
                            if whole {
                                Icon::ChevronUp
                            } else {
                                Icon::ChevronDown
                            },
                            ink,
                        );
                        let tip = if whole {
                            "Show only what it means."
                        } else {
                            "What to try, and the compiler's own words."
                        };
                        if more
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(tip)
                            .clicked()
                        {
                            turn = Some(!whole);
                        }
                    }
                });
            });
            ui.add_space(2.0);
            // A change that mends the error is offered with one press, and it is seen
            // before it is made: each line as it is now and as it will be. Where the sketch
            // was edited since and the place is gone, there is nothing to offer.
            let proposed = trouble
                .diagnostic
                .as_ref()
                .and_then(|error| error.fix.as_ref())
                .map(|fix| (fix, fix.lines(&self.buffer.text)))
                .filter(|(_, lines)| !lines.is_empty());
            let proposed_there = proposed.is_some();
            let mut offer_the_fix = |ui: &mut Ui| {
                let Some((fix, lines)) = &proposed else {
                    return;
                };
                let only_goes = lines.iter().all(|line| line.does == Does::Goes);
                ui.add_space(7.0);
                egui::Frame::new()
                    .fill(theme::with_alpha(theme::GREEN, 0.09))
                    .stroke(Stroke::new(1.0, theme::with_alpha(theme::GREEN, 0.4)))
                    .corner_radius(theme::radius(9))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (dot, _) = ui.allocate_exact_size(vec2(15.0, 17.0), Sense::hover());
                            icons::paint(ui.painter(), Rect::from_center_size(dot.center(), vec2(13.0, 13.0)), Icon::Spark, theme::GREEN);
                            let who = who_proposes(fix);
                            let title = if only_goes {
                                format!("{who} to take this out")
                            } else {
                                who.to_string()
                            };
                            widgets::words(ui, &title, theme::heading(12.5), theme::GREEN);
                        });
                        ui.add_space(3.0);
                        widgets::changed_lines(ui, lines);
                        ui.add_space(4.0);
                        widgets::words(ui, &what_is_said_of(fix), theme::body(12.0), theme::TEXT_DIM);
                        ui.add_space(5.0);
                        let press = if only_goes { "Take it out" } else { "Put it in" };
                        let button = widgets::button(ui, Some(Icon::Tick), press, Look::Primary, true)
                            .on_hover_text("Writes this into the sketch. Ctrl+Z takes it back. Then verify again.");
                        if button.clicked() {
                            mend = true;
                        }
                    });
            };
            match &trouble.help {
                Some(help) => {
                    widgets::words(ui, help.title, theme::heading(13.5), theme::TEXT);
                    // The change comes before what the error means: it is short, and most
                    // often it is the whole answer.
                    offer_the_fix(ui);
                    ui.add_space(if proposed_there { 6.0 } else { 2.0 });
                    // What it means, or the sentence about this one failure.
                    let (_, under) = trouble.words(after_upload);
                    widgets::words(ui, under, theme::body(12.5), theme::TEXT);
                    if whole && !help.try_this.is_empty() {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("Try this")
                                .font(theme::medium(11.0))
                                .color(theme::TEXT_FAINT),
                        );
                        for way in help.try_this {
                            ui.horizontal_top(|ui| {
                                let (dot, _) =
                                    ui.allocate_exact_size(vec2(10.0, 17.0), Sense::hover());
                                ui.painter()
                                    .circle_filled(dot.center(), 2.0, theme::TEXT_DIM);
                                widgets::words(ui, way, theme::body(12.5), theme::TEXT);
                            });
                        }
                    }
                    if let Some(id) = help.lesson.filter(|_| whole) {
                        if let Some(lesson) = lessons::find(id)
                            .filter(|lesson| current_lesson.as_deref() != Some(lesson.id.as_str()))
                        {
                            ui.add_space(6.0);
                            // The title of a lesson is as long as it is: it wraps.
                            if widgets::button_that_wraps(
                                ui,
                                Some(Icon::Lessons),
                                &format!("Lesson: {}", lesson.title),
                            )
                            .clicked()
                            {
                                open = Some(lesson.id.clone());
                            }
                        }
                    }
                }
                None => {
                    let (_, words) = trouble.words(after_upload);
                    widgets::words(ui, words, theme::body(12.5), theme::TEXT);
                    // Round 22: a number without plain words has those of the makers of Rust.
                    let number = trouble.diagnostic.as_ref().and_then(|error| error.code.as_deref());
                    if let Some(makers) = number.and_then(liyab_core::explain::of_the_makers) {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("The makers of Rust say").font(theme::medium(11.0)).color(theme::TEXT_FAINT));
                        widgets::words(ui, &makers.says, theme::body(12.5), theme::TEXT);
                    }
                    offer_the_fix(ui);
                }
            }
            if let Some(line) = before {
                ui.add_space(6.0);
                if widgets::button(ui, None, &format!("Go to line {line}"), Look::Quiet, true).clicked() {
                    go_to = Some(line);
                }
            }
            if let Some(error) = trouble.diagnostic.as_ref().filter(|_| whole) {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(if error.is_a_tip() { "On the board" } else { "The compiler says" })
                        .font(theme::medium(11.0))
                        .color(theme::TEXT_FAINT),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&error.message)
                            .font(theme::mono(11.5))
                            .color(theme::TEXT_DIM),
                    )
                    .wrap(),
                );
                if !error.label.is_empty() {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!("here: {}", error.label))
                                .font(theme::mono(11.5))
                                .color(tint),
                        )
                        .wrap(),
                    );
                }
                for hint in &error.help {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(hint)
                                .font(theme::mono(11.0))
                                .color(theme::TEXT_DIM),
                        )
                        .wrap(),
                    );
                }
                if error.in_sketch && error.line > 0 {
                    ui.add_space(6.0);
                    if widgets::button(
                        ui,
                        None,
                        &format!("Go to line {}", error.line),
                        Look::Quiet,
                        true,
                    )
                    .clicked()
                    {
                        go_to = Some(error.line);
                    }
                }
            }
        });
        ui.add_space(8.0);
        match turn {
            Some(true) => self.workspace.trouble_whole = Some(key),
            Some(false) => self.workspace.trouble_whole = None,
            None => {}
        }
        if let Some(line) = go_to {
            self.jump_to = Some(line);
        }
        if close {
            self.trouble = None;
        }
        if mend {
            self.put_the_fix_in();
        }
        if let Some(id) = open {
            self.open_lesson(&id);
        }
    }

    /// Makes the change that mends the error, which Lia or the compiler proposes.
    pub(crate) fn put_the_fix_in(&mut self) {
        let Some(fix) = self
            .trouble
            .as_ref()
            .and_then(|trouble| trouble.diagnostic.as_ref())
            .and_then(|error| error.fix.clone())
        else {
            self.note("There is no change to put in for this error.");
            return;
        };
        match fix.applied(&self.buffer.text) {
            Some((text, cursor)) => {
                let done = fix.done_in_words(&self.buffer.text);
                let say = format!("{done} Press Verify to see whether it builds now.");
                self.edits.push(crate::ui_find::Edit::Put { text, select: (cursor, cursor), say });
                // The mark of the error that was mended goes with it: the line is no
                // longer wrong in that way. Whether the sketch builds now, Verify says.
                if let Some(mended) = self.trouble.as_ref().and_then(|trouble| trouble.diagnostic.clone()) {
                    self.problems
                        .retain(|problem| !(problem.line == mended.line && problem.message == mended.message));
                }
                self.trouble = None;
                let now = self.now();
                self.studio.fidget(liyab_mascot::Pose::Thumb, now, 1.8);
            }
            None => self.note("The sketch was changed since the error was found, so the place is no longer there. Verify again."),
        }
    }

    /// The lesson to take next, with one button to start it.
    fn next_card(&mut self, ui: &mut Ui) {
        let Some(lesson) = self.next_lesson() else {
            let (written, _) = lessons::count();
            widgets::card(ui, Some(theme::GREEN), |ui| {
                widgets::words(
                    ui,
                    &format!("All {written} interactive lessons complete!"),
                    theme::heading(13.5),
                    theme::TEXT,
                );
            });
            return;
        };
        let fits = lesson.fits(self.board.family);
        let enabled = fits && !self.building();
        let compact = ui.ctx().screen_rect().height() < 620.;
        let (bar, hit) = ui.allocate_exact_size(
            vec2(ui.available_width(), if compact { 58. } else { 92. }),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let draw = ui.painter();
        let hot = enabled && hit.hovered();
        let hover = if self.settings.reduced_motion { f32::from(u8::from(hot)) }
            else { ui.ctx().animate_bool_with_time(hit.id, hot, 0.14) };
        let scale = if compact { 0.8 } else { 1.0 };
        let tint = if enabled { theme::EMBER } else { theme::TEXT_FAINT };
        draw.rect_filled(bar, 12, theme::mix(theme::PANEL_RAISED, tint, 0.045 + hover * 0.07));
        draw.rect_stroke(bar, 12, Stroke::new(1.0, theme::with_alpha(tint, 0.18 + hover * 0.28)),
            egui::StrokeKind::Inside);
        let origin = bar.min + vec2(13.0, if compact { 16.0 } else { 19.0 });
        let title = if self.settings.done.is_empty() { "Start learning" } else { "Next lesson" };
        let small = theme::medium(11.5);
        let bright = theme::mix(tint, theme::TEXT, 0.30);
        icons::paint(draw, Rect::from_center_size(origin + vec2(7., 0.), vec2(14., 14.)),
            Icon::Lessons, bright);
        draw.text(origin + vec2(20., 0.), Align2::LEFT_CENTER, title, small.clone(), bright);
        let room = bar.width() - 75.;
        widgets::paint_line(ui, origin + vec2(0., if compact { 20. } else { 23. }),
            &lesson.title, theme::heading(14.), theme::TEXT, room);
        let duration = format!("{} min", lesson.minutes);
        if compact {
            draw.text(bar.right_top() + vec2(-60., 16.), Align2::RIGHT_CENTER, &duration,
                small, theme::TEXT_DIM);
        } else {
            let mut x = origin.x;
            let steps = format!("{} steps", lesson.steps.len());
            let mut details = vec![(Icon::Clock, duration.as_str()), (Icon::Tasks, steps.as_str())];
            if bar.width() >= 275. && crate::voice::seconds(&format!("{}/0", lesson.id)).is_some() {
                details.push((Icon::Voice, "Voice"));
            }
            for (icon, label) in details {
                let center = pos2(x + 6., origin.y + 49.);
                icons::paint(draw, Rect::from_center_size(center, vec2(12., 12.)), icon, theme::TEXT_DIM);
                draw.text(center + vec2(10., 0.), Align2::LEFT_CENTER, label, small.clone(), theme::TEXT_DIM);
                x += 28. + widgets::text_width(ui, label, small.clone());
            }
        }
        let play = bar.right_center() - vec2(31., 0.);
        let r = scale * (17.0 + 1.6 * hover);
        draw.circle_stroke(play, r + 4., Stroke::new(1., theme::with_alpha(tint, 0.25)));
        draw.circle_filled(play, r, if enabled { tint } else { theme::PANEL_HOVER });
        icons::paint(draw, Rect::from_center_size(play + vec2(1., 0.), vec2(17., 17.) * scale),
            Icon::Play, theme::CANVAS);
        if enabled
            && hit
                .on_hover_text(format!("Start lesson: {}", lesson.title))
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
        {
            self.open_lesson(&lesson.id);
        }
        if !fits {
            widgets::words(
                ui,
                "Choose a compatible board to start this lesson.",
                theme::body(12.0),
                theme::AMBER,
            );
        }
    }

    /// A digital trace, indexed by simulated operation (not wall-clock time).
    /// Blank samples are unknown -- never invent a voltage for an unbound pin.
    fn trace_card(&mut self, ui: &mut Ui) {
        let dbg = &self.studio.debug;
        let frames = &dbg.trace.frames;
        let Some(current) = frames.get(dbg.index) else {
            return;
        };
        let mut seek = None;
        ui.horizontal(|ui| {
            widgets::words(ui, "Execution", theme::heading(14.0), theme::TEXT);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::tag(ui, "Simulation", theme::BLUE);
            });
        });
        ui.add_space(3.0);
        if let Some(led) = self
            .board
            .led
            .as_ref()
            .filter(|_| frames.iter().any(|f| f.led.is_some()))
        {
            let (area, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 124.0), Sense::hover());
            let draw = ui.painter();
            draw.rect_filled(area, 11, theme::CANVAS);
            let label = match current.led {
                Some(true) => "LED on",
                Some(false) => "LED off",
                None => "Not set",
            };
            let lamp = area.min + vec2(20.0, 21.0);
            let lit = current.led == Some(true);
            if lit {
                draw.circle_filled(lamp, 12.0, theme::with_alpha(theme::AMBER, 0.13));
            }
            draw.circle_filled(
                lamp,
                6.0,
                if lit {
                    theme::AMBER
                } else {
                    theme::PANEL_HOVER
                },
            );
            draw.circle_stroke(
                lamp,
                6.0,
                Stroke::new(
                    1.0,
                    if lit {
                        Color32::WHITE
                    } else {
                        theme::TEXT_FAINT
                    },
                ),
            );
            draw.text(
                lamp + vec2(14.0, 0.0),
                Align2::LEFT_CENTER,
                label,
                theme::heading(12.5),
                theme::TEXT,
            );
            let pin = match current.led {
                // A colored light is told its color in data, so its pin has no level to name.
                Some(on) if led.pixel => {
                    format!("{} {}", led.pin, if on { "lit" } else { "dark" })
                }
                Some(on) if on == led.lit_when_low => format!("{} LOW", led.pin),
                Some(_) => format!("{} HIGH", led.pin),
                None => led.pin.to_owned(),
            };
            draw.text(
                area.right_top() + vec2(-13.0, 21.0),
                Align2::RIGHT_CENTER,
                pin,
                theme::mono(11.5),
                theme::TEXT_DIM,
            );
            let grid = Rect::from_min_max(area.min + vec2(34.0, 42.0), area.max - vec2(14.0, 32.0));
            let count = frames.len().min(24);
            let start = dbg.index.saturating_sub(10).min(frames.len() - count);
            let span = grid.width() / count as f32;
            for high in [true, false] {
                let y = if high {
                    grid.top() + 5.0
                } else {
                    grid.bottom() - 5.0
                };
                draw.line_segment(
                    [pos2(grid.left(), y), pos2(grid.right(), y)],
                    Stroke::new(1.0, theme::BORDER),
                );
                draw.text(
                    pos2(grid.left() - 13.0, y),
                    Align2::CENTER_CENTER,
                    if high { "H" } else { "L" },
                    theme::mono(10.0),
                    theme::TEXT_FAINT,
                );
            }
            let mut last = None;
            for (slot, frame) in frames.iter().skip(start).take(count).enumerate() {
                let i = start + slot;
                let x = grid.left() + slot as f32 * span;
                let column = Rect::from_min_size(pos2(x, grid.top()), vec2(span, grid.height()));
                let hit = ui.interact(column, ui.id().with(("wave", i)), Sense::click());
                if hit.hovered() || i == dbg.index {
                    draw.rect_filled(column, 3, theme::with_alpha(theme::BLUE, 0.18));
                }
                let y = frame.led.map(|on| {
                    if on == led.lit_when_low {
                        grid.bottom() - 5.0
                    } else {
                        grid.top() + 5.0
                    }
                });
                if let Some(y) = y {
                    let stroke = Stroke::new(
                        2.0,
                        if i <= dbg.index {
                            theme::GREEN
                        } else {
                            theme::mix(theme::CANVAS, theme::GREEN, 0.48)
                        },
                    );
                    if let Some(prev) = last {
                        draw.line_segment([pos2(x, prev), pos2(x, y)], stroke);
                    }
                    draw.line_segment([pos2(x, y), pos2(x + span, y)], stroke);
                    if i == dbg.index {
                        draw.circle_filled(pos2(x + span * 0.5, y), 4.0, theme::TEXT);
                    }
                }
                last = y;
                let tip = format!(
                    "Step {} · line {} · {} ms\n{}",
                    i + 1,
                    frame.line,
                    frame.ms,
                    frame.effect
                );
                if hit
                    .on_hover_text(tip)
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    seek = Some(i);
                }
            }
            draw.text(
                area.left_bottom() + vec2(14.0, -15.0),
                Align2::LEFT_CENTER,
                "Steps",
                theme::medium(11.5),
                theme::TEXT_DIM,
            );
            draw.text(
                area.right_bottom() - vec2(14.0, 15.0),
                Align2::RIGHT_CENTER,
                format!("{} ms", current.ms),
                theme::mono_medium(11.0),
                theme::TEXT_DIM,
            );
            let note = if led.pixel {
                "This light takes its color as data, not as a level."
            } else if led.lit_when_low {
                "LOW turns this LED on."
            } else {
                "HIGH turns this LED on."
            };
            widgets::words(ui, note, theme::medium(12.5), theme::TEXT);
            widgets::words(
                ui,
                "Click the trace to jump to a step.",
                theme::body(12.0),
                theme::TEXT_DIM,
            );
        } else {
            widgets::words(ui, &current.effect, theme::heading(13.0), theme::TEXT);
            widgets::words(
                ui,
                "Click a line number in the timeline to revisit a step.",
                theme::body(12.0),
                theme::TEXT_DIM,
            );
        }
        if let Some(index) = seek {
            self.debug_seek(index);
        }
        ui.add_space(7.0);
        match widgets::action_row(
            ui,
            &[(Icon::Chat, "Explain step"), (Icon::Boards, "Pin map")],
            true,
        ) {
            Some(0) => {
                self.studio.debug.playing = false;
                self.ask_lia("Explain this step");
            }
            Some(1) => self.side = Side::Board,
            _ => {}
        }
    }

    fn board_view(&mut self, ui: &mut Ui) {
        let board = self.board;
        widgets::words(ui, board.name, theme::heading(15.0), theme::TEXT);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(board.chip)
                    .font(theme::body(12.0))
                    .color(theme::TEXT_DIM),
            );
            widgets::tag(ui, board.standing.word(), standing_colour(board.standing));
            // A kind of board that a real one has run a program on says so.
            if board.has_run() {
                widgets::tag(ui, "Ran on a real board", theme::EMBER);
            }
        });
        ui.add_space(4.0);
        widgets::words(ui, board.about, theme::body(12.5), theme::TEXT);
        ui.add_space(2.0);
        widgets::words(
            ui,
            &board.standing_sentence(),
            theme::body(12.0),
            theme::TEXT_DIM,
        );
        if !board.lacks.is_empty() {
            widgets::words(ui, board.lacks, theme::body(12.0), theme::AMBER);
        }
        ui.add_space(8.0);

        // What can harm the board comes before the picture of where to put a wire.
        if !board.cautions.is_empty() {
            ui.label(
                egui::RichText::new("Before you wire it")
                    .font(theme::medium(11.0))
                    .color(theme::AMBER),
            );
            for caution in board.cautions {
                ui.horizontal_top(|ui| {
                    let (dot, _) = ui.allocate_exact_size(vec2(10.0, 17.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 2.0, theme::AMBER);
                    widgets::words(ui, caution, theme::body(12.5), theme::TEXT);
                });
            }
            ui.add_space(8.0);
        }

        if board.has_pin_map() {
            ui.label(
                egui::RichText::new("Its pins, seen from above with the USB socket up")
                    .font(theme::medium(11.0))
                    .color(theme::TEXT_FAINT),
            );
            ui.add_space(4.0);
            // What was asked last about a pin is still lit here.
            let lit = self.studio.reply.as_ref().map(|reply| reply.pins.clone()).unwrap_or_default();
            self.pin_map(ui, &lit);
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (kind, word) in [
                    (PinKind::Io, "free to use"),
                    (PinKind::Careful, "read its note first"),
                    (PinKind::Taken, "taken"),
                    (PinKind::Power, "power"),
                    (PinKind::Ground, "ground"),
                ] {
                    let (dot, _) = ui.allocate_exact_size(vec2(10.0, 14.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 3.5, pin_colour(kind));
                    ui.label(
                        egui::RichText::new(word)
                            .font(theme::body(11.0))
                            .color(theme::TEXT_DIM),
                    );
                    ui.add_space(6.0);
                }
            });
            widgets::words(
                ui,
                "Point at a pin to read about it.",
                theme::body(11.0),
                theme::TEXT_FAINT,
            );
            ui.add_space(8.0);
        } else if board.can_build() {
            widgets::words(
                ui,
                "No pin map is drawn for this board. One is drawn only where two sources agree on every pin: a wrong pin on the screen is worse than none.",
                theme::body(12.0),
                theme::TEXT_FAINT,
            );
            ui.add_space(8.0);
        }

        // What is known of the board, and nothing that is not: a row is left out
        // sooner than filled with a guess.
        let mut facts: Vec<(&str, String)> = Vec::new();
        if let Some(led) = board.led {
            let place = if led.on_board {
                "on the board"
            } else {
                "which you wire yourself"
            };
            let lit = if led.pixel {
                "a colored light that is told its color in data"
            } else if led.lit_when_low {
                "lit when the pin is low"
            } else {
                "lit when the pin is high"
            };
            facts.push(("Light", format!("{}, {place}, {lit}", led.pin)));
        }
        if let Some(button) = board.button {
            facts.push(("Button", button.to_string()));
        }
        if board.upload != Upload::None {
            facts.push(("Program goes in by", upload_words(board.upload).to_string()));
        }
        if board.flash_bytes > 0 {
            facts.push(("Flash", crate::app::megabytes(board.flash_bytes as u64)));
        }
        if !board.target.is_empty() {
            facts.push((
                "Compiled for",
                format!("{} ({})", board.target, board.channel),
            ));
        }
        if !facts.is_empty() {
            widgets::card(ui, None, |ui| {
                for (name, value) in &facts {
                    ui.label(
                        egui::RichText::new(*name)
                            .font(theme::medium(11.0))
                            .color(theme::TEXT_FAINT),
                    );
                    widgets::words(ui, value, theme::body(12.5), theme::TEXT);
                    ui.add_space(3.0);
                }
            });
        }
    }

    /// The board from above: its two rows of pins, each named and colored by what it is. The pins in
    /// `lit` are the ones an answer is about: each has a ring that breathes while Lia speaks, and the
    /// others stand back.
    fn pin_map(&self, ui: &mut Ui, lit: &[&str]) {
        let board = self.board;
        let breathes = !lit.is_empty() && !self.settings.reduced_motion && self.studio.drawn_back(self.now());
        let breath = if breathes { (self.now() * 3.6).sin() as f32 * 0.5 + 0.5 } else { 0.6 };
        if breathes {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }
        let rows = board.left.len().max(board.right.len());
        let pitch = 17.0;
        let top_room = 34.0;
        let height = top_room + rows as f32 * pitch + 10.0;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let body = Rect::from_center_size(rect.center(), vec2(92.0, height));
        let painter = ui.painter().clone();
        painter.rect_filled(body, theme::radius(8), Color32::from_rgb(20, 44, 34));
        painter.rect_stroke(
            body,
            theme::radius(8),
            Stroke::new(1.0, Color32::from_rgb(40, 82, 62)),
            egui::StrokeKind::Inside,
        );
        let socket =
            Rect::from_center_size(pos2(body.center().x, body.top() + 9.0), vec2(30.0, 18.0));
        painter.rect_filled(socket, theme::radius(3), Color32::from_rgb(150, 152, 160));
        painter.text(
            pos2(body.center().x, body.top() + 26.0),
            Align2::CENTER_CENTER,
            "USB",
            theme::medium(9.0),
            Color32::from_rgb(120, 170, 146),
        );
        let chip = Rect::from_center_size(
            pos2(body.center().x, body.center().y + 12.0),
            vec2(42.0, 42.0),
        );
        painter.rect_filled(chip, theme::radius(4), Color32::from_rgb(24, 24, 28));
        painter.text(
            chip.center(),
            Align2::CENTER_CENTER,
            board.chip.replace("ESP32-", ""),
            theme::mono_medium(10.0),
            theme::TEXT_DIM,
        );

        let light = board.led.map(|led| led.pin);
        let draw = |pins: &[Pin], on_left: bool| {
            for (index, pin) in pins.iter().enumerate() {
                let y = body.top() + top_room + index as f32 * pitch + pitch / 2.0;
                let colour = pin_colour(pin.kind);
                let x = if on_left {
                    body.left() + 8.0
                } else {
                    body.right() - 8.0
                };
                if pin.kind == PinKind::NotConnected {
                    painter.circle_stroke(pos2(x, y), 3.0, Stroke::new(1.0, colour));
                } else {
                    painter.circle_filled(pos2(x, y), 3.5, colour);
                }
                let is_lit = lit.contains(&pin.name);
                if is_lit {
                    painter.circle_filled(pos2(x, y), 6.0 + 2.0 * breath, theme::EMBER.gamma_multiply(0.22 + 0.16 * breath));
                    painter.circle_stroke(pos2(x, y), 6.0 + 1.5 * breath, Stroke::new(1.6, theme::EMBER));
                    painter.circle_filled(pos2(x, y), 3.5, colour);
                }
                let role = if light == Some(pin.name) {
                    "light"
                } else if board.button == Some(pin.name) {
                    "button"
                } else {
                    ""
                };
                let ink = match pin.kind {
                    _ if is_lit => theme::EMBER,
                    _ if !lit.is_empty() => theme::TEXT_FAINT,
                    PinKind::Io | PinKind::Careful | PinKind::InputOnly => theme::TEXT,
                    _ => theme::TEXT_DIM,
                };
                let name = pin.name.trim_start_matches("GPIO");
                let name = if name.len() < pin.name.len() {
                    format!("IO{name}")
                } else {
                    name.to_string()
                };
                let (anchor, text_x, role_x) = if on_left {
                    (Align2::RIGHT_CENTER, body.left() - 8.0, body.left() - 46.0)
                } else {
                    (Align2::LEFT_CENTER, body.right() + 8.0, body.right() + 46.0)
                };
                painter.text(pos2(text_x, y), anchor, &name, theme::mono(11.0), ink);
                if !role.is_empty() {
                    painter.text(
                        pos2(role_x, y),
                        anchor,
                        role,
                        theme::medium(10.0),
                        theme::EMBER,
                    );
                }
                let hit = if on_left {
                    Rect::from_min_max(
                        pos2(rect.left(), y - pitch / 2.0),
                        pos2(body.left() + 16.0, y + pitch / 2.0),
                    )
                } else {
                    Rect::from_min_max(
                        pos2(body.right() - 16.0, y - pitch / 2.0),
                        pos2(rect.right(), y + pitch / 2.0),
                    )
                };
                let about = if pin.note.is_empty() {
                    pin_words(pin.kind).to_string()
                } else {
                    format!("{}\n{}", pin_words(pin.kind), pin.note)
                };
                ui.interact(hit, egui::Id::new(("pin", on_left, index)), Sense::hover())
                    .on_hover_text(format!("{}\n{about}", pin.name));
            }
        };
        draw(board.left, true);
        draw(board.right, false);
    }
}

/// The page that reports an answer: a new issue on GitHub, its title and text filled in.
fn report_url(question: &str, board: &str, reply: &liyab_core::tutor::Answer) -> String {
    let short: String = question.chars().take(80).collect();
    let title = format!("Lia's answer to: {short}");
    let mut answer = format!("{}\n\n{}", reply.title, reply.text);
    if !reply.also.is_empty() {
        answer.push_str("\n\n");
        answer.push_str(&reply.also);
    }
    if let Some((title, words)) = &reply.noted {
        answer.push_str(&format!("\n\nIn my notebook: {title}: {words}"));
    }
    for row in &reply.rows {
        answer.push_str(&format!("\n{}: {}", row.name, row.value));
    }
    let answer: String = answer.chars().take(1500).collect();
    let body = format!(
        "Question: {question}\n\nBoard: {board}\n\nLia answered:\n\n{answer}\n\nWhat is wrong with it:\n\n\n(Liyab IDE {})",
        env!("CARGO_PKG_VERSION")
    );
    format!(
        "https://github.com/JanClyde05/Liyab/issues/new?title={}&body={}",
        percent(&title),
        percent(&body)
    )
}

/// Text as a URL carries it: letters, digits and `-_.~` as they are, every other byte as %XX.
fn percent(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Prefer complete thoughts to a fixed character cut. Each slice borrows from
/// the original UTF-8 text so there is no second copy to keep in sync.
///
/// What takes no more height whole than a page with its arrows is shown whole: a fourth row is as high as the foot. And where
/// no sentence ends in reach, a comma is a better place to stop than the middle of a thought: "so that it does not flicker
/// when the number stands right at" was a page of its own until 28 December 2026.
fn caption_pages(mut text: &str) -> Vec<&str> {
    const WHOLE: usize = 180;
    const PAGE: usize = 148;
    let mut pieces = Vec::new();
    text = text.trim();
    if text.chars().count() <= WHOLE {
        return if text.is_empty() { pieces } else { vec![text] };
    }
    while text.chars().count() > PAGE {
        let end = text.char_indices().nth(137).map_or(text.len(), |p| p.0);
        let head = &text[..end];
        let last_of = |marks: &[char]| {
            head.match_indices(marks).filter(|(i, _)| *i > 45 && text[*i + 1..].starts_with(' ')).last().map(|(i, _)| i + 1)
        };
        let stop = last_of(&['.', '!', '?', ';', ':']).or_else(|| last_of(&[',']));
        let mut cut = stop.or_else(|| head.rfind(' ')).unwrap_or(end);
        if cut == 0 {
            cut = end;
        }
        pieces.push(text[..cut].trim());
        text = text[cut..].trim_start();
    }
    if !text.is_empty() {
        pieces.push(text);
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_report_carries_the_question_in_a_url_that_sends_nothing_by_itself() {
        assert_eq!(percent("a b&c=d/é"), "a%20b%26c%3Dd%2F%C3%A9");
        let mut reply = liyab_core::tutor::Answer::default();
        reply.title = "Blink the light".to_string();
        reply.text = "Toggle the light of the board, then wait.".to_string();
        let url = report_url("how do i blink the led?", "Waveshare RP2040-Zero", &reply);
        assert!(url.starts_with("https://github.com/JanClyde05/Liyab/issues/new?title=Lia%27s%20answer%20to%3A%20how%20do%20i%20blink"));
        assert!(url.contains("Board%3A%20Waveshare%20RP2040-Zero"));
        assert!(!url.contains(' ') && !url.contains('\n'));
    }

    #[test]
    fn a_row_shows_how_its_note_begins() {
        assert_eq!(how_it_begins("A relay is a switch worked by a small coil. It clicks."), "A relay is a switch worked by a small coil.");
        assert_eq!(how_it_begins("It runs on 3.3 volts and no more than that. Not on 5."), "It runs on 3.3 volts and no more than that.");
        assert_eq!(how_it_begins("Yes. It can, with a resistor before it. Do."), "Yes. It can, with a resistor before it.");
        assert_eq!(how_it_begins("no end"), "no end");
        // What a note says begins with a sentence that is short enough to be seen, or is cut by the row.
        let long = answers::all().iter().filter(|note| how_it_begins(&note.say).chars().count() > 200).count();
        assert!(long * 10 < answers::all().len(), "{long} notes begin with a very long sentence");
    }

    #[test]
    fn captions_keep_every_word_in_order() {
        for lesson in lessons::all() {
            for step in &lesson.steps {
                let pieces = caption_pages(&step.say);
                assert_eq!(pieces.join(" "), step.say);
                assert!(pieces.iter().all(|c| c.chars().count() <= if pieces.len() == 1 { 180 } else { 148 }));
            }
        }
    }
}
