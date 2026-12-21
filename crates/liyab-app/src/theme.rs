//! How Liyab looks: its colors, its two typefaces and the shape of its controls.
//!
//! The surfaces are the dark zinc of RAMS and Kislap, so that the three are seen to be of
//! one family. Each has one color of its own: RAMS emerald, Kislap amber, Liyab ember.
//! The ember is kept for what matters now: the button to press next, the lines a lesson
//! is about, the dash in the mark. A screen where everything is orange says nothing.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle};
use std::sync::Arc;

/// Behind the editor.
pub const CANVAS: Color32 = Color32::from_rgb(13, 14, 18);
/// Distinct surfaces for the navigation rail and the file strip.
pub const RAIL: Color32 = Color32::from_rgb(15, 16, 20);
pub const STRIP: Color32 = Color32::from_rgb(21, 22, 27);
/// Panels and bars.
pub const PANEL: Color32 = Color32::from_rgb(20, 21, 26);
/// A control, a card.
pub const PANEL_RAISED: Color32 = Color32::from_rgb(30, 32, 39);
pub const PANEL_HOVER: Color32 = Color32::from_rgb(42, 44, 54);
pub const BORDER: Color32 = Color32::from_rgb(43, 45, 53);
pub const TEXT: Color32 = Color32::from_rgb(237, 237, 239);
pub const TEXT_DIM: Color32 = Color32::from_rgb(171, 175, 190);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(126, 132, 149);
/// Liyab's own color: a live coal.
pub const EMBER: Color32 = Color32::from_rgb(255, 107, 44);
pub const GREEN: Color32 = Color32::from_rgb(16, 185, 129);
pub const RED: Color32 = Color32::from_rgb(239, 68, 68);
pub const BLUE: Color32 = Color32::from_rgb(96, 165, 250);
pub const AMBER: Color32 = Color32::from_rgb(245, 181, 61);
pub const VIOLET: Color32 = Color32::from_rgb(167, 139, 250);

const MEDIUM: &str = "jakarta-medium";
const SEMIBOLD: &str = "jakarta-semibold";
const BOLD: &str = "jakarta-bold";
const MONO_MEDIUM: &str = "mono-medium";

pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

pub fn heading(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn mono_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MONO_MEDIUM.into()))
}

/// A color let through by `alpha`, from nought to one.
pub fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    let alpha = alpha.clamp(0.0, 1.0);
    let part = |value: u8| (value as f32 * alpha).round() as u8;
    Color32::from_rgba_premultiplied(
        part(color.r()),
        part(color.g()),
        part(color.b()),
        (255.0 * alpha).round() as u8,
    )
}

/// Between two colors: nought is the first, one the second.
pub fn mix(a: Color32, b: Color32, amount: f32) -> Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let part = |from: u8, to: u8| (from as f32 + (to as f32 - from as f32) * amount).round() as u8;
    Color32::from_rgb(part(a.r(), b.r()), part(a.g(), b.g()), part(a.b(), b.b()))
}

pub fn radius(points: u8) -> CornerRadius {
    CornerRadius::same(points)
}

