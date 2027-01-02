//! The mark of Liyab and its small pictures, drawn in code.
//!
//! There are no picture files: each icon is a few strokes inside a square, so it is sharp
//! at every size and takes the color of whatever it sits on.
//!
//! The mark is L in Morse code with its dash stood up: the caret of an editor, lit.
//! The last row is the ember.

use crate::theme;
use egui::emath::GuiRounding;
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    /// A tick: check the program.
    Verify,
    /// An arrow: put the program on the board.
    Upload,
    Stop,
    Sketch,
    Examples,
    Lessons,
    Boards,
    Tools,
    Tick,
    Cross,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Search,
    Restore,
    Plus,
    Plug,
    Save,
    Play,
    Pause,
    Step,
    Back,
    Reset,
    Voice,
    Silent,
    Chat,
    Crate,
    Debug,
    Pulse,
    Spark,
    Pin,
    Link,
    Clock,
    Code,
    Radio,
    Terminal,
    Warning,
    Expand,
    /// A short line: less. Smaller text.
    Minus,
    /// A line at the foot: put the window away.
    Minimise,
    /// Two squares: step down from the whole screen into a window.
    Windowed,
    /// One square: fill the whole screen.
    FullScreen,
    /// Two walls and an arrow between them: make the text fit the width.
    FitWidth,
    /// A padlock that is shut: this port is never opened.
    Lock,
    /// A padlock that is open: this port may be used.
    Unlock,
    /// A folder: the File menu, and opening a sketch from anywhere.
    Folder,
    /// An arrow that turns back: take the last change away.
    Undo,
    /// An arrow that turns forward: put it back.
    Redo,
    /// Scissors.
    Cut,
    /// Two sheets, one over the other.
    Copy,
    /// A board with a clip: what was copied, put in.
    Paste,
    /// A frame with its inside filled: all of it.
    SelectAll,
    /// An arrow to one of several lines.
    GoToLine,
    /// The two strokes a comment begins with.
    Comment,
    /// Lines with an arrow that pushes them in, and one that pulls them out.
    IndentMore,
    IndentLess,
    /// A wand with a spark: tidy the program.
    Format,
    /// Two arrows, one each way: one text for another.
    Replace,
    /// A pencil: another name.
    Rename,
    /// A bin.
    Trash,
    /// A box with a lid: the sketch packed into one file.
    Archive,
    /// A ring with an i in it.
    Info,
    /// A ring with a question mark in it.
    Help,
    /// A door and an arrow out of it: leave.
    Door,
    /// Three dots: more to choose from.
    More,
    /// A filled dot: the program stops here.
    Breakpoint,
    /// An arrow up to a bar: run as far as this line.
    RunTo,
    /// Three dots each with a line: the parts of a sketch, listed.
    Symbols,
    /// A lamp.
    Bulb,
    /// A push button with an arrow on it.
    Button,
    /// A knob with its pointer.
    Dial,
    /// A thermometer.
    Thermometer,
    /// A screen on its foot.
    Display,
    /// A wheel with teeth.
    Motor,
    /// A ruler.
    Ruler,
    /// The three arcs of a radio signal over a dot.
    Wifi,
    /// Two arrows side by side: two things at once.
    Tasks,
    /// A crescent: sleep.
    Moon,
    /// A board of holes to put parts in.
    Breadboard,
    /// A keyboard.
    Keys,
    /// An eye: look inside.
    Eye,
    /// An arrow to a dot: go to where it is written.
    Target,
    /// A pan on a foot: weight, and what else is weighed out.
    Scale,
    /// A sun.
    Sun,
    /// A hand with its thumb up: it helped.
    ThumbUp,
    /// The same, turned over: not this.
    ThumbDown,
}

/// A point inside the square of an icon, from nought to one both ways.
fn at(rect: Rect, x: f32, y: f32) -> Pos2 {
    pos2(
        rect.left() + rect.width() * x,
        rect.top() + rect.height() * y,
    )
}

fn line(painter: &Painter, rect: Rect, points: &[(f32, f32)], stroke: Stroke) {
    let points: Vec<Pos2> = points.iter().map(|(x, y)| at(rect, *x, *y)).collect();
    painter.add(Shape::line(points, stroke));
}

fn closed(painter: &Painter, rect: Rect, points: &[(f32, f32)], stroke: Stroke) {
    let points: Vec<Pos2> = points.iter().map(|(x, y)| at(rect, *x, *y)).collect();
    painter.add(Shape::closed_line(points, stroke));
}

