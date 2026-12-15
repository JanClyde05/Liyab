//! The closing, and the putting away.
//!
//! Liyab opens filling the whole screen, where Windows gives a window no buttons, so it
//! has its own three: put away, step down into a window, close. Closing is the opening
//! turned round. The window goes dark, the mark leaves its place at the top and comes to
//! the middle, Lia waves and says goodbye, the dots of the mark go out one after another,
//! and the caret, which was the first thing lit, is the last light to go.
//!
//! Its camera is that of the opening, going the other way: still while the mark comes
//! to the middle, then slowly towards Lia as she waves, and at the end in on the mark,
//! where the last light is. It is heard too: the air of the window being covered, three
//! notes going down under her goodbye, and the last light going out.
//!
//! Like the opening it is drawn from the time since it started and nothing else: it can
//! be ended by any key or click, held at a moment for a picture, and it leaves nothing
//! behind. A run worked by a script does not play it.

use crate::app::App;
use crate::icons;
use crate::intro::{
    along, between, ease_in_out, ease_out, embers, glow, layers, ramp, spaced, View, KIND_GAP,
};
use crate::motion::{Camera, Shot};
use crate::settings::Settings;
use crate::sound::{Cue, Sound};
use crate::theme;
use crate::voice;
use egui::emath::GuiRounding;
use egui::{pos2, vec2, Align2, Color32, Rect};
use liyab_core::runner::Kind;
use liyab_mascot::Pose;

/// When the window is covered, and when the mark has come to the middle.
const COVERED: f32 = 0.34;
const ARRIVED: f32 = 0.5;
/// When Lia starts to wave, and how long one wave is.
const WAVES: f32 = 0.2;
const WAVE: f32 = 1.25;
/// When her goodbye starts to be typed under the name.
const SAYS: f32 = 0.5;
/// When the dots of the mark start to go out, and when the caret has gone.
const DIMS: f32 = 1.62;
const OUT: f32 = 2.02;
/// When all of it is dark and the window may close.
pub const LENGTH: f32 = 2.3;
/// The longest it waits for her to finish what she is saying.
const PATIENCE: f32 = 3.8;
/// How long the window takes to be put away, and to come back.
const TUCK: f32 = 0.24;
const BACK: f32 = 0.34;

/// The way of the camera through the closing. It is still while the mark comes from
/// its place in the window, goes slowly towards Lia while she waves, and ends on the mark.
const WAY: [(f32, f32, f32, f32); 5] = [
    (0.0, 1.0, 0.0, 0.0),
    (ARRIVED, 1.0, 0.0, 0.0),
    (DIMS, 1.06, 70.0, -12.0),
    (OUT, 1.18, -250.0, -32.0),
    (LENGTH, 1.2, -260.0, -32.0),
];

/// Where the camera of the closing is at a moment.
pub(crate) fn view(t: f32) -> View {
    along(&WAY, t)
}

/// What is heard in the closing, and when. Her goodbye is spoken over the notes, so
/// they are soft.
pub(crate) fn sounds() -> [Cue; 3] {
    [
        (0.02, Sound::Close, 0.8),
        (SAYS, Sound::Goodbye, 0.6),
        (OUT - 0.06, Sound::Out, 1.0),
    ]
}

/// The closing that is playing.
pub struct Leaving {
    since: f64,
    /// A moment a script holds it at, for a picture.
    held: Option<f32>,
    /// The line she says.
    key: String,
    /// The moment up to which its sounds have been played.
    sounded: f32,
}

/// The window on its way to the taskbar or back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tuck {
    Going(f64),
    /// It is on the taskbar, since then.
    Away(f64),
    Returning(f64),
    /// Held part of the way by a script, for a picture.
    Held(f32),
}

/// Whether a run opens filling the whole screen: when a person opened it, did not ask
/// for a plain window, and did not step down into one the last time.
pub fn fills_the_screen(scripted: bool, plain_window: bool, settings: &Settings) -> bool {
    !scripted && !plain_window && settings.full_screen
}