/// Sets the typefaces and the look of every control. Called once, when the window opens.
/// The look is the same whether Windows is set to dark or to light.
pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let files: [(&str, &'static [u8]); 6] = [
        (
            "jakarta",
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Regular.ttf"),
        ),
        (
            MEDIUM,
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Medium.ttf"),
        ),
        (
            SEMIBOLD,
            include_bytes!("../../../assets/fonts/PlusJakartaSans-SemiBold.ttf"),
        ),
        (
            BOLD,
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Bold.ttf"),
        ),
        (
            "mono",
            include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"),
        ),
        (
            MONO_MEDIUM,
            include_bytes!("../../../assets/fonts/JetBrainsMono-Medium.ttf"),
        ),
    ];
    for (name, bytes) in files {
        fonts.font_data.insert(
            name.to_owned(),
            Arc::new(egui::FontData::from_static(bytes)),
        );
    }
    // A letter a face lacks comes from the other face, then from the built-in fonts.
    let builtin = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let chain = |first: &str, second: &str| -> Vec<String> {
        let mut chain = vec![first.to_owned(), second.to_owned()];
        chain.extend(builtin.iter().cloned());
        chain
    };
    fonts
        .families
        .insert(FontFamily::Proportional, chain("jakarta", "mono"));
    fonts
        .families
        .insert(FontFamily::Monospace, chain("mono", "jakarta"));
    for name in [MEDIUM, SEMIBOLD, BOLD] {
        fonts
            .families
            .insert(FontFamily::Name(name.into()), chain(name, MONO_MEDIUM));
    }
    fonts.families.insert(
        FontFamily::Name(MONO_MEDIUM.into()),
        chain(MONO_MEDIUM, MEDIUM),
    );
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.text_styles = [
        (TextStyle::Heading, heading(18.0)),
        (TextStyle::Body, body(13.0)),
        (TextStyle::Button, medium(12.5)),
        (TextStyle::Small, body(11.5)),
        (TextStyle::Monospace, mono(12.5)),
    ]
    .into();
    // Everything sits on a four-point grid.
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size.y = 26.0;
    style.spacing.menu_margin = egui::Margin::same(6);
    // A scroll bar is a slim handle beside what it scrolls, shown while the pointer is
    // there. It has no track and covers nothing.
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 6.0,
        floating_width: 3.0,
        bar_inner_margin: 2.0,
        bar_outer_margin: 0.0,
        foreground_color: false,
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.0,
        interact_background_opacity: 0.0,
        dormant_handle_opacity: 0.0,
        active_handle_opacity: 0.7,
        interact_handle_opacity: 1.0,
        ..egui::style::ScrollStyle::floating()
    };
    // Feedback is quick: an interface that eases for a third of a second feels slow.
    style.animation_time = 0.14;

    let visuals = &mut style.visuals;
    *visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL_RAISED;
    visuals.extreme_bg_color = CANVAS;
    visuals.faint_bg_color = PANEL_RAISED;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = radius(10);
    visuals.menu_corner_radius = radius(10);
    visuals.override_text_color = Some(TEXT);
    visuals.hyperlink_color = EMBER;
    visuals.selection.bg_fill = Color32::from_rgb(74, 44, 30);
    visuals.selection.stroke = Stroke::new(1.0, TEXT);
    visuals.text_cursor.stroke = Stroke::new(2.0, EMBER);
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    visuals.window_shadow = visuals.popup_shadow;

    // Controls are told apart by their surface, not by an outline.
    let round = radius(7);
    let none = Stroke::NONE;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_DIM);
    visuals.widgets.noninteractive.corner_radius = round;
    visuals.widgets.inactive.bg_fill = PANEL_RAISED;
    visuals.widgets.inactive.weak_bg_fill = PANEL_RAISED;
    visuals.widgets.inactive.bg_stroke = none;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.corner_radius = round;
    visuals.widgets.hovered.bg_fill = PANEL_HOVER;
    visuals.widgets.hovered.weak_bg_fill = PANEL_HOVER;
    visuals.widgets.hovered.bg_stroke = none;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = round;
    visuals.widgets.hovered.expansion = 0.0;
    visuals.widgets.active.bg_fill = Color32::from_rgb(52, 52, 58);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(52, 52, 58);
    visuals.widgets.active.bg_stroke = none;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = round;
    visuals.widgets.active.expansion = 0.0;
    visuals.widgets.open.bg_fill = PANEL_HOVER;
    visuals.widgets.open.weak_bg_fill = PANEL_HOVER;
    visuals.widgets.open.bg_stroke = none;
    visuals.widgets.open.corner_radius = round;

    // Liyab has one look. egui keeps a style for a system set to dark and one for a system set
    // to light, and follows the system by itself: on a Windows set to light, as Windows comes,
    // it took its own light style from the first frame on, and every control it draws from the
    // style (a check box, a menu, a text field) came out pale and white on the dark panels.
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_let_through_half_is_half_as_strong() {
        let half = with_alpha(Color32::from_rgb(200, 100, 50), 0.5);
        assert_eq!(half.a(), 128);
        assert_eq!(half.r(), 100);
    }

    #[test]
    fn mixing_goes_from_the_first_colour_to_the_second() {
        assert_eq!(mix(CANVAS, TEXT, 0.0), CANVAS);
        assert_eq!(mix(CANVAS, TEXT, 1.0), TEXT);
    }

    /// The share of light a color gives, as the rule for readable text counts it.
    fn light(color: Color32) -> f32 {
        let part = |value: u8| {
            let value = value as f32 / 255.0;
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(color.r()) + 0.7152 * part(color.g()) + 0.0722 * part(color.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (high, low) = if light(a) > light(b) {
            (light(a), light(b))
        } else {
            (light(b), light(a))
        };
        (high + 0.05) / (low + 0.05)
    }

    #[test]
    fn a_windows_set_to_light_gets_the_same_look() {
        // Windows comes set to light. egui keeps a style for a dark system and one for a light
        // system and follows the system: Liyab's look was only its dark one, and from the first
        // frame on such a computer egui drew its own light controls on Liyab's dark panels.
        let ctx = egui::Context::default();
        apply(&ctx);
        let wanted = ctx.style_of(egui::Theme::Dark);
        let systems = [
            None,
            Some(egui::Theme::Light),
            Some(egui::Theme::Dark),
            Some(egui::Theme::Light),
        ];
        for system in systems {
            let input = egui::RawInput {
                system_theme: system,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                assert_eq!(ctx.theme(), egui::Theme::Dark, "system {system:?}");
                let style = ctx.style();
                assert_eq!(style.visuals.panel_fill, PANEL, "system {system:?}");
                assert_eq!(style.visuals.widgets.inactive.bg_fill, PANEL_RAISED);
                assert_eq!(style.visuals.widgets.inactive.fg_stroke.color, TEXT);
                assert_eq!(style.spacing.interact_size.y, 26.0);
                assert!(*style == *wanted, "system {system:?}");
            });
        }
        // Whatever asks for the light style by its name is given the same one.
        assert!(*ctx.style_of(egui::Theme::Light) == *wanted);
    }

    #[test]
    fn text_can_be_read_on_every_surface_it_is_put_on() {
        // 4.5 to 1 is what the accessibility rule asks of text of ordinary size.
        for surface in [CANVAS, PANEL, PANEL_RAISED] {
            assert!(contrast(TEXT, surface) >= 4.5);
            assert!(contrast(TEXT_DIM, surface) >= 4.5);
            assert!(contrast(EMBER, surface) >= 4.5);
        }
        // Dark words on the ember, as on the button to press next.
        assert!(contrast(CANVAS, EMBER) >= 4.5);
    }
}