/// Draws an icon to fill a square.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let width = (rect.width() / 11.0).clamp(1.2, 2.0);
    let stroke = Stroke::new(width, color);
    match icon {
        Icon::ChevronUp => line(
            painter,
            rect,
            &[(0.17, 0.65), (0.5, 0.32), (0.83, 0.65)],
            stroke,
        ),
        Icon::Search => {
            painter.circle_stroke(at(rect, 0.426, 0.426), rect.width() * 0.3, stroke);
            line(painter, rect, &[(0.65, 0.65), (0.91, 0.91)], stroke);
        }
        Icon::Restore => {
            for (sx, sy) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                let x = 0.5 + sx * 0.12;
                let y = 0.5 + sy * 0.12;
                line(
                    painter,
                    rect,
                    &[(x + sx * 0.26, y), (x, y), (x, y + sy * 0.26)],
                    stroke,
                );
            }
        }
        Icon::Verify | Icon::Tick => line(
            painter,
            rect,
            &[(0.18, 0.54), (0.41, 0.76), (0.83, 0.26)],
            stroke,
        ),
        Icon::Upload => {
            line(painter, rect, &[(0.14, 0.5), (0.84, 0.5)], stroke);
            line(
                painter,
                rect,
                &[(0.56, 0.22), (0.84, 0.5), (0.56, 0.78)],
                stroke,
            );
        }
        Icon::Stop => {
            let square = Rect::from_min_max(at(rect, 0.26, 0.26), at(rect, 0.74, 0.74));
            painter.rect_filled(square, theme::radius(2), color);
        }
        Icon::Sketch => {
            closed(
                painter,
                rect,
                &[
                    (0.24, 0.12),
                    (0.6, 0.12),
                    (0.78, 0.3),
                    (0.78, 0.88),
                    (0.24, 0.88),
                ],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.6, 0.12), (0.6, 0.3), (0.78, 0.3)],
                stroke,
            );
            line(painter, rect, &[(0.36, 0.52), (0.66, 0.52)], stroke);
            line(painter, rect, &[(0.36, 0.7), (0.58, 0.7)], stroke);
        }
        Icon::Examples => {
            closed(
                painter,
                rect,
                &[(0.14, 0.34), (0.5, 0.16), (0.86, 0.34), (0.5, 0.52)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.14, 0.52), (0.5, 0.7), (0.86, 0.52)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.14, 0.7), (0.5, 0.88), (0.86, 0.7)],
                stroke,
            );
        }
        Icon::Lessons => {
            line(painter, rect, &[(0.5, 0.3), (0.5, 0.84)], stroke);
            closed(
                painter,
                rect,
                &[
                    (0.5, 0.3),
                    (0.3, 0.2),
                    (0.1, 0.24),
                    (0.1, 0.76),
                    (0.3, 0.72),
                    (0.5, 0.84),
                ],
                stroke,
            );
            closed(
                painter,
                rect,
                &[
                    (0.5, 0.3),
                    (0.7, 0.2),
                    (0.9, 0.24),
                    (0.9, 0.76),
                    (0.7, 0.72),
                    (0.5, 0.84),
                ],
                stroke,
            );
        }
        Icon::Boards => {
            closed(
                painter,
                rect,
                &[(0.3, 0.3), (0.7, 0.3), (0.7, 0.7), (0.3, 0.7)],
                stroke,
            );
            for step in [0.4, 0.6] {
                line(painter, rect, &[(step, 0.12), (step, 0.3)], stroke);
                line(painter, rect, &[(step, 0.7), (step, 0.88)], stroke);
                line(painter, rect, &[(0.12, step), (0.3, step)], stroke);
                line(painter, rect, &[(0.7, step), (0.88, step)], stroke);
            }
        }
        Icon::Tools => {
            for (y, knob) in [(0.26, 0.64), (0.5, 0.34), (0.74, 0.58)] {
                line(painter, rect, &[(0.12, y), (0.88, y)], stroke);
                painter.circle_filled(at(rect, knob, y), rect.width() * 0.09, color);
            }
        }
        Icon::Cross => {
            line(painter, rect, &[(0.24, 0.24), (0.76, 0.76)], stroke);
            line(painter, rect, &[(0.76, 0.24), (0.24, 0.76)], stroke);
        }
        Icon::Minus => line(painter, rect, &[(0.2, 0.5), (0.8, 0.5)], stroke),
        Icon::Minimise => line(painter, rect, &[(0.2, 0.76), (0.8, 0.76)], stroke),
        Icon::Windowed => {
            line(
                painter,
                rect,
                &[(0.36, 0.3), (0.36, 0.18), (0.82, 0.18), (0.82, 0.64), (0.7, 0.64)],
                stroke,
            );
            closed(
                painter,
                rect,
                &[(0.18, 0.36), (0.64, 0.36), (0.64, 0.82), (0.18, 0.82)],
                stroke,
            );
        }
        Icon::FullScreen => closed(
            painter,
            rect,
            &[(0.2, 0.22), (0.8, 0.22), (0.8, 0.78), (0.2, 0.78)],
            stroke,
        ),
        Icon::Lock | Icon::Unlock => {
            // The body, and the bow over it. The bow of an open one has let go on the right.
            closed(
                painter,
                rect,
                &[(0.22, 0.46), (0.78, 0.46), (0.78, 0.88), (0.22, 0.88)],
                stroke,
            );
            let right_end = if matches!(icon, Icon::Lock) { 0.46 } else { 0.3 };
            line(
                painter,
                rect,
                &[
                    (0.33, 0.46),
                    (0.33, 0.28),
                    (0.41, 0.16),
                    (0.59, 0.16),
                    (0.67, 0.28),
                    (0.67, right_end),
                ],
                stroke,
            );
            line(painter, rect, &[(0.5, 0.6), (0.5, 0.74)], stroke);
        }
        Icon::FitWidth => {
            line(painter, rect, &[(0.1, 0.2), (0.1, 0.8)], stroke);
            line(painter, rect, &[(0.9, 0.2), (0.9, 0.8)], stroke);
            line(painter, rect, &[(0.26, 0.5), (0.74, 0.5)], stroke);
            line(painter, rect, &[(0.4, 0.36), (0.26, 0.5), (0.4, 0.64)], stroke);
            line(painter, rect, &[(0.6, 0.36), (0.74, 0.5), (0.6, 0.64)], stroke);
        }
        Icon::ChevronRight => line(
            painter,
            rect,
            &[(0.38, 0.24), (0.64, 0.5), (0.38, 0.76)],
            stroke,
        ),
        Icon::ChevronDown => line(
            painter,
            rect,
            &[(0.24, 0.38), (0.5, 0.64), (0.76, 0.38)],
            stroke,
        ),
        Icon::Plus => {
            line(painter, rect, &[(0.5, 0.2), (0.5, 0.8)], stroke);
            line(painter, rect, &[(0.2, 0.5), (0.8, 0.5)], stroke);
        }
        Icon::Plug => {
            closed(
                painter,
                rect,
                &[
                    (0.3, 0.34),
                    (0.7, 0.34),
                    (0.7, 0.56),
                    (0.5, 0.72),
                    (0.3, 0.56),
                ],
                stroke,
            );
            line(painter, rect, &[(0.4, 0.14), (0.4, 0.34)], stroke);
            line(painter, rect, &[(0.6, 0.14), (0.6, 0.34)], stroke);
            line(painter, rect, &[(0.5, 0.72), (0.5, 0.9)], stroke);
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![
                    at(rect, 0.23, 0.12),
                    at(rect, 0.85, 0.5),
                    at(rect, 0.23, 0.88),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            for x in [0.34, 0.66] {
                line(
                    painter,
                    rect,
                    &[(x, 0.22), (x, 0.78)],
                    Stroke::new(width * 1.7, color),
                );
            }
        }
        Icon::Back | Icon::Step => {
            let end = if icon == Icon::Step { 0.87 } else { 0.13 };
            let mid = if icon == Icon::Step { 0.66 } else { 0.34 };
            closed(
                painter,
                rect,
                &[(1.0 - end, 0.17), (mid, 0.5), (1.0 - end, 0.83)],
                stroke,
            );
            line(painter, rect, &[(end, 0.17), (end, 0.83)], stroke);
        }
        Icon::Reset => {
            line(
                painter,
                rect,
                &[
                    (0.16, 0.34),
                    (0.36, 0.15),
                    (0.62, 0.14),
                    (0.83, 0.32),
                    (0.88, 0.57),
                    (0.73, 0.79),
                    (0.51, 0.88),
                    (0.22, 0.76),
                ],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.14, 0.11), (0.14, 0.39), (0.42, 0.39)],
                stroke,
            );
        }
        Icon::Voice | Icon::Silent => {
            closed(
                painter,
                rect,
                &[
                    (0.08, 0.38),
                    (0.25, 0.38),
                    (0.48, 0.18),
                    (0.48, 0.82),
                    (0.25, 0.62),
                    (0.08, 0.62),
                ],
                stroke,
            );
            if icon == Icon::Voice {
                line(
                    painter,
                    rect,
                    &[(0.63, 0.34), (0.7, 0.5), (0.63, 0.66)],
                    stroke,
                );
                line(
                    painter,
                    rect,
                    &[(0.78, 0.19), (0.9, 0.38), (0.9, 0.62), (0.78, 0.81)],
                    stroke,
                );
            } else {
                line(painter, rect, &[(0.66, 0.38), (0.9, 0.62)], stroke);
                line(painter, rect, &[(0.66, 0.62), (0.9, 0.38)], stroke);
            }
        }
        Icon::Chat => {
            painter.rect_stroke(
                rect.shrink(rect.width() * 0.1),
                theme::radius(4),
                stroke,
                egui::StrokeKind::Inside,
            );
            for x in [0.32, 0.5, 0.68] {
                painter.circle_filled(at(rect, x, 0.5), width * 0.67, color);
            }
        }
        Icon::Crate => {
            closed(
                painter,
                rect,
                &[
                    (0.5, 0.08),
                    (0.87, 0.28),
                    (0.87, 0.71),
                    (0.5, 0.92),
                    (0.13, 0.71),
                    (0.13, 0.28),
                ],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.13, 0.28), (0.5, 0.5), (0.87, 0.28)],
                stroke,
            );
            line(painter, rect, &[(0.5, 0.5), (0.5, 0.92)], stroke);
            line(painter, rect, &[(0.31, 0.18), (0.68, 0.39)], stroke);
        }
        Icon::Debug => {
            let r = Rect::from_min_max(at(rect, 0.27, 0.23), at(rect, 0.73, 0.87));
            painter.rect_stroke(r, theme::radius(5), stroke, egui::StrokeKind::Middle);
            line(painter, rect, &[(0.5, 0.5), (0.5, 0.85)], stroke);
            for (x, y) in [(0.27, 0.07), (0.73, 0.93)] {
                for v in [0.36, 0.54, 0.72] {
                    line(
                        painter,
                        rect,
                        &[(x, v), (y, 0.5 + 1.55 * (v - 0.5))],
                        stroke,
                    );
                }
                line(
                    painter,
                    rect,
                    &[(x, 0.07), (0.5 + (x - 0.5) * 0.4, 0.23)],
                    stroke,
                );
            }
        }
        Icon::Pulse => line(
            painter,
            rect,
            &[
                (0.04, 0.5),
                (0.26, 0.5),
                (0.38, 0.12),
                (0.57, 0.88),
                (0.69, 0.5),
                (0.96, 0.5),
            ],
            stroke,
        ),
        Icon::Spark => {
            closed(
                painter,
                rect,
                &[
                    (0.44, 0.15),
                    (0.55, 0.45),
                    (0.81, 0.55),
                    (0.55, 0.65),
                    (0.44, 0.94),
                    (0.33, 0.65),
                    (0.06, 0.55),
                    (0.33, 0.45),
                ],
                stroke,
            );
            line(painter, rect, &[(0.78, 0.04), (0.78, 0.29)], stroke);
            line(painter, rect, &[(0.66, 0.17), (0.9, 0.17)], stroke);
        }
        Icon::Pin => {
            painter.circle_stroke(at(rect, 0.5, 0.5), rect.width() * 0.26, stroke);
            for x in [0.33, 0.67] {
                line(painter, rect, &[(x, 0.69), (x, 0.95)], stroke);
            }
            for x in [0.16, 0.5, 0.84] {
                line(
                    painter,
                    rect,
                    &[(x, 0.06), (0.5 + (x - 0.5) * 0.8, 0.16)],
                    stroke,
                );
            }
        }
        Icon::Link => {
            line(painter, rect, &[(0.35, 0.65), (0.65, 0.35)], stroke);
            line(
                painter,
                rect,
                &[
                    (0.43, 0.28),
                    (0.6, 0.11),
                    (0.79, 0.11),
                    (0.89, 0.21),
                    (0.89, 0.4),
                    (0.72, 0.57),
                ],
                stroke,
            );
            line(
                painter,
                rect,
                &[
                    (0.57, 0.72),
                    (0.4, 0.89),
                    (0.21, 0.89),
                    (0.11, 0.79),
                    (0.11, 0.6),
                    (0.28, 0.43),
                ],
                stroke,
            );
        }
        Icon::ThumbUp | Icon::ThumbDown => {
            let is_up = icon == Icon::ThumbUp;
            let turned = |points: &[(f32, f32)]| -> Vec<(f32, f32)> { points.iter().map(|&(x, y)| (x, if is_up { y } else { 1.0 - y })).collect() };
            line(painter, rect, &turned(&[(0.1, 0.45), (0.26, 0.45), (0.26, 0.87), (0.1, 0.87), (0.1, 0.45)]), stroke);
            line(
                painter,
                rect,
                &turned(&[(0.26, 0.5), (0.43, 0.13), (0.53, 0.13), (0.58, 0.23), (0.54, 0.42), (0.85, 0.42), (0.91, 0.51), (0.83, 0.8), (0.75, 0.87), (0.26, 0.87)]),
                stroke,
            );
        }
        Icon::Clock => {
            painter.circle_stroke(rect.center(), rect.width() * 0.38, stroke);
            line(
                painter,
                rect,
                &[(0.5, 0.26), (0.5, 0.5), (0.68, 0.59)],
                stroke,
            );
        }
        Icon::Code => {
            line(
                painter,
                rect,
                &[(0.31, 0.26), (0.09, 0.5), (0.31, 0.74)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.69, 0.26), (0.91, 0.5), (0.69, 0.74)],
                stroke,
            );
            line(painter, rect, &[(0.4, 0.88), (0.6, 0.12)], stroke);
        }
        Icon::Radio => {
            for w in [0.2, 0.39] {
                line(
                    painter,
                    rect,
                    &[
                        (0.5 - w, 0.65 - w * 0.68),
                        (0.5 - w * 0.48, 0.65 - w * 1.03),
                        (0.5, 0.65 - w * 1.13),
                        (0.5 + w * 0.48, 0.65 - w * 1.03),
                        (0.5 + w, 0.65 - w * 0.68),
                    ],
                    stroke,
                );
            }
            painter.circle_filled(at(rect, 0.5, 0.75), width * 0.91, color);
        }
        Icon::Terminal => {
            line(
                painter,
                rect,
                &[(0.12, 0.23), (0.39, 0.5), (0.12, 0.77)],
                stroke,
            );
            line(painter, rect, &[(0.46, 0.77), (0.87, 0.77)], stroke);
        }
        Icon::Warning => {
            closed(
                painter,
                rect,
                &[(0.5, 0.1), (0.92, 0.84), (0.08, 0.84)],
                stroke,
            );
            line(painter, rect, &[(0.5, 0.37), (0.5, 0.54)], stroke);
            painter.circle_filled(at(rect, 0.5, 0.68), width * 0.53, color);
        }
        Icon::Expand => {
            line(
                painter,
                rect,
                &[(0.12, 0.42), (0.12, 0.12), (0.42, 0.12)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.88, 0.58), (0.88, 0.88), (0.58, 0.88)],
                stroke,
            );
        }
        Icon::Folder => {
            // The tab of a folder at the top left, and the folder under it.
            closed(
                painter,
                rect,
                &[
                    (0.12, 0.22),
                    (0.4, 0.22),
                    (0.5, 0.36),
                    (0.88, 0.36),
                    (0.88, 0.82),
                    (0.12, 0.82),
                ],
                stroke,
            );
        }
        Icon::Save => {
            closed(
                painter,
                rect,
                &[
                    (0.16, 0.16),
                    (0.7, 0.16),
                    (0.84, 0.3),
                    (0.84, 0.84),
                    (0.16, 0.84),
                ],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.32, 0.84), (0.32, 0.56), (0.68, 0.56), (0.68, 0.84)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.34, 0.16), (0.34, 0.34), (0.6, 0.34), (0.6, 0.16)],
                stroke,
            );
        }
        Icon::Undo | Icon::Redo => {
            // The arrow of undo turns back to the left. Redo is the same, seen in a mirror.
            let side = |x: f32| if matches!(icon, Icon::Undo) { x } else { 1.0 - x };
            line(
                painter,
                rect,
                &[(side(0.4), 0.2), (side(0.2), 0.4), (side(0.4), 0.6)],
                stroke,
            );
            line(
                painter,
                rect,
                &[
                    (side(0.2), 0.4),
                    (side(0.6), 0.4),
                    (side(0.76), 0.48),
                    (side(0.82), 0.62),
                    (side(0.76), 0.76),
                    (side(0.6), 0.82),
                    (side(0.38), 0.82),
                ],
                stroke,
            );
        }
        Icon::Cut => {
            painter.circle_stroke(at(rect, 0.28, 0.76), rect.width() * 0.12, stroke);
            painter.circle_stroke(at(rect, 0.72, 0.76), rect.width() * 0.12, stroke);
            line(painter, rect, &[(0.36, 0.67), (0.76, 0.14)], stroke);
            line(painter, rect, &[(0.64, 0.67), (0.24, 0.14)], stroke);
        }
        Icon::Copy => {
            closed(
                painter,
                rect,
                &[(0.36, 0.34), (0.86, 0.34), (0.86, 0.88), (0.36, 0.88)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.64, 0.34), (0.64, 0.12), (0.14, 0.12), (0.14, 0.66), (0.36, 0.66)],
                stroke,
            );
        }
        Icon::Paste => {
            closed(
                painter,
                rect,
                &[(0.2, 0.22), (0.8, 0.22), (0.8, 0.9), (0.2, 0.9)],
                stroke,
            );
            closed(
                painter,
                rect,
                &[(0.38, 0.12), (0.62, 0.12), (0.62, 0.3), (0.38, 0.3)],
                stroke,
            );
            line(painter, rect, &[(0.36, 0.54), (0.64, 0.54)], stroke);
            line(painter, rect, &[(0.36, 0.72), (0.56, 0.72)], stroke);
        }
        Icon::SelectAll => {
            closed(
                painter,
                rect,
                &[(0.14, 0.14), (0.86, 0.14), (0.86, 0.86), (0.14, 0.86)],
                stroke,
            );
            painter.rect_filled(
                Rect::from_min_max(at(rect, 0.32, 0.32), at(rect, 0.68, 0.68)),
                theme::radius(1),
                color,
            );
        }
        Icon::GoToLine => {
            for y in [0.26, 0.5, 0.74] {
                line(painter, rect, &[(0.48, y), (0.88, y)], stroke);
            }
            line(painter, rect, &[(0.1, 0.5), (0.34, 0.5)], stroke);
            line(painter, rect, &[(0.24, 0.38), (0.36, 0.5), (0.24, 0.62)], stroke);
        }
        Icon::Comment => {
            line(painter, rect, &[(0.18, 0.84), (0.44, 0.16)], stroke);
            line(painter, rect, &[(0.52, 0.84), (0.78, 0.16)], stroke);
        }
        Icon::IndentMore | Icon::IndentLess => {
            line(painter, rect, &[(0.12, 0.18), (0.88, 0.18)], stroke);
            line(painter, rect, &[(0.48, 0.4), (0.88, 0.4)], stroke);
            line(painter, rect, &[(0.48, 0.62), (0.88, 0.62)], stroke);
            line(painter, rect, &[(0.12, 0.84), (0.88, 0.84)], stroke);
            if matches!(icon, Icon::IndentMore) {
                line(painter, rect, &[(0.14, 0.38), (0.3, 0.51), (0.14, 0.64)], stroke);
            } else {
                line(painter, rect, &[(0.3, 0.38), (0.14, 0.51), (0.3, 0.64)], stroke);
            }
        }
        Icon::Format => {
            line(painter, rect, &[(0.14, 0.88), (0.6, 0.42)], stroke);
            line(painter, rect, &[(0.72, 0.1), (0.72, 0.36)], stroke);
            line(painter, rect, &[(0.59, 0.23), (0.85, 0.23)], stroke);
            line(painter, rect, &[(0.86, 0.52), (0.86, 0.68)], stroke);
            line(painter, rect, &[(0.78, 0.6), (0.94, 0.6)], stroke);
        }
        Icon::Replace => {
            line(painter, rect, &[(0.14, 0.34), (0.86, 0.34)], stroke);
            line(painter, rect, &[(0.7, 0.18), (0.86, 0.34), (0.7, 0.5)], stroke);
            line(painter, rect, &[(0.86, 0.68), (0.14, 0.68)], stroke);
            line(painter, rect, &[(0.3, 0.52), (0.14, 0.68), (0.3, 0.84)], stroke);
        }
        Icon::Rename => {
            closed(
                painter,
                rect,
                &[(0.14, 0.86), (0.2, 0.64), (0.66, 0.18), (0.82, 0.34), (0.36, 0.8)],
                stroke,
            );
            line(painter, rect, &[(0.55, 0.29), (0.71, 0.45)], stroke);
        }
        Icon::Trash => {
            line(painter, rect, &[(0.14, 0.28), (0.86, 0.28)], stroke);
            line(
                painter,
                rect,
                &[(0.38, 0.28), (0.38, 0.14), (0.62, 0.14), (0.62, 0.28)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.24, 0.28), (0.3, 0.9), (0.7, 0.9), (0.76, 0.28)],
                stroke,
            );
            line(painter, rect, &[(0.42, 0.44), (0.43, 0.74)], stroke);
            line(painter, rect, &[(0.58, 0.44), (0.57, 0.74)], stroke);
        }
        Icon::Archive => {
            closed(
                painter,
                rect,
                &[(0.12, 0.18), (0.88, 0.18), (0.88, 0.38), (0.12, 0.38)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.2, 0.38), (0.2, 0.86), (0.8, 0.86), (0.8, 0.38)],
                stroke,
            );
            line(painter, rect, &[(0.4, 0.56), (0.6, 0.56)], stroke);
        }
        Icon::Info | Icon::Help => {
            painter.circle_stroke(at(rect, 0.5, 0.5), rect.width() * 0.4, stroke);
            if matches!(icon, Icon::Info) {
                line(painter, rect, &[(0.5, 0.46), (0.5, 0.72)], stroke);
                painter.circle_filled(at(rect, 0.5, 0.31), width * 0.6, color);
            } else {
                line(
                    painter,
                    rect,
                    &[(0.38, 0.4), (0.41, 0.31), (0.5, 0.27), (0.59, 0.31), (0.62, 0.4), (0.5, 0.52), (0.5, 0.6)],
                    stroke,
                );
                painter.circle_filled(at(rect, 0.5, 0.73), width * 0.6, color);
            }
        }
        Icon::Door => {
            line(
                painter,
                rect,
                &[(0.52, 0.14), (0.18, 0.14), (0.18, 0.86), (0.52, 0.86)],
                stroke,
            );
            line(painter, rect, &[(0.4, 0.5), (0.88, 0.5)], stroke);
            line(painter, rect, &[(0.72, 0.34), (0.88, 0.5), (0.72, 0.66)], stroke);
        }
        Icon::More => {
            for x in [0.2, 0.5, 0.8] {
                painter.circle_filled(at(rect, x, 0.5), rect.width() * 0.085, color);
            }
        }
        Icon::Breakpoint => {
            painter.circle_filled(at(rect, 0.5, 0.5), rect.width() * 0.3, color);
        }
        Icon::RunTo => {
            line(painter, rect, &[(0.1, 0.5), (0.62, 0.5)], stroke);
            line(painter, rect, &[(0.46, 0.32), (0.64, 0.5), (0.46, 0.68)], stroke);
            line(painter, rect, &[(0.84, 0.16), (0.84, 0.84)], stroke);
        }
        Icon::Symbols => {
            for y in [0.24, 0.5, 0.76] {
                painter.circle_filled(at(rect, 0.18, y), rect.width() * 0.07, color);
                line(painter, rect, &[(0.38, y), (0.88, y)], stroke);
            }
        }
        Icon::Bulb => {
            painter.circle_stroke(at(rect, 0.5, 0.4), rect.width() * 0.28, stroke);
            line(painter, rect, &[(0.4, 0.66), (0.4, 0.76), (0.6, 0.76), (0.6, 0.66)], stroke);
            line(painter, rect, &[(0.43, 0.9), (0.57, 0.9)], stroke);
        }
        Icon::Button => {
            closed(
                painter,
                rect,
                &[(0.14, 0.62), (0.86, 0.62), (0.86, 0.86), (0.14, 0.86)],
                stroke,
            );
            line(
                painter,
                rect,
                &[(0.32, 0.62), (0.32, 0.44), (0.68, 0.44), (0.68, 0.62)],
                stroke,
            );
            line(painter, rect, &[(0.5, 0.1), (0.5, 0.3)], stroke);
            line(painter, rect, &[(0.4, 0.21), (0.5, 0.31), (0.6, 0.21)], stroke);
        }
        Icon::Dial => {
            painter.circle_stroke(at(rect, 0.5, 0.52), rect.width() * 0.36, stroke);
            line(painter, rect, &[(0.5, 0.52), (0.68, 0.3)], stroke);
            painter.circle_filled(at(rect, 0.5, 0.52), width * 0.7, color);
        }
        Icon::Thermometer => {
            line(
                painter,
                rect,
                &[(0.41, 0.6), (0.41, 0.16), (0.5, 0.1), (0.59, 0.16), (0.59, 0.6)],
                stroke,
            );
            painter.circle_stroke(at(rect, 0.5, 0.73), rect.width() * 0.17, stroke);
            line(painter, rect, &[(0.5, 0.38), (0.5, 0.7)], stroke);
            painter.circle_filled(at(rect, 0.5, 0.73), rect.width() * 0.07, color);
        }
        Icon::Display => {
            closed(
                painter,
                rect,
                &[(0.1, 0.18), (0.9, 0.18), (0.9, 0.7), (0.1, 0.7)],
                stroke,
            );
            line(painter, rect, &[(0.5, 0.7), (0.5, 0.86)], stroke);
            line(painter, rect, &[(0.32, 0.87), (0.68, 0.87)], stroke);
            line(painter, rect, &[(0.24, 0.36), (0.58, 0.36)], stroke);
            line(painter, rect, &[(0.24, 0.52), (0.44, 0.52)], stroke);
        }
        Icon::Motor => {
            painter.circle_stroke(at(rect, 0.5, 0.5), rect.width() * 0.24, stroke);
            painter.circle_filled(at(rect, 0.5, 0.5), width * 0.7, color);
            for tooth in 0..8 {
                let turn = tooth as f32 * std::f32::consts::TAU / 8.0;
                let (sin, cos) = turn.sin_cos();
                line(
                    painter,
                    rect,
                    &[(0.5 + cos * 0.29, 0.5 + sin * 0.29), (0.5 + cos * 0.42, 0.5 + sin * 0.42)],
                    stroke,
                );
            }
        }
        Icon::Ruler => {
            closed(
                painter,
                rect,
                &[(0.08, 0.34), (0.92, 0.34), (0.92, 0.66), (0.08, 0.66)],
                stroke,
            );
            for (x, deep) in [(0.25, 0.48), (0.42, 0.54), (0.58, 0.48), (0.75, 0.54)] {
                line(painter, rect, &[(x, 0.34), (x, deep)], stroke);
            }
        }
        Icon::Wifi => {
            for reach in [0.2f32, 0.4, 0.6] {
                let points: Vec<(f32, f32)> = (0..=6)
                    .map(|step| {
                        let turn = (225.0 + 15.0 * step as f32).to_radians();
                        (0.5 + reach * turn.cos(), 0.82 + reach * turn.sin())
                    })
                    .collect();
                line(painter, rect, &points, stroke);
            }
            painter.circle_filled(at(rect, 0.5, 0.82), width * 0.75, color);
        }
        Icon::Tasks => {
            for y in [0.32, 0.68] {
                line(painter, rect, &[(0.12, y), (0.86, y)], stroke);
                line(painter, rect, &[(0.72, y - 0.13), (0.86, y), (0.72, y + 0.13)], stroke);
            }
        }
        Icon::Moon => {
            line(
                painter,
                rect,
                &[
                    (0.62, 0.12),
                    (0.44, 0.2),
                    (0.34, 0.36),
                    (0.34, 0.56),
                    (0.44, 0.74),
                    (0.62, 0.84),
                    (0.82, 0.8),
                    (0.66, 0.68),
                    (0.58, 0.5),
                    (0.6, 0.3),
                    (0.7, 0.16),
                    (0.62, 0.12),
                ],
                stroke,
            );
        }
        Icon::Breadboard => {
            closed(
                painter,
                rect,
                &[(0.08, 0.22), (0.92, 0.22), (0.92, 0.78), (0.08, 0.78)],
                stroke,
            );
            for x in [0.26, 0.42, 0.58, 0.74] {
                for y in [0.4, 0.6] {
                    painter.circle_filled(at(rect, x, y), width * 0.55, color);
                }
            }
        }
        Icon::Keys => {
            closed(
                painter,
                rect,
                &[(0.06, 0.26), (0.94, 0.26), (0.94, 0.76), (0.06, 0.76)],
                stroke,
            );
            for x in [0.24, 0.41, 0.59, 0.76] {
                painter.circle_filled(at(rect, x, 0.42), width * 0.55, color);
            }
            line(painter, rect, &[(0.3, 0.6), (0.7, 0.6)], stroke);
        }
        Icon::Eye => {
            closed(
                painter,
                rect,
                &[
                    (0.06, 0.5),
                    (0.26, 0.3),
                    (0.5, 0.22),
                    (0.74, 0.3),
                    (0.94, 0.5),
                    (0.74, 0.7),
                    (0.5, 0.78),
                    (0.26, 0.7),
                ],
                stroke,
            );
            painter.circle_filled(at(rect, 0.5, 0.5), rect.width() * 0.11, color);
        }
        Icon::Target => {
            line(painter, rect, &[(0.08, 0.5), (0.56, 0.5)], stroke);
            line(painter, rect, &[(0.42, 0.34), (0.58, 0.5), (0.42, 0.66)], stroke);
            painter.circle_stroke(at(rect, 0.8, 0.5), rect.width() * 0.12, stroke);
        }
        Icon::Scale => {
            line(painter, rect, &[(0.5, 0.2), (0.5, 0.82)], stroke);
            line(painter, rect, &[(0.3, 0.84), (0.7, 0.84)], stroke);
            line(painter, rect, &[(0.14, 0.26), (0.86, 0.26)], stroke);
            line(painter, rect, &[(0.06, 0.52), (0.14, 0.28), (0.3, 0.52), (0.06, 0.52)], stroke);
            line(painter, rect, &[(0.7, 0.52), (0.86, 0.28), (0.94, 0.52), (0.7, 0.52)], stroke);
        }
        Icon::Sun => {
            painter.circle_stroke(at(rect, 0.5, 0.5), rect.width() * 0.19, stroke);
            for ray in 0..8 {
                let turn = ray as f32 * std::f32::consts::TAU / 8.0;
                let (sin, cos) = turn.sin_cos();
                line(
                    painter,
                    rect,
                    &[(0.5 + cos * 0.31, 0.5 + sin * 0.31), (0.5 + cos * 0.43, 0.5 + sin * 0.43)],
                    stroke,
                );
            }
        }
    }
}

