//! A strip of colored lights, drawn as it will shine.
//!
//! Round 28: "a running light in green on my strip" is answered with a program, and from sixteen lines nobody sees what they
//! will do on a table. So the strip stands above them and does it. The pictures are those that the program itself sends down
//! the wire, for each of them was run with the `Strip` of the libraries (`answers/strips.bin`). Whoever wants it calm sees one
//! picture that stands still.

use crate::theme;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense, Shape, Stroke, StrokeKind, Ui};
use liyab_core::tutor::OnAStrip;
use std::time::Duration;

/// The band that the lights sit on, and a light that is dark.
const BAND: Color32 = Color32::from_rgb(17, 19, 27);
const DARK: Color32 = Color32::from_rgb(62, 66, 79);
const COPPER: Color32 = Color32::from_rgb(176, 112, 62);

/// The picture at a moment, and for how many milliseconds it is still seen.
fn at(show: &OnAStrip, milliseconds: u64) -> (usize, u64) {
    let round: u64 = show.pictures.iter().map(|(length, _)| u64::from(*length)).sum();
    let mut left = milliseconds % round.max(1);
    for (place, (length, _)) in show.pictures.iter().enumerate() {
        let length = u64::from(*length);
        if left < length {
            return (place, length - left);
        }
        left -= length;
    }
    (0, 1000)
}

/// The one that says most where nothing moves: the first with the most lights on.
fn fullest(show: &OnAStrip) -> usize {
    let lit = |place: usize| show.pictures[place].1.iter().filter(|light| **light != [0; 3]).count();
    (0..show.pictures.len()).rev().max_by_key(|place| lit(*place)).unwrap_or(0)
}

/// How a light looks to the eye. A strip gives half of the light for 128 of 255, and a screen a fifth.
fn seen([red, green, blue]: [u8; 3]) -> Color32 {
    let part = |value: u8| ((f32::from(value) / 255.0).powf(1.0 / 2.2) * 255.0).round() as u8;
    Color32::from_rgb(part(red), part(green), part(blue))
}

/// Draws the strip with the picture of this moment. Gives back the place it takes.
pub fn draw(ui: &mut Ui, show: &OnAStrip, calm: bool) -> Rect {
    let count = show.pictures.first().map_or(0, |(_, lights)| lights.len());
    if count == 0 {
        return Rect::NOTHING;
    }
    let width = ui.available_width().min(400.0);
    let label = 36.0;
    let pitch = (width - label - 8.0) / count as f32;
    let side = (pitch * 0.6).clamp(7.0, 19.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, side + 17.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return rect;
    }
    let (place, left) = if calm {
        (fullest(show), 0)
    } else {
        at(show, (ui.input(|input| input.time) * 1000.0) as u64)
    };
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(6), BAND, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    // Where the wire goes in, and which way the data run.
    let middle = rect.center().y;
    painter.text(pos2(rect.left() + 7.0, middle), Align2::LEFT_CENTER, "DIN", theme::mono_medium(9.5), theme::TEXT_FAINT);
    let tip = pos2(rect.left() + label - 3.0, middle);
    painter.add(Shape::convex_polygon(vec![tip, tip + vec2(-5.0, -3.5), tip + vec2(-5.0, 3.5)], theme::TEXT_FAINT, Stroke::NONE));
    let center = |light: usize| pos2(rect.left() + label + pitch * (light as f32 + 0.5), middle);
    // The spots of copper between two lights, where a strip can be cut.
    for light in 1..count {
        let between = center(light).x - pitch / 2.0;
        for down in [-0.32, 0.0, 0.32] {
            let spot = pos2(between, middle + side * down);
            painter.rect_filled(Rect::from_center_size(spot, vec2((pitch * 0.16).min(4.0), 2.0)), CornerRadius::same(1), theme::with_alpha(COPPER, 0.55));
        }
    }
    let clip = painter.with_clip_rect(rect.shrink(1.0));
    for (light, color) in show.pictures[place].1.iter().enumerate() {
        let body = Rect::from_center_size(center(light), vec2(side, side));
        let is_lit = *color != [0; 3];
        let color = seen(*color);
        if is_lit {
            // The brightest part says how far it shines around itself.
            let strong = f32::from(color.r().max(color.g()).max(color.b())) / 255.0;
            for (far, alpha) in [(1.25, 0.10), (0.95, 0.16), (0.72, 0.26)] {
                clip.circle_filled(body.center(), side * far, theme::with_alpha(color, alpha * strong));
            }
        }
        painter.rect(body, CornerRadius::same(3), Color32::from_rgb(38, 41, 52), Stroke::new(1.0, Color32::from_rgb(74, 78, 92)), StrokeKind::Inside);
        painter.circle_filled(body.center(), side * 0.36, if is_lit { color } else { DARK });
        if is_lit {
            painter.circle_filled(body.center(), side * 0.15, theme::with_alpha(Color32::WHITE, 0.45));
        }
    }
    if !calm && show.pictures.len() > 1 {
        ui.ctx().request_repaint_after(Duration::from_millis(left.max(8)));
    }
    response.on_hover_text("What the program sends down the wire, one picture after another. The first light is the one at DIN.");
    rect
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(pictures: &[(u32, [u8; 3])]) -> OnAStrip {
        OnAStrip { pictures: pictures.iter().map(|(length, light)| (*length, vec![*light, [0; 3]])).collect() }
    }

    #[test]
    fn each_picture_is_seen_for_its_time_and_then_it_begins_again() {
        let three = show(&[(100, [255, 0, 0]), (50, [0, 255, 0]), (200, [0, 0, 255])]);
        for (moment, place, left) in [(0, 0, 100), (99, 0, 1), (100, 1, 50), (150, 2, 200), (349, 2, 1), (350, 0, 100), (3_600_000, 2, 100)] {
            assert_eq!(at(&three, moment), (place, left), "{moment}");
        }
        // A file that says nothing of a time is no reason to stop the window.
        assert_eq!(at(&show(&[(0, [255, 0, 0])]), 5), (0, 1000));
    }

    #[test]
    fn who_wants_it_calm_sees_the_picture_with_the_most_lights() {
        let grows = OnAStrip { pictures: vec![(10, vec![[0; 3]; 2]), (10, vec![[9, 0, 0], [0; 3]]), (10, vec![[9, 0, 0]; 2]), (10, vec![[0, 9, 0]; 2])] };
        assert_eq!(fullest(&grows), 2);
        assert_eq!(fullest(&show(&[(10, [0; 3])])), 0);
    }

    #[test]
    fn half_the_number_is_more_than_half_as_bright() {
        assert_eq!(seen([0, 255, 0]), Color32::from_rgb(0, 255, 0));
        assert!((180..=190).contains(&seen([128, 0, 0]).r()));
    }
}
