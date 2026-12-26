//! A small table under an answer of Lia, and a resistor with its bands.
//!
//! Round 22: "which board has Bluetooth" is read off a column of ticks and crosses, and "what resistor for a red LED" is the
//! number to take, a picture of it, and the steps to it. Written as sentences both had to be searched for what was asked.

use crate::icons::{self, Icon};
use crate::theme;
use egui::{pos2, vec2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
use liyab_core::tutor::{Row, Sign};

/// Below this width a name stands over its value, and not beside it.
const NARROW: f32 = 250.0;

fn sign_of(sign: Sign) -> Option<(Icon, Color32)> {
    match sign {
        Sign::Yes => Some((Icon::Tick, theme::GREEN)),
        Sign::No => Some((Icon::Cross, theme::TEXT_FAINT)),
        Sign::Result | Sign::Plain => None,
    }
}

/// Draws the rows, and under the ones with the answer the resistor that is meant, when there is one. Gives back the
/// place they take.
pub fn draw(ui: &mut Ui, rows: &[Row], bands: &[&'static str], calm: bool) -> Rect {
    let width = ui.available_width();
    let beside = width >= NARROW;
    let longest = rows.iter().map(|row| crate::widgets::text_width(ui, &row.name, theme::medium(11.5))).fold(0.0, f32::max);
    let has_signs = rows.iter().any(|row| sign_of(row.sign).is_some());
    let before = if has_signs { 20.0 } else { 0.0 };
    let left = if beside { (longest + 14.0).clamp(56.0, width * 0.40) } else { width - 16.0 };
    let right = if beside { (width - 16.0 - before - left).max(60.0) } else { width - 16.0 - before };
    let mut all: Option<Rect> = None;
    ui.spacing_mut().item_spacing.y = 2.0;
    let answers = rows.iter().take_while(|row| row.sign == Sign::Result).count();
    for (at, row) in rows.iter().enumerate() {
        if at == answers && !bands.is_empty() {
            ui.add_space(6.0);
            resistor(ui, bands, calm);
            ui.add_space(2.0);
        }
        let painter = ui.painter().clone();
        let is_result = row.sign == Sign::Result;
        let name = painter.layout(row.name.clone(), theme::medium(11.5), if is_result { theme::AMBER } else { theme::TEXT_DIM }, left - 8.0);
        // Steps with figures in them stand in letters of one width, so that the signs are seen.
        let is_a_sum = row.value.contains(" = ");
        let font = match (is_a_sum, is_result) {
            (true, _) => theme::mono_medium(11.5),
            (false, true) => theme::medium(13.0),
            (false, false) => theme::body(12.5),
        };
        // Among others a no steps back, so that the ones that have it are seen first. Alone it is the answer.
        let ink = if row.sign == Sign::No && rows.len() > 1 { theme::TEXT_DIM } else { theme::TEXT };
        let value = painter.layout(row.value.clone(), font, ink, right);
        let height = if beside { name.size().y.max(value.size().y) + 9.0 } else { name.size().y + value.size().y + 11.0 };
        let (place, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        all = Some(all.map_or(place, |seen| seen.union(place)));
        if !ui.is_rect_visible(place) {
            continue;
        }
        if is_result {
            painter.rect(place, CornerRadius::same(6), theme::with_alpha(theme::AMBER, 0.10), Stroke::new(1.0, theme::with_alpha(theme::AMBER, 0.45)), StrokeKind::Inside);
        } else if at % 2 == 0 {
            painter.rect_filled(place, CornerRadius::same(6), theme::with_alpha(theme::PANEL_RAISED, 0.65));
        }
        let top = place.top() + 4.5;
        let mut x = place.left() + 8.0;
        if let Some((icon, tint)) = sign_of(row.sign) {
            icons::paint(&painter, Rect::from_center_size(pos2(x + 6.0, top + name.size().y / 2.0), vec2(12.0, 12.0)), icon, tint);
        }
        x += before;
        let under = name.size().y;
        painter.galley(pos2(x, top + if beside { ((value.rows.first().map_or(under, |row| row.height()) - under) / 2.0).max(0.0) } else { 0.0 }), name, theme::TEXT_DIM);
        let at_value = if beside { pos2(x + left, top) } else { pos2(x, top + under + 2.0) };
        painter.galley(at_value, value, ink);
    }
    if answers == rows.len() && !bands.is_empty() {
        ui.add_space(6.0);
        let place = resistor(ui, bands, calm);
        all = Some(all.map_or(place, |seen| seen.union(place)));
    }
    all.unwrap_or(Rect::NOTHING)
}

/// The paint of a band.
fn paint_of(name: &str) -> Color32 {
    match name {
        "black" => Color32::from_rgb(26, 26, 30),
        "brown" => Color32::from_rgb(124, 72, 38),
        "red" => Color32::from_rgb(214, 48, 49),
        "orange" => Color32::from_rgb(245, 133, 36),
        "yellow" => Color32::from_rgb(247, 208, 52),
        "green" => Color32::from_rgb(38, 152, 82),
        "blue" => Color32::from_rgb(44, 102, 220),
        "violet" => Color32::from_rgb(142, 74, 196),
        "grey" => Color32::from_rgb(134, 136, 146),
        "white" => Color32::from_rgb(244, 244, 246),
        "gold" => Color32::from_rgb(202, 160, 48),
        _ => Color32::from_rgb(196, 200, 208),
    }
}

/// Where the bands are, from 0 at the left end of the body to 1 at its right. The last one stands apart: from that a hand
/// knows at which end to begin.
fn places(many: usize) -> Vec<f32> {
    match many {
        3 => vec![0.17, 0.34, 0.51],
        5 => vec![0.13, 0.27, 0.41, 0.55, 0.86],
        _ => vec![0.15, 0.32, 0.49, 0.84],
    }
}

/// Where each of the names under the bands begins, given the middles they would like to have and their widths: as near
/// to its band as it gets, and never touching the one beside it. Two orange bands were once named "orangeorange".
fn beside_each_other(middles: &[f32], widths: &[f32], gap: f32, from: f32, to: f32) -> Vec<f32> {
    let mut lefts: Vec<f32> = middles.iter().zip(widths).map(|(middle, width)| middle - width / 2.0).collect();
    // Two that touch give way, each by half, until none does.
    for _ in 0..40 {
        for at in 1..lefts.len() {
            let too_near = lefts[at - 1] + widths[at - 1] + gap - lefts[at];
            if too_near > 0.0 {
                lefts[at - 1] -= too_near / 2.0;
                lefts[at] += too_near / 2.0;
            }
        }
    }
    let mut least = from;
    for (left, width) in lefts.iter_mut().zip(widths) {
        *left = left.max(least);
        least = *left + width + gap;
    }
    let mut most = to;
    for (left, width) in lefts.iter_mut().zip(widths).rev() {
        *left = left.min(most - width);
        most = *left - gap;
    }
    lefts
}

/// Draws a resistor with its bands, and the name of each under it. Gives back the place it takes.
fn resistor(ui: &mut Ui, bands: &[&'static str], calm: bool) -> Rect {
    let width = ui.available_width().min(300.0);
    let (place, response) = ui.allocate_exact_size(vec2(width, 66.0), Sense::hover());
    if !ui.is_rect_visible(place) {
        return place;
    }
    let painter = ui.painter();
    let middle = place.top() + 24.0;
    let body = Rect::from_min_max(pos2(place.left() + width * 0.13, middle - 15.0), pos2(place.right() - width * 0.13, middle + 15.0));
    let wire = Stroke::new(3.0, Color32::from_rgb(150, 154, 166));
    painter.line_segment([pos2(place.left() + 4.0, middle), pos2(body.left() + 4.0, middle)], wire);
    painter.line_segment([pos2(body.right() - 4.0, middle), pos2(place.right() - 4.0, middle)], wire);
    let clay = Color32::from_rgb(214, 184, 142);
    painter.rect_filled(body, CornerRadius::same(12), clay);
    // Light from above, as on every part of the board.
    painter.rect_filled(
        Rect::from_min_max(body.min + vec2(9.0, 3.0), pos2(body.right() - 9.0, body.top() + 8.0)),
        CornerRadius::same(3),
        Color32::from_white_alpha(70),
    );
    painter.rect_stroke(body, CornerRadius::same(12), Stroke::new(1.0, Color32::from_rgb(150, 118, 78)), StrokeKind::Inside);
    // The bands come one after the other, from the end where reading begins.
    let shown = ui.ctx().animate_value_with_time(response.id.with(bands), bands.len() as f32, if calm { 0.0 } else { 0.5 });
    let middles: Vec<f32> = places(bands.len()).iter().map(|part| body.left() + body.width() * part).collect();
    let labels: Vec<_> = bands
        .iter()
        .map(|name| painter.layout_no_wrap(name.to_string(), theme::body(11.0), theme::TEXT_DIM))
        .collect();
    let widths: Vec<f32> = labels.iter().map(|label| label.size().x).collect();
    let lefts = beside_each_other(&middles, &widths, 7.0, place.left(), place.right());
    for (at, (name, label)) in bands.iter().zip(labels).enumerate() {
        let come = (shown - at as f32).clamp(0.0, 1.0);
        let half = 15.0 * come;
        let band = Rect::from_min_max(pos2(middles[at] - 6.0, middle - half), pos2(middles[at] + 6.0, middle + half));
        painter.rect_filled(band, CornerRadius::ZERO, paint_of(name));
        if *name == "black" {
            painter.rect_stroke(band, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(70, 70, 78)), StrokeKind::Inside);
        }
        painter.galley(Pos2::new(lefts[at], body.bottom() + 6.0), label, theme::TEXT_DIM);
    }
    place
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resistor_has_a_place_for_each_band() {
        for many in 3..=5 {
            let places = places(many);
            assert_eq!(places.len(), many);
            assert!(places.windows(2).all(|pair| pair[1] - pair[0] > 0.12), "{places:?}");
        }
        // The one that says how good it is stands apart from the others.
        let four = places(4);
        assert!(four[3] - four[2] > 1.5 * (four[1] - four[0]));
    }

    #[test]
    fn the_names_under_the_bands_never_touch() {
        // Five long names on the narrowest panel, and four on the usual one.
        for (width, names) in [(214.0, [35.0, 35.0, 35.0, 35.0, 35.0].as_slice()), (296.0, [36.0, 36.0, 34.0, 23.0].as_slice())] {
            let middles: Vec<f32> = places(names.len()).iter().map(|part| width * (0.13 + 0.74 * part)).collect();
            let lefts = beside_each_other(&middles, names, 7.0, 0.0, width);
            for at in 1..names.len() {
                assert!(lefts[at] - lefts[at - 1] - names[at - 1] > 6.9, "{lefts:?}");
            }
            assert!(lefts[0] >= 0.0 && lefts[names.len() - 1] + names[names.len() - 1] <= width + 0.1, "{lefts:?}");
        }
        // One that has room stays under its band.
        assert_eq!(beside_each_other(&[50.0, 150.0], &[20.0, 30.0], 7.0, 0.0, 200.0), [40.0, 135.0]);
    }

    #[test]
    fn every_color_of_a_band_is_another() {
        let names = ["black", "brown", "red", "orange", "yellow", "green", "blue", "violet", "grey", "white", "gold", "silver"];
        for (at, one) in names.iter().enumerate() {
            for other in &names[at + 1..] {
                assert_ne!(paint_of(one), paint_of(other), "{one} and {other}");
            }
        }
    }

    #[test]
    fn yes_and_no_have_a_sign() {
        assert_eq!(sign_of(Sign::Yes).map(|(icon, _)| icon), Some(Icon::Tick));
        assert_eq!(sign_of(Sign::No).map(|(icon, _)| icon), Some(Icon::Cross));
        assert!(sign_of(Sign::Result).is_none());
    }
}