/// A small picture of a board, upright, its USB socket at the top: the outline, the
/// socket, a row of pins down each side, the chip, and its light. What tells one family
/// from another is the chip and what stands at the foot: the aerial of an ESP32, the
/// chip of an RP2040 set on its corner, the two jumpers of an STM32 pill, the legs of a
/// chip that stands alone. `lit` is how bright its light is, from nought to one.
pub fn board(painter: &Painter, rect: Rect, family: liyab_core::boards::Family, ink: Color32, light: Color32, lit: f32) {
    use liyab_core::boards::Family;
    let width = (rect.width() / 16.0).clamp(1.0, 1.6);
    let stroke = Stroke::new(width, ink);
    let alone = matches!(family, Family::Avr | Family::Pic32 | Family::NoRust | Family::Other);
    if alone {
        // A chip in a case of its own, eight legs to it.
        let body = Rect::from_min_max(at(rect, 0.28, 0.16), at(rect, 0.72, 0.84));
        painter.rect_filled(body, theme::radius(2), theme::with_alpha(ink, 0.16));
        painter.rect_stroke(body, theme::radius(2), stroke, egui::StrokeKind::Inside);
        for y in [0.28, 0.42, 0.58, 0.72] {
            line(painter, rect, &[(0.12, y), (0.28, y)], stroke);
            line(painter, rect, &[(0.72, y), (0.88, y)], stroke);
        }
        painter.circle_filled(at(rect, 0.4, 0.27), width * 0.9, theme::with_alpha(light, 0.35 + 0.65 * lit));
        return;
    }
    let body = Rect::from_min_max(at(rect, 0.2, 0.1), at(rect, 0.8, 0.94));
    painter.rect_filled(body, theme::radius(3), theme::with_alpha(ink, 0.12));
    painter.rect_stroke(body, theme::radius(3), stroke, egui::StrokeKind::Inside);
    // The socket of the cable, over the top edge.
    painter.rect_filled(
        Rect::from_min_max(at(rect, 0.39, 0.04), at(rect, 0.61, 0.18)),
        theme::radius(1),
        ink,
    );
    for row in 0..5 {
        let y = 0.3 + 0.13 * row as f32;
        painter.circle_filled(at(rect, 0.29, y), width * 0.62, ink);
        painter.circle_filled(at(rect, 0.71, y), width * 0.62, ink);
    }
    match family {
        Family::Rp => {
            closed(
                painter,
                rect,
                &[(0.5, 0.4), (0.62, 0.54), (0.5, 0.68), (0.38, 0.54)],
                stroke,
            );
        }
        Family::Stm32 => {
            closed(
                painter,
                rect,
                &[(0.4, 0.46), (0.6, 0.46), (0.6, 0.7), (0.4, 0.7)],
                stroke,
            );
            line(painter, rect, &[(0.4, 0.3), (0.46, 0.3)], stroke);
            line(painter, rect, &[(0.54, 0.3), (0.6, 0.3)], stroke);
        }
        _ => {
            closed(
                painter,
                rect,
                &[(0.39, 0.36), (0.61, 0.36), (0.61, 0.6), (0.39, 0.6)],
                stroke,
            );
            // The aerial, drawn on the board as a line that turns back on itself.
            line(
                painter,
                rect,
                &[(0.38, 0.86), (0.38, 0.76), (0.46, 0.76), (0.46, 0.86), (0.54, 0.86), (0.54, 0.76), (0.62, 0.76), (0.62, 0.86)],
                stroke,
            );
        }
    }
    // Its light: a glow that is never quite out, so the picture reads as a board.
    let lamp = at(rect, 0.5, 0.25);
    if lit > 0.02 {
        painter.circle_filled(lamp, width * (1.6 + 1.4 * lit), theme::with_alpha(light, 0.18 * lit));
    }
    painter.circle_filled(lamp, width * 0.95, theme::with_alpha(light, 0.4 + 0.6 * lit));
}

