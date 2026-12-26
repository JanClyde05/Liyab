//! The wires of a part, drawn as they lie on the table.
//!
//! Round 22: "how do I connect an HC-SR04" has an answer with a pin for each leg. A list of names reads like a table, and
//! what a hand has to do is take a wire: so the legs stand at the left, the pins of the board at the right, and between
//! them runs a wire in the color people take for it. Red is plus and dark is ground, as Lia says it herself; on a bus
//! the data wire is green and the clock yellow; and every other signal has a color of its own.

use crate::theme;
use egui::epaint::CubicBezierShape;
use egui::{pos2, vec2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
use liyab_core::tutor::{Carries, Wire};

/// A dark wire on a dark window: it gets a light edge, or nobody would see it.
const GROUND: Color32 = Color32::from_rgb(66, 70, 84);
/// For the signals, one after the other.
const SIGNALS: [Color32; 5] = [theme::BLUE, theme::VIOLET, theme::EMBER, theme::GREEN, theme::AMBER];

/// The color of each wire.
fn colors(wires: &[Wire]) -> Vec<Color32> {
    let mut next = 0;
    wires
        .iter()
        .map(|wire| match wire.carries {
            Carries::Plus => theme::RED,
            Carries::Ground => GROUND,
            Carries::Elsewhere | Carries::Nothing => theme::TEXT_FAINT,
            Carries::Signal if wire.beside.starts_with("SDA") => theme::GREEN,
            Carries::Signal if wire.beside.starts_with("SCL") => theme::AMBER,
            Carries::Signal => {
                next += 1;
                SIGNALS[(next - 1) % SIGNALS.len()]
            }
        })
        .collect()
}

/// Where a wire is, a part of the way along it. It hangs a little, as wires do.
fn along(from: Pos2, to: Pos2, part: f32) -> Pos2 {
    let [a, b, c, d] = bends(from, to);
    let rest = 1.0 - part;
    let weigh = |one: f32, two: f32, three: f32, four: f32| {
        rest.powi(3) * one + 3.0 * rest.powi(2) * part * two + 3.0 * rest * part.powi(2) * three + part.powi(3) * four
    };
    pos2(weigh(a.x, b.x, c.x, d.x), weigh(a.y, b.y, c.y, d.y))
}

fn bends(from: Pos2, to: Pos2) -> [Pos2; 4] {
    let third = (to.x - from.x) / 3.0;
    let sag = 5.0;
    [from, pos2(from.x + third, from.y + sag), pos2(to.x - third, to.y + sag), to]
}

/// Draws the wires, a row for each. Gives back the place they take.
pub fn draw(ui: &mut Ui, wires: &[Wire], calm: bool) -> Rect {
    let width = ui.available_width();
    let left = (width * 0.31).clamp(58.0, 150.0);
    let gap = (width * 0.15).clamp(26.0, 70.0);
    let right = (width - left - gap).max(80.0);
    let colors = colors(wires);
    let mut all: Option<Rect> = None;
    ui.spacing_mut().item_spacing.y = 3.0;
    for (wire, color) in wires.iter().zip(colors) {
        let painter = ui.painter().clone();
        let on_the_board = matches!(wire.carries, Carries::Plus | Carries::Ground | Carries::Signal) && !wire.to.starts_with("to ");
        let leg = painter.layout(wire.leg.clone(), theme::mono_medium(11.5), theme::TEXT, left - 14.0);
        let font = if on_the_board { theme::mono_medium(11.5) } else { theme::body(12.0) };
        let ink = if wire.carries == Carries::Nothing { theme::TEXT_FAINT } else { theme::TEXT };
        let to = painter.layout(wire.to.clone(), font, ink, right - 16.0);
        let beside = (!wire.beside.is_empty()).then(|| {
            // Beside the pin where there is room, and under it where there is none.
            let room = right - to.size().x - 26.0;
            let is_beside = room >= crate::widgets::text_width(ui, &wire.beside, theme::body(11.0)) + 2.0;
            let galley = painter.layout(wire.beside.clone(), theme::body(11.0), theme::TEXT_DIM, if is_beside { room } else { right - 4.0 });
            (galley, is_beside)
        });
        let under = beside.as_ref().map_or(0.0, |(galley, is_beside)| if *is_beside { 0.0 } else { galley.size().y + 2.0 });
        let height = (leg.size().y + 7.0).max(to.size().y + 7.0 + under).max(23.0);
        let (row, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        all = Some(all.map_or(row, |seen| seen.union(row)));
        if !ui.is_rect_visible(row) {
            continue;
        }
        let first_line = row.top() + (to.size().y + 7.0).max(23.0) / 2.0;
        // The leg of the part.
        let chip = Rect::from_min_size(
            pos2(row.left() + left - leg.size().x - 14.0, first_line - (leg.size().y + 7.0) / 2.0),
            leg.size() + vec2(14.0, 7.0),
        );
        let chip = chip.translate(vec2(0.0, (row.top() - chip.top()).max(0.0)));
        painter.rect(chip, CornerRadius::same(5), theme::PANEL_RAISED, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        painter.galley(chip.min + vec2(7.0, 3.5), leg, theme::TEXT);
        // Where it goes.
        let target = Rect::from_min_size(
            pos2(row.left() + left + gap, first_line - (to.size().y + 7.0) / 2.0),
            to.size() + vec2(if on_the_board { 14.0 } else { 8.0 }, 7.0),
        );
        if on_the_board {
            painter.rect(target, CornerRadius::same(5), theme::with_alpha(color, 0.16), Stroke::new(1.0, theme::with_alpha(color, 0.75)), StrokeKind::Inside);
        }
        painter.galley(target.min + vec2(7.0, 3.5), to, ink);
        if let Some((galley, is_beside)) = beside {
            let at = if is_beside { pos2(target.right() + 7.0, first_line - galley.size().y / 2.0) } else { pos2(target.left() + 1.0, target.bottom() + 2.0) };
            painter.galley(at, galley, theme::TEXT_DIM);
        }
        // The wire between them. A leg that stays free has a short end that goes nowhere.
        let from = pos2(chip.right(), chip.center().y);
        let end = pos2(target.left(), first_line);
        if wire.carries == Carries::Nothing {
            let stop = pos2(from.x + gap * 0.35, from.y);
            painter.line_segment([from, stop], Stroke::new(2.0, theme::BORDER));
            painter.circle_stroke(stop + vec2(3.0, 0.0), 2.5, Stroke::new(1.2, theme::TEXT_FAINT));
            continue;
        }
        let points = bends(from, end);
        if color == GROUND {
            painter.add(CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, Stroke::new(4.6, theme::TEXT_FAINT)));
        }
        let hovered = response.hovered();
        painter.add(CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, Stroke::new(if hovered { 4.0 } else { 3.0 }, color)));
        for at in [from, end] {
            painter.circle_filled(at, 3.4, color);
        }
        if hovered && !calm {
            // The current runs along the wire the pointer is on.
            let time = ui.input(|input| input.time) as f32;
            for behind in 0..3 {
                let part = (time * 0.9 + behind as f32 / 3.0).fract();
                painter.circle_filled(along(from, end, part), 2.2, theme::TEXT);
            }
            ui.ctx().request_repaint();
        }
    }
    all.unwrap_or(Rect::NOTHING)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wire(leg: &str, to: &str, beside: &str, carries: Carries) -> Wire {
        Wire { leg: leg.to_string(), to: to.to_string(), beside: beside.to_string(), carries }
    }

    #[test]
    fn wires_have_the_colors_people_take_for_them() {
        let wires = [
            wire("VCC", "3V3", "", Carries::Plus),
            wire("GND", "GND", "", Carries::Ground),
            wire("SDA", "GPIO6", "SDA", Carries::Signal),
            wire("SCL", "GPIO7", "SCL, through a level shifter", Carries::Signal),
            wire("TRIG", "GPIO5", "PIN_A", Carries::Signal),
            wire("ECHO", "GPIO10", "PIN_B", Carries::Signal),
        ];
        let colors = colors(&wires);
        assert_eq!(colors[..4], [theme::RED, GROUND, theme::GREEN, theme::AMBER]);
        assert_ne!(colors[4], colors[5]);
    }

    #[test]
    fn a_wire_begins_at_the_leg_and_ends_at_the_pin() {
        let (from, to) = (pos2(10.0, 20.0), pos2(60.0, 24.0));
        assert_eq!((along(from, to, 0.0), along(from, to, 1.0)), (from, to));
        assert!(along(from, to, 0.5).y > 22.0);
    }
}