impl App {
    /// Fills the whole screen, or steps down into a window. F11 and the button do this.
    pub fn set_full_screen(&mut self, ctx: &egui::Context, on: bool) {
        self.full_screen = on;
        self.settings.full_screen = on;
        // A run worked by a script keeps the window it was given.
        if !self.scripted {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
        }
        let now = self.now();
        self.studio
            .fidget(if on { Pose::Cheer } else { Pose::Watch }, now, 1.2);
        self.note(if on {
            "Liyab fills the whole screen. F11 steps down into a window."
        } else {
            "Liyab is in a window. F11 fills the whole screen."
        });
    }

    /// Puts the window away on the taskbar, with a short fold.
    pub fn minimise(&mut self, ctx: &egui::Context) {
        if self.scripted || self.settings.reduced_motion {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            return;
        }
        self.tuck = Some(Tuck::Going(self.now()));
    }

    /// Somebody asked to leave: the cross in the corner, Alt+F4, the taskbar.
    pub fn leave(&mut self, ctx: &egui::Context) {
        if self.leaving.is_some() || self.left {
            return;
        }
        if self.job.as_ref().is_some_and(|job| job.kind == Kind::Upload) {
            // A chip that is half written does not start. The upload is let through.
            self.note(
                "The program is being written to the board. Close Liyab when that is done.",
            );
            return;
        }
        // What was changed and not saved is asked about first.
        if self.asks_first(crate::app::Pending::Leave) {
            return;
        }
        if self.building() {
            self.stop();
        }
        if self.scripted || self.settings.reduced_motion {
            self.left = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.begin_leaving(ctx, None);
    }

    /// Starts the closing, or holds it at a moment for a picture.
    pub fn begin_leaving(&mut self, ctx: &egui::Context, held: Option<f32>) {
        let ways = voice::variants("bye").max(1);
        let turn = self.settings.starts as usize + self.passed as usize + self.uploads as usize;
        let key = format!("bye{}", 1 + turn % ways);
        self.studio.cancel();
        self.studio.intro = None;
        self.studio.intro_stage.wipe();
        if !self.settings.muted && !self.scripted {
            self.studio.voice.play(&key);
            self.studio.effects.warm();
        }
        ctx.memory_mut(|memory| {
            if let Some(id) = memory.focused() {
                memory.surrender_focus(id);
            }
        });
        self.leaving = Some(Leaving {
            since: self.now(),
            held,
            key,
            sounded: -1.0,
        });
    }

    /// Draws the closing while it is on. Says whether it has the window to itself.
    pub fn outro_frame(&mut self, ctx: &egui::Context) -> bool {
        let screen = ctx.screen_rect();
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("outro"));
        let top = ctx.layer_painter(layer);
        let Some(leaving) = &self.leaving else {
            if self.left {
                // Closed, and Windows has not taken the window away yet.
                top.rect_filled(screen, 0, Color32::BLACK);
            }
            return self.left;
        };
        let held = leaving.held;
        let t = held.unwrap_or((self.now() - leaving.since) as f32);
        let words = voice::words(&leaving.key)
            .unwrap_or("See you soon!")
            .to_uppercase();
        // Any key or click ends it: nobody is made to wait to leave.
        let pressed = t > 0.12
            && ctx.input(|input| {
                input.pointer.any_pressed()
                    || input
                        .events
                        .iter()
                        .any(|event| matches!(event, egui::Event::Key { pressed: true, .. }))
            });
        let said = !self.studio.voice.active() || t >= PATIENCE;
        if held.is_none() && (pressed || (t >= LENGTH && said)) {
            self.leaving = None;
            self.left = true;
            self.studio.voice.stop();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            top.rect_filled(screen, 0, Color32::BLACK);
            return true;
        }

        // What is heard. Held for a picture it is silent.
        if held.is_none() && self.sounds_on() {
            let before = self
                .leaving
                .as_mut()
                .map(|leaving| std::mem::replace(&mut leaving.sounded, t))
                .unwrap_or(t);
            self.studio.effects.play_due(&sounds(), before, t);
        }

        let s = (screen.width() / 1280.0)
            .min(screen.height() / 720.0)
            .clamp(0.7, 1.7);
        let covered = ease_in_out(ramp(t, 0.0, COVERED));
        let dark = ease_in_out(ramp(t, OUT, LENGTH));
        // The camera, and the layers it looks through, as in the opening.
        let layers = layers(ctx, "outro", view(t), s);
        let top = layers.main.clone();
        let mut ground = layers.far.clone();
        ground.set_opacity(covered);
        ground.rect_filled(
            screen.expand(4000.0),
            0,
            theme::mix(theme::CANVAS, Color32::BLACK, dark),
        );
        let mut far = layers.far.clone();
        far.set_opacity(covered * (1.0 - dark));
        let mut near = layers.near.clone();
        near.set_opacity(covered * (1.0 - dark));
        let mut words_layer = layers.words.clone();
        words_layer.set_opacity(covered * (1.0 - dark));
        let mut scene = top.clone();
        scene.set_opacity(covered * (1.0 - dark));

        // Where the mark comes to: the place it has in the opening.
        let per_point = top.pixels_per_point();
        let side = (144.0 * s * per_point / 8.0).round() * 8.0 / per_point;
        let middle = screen.center() + vec2(-24.0, -6.0) * s;
        let home = Rect::from_center_size(middle + vec2(-300.0, -30.0) * s, vec2(side, side))
            .round_to_pixels(per_point);
        let slot = self
            .places
            .get("logo")
            .copied()
            .unwrap_or(Rect::from_min_size(pos2(12.0, 17.0), vec2(32.0, 32.0)));
        let came = ease_in_out(ramp(t, 0.0, ARRIVED));
        let tile = between(slot, home, came);
        // How much of the mark's light is left as its dots go out.
        let light = 1.0 - ramp(t, DIMS, OUT);

        // The light behind the mark and the board of pads are far behind the scene.
        let behind_mark = layers.behind(home.center());
        glow(
            &far,
            behind_mark,
            280.0 * (0.35 + 0.65 * light) * s,
            theme::with_alpha(theme::EMBER, 0.10 * came * light),
        );
        // The board of pads of the opening. As the mark goes out a ring of light runs
        // in from the edges to it: the opening sent one out.
        let pitch = 32.0 * s;
        let beyond = 8.0 * pitch;
        let first = pos2(
            screen.center().x - (screen.width() / 2.0 / pitch).ceil() * pitch - beyond,
            screen.center().y - (screen.height() / 2.0 / pitch).ceil() * pitch - beyond,
        );
        let reach = screen.width().max(screen.height());
        let gathers = ramp(t, DIMS - 0.4, OUT - 0.08);
        let ring = reach * (1.0 - ease_in_out(gathers));
        let mut y = first.y;
        while y < screen.bottom() + beyond {
            let mut x = first.x;
            while x < screen.right() + beyond {
                let from_mark = pos2(x, y).distance(behind_mark);
                let lit = if gathers > 0.0 && gathers < 1.0 {
                    (1.0 - (from_mark - ring).abs() / (64.0 * s)).max(0.0)
                } else {
                    0.0
                };
                let colour = theme::mix(Color32::from_gray(66), theme::EMBER, lit);
                far.rect_filled(
                    Rect::from_center_size(pos2(x, y).round(), vec2(2.0, 2.0)),
                    0,
                    theme::with_alpha(colour, 0.42 + 0.5 * lit),
                );
                x += pitch;
            }
            y += pitch;
        }

        // The mark. Its dots go out one after another, the last one first, and the caret,
        // the first thing lit when Liyab opened, blinks as a caret does and goes last.
        let mut mark = top.clone();
        mark.set_opacity(1.0 - dark);
        icons::tile(&mark, tile);
        let hot = Color32::from_rgb(255, 226, 168);
        let mut dot = 0;
        for part in icons::parts() {
            let place = part.rect(tile);
            if part.dash {
                let blinks = t >= DIMS + 0.12;
                let on = !blinks || ((t - DIMS - 0.12) * 5.2).fract() < 0.56;
                let gone = ramp(t, OUT - 0.06, OUT);
                if on && gone < 1.0 {
                    icons::pill(
                        &mark,
                        Rect::from_center_size(place.center(), place.size() * (1.0 - gone)),
                        theme::mix(theme::EMBER, hot, 0.3 * light),
                    );
                }
                continue;
            }
            let goes = DIMS + 0.09 * (2 - dot.min(2)) as f32;
            dot += 1;
            let left = 1.0 - ease_in_out(ramp(t, goes, goes + 0.16));
            if left > 0.0 {
                icons::pill(
                    &mark,
                    Rect::from_center_size(place.center(), place.size() * left),
                    part.colour(),
                );
            }
        }

        // The name, and what she says under it, typed.
        let shown = ramp(t, COVERED * 0.7, ARRIVED + 0.1);
        let font = theme::bold(80.0 * s);
        let word = scene.layout_no_wrap(
            liyab_core::NAME.to_string(),
            font,
            theme::with_alpha(theme::TEXT, shown),
        );
        let word_size = word.size();
        let word_at = pos2(
            home.right() + 38.0 * s,
            home.center().y - word_size.y * 0.66,
        );
        let settles = (1.0 - ease_out(shown)) * 18.0 * s;
        scene.galley(word_at + vec2(settles, 0.0), word, theme::TEXT);
        // And after it what kind of thing it is, lighter, as the opening has it.
        let kind = scene.layout_no_wrap(
            liyab_core::KIND.to_string(),
            theme::body(80.0 * s),
            theme::with_alpha(theme::TEXT_DIM, shown),
        );
        scene.galley(
            word_at + vec2(word_size.x + KIND_GAP * s + settles, 0.0),
            kind,
            theme::TEXT_DIM,
        );
        let drawn = ease_out(ramp(t, SAYS - 0.1, SAYS + 0.2));
        let underline = Rect::from_min_size(
            word_at + vec2(5.0 * s, word_size.y + 2.0 * s),
            vec2(60.0 * s * drawn, 6.0 * s),
        );
        if drawn > 0.02 {
            icons::pill(&scene, underline, theme::EMBER);
        }
        if t > SAYS {
            let whole = words.chars().count();
            let typed = (((t - SAYS) * 38.0) as usize).min(whole);
            let text: String = words.chars().take(typed).collect();
            let said = spaced(&scene, &text, 12.5 * s, 1.5 * s, theme::TEXT_DIM);
            let said_at = underline.left_bottom() + vec2(0.0, 13.0 * s);
            let end = said_at + vec2(said.size().x + 3.0 * s, 1.0 * s);
            let height = said.size().y.max(15.0 * s) - 3.0 * s;
            scene.galley(said_at, said, theme::TEXT_DIM);
            if typed < whole || (t * 2.6).fract() < 0.55 {
                scene.rect_filled(
                    Rect::from_min_size(end, vec2(7.0 * s, height)),
                    1,
                    theme::EMBER,
                );
            }
        }

        // Lia, where she stood in the opening, waving.
        let here = ramp(t, 0.1, 0.44);
        if here > 0.0 {
            let size = vec2(240.0, 384.0) * s;
            let feet = pos2(
                middle.x + 330.0 * s + (1.0 - ease_out(here)) * 46.0 * s,
                middle.y + 222.0 * s,
            );
            let area = Rect::from_min_size(pos2(feet.x - size.x / 2.0, feet.y - size.y), size);
            glow(
                &scene,
                area.center() - vec2(0.0, 30.0 * s),
                250.0 * s,
                theme::with_alpha(theme::VIOLET, 0.075 * here),
            );
            scene.add(egui::Shape::ellipse_filled(
                feet + vec2(0.0, 4.0 * s),
                vec2(size.x * 0.3, size.y * 0.022),
                Color32::from_black_alpha((120.0 * here) as u8),
            ));
            let talking = self.studio.voice.active() && self.studio.voice.level() > 10;
            let shot = if t < WAVES {
                Shot::still()
            } else {
                Shot::play(Pose::Bye, ((t - WAVES) % WAVE) as f64, WAVE as f64)
            };
            self.studio.intro_stage.paint_at(
                &scene,
                area,
                Camera::Bench,
                shot.talking(talking),
                here,
            );
        }
        embers(&near, screen, t, s, 0.24 * light, 70_000);
        words_layer.text(
            screen.right_bottom() - vec2(22.0, 17.0),
            Align2::RIGHT_BOTTOM,
            "Click to leave now",
            theme::body(12.0),
            theme::with_alpha(theme::TEXT_FAINT, ramp(t, 0.3, 0.8)),
        );

        ctx.request_repaint();
        t >= COVERED
    }