/// L in Morse code: a dot, a dash, two dots. `true` is the dash.
///
/// RAMS writes its whole name, a letter to a row. Kislap writes K in one row. Liyab
/// writes L in one row and stands its dash up, so that the mark is also what is on
/// the screen while a program is being written: a caret among what has been typed.
/// The caret is the ember, and the only colored thing in the mark.
pub const CODE: [bool; 4] = [false, true, false, false];

/// The side of the tile the mark sits on, in units. A dot is one unit square and the
/// dash one wide and three high; one unit lies between two parts. That makes the mark
/// seven units wide and three high, and on a tile of 16, 32 or 64 pixels every edge
/// of it falls on a pixel.
pub const TILE: f32 = 8.0;
const LEFT: f32 = 0.5;
const TOP: f32 = 2.5;

const TILE_FILL: Color32 = Color32::from_rgb(27, 28, 35);
const TILE_EDGE: Color32 = Color32::from_rgb(52, 54, 65);

/// A dot of the mark, or its dash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// Its place in the code, from the left: the dash is the second.
    pub order: usize,
    /// Its left edge, in units from the left of the mark.
    pub from: f32,
    /// Whether it is the dash, which stands: three units high.
    pub dash: bool,
}

impl Part {
    /// Where it is on a tile.
    pub fn rect(&self, tile: Rect) -> Rect {
        let unit = tile.width() / TILE;
        let (top, high) = if self.dash { (0.0, 3.0) } else { (1.0, 1.0) };
        Rect::from_min_size(
            pos2(
                tile.left() + (LEFT + self.from) * unit,
                tile.top() + (TOP + top) * unit,
            ),
            vec2(unit, high * unit),
        )
    }

