//! The Serial tab: what the board writes, the numbers in it as lines over time, and a line to send back.
//!
//! Four small buttons stand beside the one that opens the monitor, because people asked for all four
//! (Round 21: some hundred and forty of 20,589 gathered questions): hold the lines still to read them,
//! clear them, show the time each came at, and write them into a file. A file that ends in `.csv` gets the
//! numbers as a table, with the time in its first column, which a spreadsheet opens as it is.

use crate::app::App;
use crate::icons::{self, Icon};
use crate::theme;
use crate::widgets::{self, Look};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense, Shape, Stroke, Ui};
use liyab_core::ports;
use std::collections::VecDeque;
use std::path::Path;

/// How many lines are kept. At ten a second that is half an hour of them.
pub const MOST_HEARD: usize = 20_000;

/// The numbers of the plotter: a line over time for every name, and a row for every line the board wrote
/// that holds some.
///
/// A name goes on where it was, whichever line it stands in. Until Round 21 a number was drawn by its place
/// in the line: a program that writes `t=24.1` and then `h=61` on a line of its own got one line that jumped
/// between the two, and a sketch with other names went on in the lines of the one before.
#[derive(Clone, Default)]
pub struct Plotted {
    names: Vec<String>,
    rows: VecDeque<Vec<(usize, f64)>>,
}

impl Plotted {
    const MOST_ROWS: usize = 240;

    /// Takes the numbers of one line. One without a name is called by its place.
    fn take(&mut self, readings: Vec<ports::Reading>) {
        if readings.is_empty() {
            return;
        }
        let mut row = Vec::with_capacity(readings.len());
        for (place, reading) in readings.into_iter().enumerate() {
            let name = if reading.name.is_empty() { format!("{}", place + 1) } else { reading.name };
            row.push((column_of(&mut self.names, name), reading.value));
        }
        self.rows.push_back(row);
        if self.rows.len() <= Self::MOST_ROWS {
            return;
        }
        // A name that no row holds any more is let go, with its color. The last first: those behind it move up.
        let mut gone: Vec<usize> = self.rows.pop_front().unwrap_or_default().into_iter().map(|(at, _)| at).collect();
        gone.sort_unstable_by(|one, other| other.cmp(one));
        gone.dedup();
        for at in gone {
            if self.rows.iter().flatten().all(|(own, _)| *own != at) {
                self.names.remove(at);
                for (own, _) in self.rows.iter_mut().flatten() {
                    *own -= usize::from(*own > at);
                }
            }
        }
    }

    fn clear(&mut self) {
        self.names.clear();
        self.rows.clear();
    }

    /// The values of one name, each with the row it stands in.
    fn of(&self, name: usize) -> impl DoubleEndedIterator<Item = (usize, f64)> + '_ {
        self.rows
            .iter()
            .enumerate()
            .flat_map(move |(at, row)| row.iter().filter(move |(own, _)| *own == name).map(move |(_, value)| (at, *value)))
    }
}

/// The place of a name among those that are known. A new one goes behind them.
fn column_of(names: &mut Vec<String>, name: String) -> usize {
    names.iter().position(|known| *known == name).unwrap_or_else(|| {
        names.push(name);
        names.len() - 1
    })
}

/// The lines and the numbers as they stood when they were held.
pub struct Held {
    lines: VecDeque<String>,
    times: VecDeque<String>,
    plotted: Plotted,
    /// How many lines had come until then.
    came: u64,
}

/// How the tab shows what it heard.
#[derive(Default)]
pub struct Shown {
    /// Each line has the time of day before it at which it came.
    pub times: bool,
    /// The tab stands still. What the board writes goes on being kept.
    pub held: Option<Held>,
    /// Each name in the plotter fills the whole height by itself.
    pub own_scale: bool,
    /// How many lines came since the monitor was opened or cleared.
    pub came: u64,
}