    /// Draws the window being put away to the taskbar, and coming back from it: a dark
    /// sheet folds down over it with the mark on it, and lifts again.
    pub fn tuck_frame(&mut self, ctx: &egui::Context) {
        let Some(tuck) = self.tuck else {
            return;
        };
        let now = self.now();
        let share = match tuck {
            Tuck::Going(since) => {
                let share = ramp((now - since) as f32, 0.0, TUCK);
                if share >= 1.0 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    self.tuck = Some(Tuck::Away(now));
                }
                share
            }
            Tuck::Away(since) => {
                // Windows says a moment late that the window is away. When it is asked
                // back after that, the sheet lifts and Lia says hello again.
                let away = ctx.input(|input| input.viewport().minimized.unwrap_or(false));
                if !away && now - since > 0.5 {
                    self.tuck = Some(Tuck::Returning(now));
                    self.studio.gesture(Pose::Peek, now, 1.6);
                }
                1.0
            }
            Tuck::Returning(since) => {
                let share = 1.0 - ramp((now - since) as f32, 0.0, BACK);
                if share <= 0.0 {
                    self.tuck = None;
                }
                share
            }
            Tuck::Held(share) => share.clamp(0.0, 1.0),
        };
        let screen = ctx.screen_rect();
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("tuck"));
        let painter = ctx.layer_painter(layer);
        let down = ease_in_out(share);
        let sheet = Rect::from_min_max(
            screen.min,
            pos2(screen.right(), screen.top() + screen.height() * down),
        );
        painter.rect_filled(sheet, 0, theme::CANVAS);
        // Its lower edge is lit, as the caret of the mark is.
        if down > 0.0 && down < 1.0 {
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(screen.left(), sheet.bottom() - 2.0),
                    sheet.right_bottom(),
                ),
                0,
                theme::EMBER,
            );
        }
        if sheet.height() > 96.0 {
            let mut mark = painter.clone();
            mark.set_opacity(ramp(down, 0.25, 0.7));
            let tile = Rect::from_center_size(sheet.center(), vec2(64.0, 64.0));
            icons::logo(&mark.with_clip_rect(sheet), tile);
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_of_the_closing_waits_for_the_mark_and_ends_on_it() {
        // While the mark comes from its place in the window, nothing may move it.
        for step in 0..=50 {
            assert_eq!(view(step as f32 * 0.01), View::STILL);
        }
        // It ends on the mark, close, and stays there however long her goodbye takes.
        let last = view(LENGTH);
        assert!(last.zoom > 1.15 && last.look.x < -240.0, "{last:?}");
        assert_eq!(view(PATIENCE), last);
        // What is heard comes in the order it is seen.
        let cues = sounds();
        assert!(cues.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(cues.iter().all(|cue| cue.0 < LENGTH));
        assert_eq!(cues[2].1, Sound::Out);
    }

    #[test]
    fn the_closing_is_in_order_and_short() {
        let order = [0.0, WAVES, COVERED, ARRIVED, SAYS, DIMS, OUT, LENGTH, PATIENCE];
        assert!(order.windows(2).all(|pair| pair[0] <= pair[1]), "{order:?}");
        assert!(LENGTH <= 2.5, "nobody is made to wait long to leave");
        assert!(TUCK < 0.3 && BACK < 0.4);
    }

    #[test]
    fn every_goodbye_fits_under_the_name() {
        let ways = voice::variants("bye");
        assert!(ways >= 3);
        for way in 1..=ways {
            let words = voice::words(&format!("bye{way}")).unwrap();
            assert!(words.len() <= 44, "{words}");
            // All of it is typed before the mark starts to go out.
            assert!(SAYS + words.chars().count() as f32 / 38.0 < DIMS, "{words}");
        }
    }

    #[test]
    fn only_a_person_who_did_not_ask_for_a_window_gets_the_whole_screen() {
        let mut settings = Settings::default();
        assert!(fills_the_screen(false, false, &settings), "a first start");
        assert!(!fills_the_screen(true, false, &settings), "a script");
        assert!(!fills_the_screen(false, true, &settings), "--windowed, --size, --aside");
        settings.full_screen = false;
        assert!(!fills_the_screen(false, false, &settings), "stepped down last time");
    }
}