    /// The dash is the ember: the caret, lit.
    pub fn colour(&self) -> Color32 {
        if self.dash {
            theme::EMBER
        } else {
            theme::TEXT
        }
    }
}

/// The four parts of the mark, left to right, as a key sends them.
pub fn parts() -> [Part; 4] {
    let mut parts = [Part {
        order: 0,
        from: 0.0,
        dash: false,
    }; 4];
    for (order, dash) in CODE.iter().enumerate() {
        parts[order] = Part {
            order,
            from: 2.0 * order as f32,
            dash: *dash,
        };
    }
    parts
}

fn round_of(width: f32) -> egui::CornerRadius {
    egui::CornerRadius::same((width / 2.0).round().clamp(1.0, 120.0) as u8)
}

/// The dark tile the mark sits on.
pub fn tile(painter: &Painter, rect: Rect) {
    let round = egui::CornerRadius::same((rect.width() * 0.225).round().clamp(2.0, 120.0) as u8);
    painter.rect_filled(rect, round, TILE_FILL);
    painter.rect_stroke(
        rect,
        round,
        Stroke::new((rect.width() / 64.0).clamp(1.0, 2.5), TILE_EDGE),
        egui::StrokeKind::Inside,
    );
}

/// One dot, or the dash, as a pill.
pub fn pill(painter: &Painter, rect: Rect, colour: Color32) {
    painter.rect_filled(rect, round_of(rect.width().min(rect.height())), colour);
}