/// The lines as a file of text, each with its time when `times` says so.
pub fn as_text<'a>(lines: impl Iterator<Item = (&'a str, &'a str)>, times: bool) -> String {
    let mut out = String::new();
    for (time, line) in lines {
        if times {
            out.push_str(time);
            out.push_str("  ");
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The numbers as a table: a row for every line that holds some, first the time it came at, then a column
/// for every name in the order they were met. A number that came without a name is called by its place.
pub fn as_table<'a>(lines: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let mut names: Vec<String> = Vec::new();
    let mut rows: Vec<(String, Vec<(usize, f64)>)> = Vec::new();
    for (time, line) in lines {
        let mut row = Vec::new();
        for (place, reading) in ports::readings(line).into_iter().enumerate() {
            let name = if reading.name.is_empty() { format!("{}", place + 1) } else { reading.name };
            row.push((column_of(&mut names, name), reading.value));
        }
        if !row.is_empty() {
            rows.push((time.to_string(), row));
        }
    }
    let mut out = String::from("time");
    for name in &names {
        out.push(',');
        // A comma or a quotation mark in a name would open another column.
        out.extend(name.chars().filter(|letter| !matches!(letter, ',' | '"')));
    }
    out.push('\n');
    for (time, row) in rows {
        out.push_str(&time);
        for column in 0..names.len() {
            out.push(',');
            if let Some((_, value)) = row.iter().find(|(own, _)| *own == column) {
                out.push_str(&value.to_string());
            }
        }
        out.push('\n');
    }
    out
}

impl App {
    /// Takes a line a board sent: keeps it to show, with the time it came at, and its numbers to plot.
    pub fn hear(&mut self, line: String) {
        self.plotted.take(ports::readings(&line));
        self.keep_line(line);
    }

    /// A line in the list, whoever wrote it.
    pub(crate) fn keep_line(&mut self, line: String) {
        self.heard.push_back(line);
        self.heard_at.push_back(liyab_core::edit::local_clock());
        self.serial.came += 1;
        while self.heard.len() > MOST_HEARD {
            self.heard.pop_front();
            self.heard_at.pop_front();
        }
    }

    /// The list and the plot are empty again, and nothing is held.
    pub fn clear_serial(&mut self) {
        self.heard.clear();
        self.heard_at.clear();
        self.plotted.clear();
        self.serial.held = None;
        self.serial.came = 0;
    }

    /// Holds the lines still, or lets them go on.
    pub fn hold_serial(&mut self) {
        self.serial.held = match self.serial.held.take() {
            Some(_) => None,
            None => Some(Held {
                lines: self.heard.clone(),
                times: self.heard_at.clone(),
                plotted: self.plotted.clone(),
                came: self.serial.came,
            }),
        };
    }

    /// Writes what the tab shows into a file: the numbers as a table when its name ends in `.csv`, and the
    /// lines as they came otherwise.
    pub fn write_serial(&mut self, path: &Path) -> Result<(), String> {
        let is_table = path.extension().is_some_and(|end| end.eq_ignore_ascii_case("csv"));
        let (lines, times) = match &self.serial.held {
            Some(held) => (&held.lines, &held.times),
            None => (&self.heard, &self.heard_at),
        };
        let each = || times.iter().map(String::as_str).zip(lines.iter().map(String::as_str));
        let (text, what) = if is_table {
            let table = as_table(each());
            let rows = table.lines().count() - 1;
            if rows == 0 {
                return Err("There are no numbers to write yet. A line such as t=24.5 h=61 holds two, and a sentence holds none.".to_string());
            }
            (table, format!("{rows} rows of numbers"))
        } else {
            (as_text(each(), self.serial.times), format!("{} lines", lines.len()))
        };
        std::fs::write(path, text).map_err(|error| format!("{} could not be written: {error}", path.display()))?;
        let name = path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
        self.note(format!("{what} are in {name} now."));
        Ok(())
    }

    /// Asks where to, and writes it there.
    fn ask_and_write_serial(&mut self) {
        let folder = self.paths.sketchbook();
        let name = format!("{}-serial.txt", self.buffer.name);
        if let Some(path) = crate::files::choose_to_write(&folder, &name) {
            if let Err(error) = self.write_serial(&path) {
                self.warn(error);
            }
        }
    }

    /// What the Serial tab shows, for a script.
    pub(crate) fn serial_says(&self) -> String {
        let mut state = match &self.monitor {
            Some(monitor) => format!("listening on {}", monitor.port),
            None => "not listening".to_string(),
        };
        if let Some(held) = &self.serial.held {
            state.push_str(&format!("; held, {} more since", self.serial.came - held.came));
        }
        if self.serial.times {
            state.push_str("; with the times");
        }
        let lines = self.serial.held.as_ref().map_or(&self.heard, |held| &held.lines);
        format!("{state}\n{}", lines.iter().map(String::as_str).collect::<Vec<_>>().join("\n"))
    }

    /// A small button of the row: its picture, and what it does when the pointer rests on it.
    fn serial_tool(&mut self, ui: &mut Ui, place: &'static str, icon: Icon, lit: bool, about: &str) -> bool {
        let look = if lit { Look::Primary } else { Look::Quiet };
        let button = widgets::button(ui, Some(icon), "", look, true).on_hover_text(about);
        self.places.insert(place, button.rect);
        button.clicked()
    }

    pub(crate) fn serial_tab(&mut self, ui: &mut Ui) {
        let open = self.monitor.is_some();
        let has_lines = !self.heard.is_empty();
        ui.horizontal(|ui| {
            // Where the row is short of room the button says one word, and what it does on its hover.
            let narrow = ui.available_width() < 640.0;
            let (label, about) = match (open, narrow) {
                (true, false) => ("Close the monitor", "Stops listening. The port is free for another program then."),
                (true, true) => ("Close", "Close the monitor: stops listening. The port is free for another program then."),
                (false, false) => ("Open the monitor", "Listens to the board on the port chosen at the top."),
                (false, true) => ("Open", "Open the monitor: listens to the board on the port chosen at the top."),
            };
            if widgets::button(ui, Some(Icon::Plug), label, Look::Quiet, true).on_hover_text(about).clicked() {
                if open {
                    self.monitor = None;
                } else {
                    self.open_monitor();
                }
            }
            if has_lines {
                let held = self.serial.held.is_some();
                let (icon, about) = if held {
                    (Icon::Play, "Go on: shows what came in the meantime, and follows the board again.")
                } else {
                    (Icon::Pause, "Hold it still, to read. What the board writes in the meantime is kept.")
                };
                if self.serial_tool(ui, "serial.hold", icon, held, about) {
                    self.hold_serial();
                }
                let times = self.serial.times;
                if self.serial_tool(ui, "serial.times", Icon::Clock, times, "Show the time of day at which each line came.") {
                    self.serial.times = !times;
                }
                if self.serial_tool(ui, "serial.save", Icon::Save, false, "Write it into a file. With .csv at the end of its name the numbers go in as a table, for a spreadsheet.") {
                    self.ask_and_write_serial();
                }
                if self.serial_tool(ui, "serial.clear", Icon::Trash, false, "Clear it: the lines and the plot are gone. The board does not notice.") {
                    self.clear_serial();
                }
            }
            let more = self.serial.held.as_ref().map(|held| self.serial.came - held.came);
            let state = match (&self.monitor, more, self.port.is_empty()) {
                (_, Some(more), _) => format!("Held still. {more} more lines since."),
                (Some(monitor), _, _) => format!("Listening on {} at {} baud.", monitor.port, monitor.baud),
                (None, _, true) => "No board is plugged in.".to_string(),
                (None, _, false) => format!("Shows what the board on {} writes with println!.", self.port),
            };
            // The row must not grow wider than the panel, because what is under it is laid
            // out from the width of this row. The field and its button take their room
            // first. The sentence gets the rest, and ends in "…" when that is not enough.
            let gap = ui.spacing().item_spacing.x;
            let field_width = if open { (ui.available_width() * 0.42).clamp(96.0, 200.0) } else { 0.0 };
            let send_width = widgets::text_width(ui, "Send", theme::medium(12.5)) + 24.0;
            let taken = if open { field_width + send_width + 4.0 * gap } else { 0.0 };
            let room = ui.available_width() - taken;
            if room >= 48.0 {
                let galley = widgets::one_line(ui, &state, theme::body(12.0), theme::TEXT_DIM, room);
                let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
                ui.painter().galley(rect.min, galley, theme::TEXT_DIM);
            }
            if open {
                // A line typed here goes to the board when Enter or Send is pressed.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let send = widgets::button(ui, None, "Send", Look::Quiet, !self.to_send.is_empty()).clicked();
                    let field = ui.add(
                        egui::TextEdit::singleline(&mut self.to_send)
                            .desired_width(field_width)
                            .hint_text("a line to send to the board"),
                    );
                    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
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
        let (heard, times, plotted) = match &self.serial.held {
            Some(held) => (&held.lines, &held.times, &held.plotted),
            None => (&self.heard, &self.heard_at, &self.plotted),
        };
        // Tools, Serial plotter gives the plot the wide part of the tab, and shows its
        // frame before any number has come, so that it is seen where they will be drawn.
        let wide = self.workspace.plot_wide;
        let has_numbers = plotted.rows.len() >= 2 || wide;
        let plot_width = if wide {
            (whole.width() * 0.66).max(160.0)
        } else if has_numbers {
            (whole.width() * 0.42).min(360.0)
        } else {
            0.0
        };
        let mut text_area = Rect::from_min_max(
            whole.min,
            pos2(whole.right() - plot_width - if has_numbers { 12.0 } else { 0.0 }, whole.bottom()),
        );
        let font = theme::mono(11.5);
        let row_height = ui.fonts(|fonts| fonts.row_height(&font));
        const ROW_GAP: f32 = 2.0;
        if !heard.is_empty() {
            // The newest line stands at the foot. The room above it is cut to whole
            // lines, so the oldest line that shows is never half a line.
            let pitch = row_height + ROW_GAP;
            let fit = ((text_area.height() + ROW_GAP) / pitch).floor().max(1.0);
            text_area.min.y = text_area.max.y - (fit * pitch - ROW_GAP).min(text_area.height());
        }
        let with_times = self.serial.times;
        let mut text_ui = ui.new_child(egui::UiBuilder::new().max_rect(text_area));
        if heard.is_empty() {
            widgets::words(&mut text_ui, "Nothing has arrived yet. A program says something with println!, as the Hello example does.", theme::body(12.5), theme::TEXT_FAINT);
        } else {
            text_ui.spacing_mut().item_spacing.y = ROW_GAP;
            egui::ScrollArea::both()
                // The lines that are held have a place of their own to scroll in: the list that
                // goes on is at its foot again when they are let go.
                .id_salt(("serial", self.serial.held.is_some()))
                .auto_shrink([false, false])
                // A list that scrolls is never made lower than 64 points unless it is told
                // otherwise, and takes them whether they are there or not. In a window
                // lower than 640 points this one has fewer: it reached under the bar at
                // the foot of the window, and the line the board wrote last stood there,
                // where nobody saw it.
                .min_scrolled_height(0.0)
                .stick_to_bottom(true)
                .show_rows(&mut text_ui, row_height, heard.len(), |ui, rows| {
                    for index in rows {
                        let line = &heard[index];
                        // What the chip said while it started is not the program's: it
                        // stands back.
                        let ink = if ports::is_start_up_note(line) { theme::TEXT_DIM } else { theme::TEXT };
                        let mut words = egui::text::LayoutJob::default();
                        if with_times {
                            let format = egui::TextFormat { font_id: font.clone(), color: theme::TEXT_FAINT, ..Default::default() };
                            words.append(&format!("{}  ", times.get(index).map_or("", String::as_str)), 0.0, format);
                        }
                        words.append(line, 0.0, egui::TextFormat { font_id: font.clone(), color: ink, ..Default::default() });
                        ui.add(egui::Label::new(words).extend());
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
    fn plot(&mut self, ui: &Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, theme::radius(8), theme::CANVAS);
        let plotted = self.serial.held.as_ref().map_or(&self.plotted, |held| &held.plotted);
        if plotted.rows.len() < 2 {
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
        let colours = [theme::EMBER, theme::BLUE, theme::GREEN, theme::VIOLET, theme::AMBER, theme::TEXT];
        let series = plotted.names.len().min(colours.len());
        let ends_of = |values: &mut dyn Iterator<Item = f64>| {
            values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)))
        };
        let (low, high) = ends_of(&mut (0..series).flat_map(|which| plotted.of(which)).map(|(_, value)| value));
        let own = self.serial.own_scale && series > 1;

        let font = theme::mono(10.5);
        let mut x = rect.left() + 10.0;
        let legend = rect.top() + 12.0;
        // The names end before the button at the right, and say when there are more of them.
        let room = rect.right() - 28.0;
        for (which, colour) in colours.iter().enumerate().take(series) {
            let name = &plotted.names[which];
            let value = plotted.of(which).next_back().map(|(_, value)| format!(" {value}")).unwrap_or_default();
            let words = format!("{name}{value}");
            let width = widgets::text_width(ui, &words, font.clone());
            if x + 10.0 + width > room && which > 0 {
                painter.text(pos2(x, legend), Align2::LEFT_CENTER, "…", font.clone(), theme::TEXT_DIM);
                break;
            }
            painter.circle_filled(pos2(x + 3.0, legend), 3.0, *colour);
            painter.text(pos2(x + 10.0, legend), Align2::LEFT_CENTER, &words, font.clone(), theme::TEXT_DIM);
            x += 10.0 + width + 12.0;
        }

        // The lines, with the top and the bottom of what is drawn at their right.
        let inner = Rect::from_min_max(
            pos2(rect.left() + 10.0, rect.top() + 28.0),
            pos2(rect.right() - 44.0, rect.bottom() - 10.0),
        );
        let count = plotted.rows.len().max(2) as f32;
        for (which, colour) in colours.iter().enumerate().take(series) {
            let (low, high) = if own { ends_of(&mut plotted.of(which).map(|(_, value)| value)) } else { (low, high) };
            let span = if (high - low).abs() < 1e-9 { 1.0 } else { high - low };
            let points: Vec<Pos2> = plotted
                .of(which)
                .map(|(index, value)| {
                    let x = inner.left() + inner.width() * index as f32 / (count - 1.0);
                    let y = inner.bottom() - inner.height() * ((value - low) / span) as f32;
                    pos2(x, y)
                })
                .collect();
            painter.add(Shape::line(points, Stroke::new(1.6, *colour)));
        }
        if !own {
            for (value, y) in [(high, inner.top()), (low, inner.bottom())] {
                painter.text(pos2(rect.right() - 8.0, y), Align2::RIGHT_CENTER, format!("{value:.1}"), font.clone(), theme::TEXT_FAINT);
            }
        }
        // With two names or more, one that is much larger than the others presses them flat. This gives
        // each the whole height.
        if series > 1 {
            let spot = Rect::from_center_size(pos2(rect.right() - 14.0, rect.top() + 13.0), vec2(20.0, 20.0));
            let button = ui.interact(spot, egui::Id::new("plot-own-scale"), Sense::click());
            let ink = if own { theme::EMBER } else if button.hovered() { theme::TEXT } else { theme::TEXT_DIM };
            if button.hovered() {
                painter.rect_filled(spot, theme::radius(5), theme::PANEL_HOVER);
            }
            icons::paint(&painter, spot.shrink(4.0), Icon::Scale, ink);
            let about = if own {
                "All on one scale again, so that they can be compared."
            } else {
                "Each on a scale of its own: a small number is not pressed flat by a large one."
            };
            let clicked = button.on_hover_text(about).clicked();
            self.places.insert("plot.scale", spot);
            if clicked {
                self.serial.own_scale = !own;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEARD: [(&str, &str); 4] = [
        ("14:03:27.512", "Hello from the board"),
        ("14:03:28.013", "t=24.5 h=61"),
        ("14:03:28.514", "t=24.6"),
        ("14:03:29.015", "h=62 light=3"),
    ];

    #[test]
    fn the_lines_go_into_a_file_as_they_came() {
        assert_eq!(as_text(HEARD.into_iter(), false), "Hello from the board\nt=24.5 h=61\nt=24.6\nh=62 light=3\n");
        assert!(as_text(HEARD.into_iter(), true).starts_with("14:03:27.512  Hello from the board\n"));
    }

    /// What the plotter holds after these lines: every name with its values in their order.
    fn drawn(lines: &[&str]) -> Vec<(String, Vec<f64>)> {
        let mut plotted = Plotted::default();
        for line in lines {
            plotted.take(ports::readings(line));
        }
        plotted
            .names
            .iter()
            .enumerate()
            .map(|(at, name)| (name.clone(), plotted.of(at).map(|(_, value)| value).collect()))
            .collect()
    }

    #[test]
    fn a_name_is_one_line_of_the_plot_whichever_line_it_is_written_in() {
        let two = [("t".to_string(), vec![24.0, 25.0]), ("h".to_string(), vec![61.0, 60.0])];
        assert_eq!(drawn(&["t=24 h=61", "t=25 h=60"]), two);
        // Two prints for two values, as a beginner writes them.
        assert_eq!(drawn(&["t=24", "h=61", "Hello", "t=25", "h=60"]), two);
        // The other way round, and one of them left out.
        assert_eq!(drawn(&["t=24 h=61", "h=60 t=25"]), two);
        assert_eq!(drawn(&["3, 4", "5"]), [("1".to_string(), vec![3.0, 5.0]), ("2".to_string(), vec![4.0])]);
    }

    #[test]
    fn a_name_that_is_no_longer_written_leaves_the_plot() {
        let mut plotted = Plotted::default();
        plotted.take(ports::readings("t=1 p=1013"));
        for round in 0..Plotted::MOST_ROWS {
            plotted.take(ports::readings(&format!("h={round}")));
        }
        assert_eq!(plotted.names, ["h"]);
        assert_eq!(plotted.rows.len(), Plotted::MOST_ROWS);
        assert_eq!(plotted.of(0).next_back(), Some((Plotted::MOST_ROWS - 1, 239.0)));
        assert_eq!(plotted.of(0).count(), Plotted::MOST_ROWS);
    }

    #[test]
    fn the_numbers_go_into_a_table_with_a_column_for_each_name() {
        assert_eq!(
            as_table(HEARD.into_iter()),
            "time,t,h,light\n14:03:28.013,24.5,61,\n14:03:28.514,24.6,,\n14:03:29.015,,62,3\n"
        );
        // Numbers without a name are called by their place in the line.
        assert_eq!(as_table([("10:00:00.000", "3, 4.25, 7")].into_iter()), "time,1,2,3\n10:00:00.000,3,4.25,7\n");
        assert_eq!(as_table([("10:00:00.000", "nothing to draw here")].into_iter()), "time\n");
    }
}
