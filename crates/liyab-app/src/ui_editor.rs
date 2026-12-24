//! The editor in the middle, and under it what the compiler and the board say.
//!
//! The editor shows where things are instead of telling: the lines a lesson is about stay
//! bright while the rest dims, and an error is a red line under the very word, with its
//! line tinted, before a single message has been read.

use crate::app::{kilobytes, megabytes, App, Last, Tab, Tone};
use crate::icons::{self, Icon};
use crate::theme;
use crate::ui_frame::tone_colour;
use crate::widgets::{self, Look};
use egui::text::{CCursor, CCursorRange};
use egui::{pos2, vec2, Align, Align2, Color32, CursorIcon, Pos2, Rect, Sense, Shape, Stroke, Ui};
use liyab_core::boards::Standing;
use liyab_core::edit;
use liyab_core::explain;
use liyab_core::runner::{Diagnostic, Level};

/// How wide the strip with the line numbers is.
const GUTTER: f32 = 48.0;
const CODE_SIZE: f32 = 13.0;
/// Fitting the text to the width never counts on fewer letters to a line than this, so
/// that a program of short lines is not made enormous.
const FIT_AT_LEAST: usize = 48;

/// The byte in a text where a character begins, counted in characters.
pub fn byte_of(text: &str, character: usize) -> usize {
    text.char_indices()
        .nth(character)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

/// The character at which a line begins, the line counted from one.
pub fn start_of_line(text: &str, line: usize) -> usize {
    text.split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(|line| line.chars().count())
        .sum()
}

/// What to put after a new line so that it starts under the line before it: the same
/// spaces, and four more after a line that opens a block.
pub fn indent_after(text: &str, cursor: usize) -> String {
    let before: String = text.chars().take(cursor).collect();
    let Some(without_break) = before.strip_suffix('\n') else {
        return String::new();
    };
    let last = without_break.rsplit('\n').next().unwrap_or("");
    let mut indent: String = last.chars().take_while(|letter| *letter == ' ').collect();
    if last.trim_end().ends_with(['{', '(', '[']) {
        indent.push_str("    ");
    }
    indent
}

/// A wavy line under a span, as a spelling checker draws one.
fn squiggle(from: Pos2, to: Pos2, color: Color32) -> Shape {
    let mut points = Vec::new();
    let mut x = from.x;
    let mut up = true;
    while x <= to.x.max(from.x + 6.0) {
        points.push(pos2(x, from.y + if up { -1.5 } else { 1.5 }));
        x += 3.0;
        up = !up;
    }
    Shape::line(points, Stroke::new(1.3, color))
}

impl App {
    /// The first and last line the step of the open lesson is about, if it is about
    /// lines and the lesson's own program is still in the editor.
    fn lit_lines(&self) -> Option<(usize, usize)> {
        if self.debug_visible() {
            return self.studio.debug.line().map(|n| (n, n));
        }
        self.step_in_its_program()?.focus.map(|[first, last]| (first, last))
    }

    /// The step of the open lesson, while the lesson's own program is the one in the
    /// editor: what the step lights and marks is lines and words of that program.
    pub(crate) fn step_in_its_program(&self) -> Option<&'static liyab_core::lessons::Step> {
        let run = self.lesson.as_ref()?;
        let its_program = matches!(&self.buffer.origin, crate::app::Origin::Lesson { lesson, program } if *lesson == run.lesson.id && run.lesson.program_at(run.step) == Some(program.as_str()));
        its_program.then(|| run.current())
    }

    /// The words of the lit lines that the step is about, each from a byte of the program
    /// to a byte. None while the simulator has the editor: there the line that is lit is
    /// the one that runs.
    pub(crate) fn lit_marks(&self) -> Vec<(usize, usize)> {
        if self.debug_visible() {
            return Vec::new();
        }
        self.step_in_its_program()
            .map(|step| step.marks(&self.buffer.text))
            .unwrap_or_default()
    }

    /// What is shown where the editor would be when there is no program to show: the
    /// board is one Liyab has no examples for, because it cannot build for it.
    fn nothing_to_edit(&mut self, ui: &mut Ui) {
        let area = ui.available_rect_before_wrap();
        self.places.insert("editor", area);
        let board = self.board;
        let width = (area.width() - 80.0).clamp(200.0, 470.0);
        let place = Rect::from_center_size(area.center() - vec2(0.0, 16.0), vec2(width, 180.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(place)
                .layout(egui::Layout::top_down(Align::Center)),
        );
        let (icon, _) = child.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
        icons::paint(
            child.painter(),
            icon.shrink(4.0),
            Icon::Boards,
            theme::TEXT_FAINT,
        );
        child.add_space(8.0);
        // "Yet" is said only of what will come: a chip Rust cannot program gets no "yet".
        let (title, why) = match board.standing {
            Standing::NoRust => (
                format!("Rust cannot program the {}", board.name),
                "So there is nothing to write for it here. The Board tab on the right says why, and which chip to take instead.",
            ),
            _ => (
                format!("No program for the {} yet", board.name),
                "Liyab cannot build for this board yet, so it has no examples or lessons for it. The Board tab on the right says what it still needs. The boards marked Builds can be programmed today.",
            ),
        };
        widgets::words(&mut child, &title, theme::heading(15.0), theme::TEXT);
        child.add_space(4.0);
        widgets::words(&mut child, why, theme::body(12.5), theme::TEXT_DIM);
    }

    pub fn editor(&mut self, ui: &mut Ui) {
        if self.buffer.is_nothing() {
            self.nothing_to_edit(ui);
            return;
        }
        // A line of the sketch is to be shown: an error, a step of a lesson, a definition.
        if self.data.open.is_some() && (self.jump_to.is_some() || self.reveal.is_some() || self.debug_visible()) {
            self.data_close();
        }
        self.editor_header(ui);
        self.data_tabs(ui);
        if self.data.open.is_some() {
            self.data_editor(ui);
            return;
        }
        // What a menu asked to have done to the text is done before the text is shown.
        self.apply_edits(ui.ctx());
        if self.find.open || !self.find.query.is_empty() {
            self.find_refresh();
        }
        let area = ui.available_rect_before_wrap();
        self.places.insert("editor", area);
        // The size of its text. Ctrl and the wheel over the editor changes it, as in the
        // editors students come from, a tenth to a notch.
        if ui.rect_contains_pointer(area) {
            let notches: f32 = ui.input(|input| {
                input
                    .events
                    .iter()
                    .map(|event| match event {
                        egui::Event::MouseWheel {
                            unit,
                            delta,
                            modifiers,
                        } if modifiers.command || modifiers.ctrl => match unit {
                            egui::MouseWheelUnit::Point => delta.y / 50.0,
                            _ => delta.y,
                        },
                        _ => 0.0,
                    })
                    .sum()
            });
            if notches != 0.0 {
                self.zoom_by(notches.clamp(-3.0, 3.0) * 0.1);
            }
        }
        if std::mem::take(&mut self.workspace.fit_zoom) {
            // The size at which the longest line just fits. The text and the line
            // numbers both grow with it, so what there is of width is shared out.
            let longest = self
                .buffer
                .text
                .lines()
                .map(|line| line.chars().count())
                .max()
                .unwrap_or(0)
                .max(FIT_AT_LEAST);
            let letter = ui.fonts(|fonts| fonts.glyph_width(&theme::mono(CODE_SIZE), 'm'));
            let fit = (area.width() - 28.0) / (longest as f32 * letter + GUTTER);
            self.zoom_to((fit * 20.0).floor() / 20.0);
        }
        let zoom = self.settings.zoom;
        let font = theme::mono((CODE_SIZE * zoom * 2.0).round() / 2.0);
        let gutter = (GUTTER * zoom.clamp(0.85, 2.2)).round();
        let number_font = theme::mono((11.0 * zoom).clamp(9.0, 26.0));
        let lit = self.lit_lines();
        let marks = self.lit_marks();
        // The light of a lesson goes to the lit lines themselves when the step is about
        // lines of the program and it is the lesson that lit them.
        let lit_by_the_lesson = lit.is_some() && !self.debug_visible();
        let id = egui::Id::new("code");
        let row_height = ui.fonts(|fonts| fonts.row_height(&font));
        let rows_to_fill = ((area.height() - 16.0) / row_height).floor().max(4.0) as usize;
        let errors = self.problems_as_they_stand();
        let jump = self.jump_to.take();

        egui::ScrollArea::both()
            .id_salt("code-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let view = ui.clip_rect();
                let under_text = ui.painter().add(Shape::Noop);
                ui.add_space(8.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(gutter);
                    let highlighter = &mut self.highlighter;
                    let mut layouter = |ui: &Ui, text: &str, _wrap_width: f32| {
                        let job = highlighter.job_for(text, font.clone(), lit, &marks);
                        ui.fonts(|fonts| fonts.layout_job(job))
                    };
                    let mut output = egui::TextEdit::multiline(&mut self.buffer.text)
                        .id(id)
                        .font(font.clone())
                        .code_editor()
                        .frame(false)
                        .margin(egui::Margin::ZERO)
                        .desired_width(f32::INFINITY)
                        .desired_rows(rows_to_fill)
                        .lock_focus(true)
                        .layouter(&mut layouter)
                        .show(ui);

                    // What was typed is tidied: a tab becomes four spaces, and a new line
                    // starts under the one before it.
                    if output.response.changed() {
                        self.forget_an_answer_about_the_sketch();
                        self.forget_the_trace();
                        self.stops_follow_their_lines();
                        // Lia watches the editor while it is typed in.
                        let now = self.now();
                        self.studio.typed(now);
                        let cursor = output
                            .cursor_range
                            .filter(|range| range.is_empty())
                            .map(|range| range.primary.ccursor.index);
                        if let Some(cursor) = cursor {
                            let mut moved = cursor;
                            if self.buffer.text.contains('\t') {
                                let tabs_before = self
                                    .buffer
                                    .text
                                    .chars()
                                    .take(cursor)
                                    .filter(|letter| *letter == '\t')
                                    .count();
                                self.buffer.text = self.buffer.text.replace('\t', "    ");
                                moved += 3 * tabs_before;
                            } else if ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                                let indent = indent_after(&self.buffer.text, cursor);
                                if !indent.is_empty() {
                                    let at = byte_of(&self.buffer.text, cursor);
                                    self.buffer.text.insert_str(at, &indent);
                                    moved += indent.len();
                                }
                            }
                            if moved != cursor {
                                output
                                    .state
                                    .cursor
                                    .set_char_range(Some(CCursorRange::one(CCursor::new(moved))));
                                output.state.clone().store(ui.ctx(), id);
                            }
                        }
                    }

                    // What was typed is offered its words: after a dot, and after two
                    // letters of a word. Ctrl+Space, or a script, asks for them anywhere.
                    let typed = output.response.changed();
                    let wanted = self.offer_wanted.take();
                    if typed || wanted.is_some() {
                        let cursor = output
                            .cursor_range
                            .filter(|range| range.is_empty())
                            .map(|range| byte_of(&self.buffer.text, range.primary.ccursor.index));
                        match cursor {
                            Some(byte) => self.offer_at(byte, wanted == Some(true)),
                            None => self.offering = None,
                        }
                    }
                    if let Some(range) = output.cursor_range {
                        let cursor = range.primary.pcursor;
                        self.workspace.caret = Some((cursor.paragraph + 1, cursor.offset + 1));
                        // What is selected, in bytes: the menus and a script read it.
                        let (one, other) = (range.primary.ccursor.index, range.secondary.ccursor.index);
                        let from = byte_of(&self.buffer.text, one.min(other));
                        let to = if one == other {
                            from
                        } else {
                            let between: usize = self.buffer.text[from..]
                                .chars()
                                .take(one.max(other) - one.min(other))
                                .map(char::len_utf8)
                                .sum();
                            from + between
                        };
                        self.workspace.selection = (from, to);
                    }
                    // A mark on a line follows its line when lines are put in above it:
                    // how many lines there were, and where the cursor was, is kept for that.
                    self.lines_before = if self.studio.debug.stops.is_empty() {
                        (0, 0)
                    } else {
                        (
                            self.buffer.text.lines().count(),
                            self.workspace.caret.map_or(0, |(line, _)| line),
                        )
                    };
                    let active_line = if output.response.has_focus() && lit.is_none() {
                        self.workspace.caret.map(|(line, _)| line)
                    } else {
                        None
                    };
                    let galley = output.galley.clone();
                    let origin = output.galley_pos;
                    let mut behind = Vec::new();
                    let mut numbers = Vec::new();
                    let mut line = 1;
                    let mut starts_a_line = true;
                    let mut row_of_line: Vec<Rect> = Vec::new();
                    // The rows that are lit, for the bar beside them and the light round them.
                    let mut lit_rows: Vec<Rect> = Vec::new();
                    for row in &galley.rows {
                        let rect = row.rect.translate(origin.to_vec2());
                        let band = Rect::from_min_max(
                            pos2(view.left(), rect.top()),
                            pos2(view.right(), rect.bottom()),
                        );
                        let in_the_light =
                            lit.is_some_and(|(first, last)| line >= first && line <= last);
                        let wrong = errors.iter().find(|error| error.line == line);
                        if active_line == Some(line) && wrong.is_none() {
                            behind.push(Shape::rect_filled(band, 0, theme::STRIP));
                        }
                        // Trace nested blocks on visible rows only. Anchor each
                        // guide to the actual glyph so zoom and scroll agree.
                        if starts_a_line && rect.bottom() >= view.top() && rect.top() <= view.bottom() {
                            let mut leading = row.glyphs.iter().take_while(|g| g.chr == ' ');
                            while let Some(fourth) = leading.nth(3) {
                                let x = origin.x + fourth.pos.x - 3.0 * fourth.advance_width;
                                if x > view.left() + gutter - 6.0 && x < view.right() {
                                    let ink = if in_the_light { theme::with_alpha(theme::EMBER, 0.35) }
                                        else { theme::with_alpha(theme::TEXT_DIM, 0.14) };
                                    behind.push(Shape::line_segment(
                                        [pos2(x, rect.top()), pos2(x, rect.bottom())],
                                        Stroke::new(1.0, ink),
                                    ));
                                }
                            }
                        }
                        if in_the_light {
                            // Twice as strong as it was: a band that had to be looked
                            // for did not say where to look.
                            behind.push(Shape::rect_filled(
                                band,
                                egui::CornerRadius::ZERO,
                                theme::with_alpha(theme::EMBER, 0.14),
                            ));
                            lit_rows.push(rect);
                        }
                        if let Some(error) = wrong {
                            let tint = if error.level == Level::Error {
                                theme::RED
                            } else {
                                theme::AMBER
                            };
                            behind.push(Shape::rect_filled(
                                band,
                                egui::CornerRadius::ZERO,
                                theme::with_alpha(tint, 0.10),
                            ));
                        }
                        if starts_a_line {
                            row_of_line.push(rect);
                            if rect.bottom() >= view.top() && rect.top() <= view.bottom() {
                                let ink = match (wrong, in_the_light) {
                                    (Some(error), _) if error.level == Level::Error => theme::RED,
                                    (Some(_), _) => theme::AMBER,
                                    (None, _) if active_line == Some(line) => theme::EMBER,
                                    (None, true) => theme::EMBER,
                                    (None, false) => theme::TEXT_FAINT,
                                };
                                numbers.push((rect.center().y, line, ink));
                            }
                        }
                        starts_a_line = row.ends_with_newline;
                        if row.ends_with_newline {
                            line += 1;
                        }
                    }
                    // Every place the bar that finds has found stands on a ground of its own,
                    // and the one that is shown on a brighter one with an edge.
                    if self.find.open && !self.find.in_letters.is_empty() {
                        let top_line = row_of_line.partition_point(|row| row.bottom() < view.top()) + 1;
                        let bottom_line = row_of_line.partition_point(|row| row.top() <= view.bottom());
                        for (index, (from, to, on_line)) in self.find.in_letters.iter().enumerate() {
                            if *on_line < top_line || *on_line > bottom_line {
                                continue;
                            }
                            let begins = galley.pos_from_ccursor(CCursor::new(*from));
                            let ends = galley.pos_from_ccursor(CCursor::new(*to));
                            let place = Rect::from_min_max(begins.left_top(), ends.right_bottom())
                                .translate(origin.to_vec2())
                                .expand2(vec2(1.0, 0.0));
                            if index == self.find.at {
                                behind.push(Shape::rect_filled(place, 3, theme::with_alpha(theme::EMBER, 0.42)));
                                behind.push(Shape::rect_stroke(
                                    place,
                                    3,
                                    Stroke::new(1.0, theme::EMBER),
                                    egui::StrokeKind::Outside,
                                ));
                            } else {
                                behind.push(Shape::rect_filled(place, 3, theme::with_alpha(theme::AMBER, 0.22)));
                            }
                        }
                    }
                    ui.painter().set(under_text, Shape::Vec(behind));

                    // A red line under what the compiler points at, and its words on hover.
                    for error in &errors {
                        let Some(rect) = row_of_line.get(error.line - 1) else {
                            continue;
                        };
                        let Some(row) = galley
                            .rows
                            .iter()
                            .find(|row| (row.rect.top() + origin.y - rect.top()).abs() < 0.5)
                        else {
                            continue;
                        };
                        let x_of = |column: usize| {
                            row.glyphs
                                .get(column.saturating_sub(1))
                                .map(|glyph| glyph.pos.x)
                                .unwrap_or(row.rect.right())
                                + origin.x
                        };
                        let from = x_of(error.column);
                        let to = if error.end_line == error.line {
                            x_of(error.end_column)
                        } else {
                            row.rect.right() + origin.x
                        };
                        let colour = if error.level == Level::Error {
                            theme::RED
                        } else {
                            theme::AMBER
                        };
                        ui.painter().add(squiggle(
                            pos2(from, rect.bottom() - 0.5),
                            pos2(to, rect.bottom() - 0.5),
                            colour,
                        ));
                        let span = Rect::from_min_max(
                            pos2(from, rect.top()),
                            pos2(to.max(from + 8.0), rect.bottom()),
                        );
                        ui.interact(
                            span,
                            id.with(("problem", error.line, error.column)),
                            Sense::hover(),
                        )
                        .on_hover_ui(|ui| {
                            // What it is in plain words, and under it the compiler's own.
                            if let Some(help) = explain::of(error) {
                                widgets::words(ui, help.title, theme::medium(12.5), theme::TEXT);
                            }
                            let said = egui::RichText::new(&error.message).font(theme::mono(11.0));
                            ui.add(egui::Label::new(said.color(theme::TEXT_DIM)).wrap());
                        });
                    }

                    // The line numbers stay where they are when the code is moved sideways.
                    let strip = Rect::from_min_max(
                        pos2(view.left(), view.top()),
                        pos2(view.left() + gutter - 10.0, view.bottom()),
                    );
                    let painter = ui.painter().with_clip_rect(view);
                    painter.rect_filled(strip, egui::CornerRadius::ZERO, theme::CANVAS);
                    let edge = strip.right() + 2.;
                    painter.line_segment(
                        [pos2(edge, view.top()), pos2(edge, view.bottom())],
                        Stroke::new(1., theme::STRIP),
                    );
                    // A bar of ember down the edge of the lit lines, where the numbers end.
                    for row in &lit_rows {
                        painter.rect_filled(
                            Rect::from_min_max(pos2(edge - 1.5, row.top()), pos2(edge + 1.5, row.bottom())),
                            egui::CornerRadius::ZERO,
                            theme::EMBER,
                        );
                    }
                    // Where the light of the lesson goes for a step about lines: round the
                    // lit lines as far as their longest reaches, and what of them is in view.
                    // While the simulator shows, the line that is lit is the one that
                    // runs. A step that is about other lines has its light go to those
                    // all the same: the line a breakpoint was put on, for one.
                    let lesson_rows: Vec<Rect> = if lit_by_the_lesson {
                        lit_rows.clone()
                    } else if self.debug_visible() {
                        match self.step_in_its_program().and_then(|step| step.focus) {
                            Some([first, last]) => row_of_line
                                .iter()
                                .skip(first.saturating_sub(1))
                                .take((last + 1).saturating_sub(first))
                                .copied()
                                .collect(),
                            None => Vec::new(),
                        }
                    } else {
                        Vec::new()
                    };
                    if let (Some(first), Some(last)) = (lesson_rows.first(), lesson_rows.last()) {
                        let reach = lesson_rows.iter().map(|row| row.right()).fold(f32::MIN, f32::max);
                        let left = view.left() + gutter - 6.0;
                        let right = (reach + 18.0).clamp(left + 240.0, (view.right() - 6.0).max(left + 240.0));
                        let top = first.top().max(view.top() + 2.0);
                        let bottom = last.bottom().min(view.bottom() - 2.0);
                        if bottom - top >= row_height * 0.6 {
                            self.places
                                .insert("lines", Rect::from_min_max(pos2(left, top), pos2(right, bottom)));
                            // The pointer comes to rest past the end of the first of them,
                            // where it covers no letter of what is to be read.
                            let rest = pos2(
                                (first.right() + 12.0).clamp(left + 30.0, right - 4.0),
                                (first.center().y + 1.0).clamp(top, bottom),
                            );
                            self.places.insert("lines.tip", Rect::from_center_size(rest, vec2(2.0, 2.0)));
                        }
                    }
                    let stepping = self.debug_visible();
                    for (y, number, ink) in numbers {
                        // A click beside the number of a line marks it: the simulator
                        // stops there. The mark can be set at any time, as in the
                        // debuggers students go on to, and is kept while the sketch is
                        // written on.
                        {
                            let at = pos2(view.left() + 9.0, y);
                            let area = Rect::from_center_size(at, vec2(16.0, row_height));
                            let tap = ui.interact(area, id.with(("stop", number)), Sense::click());
                            if tap.clicked() {
                                self.toggle_stop(number);
                            }
                            let marked = self.studio.debug.stops.contains(&number);
                            let runs_here = stepping && self.studio.debug.line() == Some(number);
                            if marked {
                                painter.circle_filled(at, 4.3, theme::RED);
                                if runs_here {
                                    // The program stands on a line that is marked.
                                    painter.circle_stroke(at, 6.4, Stroke::new(1.2, theme::EMBER));
                                }
                            } else if runs_here {
                                icons::paint(&painter, area.shrink(1.5), Icon::Play, theme::EMBER);
                            } else if tap.hovered() {
                                painter.circle_stroke(at, 4.3, Stroke::new(1.0, theme::RED));
                            }
                            tap.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(if marked {
                                "Take the breakpoint off this line. F9"
                            } else {
                                "Break here: the simulator stops when the program comes to this line. F9"
                            });
                        }
                        painter.text(
                            pos2(view.left() + gutter - 18.0, y),
                            Align2::RIGHT_CENTER,
                            number.to_string(),
                            number_font.clone(),
                            ink,
                        );
                    }

                    // Where the lines begin, with the room for their numbers, and rows as wide as
                    // the window on them: brought into view, they show how the lines begin. A long
                    // line that was put in the middle of the window had its first letters under
                    // the numbers, and all the others with it.
                    let lines_begin = origin.x - gutter;
                    let from_the_left = |rows: egui::Rangef| {
                        Rect::from_x_y_ranges(lines_begin..=lines_begin + view.width() - 2.0, rows)
                    };

                    // The lines a step is about are brought into view when the step is
                    // shown, and again when the room for the editor changes, as it does
                    // when the output opens under it. After that the student scrolls.
                    let seen = lit.map(|(first, last)| (first, last, view.height().round() as i32));
                    if self.workspace.lit_seen != seen {
                        self.workspace.lit_seen = seen;
                        let rows = lit.and_then(|(first, last)| {
                            let top = row_of_line.get(first.saturating_sub(1))?;
                            let bottom = row_of_line.get(last.saturating_sub(1))?;
                            Some(top.union(*bottom))
                        });
                        if let (Some(rows), None, false) = (rows, jump, self.debug_visible()) {
                            let hidden = rows.top() < view.top() + 2.0
                                || rows.bottom() > view.bottom() - 2.0
                                || lines_begin < view.left() - 0.5;
                            if hidden {
                                ui.scroll_to_rect(
                                    from_the_left(rows.y_range().expand(2.0 * row_height)),
                                    Some(Align::Center),
                                );
                            }
                        }
                    }

                    if let Some(line) = jump {
                        if let Some(rect) = row_of_line.get(line.saturating_sub(1)) {
                            let at = start_of_line(&self.buffer.text, line);
                            output
                                .state
                                .cursor
                                .set_char_range(Some(CCursorRange::one(CCursor::new(at))));
                            output.state.clone().store(ui.ctx(), id);
                            if !self.debug_visible() {
                                ui.memory_mut(|memory| memory.request_focus(id));
                            }
                            ui.scroll_to_rect(from_the_left(rect.y_range().expand(60.0)), Some(Align::Center));
                            // The cursor is there from now, whoever asks where it is.
                            self.workspace.caret = Some((line, 1));
                        }
                    }

                    // Looking inside a word: what was asked for, and the panel.
                    if output.response.changed() {
                        // What was typed moved the lines the panel hangs under.
                        self.looking.peek = None;
                    }
                    // What a menu selected or changed is brought into view, no further
                    // than it has to be.
                    if let Some(letter) = self.reveal.take() {
                        let at = galley
                            .pos_from_ccursor(CCursor::new(letter))
                            .translate(origin.to_vec2());
                        // Where the place can be seen with the lines from their beginning, that
                        // is how they are shown.
                        let is_near = at.right() + 24.0 - lines_begin <= view.width();
                        let wanted = if is_near {
                            from_the_left(at.y_range().expand(2.5 * row_height))
                        } else {
                            at.expand2(vec2(60.0, 2.5 * row_height))
                        };
                        let hidden = wanted.top() < view.top()
                            || wanted.bottom() > view.bottom()
                            || is_near && lines_begin < view.left() - 0.5
                            || at.left() < view.left() + gutter
                            || at.right() > view.right() - 20.0;
                        if hidden {
                            ui.scroll_to_rect(wanted, None);
                        }
                    }
                    let seen = crate::ui_peek::EditorView {
                        galley: &galley,
                        origin,
                        view,
                        rows: &row_of_line,
                        gutter,
                        font: font.clone(),
                        row_height,
                        response: &output.response,
                    };
                    self.peek_frame(ui, &seen);
                    // The words that can be written at the cursor, under what is typed.
                    if !output.response.has_focus() && !self.scripted {
                        self.offering = None;
                    }
                    self.offering_list(ui, &galley, origin, view, row_height);
                });
            });
        self.find_bar(ui, area);
    }

    fn editor_header(&mut self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::hover());
        let painter = ui.painter().clone();
        painter.rect_filled(rect, 0, theme::STRIP);
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1., theme::BORDER),
        );
        // With other files beside it, the row of tabs below names the sketch as one of them.
        // Then this is the name of the whole: the sketch and what goes with it.
        let has_tabs = self.data.open.is_some() || !self.data_list().is_empty();
        let name = if has_tabs { self.buffer.name.clone() } else { format!("{}.rs", self.buffer.name) };
        let kind = self.buffer.kind();
        let changed = self.buffer.changed();
        let is_sketch = matches!(self.buffer.origin, crate::app::Origin::Sketch(_));
        let label = if rect.width() < 360. {
            ""
        } else if is_sketch {
            "Save"
        } else {
            "Save copy"
        };
        let button_width = widgets::text_width(ui, label, theme::medium(12.5)) + 46.;
        let place = Rect::from_min_size(
            rect.right_top() + vec2(-button_width - 6., 5.),
            vec2(button_width, 30.),
        );
        self.places.insert("save-copy", place);
        // Smaller, the size, larger and fit, to the left of Save where there is room.
        let zoom_parts: &[(&str, f32)] = if rect.width() >= 600. {
            &[("smaller", 26.), ("size", 46.), ("larger", 26.), ("fit", 28.)]
        } else if rect.width() >= 470. {
            &[("smaller", 26.), ("size", 46.), ("larger", 26.)]
        } else {
            &[]
        };
        let zoom_width: f32 = zoom_parts.iter().map(|part| part.1).sum();
        let zoom_left = place.left() - zoom_width - if zoom_parts.is_empty() { 0. } else { 8. };
        let kind_width = widgets::text_width(ui, kind, theme::medium(10.5)) + 12.;
        // The small plus for a file beside the sketch. With the row of tabs open it stands there.
        let plus = if rect.width() >= 420. && !has_tabs { 30. } else { 0. };
        let room = zoom_left - rect.left() - 65. - plus;
        let show_kind = room > kind_width + 114.;
        let available = (room - if show_kind { kind_width + 20. } else { 0. }).max(40.);
        let font = theme::heading(13.);
        let name_width = widgets::text_width(ui, &name, font.clone()).min(available);
        let tab = Rect::from_min_size(
            rect.min,
            vec2(
                name_width + if changed { 62. } else { 50. },
                rect.height() + 1.,
            ),
        );
        painter.rect_filled(tab, 0, theme::CANVAS);
        let accent = if changed { theme::AMBER } else { theme::EMBER };
        painter.rect_filled(Rect::from_min_size(tab.min, vec2(tab.width(), 2.)), 1, accent);
        self.places.insert("editor.name", tab);

        icons::paint(
            &painter,
            Rect::from_center_size(tab.left_center() + vec2(19., 0.), vec2(15., 15.)),
            if has_tabs { Icon::Folder } else { Icon::Code },
            theme::EMBER,
        );
        widgets::paint_line(
            ui,
            tab.left_center() + vec2(33., 0.),
            &name,
            font,
            theme::TEXT,
            name_width + 1.,
        );
        if changed {
            painter.circle_filled(tab.right_center() - vec2(14., 0.), 3.5, theme::EMBER);
        }
        // A sketch says where its file lies: it can be anywhere on the computer.
        let whole = match &self.buffer.origin {
            crate::app::Origin::Sketch(path) => path.display().to_string(),
            _ => name.clone(),
        };
        ui.interact(tab, egui::Id::new("filename"), Sense::hover())
            .on_hover_text(if changed {
                format!("{whole} · Unsaved changes")
            } else {
                whole
            });
        if show_kind {
            widgets::tag_at(
                ui,
                tab.right_center() + vec2(kind_width + 10., 0.),
                kind,
                match self.buffer.origin {
                    crate::app::Origin::Example(_) => theme::BLUE,
                    crate::app::Origin::Lesson { .. } => theme::VIOLET,
                    _ => theme::TEXT_DIM,
                },
            );
        }
        if plus > 0. {
            let left = tab.right() + if show_kind { kind_width + 14. } else { 4. };
            let place = Rect::from_min_size(pos2(left, rect.top() + 7.), vec2(26., 26.));
            self.data_plus(ui, place);
        }
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(place));
        let save = widgets::button(
            &mut child,
            Some(Icon::Save),
            label,
            Look::Bare,
            !is_sketch || changed,
        )
        .on_hover_text(if is_sketch {
            "Save this sketch in its file. Ctrl+S. File, at the top, saves it under another name."
        } else {
            "Keep this program in your sketchbook, as a sketch of your own. Ctrl+S"
        });
        if save.clicked() {
            self.save_and_say();
        }
        let mut x = zoom_left;
        for (name, width) in zoom_parts {
            let cell = Rect::from_min_size(pos2(x, rect.top() + 7.), vec2(*width, 26.));
            x += width;
            match *name {
                "smaller" => {
                    let button = Self::header_button(ui, cell, name, Some(Icon::Minus), "")
                        .on_hover_text("Smaller text. Ctrl+Minus, or Ctrl and the wheel");
                    if button.clicked() {
                        self.zoom_by(-0.1);
                    }
                }
                "larger" => {
                    let button = Self::header_button(ui, cell, name, Some(Icon::Plus), "")
                        .on_hover_text("Larger text. Ctrl+Plus, or Ctrl and the wheel");
                    if button.clicked() {
                        self.zoom_by(0.1);
                    }
                }
                "size" => {
                    let label = format!("{} %", self.settings.zoom_percent());
                    let button = Self::header_button(ui, cell, name, None, &label)
                        .on_hover_text("The size of the text. Click to put it back to 100 %. Ctrl+0");
                    if button.clicked() {
                        self.zoom_to(1.0);
                    }
                }
                _ => {
                    let button = Self::header_button(ui, cell, name, Some(Icon::FitWidth), "")
                        .on_hover_text("Fit the longest line to the width of the editor. Ctrl+9");
                    if button.clicked() {
                        self.workspace.fit_zoom = true;
                    }
                }
            }
        }
        if !zoom_parts.is_empty() {
            let all = Rect::from_min_size(pos2(zoom_left, rect.top() + 7.), vec2(zoom_width, 26.));
            self.places.insert("zoom", all);
        }
    }

    /// A small button of the editor's header: an icon or a few characters, lit under
    /// the pointer.
    fn header_button(ui: &Ui, rect: Rect, name: &str, icon: Option<Icon>, text: &str) -> egui::Response {
        let response = ui.interact(rect, egui::Id::new(("editor-header", name)), Sense::click());
        let hot = response.hovered();
        if hot {
            ui.painter()
                .rect_filled(rect, theme::radius(6), theme::PANEL_HOVER);
        }
        let ink = if hot { theme::TEXT } else { theme::TEXT_DIM };
        match icon {
            Some(icon) => icons::paint(
                ui.painter(),
                Rect::from_center_size(rect.center(), vec2(12., 12.)),
                icon,
                ink,
            ),
            None => {
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    text,
                    theme::medium(11.5),
                    ink,
                );
            }
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }

    /// Makes the text of the editor larger or smaller by a share of its ordinary size.
    pub fn zoom_by(&mut self, change: f32) {
        let to = self.settings.zoom + change;
        self.zoom_to(to);
    }

    /// Sets the size of the editor's text, where one is its ordinary size.
    pub fn zoom_to(&mut self, zoom: f32) {
        let before = self.settings.zoom_percent();
        self.settings.set_zoom(zoom);
        let after = self.settings.zoom_percent();
        if after == before {
            return;
        }
        self.note(if after == 100 {
            "The text of the editor is back at 100 %.".to_string()
        } else {
            format!("The text of the editor is at {after} %. Ctrl+0 puts it back to 100 %.")
        });
        // She holds a glass to her eye for larger text, and brings her hands together
        // for smaller. The lines a step is about are brought into view again.
        let now = self.now();
        let pose = if after > before {
            liyab_mascot::Pose::Magnify
        } else {
            liyab_mascot::Pose::Pinch
        };
        self.studio.fidget(pose, now, 1.3);
        self.workspace.lit_seen = None;
    }

    pub fn open_tab(&mut self, tab: Tab) {
        self.workspace.reveal_dock();
        if self.lesson.is_none() {
            let icon = match tab {
                Tab::Debug => Icon::Debug,
                Tab::Output => Icon::Display,
                Tab::Serial => Icon::Terminal,
                Tab::Problems => Icon::Warning,
            };
            self.studio.touch(icon, self.now());
        }
        if tab == Tab::Debug && self.studio.debug.trace.frames.is_empty() {
            self.start_debug();
        } else {
            self.studio.debug.playing = false;
            self.tab = tab;
        }
    }

    pub fn toggle_dock(&mut self) {
        if self.workspace.dock_open {
            self.studio.debug.playing = false;
            self.workspace.dock_open = false;
        } else {
            self.open_tab(self.tab);
        }
    }

    pub fn bottom(&mut self, ui: &mut Ui) {
        self.places.insert("output", ui.max_rect());
        self.places.insert("serial", ui.max_rect());
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
        self.places.insert("tabs", bar);
        ui.painter().line_segment(
            [bar.left_bottom(), bar.right_bottom()],
            Stroke::new(1.0, theme::BORDER),
        );
        let errors = self
            .problems
            .iter()
            .filter(|problem| problem.level == Level::Error)
            .count();
        let warnings = self.problems.len() - errors;
        let problems = match (errors, warnings) {
            (0, 0) => "Problems".to_string(),
            (0, warnings) => format!("Problems  {warnings}"),
            (errors, _) => format!("Problems  {errors}"),
        };
        let open = self.workspace.dock_open;
        let small = bar.width() < 477.0;
        let mut x = bar.left() + 7.0;
        let tabs = [
            (Tab::Output, "Output".to_string(), Icon::Terminal),
            (Tab::Problems, problems, Icon::Warning),
            (
                Tab::Serial,
                if small { "Serial" } else { "Serial monitor" }.to_string(),
                Icon::Pulse,
            ),
            (Tab::Debug, "Debug".to_string(), Icon::Debug),
        ];
        for (tab, label, icon) in tabs {
            let selected = open && self.tab == tab;
            let show_text = !small || bar.width() >= 412. || self.tab == tab;
            let width = if show_text {
                widgets::text_width(ui, &label, theme::medium(12.0)) + 36.0
            } else {
                32.0
            };
            let rect = Rect::from_min_size(pos2(x, bar.top() + 4.0), vec2(width, 26.0));
            self.places.insert(
                match tab {
                    Tab::Output => "tab.output",
                    Tab::Problems => "tab.problems",
                    Tab::Serial => "tab.serial",
                    Tab::Debug => "tab.debug",
                },
                rect,
            );
            let r = ui.interact(rect, egui::Id::new(("tab", label.as_str())), Sense::click());
            crate::studio::touched(&r, icon);
            let ink = if tab == Tab::Problems && errors > 0 {
                theme::RED
            } else if selected || r.hovered() {
                theme::TEXT
            } else {
                theme::TEXT_DIM
            };
            if selected || r.hovered() {
                ui.painter()
                    .rect_filled(rect, theme::radius(7), theme::PANEL_RAISED);
            }
            if selected {
                let tint = if tab == Tab::Problems && errors > 0 { theme::RED } else { theme::EMBER };
                ui.painter().rect_filled(
                    Rect::from_center_size(rect.center_bottom(), vec2(rect.width()-16., 2.)),
                    1, tint,
                );
            }
            let center = rect.left_center() + vec2(15.0, 0.0);
            icons::paint(
                ui.painter(),
                Rect::from_center_size(center, vec2(13.0, 13.0)),
                icon,
                if selected { theme::EMBER } else { ink },
            );
            if show_text {
                ui.painter().text(
                    center + vec2(12.0, 0.0),
                    Align2::LEFT_CENTER,
                    &label,
                    theme::medium(12.0),
                    ink,
                );
            }
            if r.on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(&label)
                .clicked()
            {
                if selected {
                    self.toggle_dock();
                } else {
                    self.open_tab(tab);
                }
            }
            x += width + 2.0;
        }
        let toggle = Rect::from_center_size(bar.right_center() - vec2(20., 0.), vec2(28., 26.));
        self.places.insert("dock", toggle);
        let response = ui.interact(toggle, egui::Id::new("dock-toggle"), Sense::click());
        if response.hovered() {
            ui.painter()
                .rect_filled(toggle, theme::radius(7), theme::PANEL_HOVER);
        }
        icons::paint(
            ui.painter(),
            toggle.shrink(6.),
            if open {
                Icon::ChevronDown
            } else {
                Icon::ChevronUp
            },
            theme::TEXT_DIM,
        );
        if response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Toggle console · Ctrl+J")
            .clicked()
        {
            self.toggle_dock();
        }
        if bar.right() - x > 232.0 && self.tab != Tab::Debug {
            let meter = Rect::from_min_max(pos2(x, bar.top()), bar.right_bottom() - vec2(35., 0.));
            self.places.insert("flash", meter);
            self.flash_meter(ui, meter);
        }
        // The panel will have the new height on the next frame. Prevent overflow
        // while an opening click is being processed at the collapsed height.
        if !open || !self.workspace.dock_open || ui.available_height() < 28. {
            return;
        }
        let inner = ui.available_rect_before_wrap().shrink2(vec2(12.0, 6.0));
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        match self.tab {
            Tab::Output => self.output_tab(&mut ui),
            Tab::Problems => self.problems_tab(&mut ui),
            Tab::Serial => self.serial_tab(&mut ui),
            Tab::Debug => self.debug_panel(&mut ui),
        }
    }

    pub fn debug_visible(&self) -> bool {
        self.workspace.dock_open && self.tab == Tab::Debug
    }

    /// The text of the sketch is another now: what the simulator worked out belonged to
    /// the text as it was. The lines that are marked for it to stop at are kept.
    pub(crate) fn forget_the_trace(&mut self) {
        let stops = std::mem::take(&mut self.studio.debug.stops);
        self.studio.debug = Default::default();
        self.studio.debug.stops = stops;
    }

    /// How the lines of the sketch have moved since the build that found its problems. Nothing
    /// when they stand as they were.
    fn moved_since_the_build(&self) -> Option<edit::Moved> {
        let built = self.text_of_the_problems().filter(|built| *built != self.buffer.text)?;
        Some(edit::Moved::between(built, &self.buffer.text))
    }

    /// What is underlined in the editor, for a script: `error on line 11, columns 26 to 51`.
    pub(crate) fn marks_say(&self) -> String {
        let marks: Vec<String> = self
            .problems_as_they_stand()
            .iter()
            .map(|problem| {
                let what = if problem.level == Level::Error { "error" } else { "warning" };
                let to = if problem.end_line == problem.line {
                    format!("columns {} to {}", problem.column, problem.end_column)
                } else {
                    format!("column {} to line {}", problem.column, problem.end_line)
                };
                format!("{what} on line {}, {to}", problem.line)
            })
            .collect();
        if marks.is_empty() { "nothing is underlined".to_string() } else { marks.join("; ") }
    }

    /// The problems of the sketch with the lines they are on now. One whose line was changed is
    /// left out: whether it is still there, the next build says.
    fn problems_as_they_stand(&self) -> Vec<Diagnostic> {
        let moved = self.moved_since_the_build();
        let in_the_sketch = self.problems.iter().filter(|problem| problem.in_sketch && problem.line > 0);
        in_the_sketch
            .filter_map(|problem| {
                let line = moved.map_or(Some(problem.line), |moved| moved.line(problem.line))?;
                let long = problem.end_line.saturating_sub(problem.line);
                Some(Diagnostic {
                    line,
                    end_line: line + long,
                    ..problem.clone()
                })
            })
            .collect()
    }

    /// Lines were put in or taken out by typing: the marks below the cursor move with
    /// their lines.
    fn stops_follow_their_lines(&mut self) {
        let (before, caret) = self.lines_before;
        if self.studio.debug.stops.is_empty() || before == 0 {
            return;
        }
        let now = self.buffer.text.lines().count();
        if now == before {
            return;
        }
        let moved = now as isize - before as isize;
        self.studio.debug.stops = self
            .studio
            .debug
            .stops
            .iter()
            .map(|line| {
                if *line > caret {
                    (*line as isize + moved).max(1) as usize
                } else {
                    *line
                }
            })
            .collect();
    }

    /// Marks a line for the simulator to stop at, or takes the mark off.
    pub fn toggle_stop(&mut self, line: usize) {
        let lines = self.buffer.text.lines().count().max(1);
        if line == 0 || line > lines {
            self.warn(format!("There is no line {line}: the sketch has {lines}."));
            return;
        }
        *self.chosen.entry("breakpoint".to_string()).or_default() += 1;
        if self.studio.debug.stops.remove(&line) {
            self.studio.touch(Icon::Breakpoint, self.now());
            self.note(format!("The breakpoint is off line {line}."));
            return;
        }
        self.studio.debug.stops.insert(line);
        // The line that was marked is brought into view, when a key, a menu or a
        // lesson marked it and it is not on the screen.
        let start = liyab_core::edit::line_start(&self.buffer.text, line).min(self.buffer.text.len());
        self.reveal = Some(self.buffer.text[..start].chars().count());
        self.note(if self.debug_visible() {
            format!("Line {line} is marked. Play, F5, runs until the program comes to it.")
        } else {
            format!("Line {line} is marked. Step through it, F10, and Play, F5, runs until the program comes to it.")
        });
        // A foot tapping: here it waits.
        let now = self.now();
        self.studio.fidget(liyab_mascot::Pose::Tap, now, 1.6);
    }

    /// Runs the simulator on from where it is until the program comes to a line, and
    /// stops there. The simulator is started first when it is not running.
    pub fn debug_run_to(&mut self, line: usize) {
        if !self.debug_visible() || self.studio.debug.trace.frames.is_empty() {
            self.start_debug();
        }
        let dbg = &self.studio.debug;
        if dbg.trace.frames.is_empty() {
            // Why it has no steps is said in the Debug tab.
            return;
        }
        let from = dbg.index;
        let ahead = dbg.trace.frames[from + 1..]
            .iter()
            .position(|frame| frame.line == line)
            .map(|more| from + 1 + more);
        match ahead {
            Some(index) => {
                self.debug_seek(index);
                self.note(format!(
                    "Ran {} to line {line}. Step {} of {}.",
                    if index - from == 1 { "1 step".to_string() } else { format!("{} steps", index - from) },
                    index + 1,
                    self.studio.debug.trace.frames.len()
                ));
                let now = self.now();
                self.studio.fidget(liyab_mascot::Pose::Walk, now, 1.2);
            }
            None if self.studio.debug.line() == Some(line) => {
                self.note(format!("The program stands on line {line} already, and does not come to it again in the steps the simulator has."));
            }
            None => self.note(format!(
                "From here the program does not come to line {line} in the steps the simulator has. A line that only names something, or one that is never reached, is not a step."
            )),
        }
    }

    /// Show the simulator rather than hiding the current line behind the drawer.
    pub fn start_debug(&mut self) {
        self.workspace.reveal_dock();
        self.tab = Tab::Debug;
        self.studio.debug.playing = false;
        self.studio.debug.events.clear();
        self.studio.debug.index = 0;
        self.load_trace();
        // She watches the editor, where the step is shown.
        let now = self.now();
        self.studio.debug.stepped = now;
        // She points at the bug that is being looked for.
        if self.studio.debug.trace.frames.is_empty() {
            self.studio.caution(now);
        } else {
            self.studio.fidget(liyab_mascot::Pose::Bug, now, 2.0);
        }
    }

    fn load_trace(&mut self) {
        let dbg = &mut self.studio.debug;
        match liyab_core::debug::trace(&self.buffer.text, self.board, &dbg.events) {
            Ok(trace) => {
                dbg.trace = trace;
                dbg.index = dbg.index.min(dbg.trace.frames.len().saturating_sub(1));
                self.jump_to = dbg.line();
            }
            Err(message) => {
                dbg.trace = liyab_core::debug::Trace {
                    frames: vec![],
                    end: message,
                };
            }
        }
    }

    pub fn debug_step(&mut self, by: isize) {
        let now = self.now();
        let dbg = &mut self.studio.debug;
        dbg.stepped = now;
        let last = dbg.trace.frames.len().saturating_sub(1);
        dbg.index = dbg.index.saturating_add_signed(by).min(last);
        if dbg.index == last || dbg.line().is_some_and(|line| dbg.stops.contains(&line)) {
            dbg.playing = false;
        }
        let by_hand = !dbg.playing;
        self.jump_to = dbg.line();
        if by_hand {
            // A step taken by hand: she takes one too.
            self.studio.fidget(liyab_mascot::Pose::Walk, now, 0.9);
        }
    }
    /// A step over: a function that is called from here is run through as one step.
    pub fn debug_over(&mut self) {
        self.studio.debug.playing = false;
        let to = self.studio.debug.trace.over(self.studio.debug.index);
        self.debug_seek(to);
    }

    /// A step out: on to where the function the program is in gives back.
    pub fn debug_out(&mut self) {
        self.studio.debug.playing = false;
        let to = self.studio.debug.trace.out(self.studio.debug.index);
        self.debug_seek(to);
    }

    pub fn debug_seek(&mut self, index: usize) {
        let now = self.now();
        let dbg = &mut self.studio.debug;
        if index < dbg.trace.frames.len() {
            dbg.stepped = now;
            dbg.playing = false;
            dbg.index = index;
            self.jump_to = dbg.line();
            self.studio.touch(Icon::Step, now);
        }
    }

    pub fn debug_press(&mut self) {
        let now = self.now();
        let dbg = &mut self.studio.debug;
        dbg.stepped = now;
        let held = !dbg.pressed();
        dbg.events.retain(|(i, _)| *i <= dbg.index);
        dbg.events.push((dbg.index + 1, held));
        self.load_trace();
        self.studio.touch(Icon::Button, now);
    }

    fn debug_panel(&mut self, ui: &mut Ui) {
        let about = "This runs your sketch on this computer, not on a board. Click beside a line number to make Play stop there. Verify checks the types of the whole sketch.";
        let index = self.studio.debug.index;
        let size = self.studio.debug.trace.frames.len();
        // The button of the board: read with the library of the chip, or with the kit.
        let has_button = ["Input::new", "board.button", "Button::at"]
            .iter()
            .any(|word| self.buffer.text.contains(word));
        // The row is drawn with words on its buttons only where all of it fits, and with
        // pictures alone where it does not. It used to be drawn with words from 450
        // points of width on, which is less than it needs: in between, as in a window of
        // 1100 with the list of lessons open, the count of steps was pressed into the
        // last twenty points and stood one letter over the other (seen on 21 December
        // 2026). It is measured with the longest words it can come to hold, so that it
        // does not change while a program is stepped. The count of steps is shown where
        // it fits beside the buttons as they are drawn, and is left out where it does not.
        let gap = 4.0;
        let picture = widgets::button_width(ui, true, "");
        let worded: f32 = ["Step", "Over", "Out", "Look inside"]
            .iter()
            .map(|word| widgets::button_width(ui, true, word))
            .sum();
        let boot = if has_button { widgets::button_width(ui, false, "Release") + gap } else { 0.0 };
        let count = widgets::text_width(ui, &format!("Step {size} / {size}"), theme::mono(11.5)) + gap;
        let mark = widgets::tag_width(ui, "Simulator");
        let room = ui.available_width() - 16.0;
        let with_words = 3.0 * picture + worded + 7.0 * gap + boot + count + mark;
        let with_pictures = 7.0 * picture + 7.0 * gap + boot + count + mark;
        let compact = room < with_words;
        let counted = size > 0 && room >= if compact { with_pictures } else { with_words };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let playing = self.studio.debug.playing;
            // A lesson lights each of these by name, and its pointer presses them.
            let restart = widgets::button(ui, Some(Icon::Reset), "", Look::Quiet, true)
                .on_hover_text("Start the simulator again");
            self.places.insert("sim.restart", restart.rect);
            if restart.clicked() {
                self.start_debug();
            }
            let back = widgets::button(ui, Some(Icon::Back), "", Look::Quiet, index > 0)
                .on_hover_text("Step back · Shift+F10");
            self.places.insert("sim.back", back.rect);
            if back.clicked() {
                self.studio.debug.playing = false;
                self.debug_step(-1);
            }
            let play = widgets::button(
                ui,
                Some(if playing { Icon::Pause } else { Icon::Play }),
                "",
                Look::Quiet,
                index + 1 < size,
            )
            .on_hover_text("Play or pause · F5");
            self.places.insert("sim.play", play.rect);
            if play.clicked() {
                self.studio.debug.playing = !playing;
            }
            let step = widgets::button(
                ui,
                Some(Icon::Step),
                if compact { "" } else { "Step" },
                Look::Primary,
                index + 1 < size,
            )
            .on_hover_text("The next operation · F10");
            self.places.insert("sim.step", step.rect);
            if step.clicked() {
                self.studio.debug.playing = false;
                self.debug_step(1);
            }
            // Over a function that is called here, and out of the one the program is in:
            // the two steps the debuggers students go on to have beside the plain one.
            let deep = self
                .studio
                .debug
                .trace
                .frames
                .get(index)
                .map_or(0, liyab_core::debug::Frame::depth);
            let over = widgets::button(
                ui,
                Some(Icon::ChevronRight),
                if compact { "" } else { "Over" },
                Look::Quiet,
                index + 1 < size,
            )
            .on_hover_text("Step over: a function that is called on this line is run through as one step · F8");
            self.places.insert("sim.over", over.rect);
            if over.clicked() {
                self.debug_over();
            }
            let out = widgets::button(
                ui,
                Some(Icon::ChevronUp),
                if compact { "" } else { "Out" },
                Look::Quiet,
                index + 1 < size && deep > 1,
            )
            .on_hover_text("Step out: run on to where the function the program is in gives back · Shift+F8");
            self.places.insert("sim.out", out.rect);
            if out.clicked() {
                self.debug_out();
            }
            // What the line that runs is made of can be looked into, where Liyab has it.
            let line = self.studio.debug.line();
            let inside = widgets::button(ui, Some(Icon::Code), if compact { "" } else { "Look inside" }, Look::Quiet, line.is_some())
                .on_hover_text("Look inside the function this line calls: in your sketch, or in the Liyab libraries");
            if let (true, Some(line)) = (inside.clicked(), line) {
                self.look_inside_line(line);
            }
            self.places
                .insert("sim.controls", restart.rect.union(inside.rect));
            if has_button {
                let held = self.studio.debug.pressed();
                let boot = widgets::button(
                    ui,
                    None,
                    if held { "Release" } else { "BOOT" },
                    if held { Look::Primary } else { Look::Quiet },
                    size > 0,
                )
                .on_hover_text("Press or let go of the button of the board, for the next time the sketch reads it");
                self.places.insert("sim.boot", boot.rect);
                if boot.clicked() {
                    self.debug_press();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::tag(ui, "Simulator", theme::BLUE).on_hover_text(about);
                if counted {
                    // One line whatever the room: it is never set one letter to a line.
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!("Step {} / {size}", index + 1))
                                .font(theme::mono(11.5))
                                .color(theme::TEXT_DIM),
                        )
                        .extend()
                        .selectable(false),
                    );
                }
            });
        });
        ui.add_space(2.0);
        let mut jump = None;
        // Where the words of the operation, the values and the row of tiles are drawn.
        let (mut now_rect, mut values_rect, mut tiles_rect) = (None, None, None);
        egui::ScrollArea::vertical()
            .id_salt("trace")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let dbg = &self.studio.debug;
                let frames = &dbg.trace.frames;
                if let Some(debug) = frames.get(dbg.index) {
                    let previous = dbg.index.checked_sub(1).and_then(|i| frames.get(i));
                    let what = ui.horizontal_wrapped(|ui| {
                        widgets::tag(ui, &format!("L{}", debug.line), theme::EMBER);
                        widgets::words(ui, &debug.effect, theme::heading(13.0), theme::TEXT);
                    });
                    now_rect = Some(what.response.rect);
                    let values = ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        widgets::tag(ui, &debug.stack, theme::TEXT_DIM);
                        widgets::tag(ui, &format!("{} ms", debug.ms), theme::TEXT_DIM);
                        if let Some(on) = debug.led {
                            widgets::tag(
                                ui,
                                if on { "LED on" } else { "LED off" },
                                if on { theme::GREEN } else { theme::TEXT_DIM },
                            );
                        }
                        for (name, value) in &debug.locals {
                            let unchanged = previous.is_some_and(|f| {
                                f.locals.iter().any(|(k, v)| k == name && v == value)
                            });
                            widgets::tag(
                                ui,
                                &format!("{name}: {value}"),
                                if unchanged {
                                    theme::TEXT_DIM
                                } else {
                                    theme::GREEN
                                },
                            );
                        }
                    });
                    values_rect = Some(values.response.rect);
                    // Each tile is an operation, not a line in source order. A
                    // loop can therefore visit the same line several times.
                    let (bar, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
                    tiles_rect = Some(bar);
                    let visible = ((bar.width() / 30.0).floor() as usize).clamp(1, 25);
                    let start = dbg
                        .index
                        .saturating_sub(visible / 3)
                        .min(frames.len().saturating_sub(visible));
                    let spacing = (bar.width() / visible as f32).min(38.0);
                    for (slot, frame) in frames.iter().skip(start).take(visible).enumerate() {
                        let i = slot + start;
                        let center = bar.left_center() + vec2(spacing * (slot as f32 + 0.5), 0.0);
                        let tile = Rect::from_center_size(center, vec2(spacing - 3.0, 22.0));
                        let hit =
                            ui.interact(tile, ui.id().with(("debug-seek", i)), Sense::click());
                        let selected = i == dbg.index;
                        let fill = if selected {
                            theme::EMBER
                        } else if hit.hovered() {
                            theme::PANEL_HOVER
                        } else if i < dbg.index {
                            theme::mix(theme::PANEL_RAISED, theme::EMBER, 0.08)
                        } else {
                            theme::PANEL_RAISED
                        };
                        ui.painter().rect_filled(tile, 6, fill);
                        ui.painter().text(
                            center,
                            Align2::CENTER_CENTER,
                            frame.line.to_string(),
                            theme::mono_medium(11.0),
                            if selected {
                                theme::CANVAS
                            } else {
                                theme::TEXT_DIM
                            },
                        );
                        if dbg.stops.contains(&frame.line) {
                            ui.painter().circle_filled(
                                tile.right_top() + vec2(-2.0, 2.0),
                                3.0,
                                theme::RED,
                            );
                        }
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
                            jump = Some(i);
                        }
                    }
                    if let Some(next) = frames.get(dbg.index + 1) {
                        let label = if next.line < debug.line {
                            "Jump to"
                        } else {
                            "Next"
                        };
                        widgets::words(
                            ui,
                            &format!("{label} line {}  ·  {}", next.line, next.effect),
                            theme::medium(12.0),
                            theme::TEXT_DIM,
                        );
                        return;
                    }
                }
                let msg = if dbg.trace.end.is_empty() {
                    "Sketch changed. Restart to simulate it again."
                } else {
                    &dbg.trace.end
                };
                widgets::words(ui, msg, theme::body(12.0), theme::AMBER);
            });
        for (name, rect) in [
            ("sim.now", now_rect),
            ("sim.values", values_rect),
            ("sim.tiles", tiles_rect),
        ] {
            if let Some(rect) = rect {
                self.places.insert(name, rect);
            }
        }
        if let Some(index) = jump {
            self.debug_seek(index);
        }
    }

    fn flash_meter(&self, ui: &Ui, bar: Rect) {
        let painter = ui.painter();
        let right = bar.right() - 14.0;
        if self.building() {
            // Cargo names the folder of what it compiles after its name. The name is
            // enough here, and all of the line is in the Output tab.
            let words = self.doing.split(" (").next().unwrap_or_default();
            let galley = widgets::one_line(
                ui,
                words,
                theme::body(11.5),
                theme::TEXT_DIM,
                bar.width() - 30.0,
            );
            let size = galley.size();
            painter.galley(
                pos2(right - size.x, bar.center().y - size.y / 2.0),
                galley,
                theme::TEXT_DIM,
            );
            return;
        }
        let Last::Built {
            bytes: Some(bytes), ..
        } = self.last
        else {
            return;
        };
        let whole = self.board.flash_bytes as u64;
        let words = format!("{} of {} flash", kilobytes(bytes), megabytes(whole));
        painter.text(
            pos2(right, bar.center().y),
            Align2::RIGHT_CENTER,
            &words,
            theme::body(11.5),
            theme::TEXT_DIM,
        );
        let width = widgets::text_width(ui, &words, theme::body(11.5));
        let track = Rect::from_min_size(
            pos2(right - width - 74.0, bar.center().y - 2.5),
            vec2(64.0, 5.0),
        );
        painter.rect_filled(track, theme::radius(3), theme::PANEL_RAISED);
        let share = (bytes as f32 / whole.max(1) as f32).clamp(0.02, 1.0);
        let colour = if share > 0.9 {
            theme::RED
        } else {
            theme::GREEN
        };
        painter.rect_filled(
            Rect::from_min_size(track.min, vec2(track.width() * share, track.height())),
            theme::radius(3),
            colour,
        );
    }

    fn output_tab(&mut self, ui: &mut Ui) {
        if self.output.is_empty() {
            widgets::words(
                ui,
                "What the compiler says appears here when you press Verify.",
                theme::body(12.5),
                theme::TEXT_FAINT,
            );
            return;
        }
        let font = theme::mono(11.5);
        let row_height = ui.fonts(|fonts| fonts.row_height(&font)) + 2.0;
        ui.spacing_mut().item_spacing.y = 2.0;
        egui::ScrollArea::both()
            .id_salt("output")
            .auto_shrink([false, false])
            // As high as the room it has, and no higher: see `serial_tab`.
            .min_scrolled_height(0.0)
            .stick_to_bottom(true)
            .show_rows(ui, row_height - 2.0, self.output.len(), |ui, rows| {
                for line in &self.output[rows] {
                    let colour = if line.tone == Tone::Plain {
                        theme::TEXT_DIM
                    } else {
                        tone_colour(line.tone)
                    };
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&line.text)
                                .font(font.clone())
                                .color(colour),
                        )
                        .extend(),
                    );
                }
            });
    }

    fn problems_tab(&mut self, ui: &mut Ui) {
        if self.problems.is_empty() {
            let words = match self.last {
                Last::Nothing => "Press Verify to check the program. What is wrong with it is listed here, one line each.",
                _ => "No problems. The compiler has nothing to say against this program.",
            };
            widgets::words(ui, words, theme::body(12.5), theme::TEXT_FAINT);
            return;
        }
        let mut go_to = None;
        egui::ScrollArea::vertical()
            .id_salt("problems")
            .auto_shrink([false, false])
            // As high as the room it has, and no higher: see `serial_tab`.
            .min_scrolled_height(0.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let moved = self.moved_since_the_build();
                for (index, problem) in self.problems.iter().enumerate() {
                    let is_error = problem.level == Level::Error;
                    let colour = if is_error { theme::RED } else { theme::AMBER };
                    let place = if problem.in_sketch && problem.line > 0 {
                        let now = moved.map_or(Some(problem.line), |moved| moved.line(problem.line));
                        format!("Line {}", now.unwrap_or(problem.line))
                    } else {
                        "Not in the sketch".to_string()
                    };
                    let plain = explain::of(problem).map(|help| help.title).unwrap_or("");
                    let (rect, response) = ui.allocate_exact_size(
                        vec2(
                            ui.available_width(),
                            if plain.is_empty() { 26.0 } else { 42.0 },
                        ),
                        Sense::click(),
                    );
                    let painter = ui.painter();
                    if response.hovered() {
                        painter.rect_filled(rect, theme::radius(7), theme::PANEL_RAISED);
                    }
                    painter.circle_filled(pos2(rect.left() + 10.0, rect.top() + 13.0), 3.5, colour);
                    let placed = painter.text(
                        pos2(rect.left() + 22.0, rect.top() + 13.0),
                        Align2::LEFT_CENTER,
                        &place,
                        theme::medium(12.0),
                        colour,
                    );
                    // What the compiler says begins in one column for every line, and
                    // further right where the place is longer than that: "Not in the
                    // sketch" is, and was written over by the message until 21 December
                    // 2026.
                    let message_left = (rect.left() + 86.0).max(placed.right() + 12.0);
                    let room = rect.right() - message_left - 8.0;
                    let code = problem
                        .code
                        .as_deref()
                        .map(|code| format!("  [{code}]"))
                        .unwrap_or_default();
                    // The plain words come first, as on Lia's card, and the compiler's own
                    // under them. Until 24 December 2026 it was the other way round.
                    let (compiler_at, ink) = if plain.is_empty() {
                        (rect.top() + 13.0, theme::TEXT)
                    } else {
                        let first = pos2(message_left, rect.top() + 13.0);
                        widgets::paint_words(ui, first, plain, theme::medium(12.5), theme::TEXT, room);
                        (rect.top() + 31.0, theme::TEXT_DIM)
                    };
                    widgets::paint_line(
                        ui,
                        pos2(message_left, compiler_at),
                        &format!("{}{code}", problem.message),
                        theme::mono(11.0),
                        ink,
                        room,
                    );
                    if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        go_to = Some(index);
                    }
                }
            });
        if let Some(index) = go_to {
            let problem = self.problems[index].clone();
            if problem.in_sketch && problem.line > 0 {
                let moved = self.moved_since_the_build();
                self.jump_to = Some(moved.map_or(Some(problem.line), |moved| moved.line(problem.line)).unwrap_or(problem.line));
            }
            self.trouble = Some(crate::app::Trouble {
                help: explain::of(&problem),
                diagnostic: Some(problem),
                said: None,
                before: None,
            });
            self.side = crate::app::Side::Lia;
        }
    }

    fn serial_tab(&mut self, ui: &mut Ui) {
        let open = self.monitor.is_some();
        ui.horizontal(|ui| {
            let label = if open {
                "Close the monitor"
            } else {
                "Open the monitor"
            };
            if widgets::button(ui, Some(Icon::Plug), label, Look::Quiet, true).clicked() {
                if open {
                    self.monitor = None;
                } else {
                    self.open_monitor();
                }
            }
            let state = match (&self.monitor, self.port.is_empty()) {
                (Some(monitor), _) => {
                    format!("Listening on {} at {} baud.", monitor.port, monitor.baud)
                }
                (None, true) => "No board is plugged in.".to_string(),
                (None, false) => format!(
                    "Shows what the board on {} writes with println!.",
                    self.port
                ),
            };
            // The row must not grow wider than the panel, because what is under it is laid
            // out from the width of this row. The field and its button take their room
            // first. The sentence gets the rest, and ends in "…" when that is not enough.
            let gap = ui.spacing().item_spacing.x;
            let field_width = if open {
                (ui.available_width() * 0.38).clamp(110.0, 200.0)
            } else {
                0.0
            };
            let send_width = widgets::text_width(ui, "Send", theme::medium(12.5)) + 24.0;
            let taken = if open {
                field_width + send_width + 4.0 * gap
            } else {
                0.0
            };
            let room = ui.available_width() - taken;
            if room >= 48.0 {
                let galley =
                    widgets::one_line(ui, &state, theme::body(12.0), theme::TEXT_DIM, room);
                let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
                ui.painter().galley(rect.min, galley, theme::TEXT_DIM);
            }
            if open {
                // A line typed here goes to the board when Enter or Send is pressed.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let send =
                        widgets::button(ui, None, "Send", Look::Quiet, !self.to_send.is_empty())
                            .clicked();
                    let field = ui.add(
                        egui::TextEdit::singleline(&mut self.to_send)
                            .desired_width(field_width)
                            .hint_text("a line to send to the board"),
                    );
                    let entered =
                        field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    if send || entered {
                        self.send_typed();
                    }
                });
            }
        });
        // No space is added under the row: in a window lower than 640 points the four
        // points that stood here left room for two lines of what the board wrote, one
        // point short of three.
        let whole = ui.available_rect_before_wrap();
        // Tools, Serial plotter gives the plot the wide part of the tab, and shows its
        // frame before any number has come, so that it is seen where they will be drawn.
        let wide = self.workspace.plot_wide;
        let has_numbers = self.plotted.len() >= 2 || wide;
        let plot_width = if wide {
            (whole.width() * 0.66).max(160.0)
        } else if has_numbers {
            (whole.width() * 0.42).min(360.0)
        } else {
            0.0
        };
        let mut text_area = Rect::from_min_max(
            whole.min,
            pos2(
                whole.right() - plot_width - if has_numbers { 12.0 } else { 0.0 },
                whole.bottom(),
            ),
        );
        let font = theme::mono(11.5);
        let row_height = ui.fonts(|fonts| fonts.row_height(&font));
        const ROW_GAP: f32 = 2.0;
        if !self.heard.is_empty() {
            // The newest line stands at the foot. The room above it is cut to whole
            // lines, so the oldest line that shows is never half a line.
            let pitch = row_height + ROW_GAP;
            let fit = ((text_area.height() + ROW_GAP) / pitch).floor().max(1.0);
            text_area.min.y = text_area.max.y - (fit * pitch - ROW_GAP).min(text_area.height());
        }
        let mut text_ui = ui.new_child(egui::UiBuilder::new().max_rect(text_area));
        if self.heard.is_empty() {
            widgets::words(&mut text_ui, "Nothing has arrived yet. A program says something with println!, as the Hello example does.", theme::body(12.5), theme::TEXT_FAINT);
        } else {
            text_ui.spacing_mut().item_spacing.y = ROW_GAP;
            egui::ScrollArea::both()
                .id_salt("serial")
                .auto_shrink([false, false])
                // A list that scrolls is never made lower than 64 points unless it is told
                // otherwise, and takes them whether they are there or not. In a window
                // lower than 640 points this one has fewer: it reached under the bar at
                // the foot of the window, and the line the board wrote last stood there,
                // where nobody saw it.
                .min_scrolled_height(0.0)
                .stick_to_bottom(true)
                .show_rows(&mut text_ui, row_height, self.heard.len(), |ui, rows| {
                    for index in rows {
                        let line = &self.heard[index];
                        // What the chip said while it started is not the program's: it
                        // stands back.
                        let ink = if liyab_core::ports::is_start_up_note(line) {
                            theme::TEXT_DIM
                        } else {
                            theme::TEXT
                        };
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(line).font(font.clone()).color(ink),
                            )
                            .extend(),
                        );
                    }
                });
        }
        if has_numbers {
            let plot = Rect::from_min_max(pos2(whole.right() - plot_width, whole.top()), whole.max);
            self.plot(ui, plot);
        }
    }

    /// Draws the numbers the board sent as lines over time: one line a number in a row,
    /// with its name and its newest value above, so it is plain which line is which.
    fn plot(&self, ui: &Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, theme::radius(8), theme::CANVAS);
        if self.plotted.len() < 2 {
            // The plotter was asked for before any number came: it says what it draws.
            icons::paint(
                &painter,
                Rect::from_center_size(rect.center() - vec2(0.0, 26.0), vec2(22.0, 22.0)),
                Icon::Pulse,
                theme::TEXT_FAINT,
            );
            let words = ui.fonts(|fonts| {
                fonts.layout(
                    "The plotter draws the numbers the board writes, as lines over time. A line such as t=24.5 h=61 gives two lines, named t and h.".to_owned(),
                    theme::body(11.5),
                    theme::TEXT_DIM,
                    (rect.width() - 40.0).clamp(80.0, 380.0),
                )
            });
            painter.galley(
                pos2(rect.center().x - words.size().x / 2.0, rect.center().y - 8.0),
                words,
                theme::TEXT_DIM,
            );
            return;
        }
        let all: Vec<f64> = self.plotted.iter().flatten().copied().collect();
        let low = all.iter().copied().fold(f64::INFINITY, f64::min);
        let high = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let span = if (high - low).abs() < 1e-9 {
            1.0
        } else {
            high - low
        };
        let colours = [theme::EMBER, theme::BLUE, theme::GREEN, theme::VIOLET];
        let series = self
            .plotted
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or(0)
            .min(colours.len());

        let newest = self.plotted.back();
        let font = theme::mono(10.5);
        let mut x = rect.left() + 10.0;
        let legend = rect.top() + 12.0;
        for (which, colour) in colours.iter().enumerate().take(series) {
            let name = match self.plot_names.get(which) {
                Some(name) if !name.is_empty() => name.clone(),
                _ => format!("{}", which + 1),
            };
            let value = newest
                .and_then(|row| row.get(which))
                .map(|value| format!(" {value}"))
                .unwrap_or_default();
            let words = format!("{name}{value}");
            painter.circle_filled(pos2(x + 3.0, legend), 3.0, *colour);
            painter.text(
                pos2(x + 10.0, legend),
                Align2::LEFT_CENTER,
                &words,
                font.clone(),
                theme::TEXT_DIM,
            );
            x += 10.0 + widgets::text_width(ui, &words, font.clone()) + 12.0;
        }

        // The lines, with the top and the bottom of what is drawn at their right.
        let inner = Rect::from_min_max(
            pos2(rect.left() + 10.0, rect.top() + 28.0),
            pos2(rect.right() - 44.0, rect.bottom() - 10.0),
        );
        let count = self.plotted.len().max(2) as f32;
        for (which, colour) in colours.iter().enumerate().take(series) {
            let points: Vec<Pos2> = self
                .plotted
                .iter()
                .enumerate()
                .filter_map(|(index, row)| row.get(which).map(|value| (index, value)))
                .map(|(index, value)| {
                    let x = inner.left() + inner.width() * index as f32 / (count - 1.0);
                    let y = inner.bottom() - inner.height() * ((value - low) / span) as f32;
                    pos2(x, y)
                })
                .collect();
            painter.add(Shape::line(points, Stroke::new(1.6, *colour)));
        }
        painter.text(
            pos2(rect.right() - 8.0, inner.top()),
            Align2::RIGHT_CENTER,
            format!("{high:.1}"),
            font.clone(),
            theme::TEXT_FAINT,
        );
        painter.text(
            pos2(rect.right() - 8.0, inner.bottom()),
            Align2::RIGHT_CENTER,
            format!("{low:.1}"),
            font,
            theme::TEXT_FAINT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_found_by_its_number() {
        let text = "one\ntwo\nthree";
        assert_eq!(start_of_line(text, 1), 0);
        assert_eq!(start_of_line(text, 2), 4);
        assert_eq!(start_of_line(text, 3), 8);
        assert_eq!(byte_of("añb", 2), 3, "ñ is two bytes long");
    }

    #[test]
    fn a_new_line_starts_under_the_one_before_it() {
        let text = "fn main() {\n    let x = 1;\n";
        assert_eq!(indent_after(text, text.chars().count()), "    ");
        let opened = "    loop {\n";
        assert_eq!(
            indent_after(opened, opened.chars().count()),
            "        ",
            "a block is one step in"
        );
        assert_eq!(indent_after("let x = 1;\n", 11), "");
        assert_eq!(
            indent_after("no line end", 5),
            "",
            "the cursor is not after a new line"
        );
    }
}