/// Draws the mark of Liyab on its tile, to fill a square.
pub fn logo(painter: &Painter, rect: Rect) {
    let rect = rect.round_to_pixels(painter.pixels_per_point());
    tile(painter, rect);
    for part in parts() {
        pill(painter, part.rect(rect), part.colour());
    }
}

/// The color of the icon at a point, in pixels, of an icon `size` pixels a side.
fn icon_rgb(p: Pos2, size: f32) -> [u8; 4] {
    let whole = Rect::from_min_size(Pos2::ZERO, vec2(size, size));
    // How far inside a rectangle with round corners a point is: below nought is outside.
    let inside = |rect: Rect, round: f32| {
        let reach = rect.size() / 2.0 - vec2(round, round);
        let from_centre = p - rect.center();
        let over = vec2(
            (from_centre.x.abs() - reach.x).max(0.0),
            (from_centre.y.abs() - reach.y).max(0.0),
        );
        round - over.length()
    };
    let depth = inside(whole, 0.225 * size);
    if depth < 0.0 {
        return [0; 4];
    }
    // A whole number of pixels to a unit, and the mark on whole pixels. At sixteen
    // pixels a dot is two pixels square and the caret two wide and six high.
    let unit = (size / TILE).floor().max(1.0);
    let corner = pos2(
        ((size - 7.0 * unit) / 2.0).floor(),
        ((size - 3.0 * unit) / 2.0).floor(),
    );
    let round = if unit < 3.0 { 0.0 } else { 0.5 * unit };
    for part in parts() {
        let (top, high) = if part.dash { (0.0, 3.0) } else { (1.0, 1.0) };
        let rect = Rect::from_min_size(
            corner + vec2(part.from, top) * unit,
            vec2(1.0, high) * unit,
        );
        if inside(rect, round) >= 0.0 {
            return part.colour().to_array();
        }
    }
    if depth < (size / 64.0).max(1.0) {
        TILE_EDGE.to_array()
    } else {
        TILE_FILL.to_array()
    }
}

/// The picture of the window in the taskbar: the mark, `size` pixels a side.
pub fn window_icon(size: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0usize; 4];
            for sy in 0..4 {
                for sx in 0..4 {
                    let pt = pos2((4 * x + sx) as f32 + 0.5, (4 * y + sy) as f32 + 0.5) / 4.0;
                    for (channel, value) in sum.iter_mut().zip(icon_rgb(pt, size as f32)) {
                        *channel += value as usize;
                    }
                }
            }
            let n = (sum[3] / 255).max(1);
            data.extend_from_slice(&[
                (sum[0] / n) as u8,
                (sum[1] / n) as u8,
                (sum[2] / n) as u8,
                (sum[3] / 16) as u8,
            ]);
        }
    }
    data
}

/// The mark as a Windows icon file, at the sizes Windows asks for: what the program
/// file itself shows in a folder and on the taskbar. `liyab --icon FILE` writes it, and
/// `assets/liyab.ico` is kept equal to it.
pub fn ico() -> Vec<u8> {
    const SIZES: [usize; 6] = [16, 24, 32, 48, 64, 256];
    let pictures: Vec<Vec<u8>> = SIZES
        .iter()
        .map(|&size| {
            let rgba = window_icon(size);
            if size < 256 {
                return icon_bitmap(&rgba, size);
            }
            // The largest is kept as a PNG, as Windows has had it since Vista.
            let mut png = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_raw(size as u32, size as u32, rgba)
                .expect("a square picture")
                .write_to(&mut png, image::ImageFormat::Png)
                .expect("a PNG in memory");
            png.into_inner()
        })
        .collect();
    let mut file = vec![0, 0, 1, 0];
    file.extend_from_slice(&(SIZES.len() as u16).to_le_bytes());
    let mut at = 6 + 16 * SIZES.len();
    for (size, picture) in SIZES.iter().zip(&pictures) {
        // A side of 256 is written as nought.
        let side = (*size % 256) as u8;
        file.extend_from_slice(&[side, side, 0, 0]);
        file.extend_from_slice(&1u16.to_le_bytes());
        file.extend_from_slice(&32u16.to_le_bytes());
        file.extend_from_slice(&(picture.len() as u32).to_le_bytes());
        file.extend_from_slice(&(at as u32).to_le_bytes());
        at += picture.len();
    }
    for picture in pictures {
        file.extend(picture);
    }
    file
}

/// A picture as an icon file keeps a small one: a bitmap from the bottom row up, blue
/// first, and after it a mask of one bit a pixel that the alpha makes needless.
fn icon_bitmap(rgba: &[u8], size: usize) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&(2 * size as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for y in (0..size).rev() {
        for pixel in rgba[y * size * 4..(y + 1) * size * 4].chunks_exact(4) {
            out.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    let mask_row = size.div_ceil(32) * 4;
    out.resize(out.len() + mask_row * size, 0);
    out
}

/// The mark in the middle of a clear picture, `side` points on each side.
fn mark_on(width: usize, height: usize, side: usize) -> Vec<u8> {
    let mark = window_icon(side);
    let mut picture = vec![0u8; width * height * 4];
    let left = (width - side) / 2;
    let top = (height - side) / 2;
    for y in 0..side {
        let from = y * side * 4;
        let to = ((top + y) * width + left) * 4;
        picture[to..to + side * 4].copy_from_slice(&mark[from..from + side * 4]);
    }
    picture
}

fn png(width: usize, height: usize, rgba: Vec<u8>) -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_raw(width as u32, height as u32, rgba)
        .expect("a picture of the size asked for")
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("a PNG in memory");
    png.into_inner()
}

/// The pictures a Microsoft Store package names in its manifest, each the mark as the code
/// draws it: the icon of the Start list and the taskbar at every scale and size Windows
/// asks for, the tiles with room around the mark, and the splash screen. `liyab --logos
/// FOLDER` writes them for `packaging/make-msix.ps1`. Each is (file name, width, height,
/// PNG).
pub fn store_logos() -> Vec<(String, usize, usize, Vec<u8>)> {
    let mut logos = Vec::new();
    let mut add = |name: String, width: usize, height: usize, side: usize| {
        let picture = png(width, height, mark_on(width, height, side));
        logos.push((name, width, height, picture));
    };
    // The icon itself: the mark fills it.
    for (scale, side) in [(100, 44), (125, 55), (150, 66), (200, 88), (400, 176)] {
        add(format!("Square44x44Logo.scale-{scale}.png"), side, side, side);
    }
    for side in [16, 24, 32, 48, 256] {
        add(format!("Square44x44Logo.targetsize-{side}.png"), side, side, side);
        add(format!("Square44x44Logo.targetsize-{side}_altform-unplated.png"), side, side, side);
    }
    for (scale, side) in [(100, 50), (200, 100), (400, 200)] {
        add(format!("StoreLogo.scale-{scale}.png"), side, side, side);
    }
    // Tiles: the mark with room around it, as Windows' own tiles have.
    for (scale, side) in [(100, 71), (200, 142)] {
        add(format!("Square71x71Logo.scale-{scale}.png"), side, side, side * 3 / 5);
    }
    for (scale, side) in [(100, 150), (200, 300), (400, 600)] {
        add(format!("Square150x150Logo.scale-{scale}.png"), side, side, side * 3 / 5);
    }
    for (scale, side) in [(100, 310), (200, 620)] {
        add(format!("Square310x310Logo.scale-{scale}.png"), side, side, side / 2);
    }
    for (scale, width, height) in [(100, 310, 150), (200, 620, 300)] {
        add(format!("Wide310x150Logo.scale-{scale}.png"), width, height, height * 3 / 5);
    }
    for (scale, width, height) in [(100, 620, 300), (200, 1240, 600)] {
        add(format!("SplashScreen.scale-{scale}.png"), width, height, height / 2);
    }
    logos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_store_pictures_are_the_sizes_their_names_say() {
        let logos = store_logos();
        let names: Vec<&str> = logos.iter().map(|(name, ..)| name.as_str()).collect();
        for wanted in [
            "Square44x44Logo.scale-100.png",
            "Square44x44Logo.targetsize-256_altform-unplated.png",
            "Square150x150Logo.scale-200.png",
            "Wide310x150Logo.scale-100.png",
            "StoreLogo.scale-100.png",
            "SplashScreen.scale-200.png",
        ] {
            assert!(names.contains(&wanted), "no {wanted}");
        }
        for (name, width, height, png) in &logos {
            let picture = image::load_from_memory(png).expect("a PNG");
            assert_eq!((picture.width() as usize, picture.height() as usize), (*width, *height), "{name}");
            let rgba = picture.to_rgba8();
            // The middle is the mark; a corner of a tile with room around it is clear.
            assert!(rgba.get_pixel(*width as u32 / 2, *height as u32 / 2)[3] > 0, "{name}: no mark");
            if name.starts_with("Square150") || name.starts_with("Wide") || name.starts_with("Splash") {
                assert_eq!(rgba.get_pixel(0, 0)[3], 0, "{name}: a corner is not clear");
            }
        }
    }

    #[test]
    fn the_icon_file_in_assets_is_the_mark_as_the_code_draws_it() {
        let kept: &[u8] = include_bytes!("../../../assets/liyab.ico");
        let made = ico();
        assert_eq!(&kept[..6], [0, 0, 1, 0, 6, 0], "an icon file of six pictures");
        // Every small picture of the kept file, pixel for pixel. The large one is a
        // PNG, which is compared after it is opened.
        let number = |at: usize| u32::from_le_bytes(kept[at..at + 4].try_into().unwrap()) as usize;
        for entry in 0..6 {
            let head = 6 + 16 * entry;
            let size = if kept[head] == 0 { 256 } else { kept[head] as usize };
            let (length, at) = (number(head + 8), number(head + 12));
            let picture = &kept[at..at + length];
            let expected = window_icon(size);
            if size == 256 {
                let opened = image::load_from_memory(picture).unwrap().to_rgba8();
                assert_eq!(opened.as_raw(), &expected, "256");
            } else {
                assert_eq!(picture, icon_bitmap(&expected, size), "{size}");
            }
        }
        assert_eq!(kept.len(), made.len());
    }

    #[test]
    fn the_mark_is_the_first_letter_of_the_name_in_morse_code() {
        assert!(liyab_core::NAME.starts_with('L'));
        // L is dot, dash, dot, dot.
        let drawn: String = CODE.iter().map(|dash| if *dash { '-' } else { '.' }).collect();
        assert_eq!(drawn, ".-..");
        let parts = parts();
        assert_eq!(parts.iter().filter(|part| part.dash).count(), 1, "one dash");
        assert!(parts[1].dash, "and it is the second part");
    }

    #[test]
    fn the_dash_stands_and_the_mark_is_seven_units_by_three_on_its_tile() {
        let tile = Rect::from_min_size(pos2(0.0, 0.0), vec2(64.0, 64.0));
        let mut bounds = Rect::NOTHING;
        for part in parts() {
            let rect = part.rect(tile);
            assert_eq!(rect.width(), 8.0, "every part is a unit wide");
            assert_eq!(rect.height(), if part.dash { 24.0 } else { 8.0 });
            assert_eq!(rect.center().y, 32.0, "all on one line");
            for edge in [rect.left(), rect.top(), rect.right(), rect.bottom()] {
                assert_eq!(edge.fract(), 0.0, "every edge on a pixel");
            }
            bounds = bounds.union(rect);
        }
        assert_eq!(bounds.size(), vec2(56.0, 24.0));
        assert_eq!(bounds.center(), tile.center(), "in the middle of the tile");
        // Left to right, a unit apart.
        let parts = parts();
        for pair in parts.windows(2) {
            assert_eq!(pair[1].from, pair[0].from + 2.0);
        }
    }

    #[test]
    fn the_icon_is_the_mark_with_only_its_caret_in_ember() {
        let icon = window_icon(64);
        assert_eq!(icon.len(), 64 * 64 * 4);
        let pixel = |x: usize, y: usize| -> [u8; 4] {
            icon[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4]
                .try_into()
                .unwrap()
        };
        assert_eq!(pixel(0, 0)[3], 0, "round corners");
        assert_eq!(pixel(32, 5), TILE_FILL.to_array(), "the tile above the mark");
        // A unit is eight pixels: a dot, the caret, a dot, a dot, with a unit between.
        assert_eq!(pixel(8, 32), theme::TEXT.to_array());
        assert_eq!(pixel(16, 32), TILE_FILL.to_array());
        assert_eq!(pixel(24, 32), theme::EMBER.to_array());
        assert_eq!(pixel(24, 22), theme::EMBER.to_array(), "the caret stands above the dots");
        assert_eq!(pixel(8, 22), TILE_FILL.to_array());
        assert_eq!(pixel(40, 32), theme::TEXT.to_array());
        assert_eq!(pixel(56, 32), theme::TEXT.to_array());
        let ember = icon
            .chunks_exact(4)
            .filter(|p| *p == theme::EMBER.to_array())
            .count();
        assert!((150..=192).contains(&ember), "one caret of eight by twenty-four: {ember}");

        // At sixteen pixels it is still all there, on whole pixels.
        let small = window_icon(16);
        let at = |x: usize, y: usize| -> [u8; 4] {
            small[(y * 16 + x) * 4..(y * 16 + x) * 4 + 4]
                .try_into()
                .unwrap()
        };
        assert_eq!(at(1, 7), theme::TEXT.to_array());
        assert_eq!(at(3, 7), TILE_FILL.to_array());
        assert_eq!(at(5, 5), theme::EMBER.to_array());
        assert_eq!(at(5, 10), theme::EMBER.to_array());
        assert_eq!(at(9, 7), theme::TEXT.to_array());
        assert_eq!(at(13, 8), theme::TEXT.to_array());
    }
}
