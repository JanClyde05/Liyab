//! The opening. Lia writes a program in front of you. She waves, takes out her laptop,
//! and the editor comes out of it: what she types goes across to the caret, a blink a
//! line at a time. She stops, has the idea for the rest, and types it faster. It is
//! verified, and she sends it over with a bolt from her hand. What was typed goes into
//! the caret, the editor closes down to a tile, and the caret is left standing in it
//! among three dots, which is the mark: L in Morse code with its dash stood up. Then
//! the program runs: the dash is its light, and it blinks as the program says. She
//! cheers, and shows the name. The mark goes to its place at the top of the window,
//! which is already there underneath.
//!
//! All of it is drawn from the time since it started and nothing else, so it can
//! be skipped or photographed at any moment and leaves nothing behind.

use crate::app::App;
use crate::icons;
use crate::motion::{Camera, Shot};
use crate::theme;
use egui::emath::GuiRounding;
use egui::{pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Stroke, Vec2};
use liyab_mascot::Pose;

/// Who made Liyab. The name is the one the package carries.
const CREATOR: &str = env!("CARGO_PKG_AUTHORS");
const LINE: &str = "EMBEDDED RUST, TAUGHT BY LIA";
/// The room between the name and the kind of thing it is, where the two are drawn large.
pub(crate) const KIND_GAP: f32 = 20.0;

/// Lia's part before the code: she waves, and then her laptop is out and the editor
/// comes out of it.
const WAVES: f32 = 0.15;
const OPENS: f32 = 0.5;
/// She starts to type, stops to think, has the idea, and the last character is in.
const TYPES: f32 = 0.62;
const STOPS: f32 = 1.12;
const RESUMES: f32 = 1.5;
const TYPED: f32 = 1.95;
/// How many rows she has written when she stops to think.
const FIRST_ROWS: usize = 3;
/// Verify is pressed, and the compiler has answered.
const VERIFIES: f32 = 2.02;
const VERIFIED: f32 = 2.3;
/// Upload is pressed: she sends the program over, and it is on the board.
const UPLOADS: f32 = 2.42;
const UPLOADED: f32 = 2.9;
/// The editor starts to close down to the tile, and the mark is whole.
const CLOSES: f32 = 2.85;
const WHOLE: f32 = 3.3;
/// The program runs from then: the light of the mark goes on and off for this long, and
/// this long after the first time it comes on the second time.
const BLINKS: f32 = 0.58;
const AGAIN: f32 = 0.3;
/// She cheers when it runs, and shows the name with a nod.
const CHEERS: f32 = 3.25;
const SHOWS: f32 = 4.1;
const NODS: f32 = 4.45;
/// When who made it is said.
const CREDIT: f32 = 3.75;
/// When the window comes up underneath, and when the opening is over.
const LEAVES: f32 = 5.0;
const LENGTH: f32 = 5.45;
/// Over a window that is already open, it comes in this fast.
const ARRIVES: f32 = 0.18;

/// What a word of the program is, for its colour.
#[derive(Clone, Copy)]
enum Ink {
    Plain,
    Key,
    Kind,
    Call,
    Mark,
    Number,
    Sign,
}

impl Ink {
    /// The colours the editor gives the same words.
    fn colour(self) -> Color32 {
        match self {
            Ink::Plain => theme::TEXT,
            Ink::Key => Color32::from_rgb(255, 138, 91),
            Ink::Kind => Color32::from_rgb(125, 184, 247),
            Ink::Call => Color32::from_rgb(234, 197, 111),
            Ink::Mark => Color32::from_rgb(92, 200, 215),
            Ink::Number => Color32::from_rgb(196, 161, 246),
            Ink::Sign => Color32::from_rgb(180, 180, 190),
        }
    }
}

type Row = &'static [(&'static str, Ink)];

/// The program that is typed: the blink, which is the first one anybody writes.
const PROGRAM: [Row; 8] = [
    &[("#[main]", Ink::Mark)],
    &[
        ("fn", Ink::Key),
        (" ", Ink::Plain),
        ("main", Ink::Call),
        ("() -> ! {", Ink::Sign),
    ],
    &[
        ("    ", Ink::Plain),
        ("let mut", Ink::Key),
        (" led = ", Ink::Plain),
        ("Output", Ink::Kind),
        ("::", Ink::Sign),
        ("new", Ink::Call),
        ("(pin, ", Ink::Plain),
        ("Level", Ink::Kind),
        ("::", Ink::Sign),
        ("Low", Ink::Number),
        (");", Ink::Sign),
    ],
    &[("    ", Ink::Plain), ("loop", Ink::Key), (" {", Ink::Sign)],
    &[
        ("        led.", Ink::Plain),
        ("toggle", Ink::Call),
        ("();", Ink::Sign),
    ],
    &[
        ("        delay.", Ink::Plain),
        ("delay_millis", Ink::Call),
        ("(", Ink::Sign),
        ("500", Ink::Number),
        (");", Ink::Sign),
    ],
    &[("    }", Ink::Sign)],
    &[("}", Ink::Sign)],
];

/// The line of it that the light of the mark is seen to obey once it runs.
const RUNS: Row = &[("led.", Ink::Plain), ("toggle", Ink::Call), ("();", Ink::Sign)];

/// Where her laptop is in the picture of her typing, and her hand in the picture of her
/// sending, as shares of the width and the height the picture is drawn in.
const LAPTOP: (f32, f32) = (0.48, 0.556);
const HAND: (f32, f32) = (0.07, 0.37);

/// How many characters a row of the program has.
fn letters(row: Row) -> usize {
    row.iter().map(|(text, _)| text.len()).sum()
}

/// The first `shown` characters of a row, in the editor's colours.
fn written(painter: &Painter, row: Row, shown: usize, size: f32, alpha: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    let mut left = shown;
    for (text, ink) in row {
        if left == 0 {
            break;
        }
        let take = text.len().min(left);
        job.append(
            &text[..take],
            0.0,
            egui::TextFormat {
                font_id: theme::mono(size),
                color: theme::with_alpha(ink.colour(), alpha),
                ..Default::default()
            },
        );
        left -= take;
    }
    painter.layout_job(job)
}

/// What Lia is doing at a moment of the opening. She writes the program herself.
fn lia(t: f32) -> Shot {
    let play = |pose: Pose, from: f32, to: f32| Shot::play(pose, (t - from) as f64, (to - from) as f64);
    if t < WAVES {
        Shot::still()
    } else if t < OPENS {
        play(Pose::Wave, WAVES, OPENS)
    } else if t < STOPS {
        play(Pose::Type, OPENS, STOPS)
    } else if t < RESUMES {
        play(Pose::Idea, STOPS, RESUMES)
    } else if t < UPLOADS {
        play(Pose::Type, RESUMES, UPLOADS)
    } else if t < CHEERS {
        play(Pose::Zap, UPLOADS, CHEERS)
    } else if t < SHOWS {
        play(Pose::Cheer, CHEERS, SHOWS)
    } else {
        Shot::play(Pose::Point, 0.5, 1.0)
    }
}

/// How much of the program is written at a moment, from nothing to all of it. She
/// writes the first rows, stops, and writes the rest faster once she knows how it goes.
fn typed_share(t: f32) -> f32 {
    let count = |rows: &[Row]| rows.iter().map(|row| letters(row) + 1).sum::<usize>() as f32;
    let first = count(&PROGRAM[..FIRST_ROWS]) / count(&PROGRAM);
    if t < STOPS {
        first * ramp(t, TYPES, STOPS)
    } else {
        first + (1.0 - first) * ramp(t, RESUMES, TYPED)
    }
}

/// Whether she is typing at a moment, for what goes from her laptop to the caret.
fn at_the_keys(t: f32) -> bool {
    (TYPES..STOPS).contains(&t) || (RESUMES..TYPED).contains(&t)
}

/// When the program that runs switches its light, in seconds after it started: on,
/// off, on, off, and on to stay.
const TOGGLES: [f32; 5] = [0.0, 0.16, AGAIN, 0.46, BLINKS];

/// Whether the light of the mark is on, `since` seconds after the program started.
fn lit(since: f32) -> bool {
    TOGGLES.iter().filter(|at| since >= **at).count() % 2 == 1
}

/// A rectangle part of the way from one to another.
pub(crate) fn between(from: Rect, to: Rect, t: f32) -> Rect {
    Rect::from_min_max(from.min.lerp(to.min, t), from.max.lerp(to.max, t))
}

/// How far along something is that goes from `from` to `to`: nought before, one after.
pub(crate) fn ramp(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

/// Fast, then settling.
pub(crate) fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

pub(crate) fn ease_in_out(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Past the end a little, and back.
pub(crate) fn overshoot(t: f32) -> f32 {
    const BACK: f32 = 1.70158;
    1.0 + (BACK + 1.0) * (t - 1.0).powi(3) + BACK * (t - 1.0).powi(2)
}

/// A number from nought to one that is always the same for the same seed.
fn noise(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B1).wrapping_add(0x7F4A_7C15);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// A soft light: brightest in the middle, nothing at its edge.
pub(crate) fn glow(painter: &Painter, centre: Pos2, radius: f32, colour: Color32) {
    const AROUND: u32 = 40;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(centre, colour);
    for (reach, strength) in [(0.45, 0.4), (1.0, 0.0)] {
        for i in 0..AROUND {
            let angle = i as f32 / AROUND as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(
                centre + Vec2::angled(angle) * radius * reach,
                colour.gamma_multiply(strength),
            );
        }
    }
    for i in 0..AROUND {
        let next = (i + 1) % AROUND;
        let (inner, inner_next) = (1 + i, 1 + next);
        let (outer, outer_next) = (1 + AROUND + i, 1 + AROUND + next);
        mesh.add_triangle(0, inner, inner_next);
        mesh.add_triangle(inner, outer, outer_next);
        mesh.add_triangle(inner, outer_next, inner_next);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Sparks that rise from the bottom of the window, as from a fire: `liyab` is a blaze.
pub(crate) fn embers(painter: &Painter, screen: Rect, t: f32, s: f32, strength: f32, seed: u32) {
    if strength <= 0.0 {
        return;
    }
    for i in 0..44u32 {
        let n = |k: u32| noise(seed + i * 16 + k);
        let through = (t / (2.4 + 2.6 * n(0)) + n(1)).fract();
        let sway = (t * (0.7 + n(3)) + i as f32).sin() * 16.0 * s;
        let x = screen.left() + screen.width() * n(2) + sway;
        let y = screen.bottom() + 8.0 - through * screen.height() * (0.3 + 0.6 * n(4));
        let size = 2.0 + (n(5) * 2.6).floor();
        let alpha = (1.0 - through).powf(1.6) * (0.2 + 0.6 * n(6)) * strength;
        let colour = theme::mix(theme::EMBER, theme::AMBER, n(7));
        painter.rect_filled(
            Rect::from_center_size(pos2(x, y).round(), vec2(size, size)),
            0,
            theme::with_alpha(colour, alpha),
        );
    }
}

/// Sparks thrown up from a place, `since` seconds ago.
fn burst(painter: &Painter, origin: Pos2, width: f32, since: f32, s: f32, seed: u32) {
    if !(0.0..1.3).contains(&since) {
        return;
    }
    for i in 0..26u32 {
        let n = |k: u32| noise(seed + i * 8 + k);
        let life = 0.55 + 0.7 * n(2);
        let age = since / life;
        if age >= 1.0 {
            continue;
        }
        let angle = -std::f32::consts::FRAC_PI_2 + (n(0) - 0.5) * 2.3;
        let speed = (80.0 + 240.0 * n(1)) * s;
        let flown = Vec2::angled(angle) * speed * since * (1.0 - 0.45 * age);
        let at = origin + vec2((n(3) - 0.5) * width, -30.0 * s * since * since) + flown;
        let size = 2.0 + (n(4) * 2.6).floor();
        let colour = theme::mix(theme::EMBER, theme::AMBER, n(5));
        painter.rect_filled(
            Rect::from_center_size(at.round(), vec2(size, size)),
            0,
            theme::with_alpha(colour, (1.0 - age).powf(1.3)),
        );
    }
}

/// Light thrown from a place onto an upright edge: bright where it leaves, and all
/// but gone where it lands. Her laptop throws the editor like this.
fn beam(painter: &Painter, from: Pos2, edge: [Pos2; 2], colour: Color32, strength: f32) {
    if strength <= 0.0 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(from, colour.gamma_multiply(0.3 * strength));
    mesh.colored_vertex(edge[0], colour.gamma_multiply(0.025 * strength));
    mesh.colored_vertex(edge[1], colour.gamma_multiply(0.025 * strength));
    mesh.add_triangle(0, 1, 2);
    painter.add(egui::Shape::mesh(mesh));
}

/// What she types, on its way from her laptop to where the caret stands: squares one
/// after another, on a bow.
fn stream(painter: &Painter, from: Pos2, to: Pos2, t: f32, s: f32, strength: f32, hot: Color32) {
    if strength <= 0.0 {
        return;
    }
    const SQUARES: u32 = 18;
    let over = from.lerp(to, 0.5) - vec2(0.0, 74.0 * s);
    for i in 0..SQUARES {
        let along = (t * 5.5 + i as f32 / SQUARES as f32).fract();
        let rising = from.lerp(over, along);
        let falling = over.lerp(to, along);
        let at = rising.lerp(falling, along) + vec2(0.0, (noise(900 + i) - 0.5) * 10.0 * s);
        let side = ((3.0 + (noise(910 + i) * 2.6).floor()) * s).round().max(2.0);
        let seen = (along * std::f32::consts::PI).sin().powf(0.5) * strength;
        painter.rect_filled(
            Rect::from_center_size(pos2(at.x.round(), at.y.round()), vec2(side, side)),
            0,
            theme::with_alpha(theme::mix(hot, theme::EMBER, along), seen),
        );
    }
}

/// A bolt from her hand to a place, in squares: its light first, wide and faint, then a
/// thinner strand beside it, then the bolt itself. It is tied down at both ends, free in
/// between, and another one many times a second.
fn bolt(painter: &Painter, from: Pos2, to: Pos2, t: f32, s: f32, strength: f32, hot: Color32) {
    if strength <= 0.0 {
        return;
    }
    const JOINTS: u32 = 9;
    let frame = (t * 24.0) as u32;
    let across = to - from;
    let aside = across.rot90().normalized();
    for (strand, width, weight, colour) in [
        (0u32, 10.0f32, 0.14f32, theme::EMBER),
        (1, 2.5, 0.55, theme::AMBER),
        (0, 4.0, 1.0, hot),
    ] {
        let side = (width * s).round().max(2.0);
        let mut last = from;
        for joint in 1..=JOINTS {
            let along = joint as f32 / JOINTS as f32;
            let free = (along * std::f32::consts::PI).sin();
            let sway = (noise(40_000 + frame * 64 + strand * 16 + joint) - 0.5) * 84.0 * s * free;
            let next = from + across * along + aside * sway;
            let steps = ((next - last).length() / (side * 0.8)).ceil().max(1.0) as u32;
            for step in 0..steps {
                let at = last.lerp(next, step as f32 / steps as f32);
                painter.rect_filled(
                    Rect::from_center_size(pos2(at.x.round(), at.y.round()), vec2(side, side)),
                    0,
                    theme::with_alpha(colour, strength * weight),
                );
            }
            last = next;
        }
    }
}

/// Text in capitals with air between the letters, and how wide it came out.
pub(crate) fn spaced(painter: &Painter, text: &str, size: f32, air: f32, colour: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: theme::mono_medium(size),
            color: colour,
            extra_letter_spacing: air,
            ..Default::default()
        },
    );
    painter.layout_job(job)
}

impl App {
    /// Starts the opening. Over a window that is already open it comes in softly.
    pub fn open_intro(&mut self, over_the_window: bool) {
        self.studio.intro = Some(self.now());
        self.studio.intro_arrives = over_the_window;
        self.studio.intro_waits = 0;
        self.studio.intro_held = None;
        self.studio.intro_stage.wipe();
    }

    /// Shows the opening as it is at a moment, and holds it there for a picture. A
    /// moment past its end puts it away.
    pub fn hold_intro(&mut self, at: f32) {
        if at >= LENGTH {
            if self.studio.intro.is_some() {
                self.end_intro(false);
            }
            return;
        }
        if self.studio.intro_held.is_none() {
            self.studio.intro_stage.wipe();
        }
        self.studio.intro = Some(self.now());
        self.studio.intro_arrives = false;
        self.studio.intro_waits = 0;
        self.studio.intro_held = Some(at.max(0.0));
    }

    /// What she says hello with. The first time Liyab is opened she says who she is;
    /// after that she takes turns between her shorter greetings.
    pub fn greeting(&self) -> &'static str {
        match self.settings.starts {
            0 | 1 => "hello",
            starts if starts % 2 == 0 => "hello2",
            _ => "hello3",
        }
    }

    fn end_intro(&mut self, played: bool) {
        self.studio.intro = None;
        self.studio.intro_held = None;
        let now = self.now();
        self.studio.gesture(Pose::Wave, now, 2.5);
        // She says hello to whoever has just opened the window and seen it through.
        let greeting = self.lesson.is_none() && self.said == crate::app::HELLO;
        if played && greeting && !self.settings.muted && !self.scripted && !self.studio.voice.active()
        {
            let key = self.greeting();
            self.studio.voice.play(key);
        }
    }

    /// Draws the opening while it is on. It says whether it has the window to
    /// itself: as it comes in over an open window and as it leaves, the window is
    /// drawn underneath it.
    pub fn intro_frame(&mut self, ctx: &egui::Context) -> bool {
        let Some(started) = self.studio.intro else {
            return false;
        };
        let now = self.now();
        if self.settings.reduced_motion {
            self.end_intro(false);
            return false;
        }
        if self.studio.intro_waits > 0 {
            // The window has just been made. Its first frames are only the dark
            // canvas, and the opening starts counting when they are through.
            self.studio.intro_waits -= 1;
            self.studio.intro = Some(now);
            let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("intro"));
            ctx.layer_painter(layer)
                .rect_filled(ctx.screen_rect(), 0, theme::CANVAS);
            ctx.request_repaint();
            return true;
        }
        // Held at a moment for a picture, it neither runs on nor can be skipped.
        let held = self.studio.intro_held;
        let mut t = held.unwrap_or((now - started) as f32);
        if t >= LENGTH {
            self.end_intro(true);
            return false;
        }
        let skipped = held.is_none()
            && t < LEAVES
            && ctx.input(|input| {
                input.pointer.any_pressed()
                    || input.key_pressed(egui::Key::Escape)
                    || input.key_pressed(egui::Key::Space)
            });
        if skipped {
            // Skipping goes to the end of it: the mark still takes its place.
            self.studio.intro = Some(now - LEAVES as f64);
            t = LEAVES;
        }

        let screen = ctx.screen_rect();
        let s = (screen.width() / 1280.0)
            .min(screen.height() / 720.0)
            .clamp(0.7, 1.7);
        let leaving = ease_in_out(ramp(t, LEAVES, LENGTH));
        let arriving = if self.studio.intro_arrives {
            ramp(t, 0.0, ARRIVES)
        } else {
            1.0
        };
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("intro"));
        // The mark is drawn whole to the end. Everything else goes as the window
        // comes up.
        let top = ctx.layer_painter(layer);
        let mut scene = top.clone();
        scene.set_opacity((1.0 - leaving) * arriving);
        scene.rect_filled(screen, 0, theme::CANVAS);

        // Where the mark ends up, on a tile whose units are whole pixels, and the
        // editor that closes down to it.
        let per_point = top.pixels_per_point();
        let side = (144.0 * s * per_point / 8.0).round() * 8.0 / per_point;
        let middle = screen.center() + vec2(-24.0, -6.0) * s;
        let home = Rect::from_center_size(middle + vec2(-300.0, -30.0) * s, vec2(side, side))
            .round_to_pixels(per_point);
        let desk = Rect::from_center_size(
            home.center() + vec2(64.0, 6.0) * s,
            vec2(500.0, 296.0) * s,
        );
        // Lia stands on the side the editor is not. Her laptop is where the editor comes
        // from, and her hand is where the program leaves her when she sends it.
        let here = ramp(t, 0.1, 0.44);
        let figure = vec2(240.0, 384.0) * s;
        let feet = pos2(
            middle.x + 330.0 * s + (1.0 - ease_out(here)) * 46.0 * s,
            middle.y + 222.0 * s,
        );
        let area = Rect::from_min_size(pos2(feet.x - figure.x / 2.0, feet.y - figure.y), figure);
        let laptop = area.min + vec2(LAPTOP.0 * figure.x, LAPTOP.1 * figure.y);
        let hand = area.min + vec2(HAND.0 * figure.x, HAND.1 * figure.y);

        let closing = ease_in_out(ramp(t, CLOSES, WHOLE - 0.12));
        let closed = closing >= 1.0;
        // The editor comes out of her laptop, small at first, and goes back into the tile.
        let out = ramp(t, OPENS - 0.04, OPENS + 0.26);
        let resting = between(desk, home, closing);
        let card = if closing > 0.0 {
            resting
        } else {
            let seed = Rect::from_center_size(laptop, desk.size() * 0.05);
            let grown = between(seed, desk, ease_out(out));
            Rect::from_center_size(grown.center(), grown.size() * (0.9 + 0.1 * overshoot(out)))
        };
        let built = ramp(t, UPLOADS, WHOLE);
        let nod = NODS;
        let flash = |at: f32| (1.0 - ramp(t, at, at + 0.9)) * (t >= at) as u8 as f32;
        let hot = Color32::from_rgb(255, 226, 168);

        // A light behind it all, a board of pads, and sparks behind everything.
        glow(
            &scene,
            resting.center(),
            (300.0 + 60.0 * flash(WHOLE).max(flash(nod))) * s,
            theme::with_alpha(theme::EMBER, 0.04 + 0.08 * built + 0.06 * flash(nod)),
        );
        let pitch = 32.0 * s;
        let seen = ramp(t, 0.0, 0.4);
        let first = pos2(
            screen.center().x - (screen.width() / 2.0 / pitch).ceil() * pitch,
            screen.center().y - (screen.height() / 2.0 / pitch).ceil() * pitch,
        );
        let mut y = first.y;
        while y < screen.bottom() {
            let mut x = first.x;
            while x < screen.right() {
                // A ring of light crosses the board when the mark is whole, and at her nod.
                let from_mark = pos2(x, y).distance(home.center());
                let mut lit: f32 = 0.0;
                for at in [WHOLE, WHOLE + AGAIN, nod] {
                    if t >= at {
                        let ring = (t - at) * 820.0 * s;
                        let near = 1.0 - (from_mark - ring).abs() / (64.0 * s);
                        lit = lit.max(near * (1.0 - ramp(t, at, at + 1.0)));
                    }
                }
                let colour = theme::mix(Color32::from_gray(66), theme::EMBER, lit);
                scene.rect_filled(
                    Rect::from_center_size(pos2(x, y).round(), vec2(2.0, 2.0)),
                    0,
                    theme::with_alpha(colour, (0.42 + 0.5 * lit.max(0.0)) * seen),
                );
                x += pitch;
            }
            y += pitch;
        }
        embers(&scene, screen, t, s, 0.2 + 0.7 * built, 0);

        // The editor: a tab, the two buttons of the top bar, and the program.
        let head = 34.0 * s;
        let size = 14.5 * s;
        let line = 21.0 * s;
        let code_at = desk.left_top() + vec2(52.0 * s, head + 16.0 * s);
        let chrome = ramp(t, OPENS + 0.14, OPENS + 0.32) * (1.0 - ramp(t, CLOSES - 0.08, CLOSES + 0.14));
        let writing = 1.0 - ramp(t, UPLOADS + 0.06, UPLOADED - 0.04);
        // Her laptop throws the editor: a light from it to the edge of the card, which
        // flickers while she types.
        // It is thrown while the laptop is out: not while she stops to think, and not
        // once she sends the program.
        let before = ease_out(out) * (1.0 - ramp(t, STOPS - 0.04, STOPS + 0.08));
        let after = ramp(t, RESUMES - 0.06, RESUMES + 0.08) * (1.0 - ramp(t, UPLOADS - 0.08, UPLOADS + 0.04));
        let thrown = before.max(after);
        if thrown > 0.0 && !closed {
            let flicker = if at_the_keys(t) {
                0.8 + 0.2 * noise(300 + (t * 30.0) as u32)
            } else {
                0.8
            };
            beam(
                &scene,
                laptop - vec2(0.17 * figure.x, 0.0),
                [
                    card.right_top() + vec2(-2.0 * s, 0.14 * card.height()),
                    card.right_bottom() + vec2(-2.0 * s, -0.14 * card.height()),
                ],
                theme::EMBER,
                thrown * flicker,
            );
        }
        if !closed && out > 0.02 {
            let round = (12.0 * s + (0.225 * side - 12.0 * s) * closing).clamp(2.0, 120.0) as u8;
            scene.rect_filled(
                card,
                egui::CornerRadius::same(round),
                theme::mix(theme::PANEL, Color32::from_rgb(27, 28, 35), closing),
            );
            scene.rect_stroke(
                card,
                egui::CornerRadius::same(round),
                Stroke::new(1.0, theme::mix(theme::BORDER, Color32::from_rgb(52, 54, 65), closing)),
                egui::StrokeKind::Inside,
            );
        }
        if chrome > 0.0 {
            let ink = |colour: Color32| theme::with_alpha(colour, chrome);
            icons::paint(
                &scene,
                Rect::from_center_size(desk.left_top() + vec2(22.0 * s, head / 2.0), vec2(14.0, 14.0) * s),
                icons::Icon::Code,
                ink(theme::EMBER),
            );
            scene.text(
                desk.left_top() + vec2(36.0 * s, head / 2.0),
                Align2::LEFT_CENTER,
                "blink.rs",
                theme::medium(12.5 * s),
                ink(theme::TEXT),
            );
            for (index, (label, pressed, done)) in
                [("Verify", VERIFIES, VERIFIED), ("Upload", UPLOADS, UPLOADED)]
                    .into_iter()
                    .enumerate()
            {
                let width = 62.0 * s;
                let chip = Rect::from_min_size(
                    pos2(
                        desk.right() - (2 - index) as f32 * (width + 8.0 * s) - 4.0 * s,
                        desk.top() + 7.0 * s,
                    ),
                    vec2(width, 20.0 * s),
                );
                let working = t >= pressed && t < done;
                let press = flash(pressed).powi(2);
                let fill = theme::mix(theme::PANEL_HOVER, theme::EMBER, if working { 1.0 } else { press });
                scene.rect_filled(chip.expand(2.0 * s * press), egui::CornerRadius::same(6), ink(fill));
                scene.text(
                    chip.center(),
                    Align2::CENTER_CENTER,
                    label,
                    theme::medium(11.0 * s),
                    ink(if working { theme::CANVAS } else { theme::TEXT }),
                );
            }
            let under = desk.top() + head;
            scene.line_segment(
                [pos2(desk.left(), under), pos2(desk.right(), under)],
                Stroke::new(1.0, ink(theme::BORDER)),
            );
            // What the buttons are doing, along the line under them.
            for (from, to, colour) in [
                (VERIFIES, VERIFIED, theme::GREEN),
                (UPLOADS, UPLOADED, theme::EMBER),
            ] {
                let done = ramp(t, from, to);
                if done > 0.0 && t < to + 0.25 {
                    scene.line_segment(
                        [
                            pos2(desk.left(), under),
                            pos2(desk.left() + desk.width() * ease_out(done), under),
                        ],
                        Stroke::new(2.0 * s, ink(theme::with_alpha(colour, 1.0 - ramp(t, to, to + 0.25)))),
                    );
                }
            }
            // And in words, at the foot of the editor.
            let (words, colour) = if t < VERIFIES {
                (String::new(), theme::TEXT_DIM)
            } else if t < VERIFIED {
                ("Compiling blink for the ESP32-C3".to_string(), theme::TEXT_DIM)
            } else if t < UPLOADS {
                ("It builds. No errors.".to_string(), theme::GREEN)
            } else if t < UPLOADED {
                (
                    format!("Uploading {:.0}%", 100.0 * ramp(t, UPLOADS, UPLOADED)),
                    theme::EMBER,
                )
            } else {
                ("It runs.".to_string(), theme::GREEN)
            };
            scene.text(
                desk.left_bottom() + vec2(18.0 * s, -18.0 * s),
                Align2::LEFT_CENTER,
                words,
                theme::mono(12.0 * s),
                ink(colour),
            );
        }
        // The program, as far as it has been typed, and where the caret stands.
        let total: usize = PROGRAM.iter().map(|row| letters(row) + 1).sum();
        let typed = (typed_share(t) * total as f32 + 0.001) as usize;
        let mut left = typed;
        let mut caret_row = 0;
        let mut caret_x = 0.0;
        for (row, words) in PROGRAM.iter().enumerate() {
            let length = letters(words);
            let shown = left.min(length);
            let at = pos2(code_at.x, code_at.y + row as f32 * line);
            if chrome > 0.0 && t >= TYPES {
                scene.text(
                    pos2(code_at.x - 16.0 * s, at.y + line * 0.44),
                    Align2::RIGHT_CENTER,
                    (row + 1).to_string(),
                    theme::mono(11.5 * s),
                    theme::with_alpha(theme::TEXT_FAINT, chrome),
                );
                let galley = written(&scene, words, shown, size, writing * chrome);
                caret_x = galley.size().x;
                scene.galley(at, galley, theme::TEXT);
            }
            caret_row = row;
            if left <= length {
                break;
            }
            left -= length + 1;
        }

        // What was typed goes into the caret, a few squares at a time.
        let dash = icons::parts()[1].rect(home);
        let typing = Rect::from_min_size(
            pos2(
                code_at.x + caret_x + 2.0 * s,
                code_at.y + caret_row as f32 * line + 2.0 * s,
            ),
            vec2(5.0 * s, line - 5.0 * s),
        );
        let gather = ease_in_out(ramp(t, UPLOADS + 0.2, WHOLE - 0.14));
        let caret = between(typing, dash, gather);
        if t > UPLOADS && !closed {
            for i in 0..72u32 {
                let n = |k: u32| noise(7000 + i * 8 + k);
                let row = (i % PROGRAM.len() as u32) as usize;
                let starts = UPLOADS + 0.04 + 0.36 * n(0);
                let flight = ramp(t, starts, starts + 0.26);
                if flight <= 0.0 || flight >= 1.0 {
                    continue;
                }
                let from = pos2(
                    code_at.x + n(1) * letters(PROGRAM[row]) as f32 * size * 0.6,
                    code_at.y + (row as f32 + 0.5) * line,
                );
                let lift = 4.0 * flight * (1.0 - flight) * (n(2) - 0.3) * 26.0 * s;
                let at = from.lerp(caret.center(), flight * flight) - vec2(0.0, lift);
                let side = 2.0 + (n(3) * 2.5).floor();
                scene.rect_filled(
                    Rect::from_center_size(pos2(at.x.round(), at.y.round()), vec2(side, side)),
                    0,
                    theme::with_alpha(theme::mix(hot, theme::EMBER, flight), 1.0 - 0.4 * flight),
                );
            }
        }
        if t >= TYPES - 0.1 && !closed {
            let fed = ramp(t, UPLOADS, UPLOADED);
            if fed > 0.0 {
                glow(
                    &scene,
                    caret.center(),
                    (34.0 + 70.0 * fed) * s,
                    theme::with_alpha(theme::EMBER, 0.10 + 0.16 * fed),
                );
            }
            // While she thinks, and between typing and the buttons, it blinks as a caret does.
            let waits = (t > TYPED && t < VERIFIES) || (t > STOPS && t < RESUMES);
            if !waits || (t * 4.0).fract() < 0.6 {
                icons::pill(&scene, caret, theme::mix(theme::EMBER, hot, 0.5 * fed * (1.0 - gather)));
            }
        }

        // The mark: the tile the editor closed down to, the caret, and three dots.
        let slot = self
            .places
            .get("logo")
            .copied()
            .unwrap_or(Rect::from_min_size(pos2(12.0, 12.0), vec2(32.0, 32.0)));
        let beat = 1.0 + 0.045 * flash(WHOLE).powi(3) + 0.03 * flash(nod).powi(3);
        let tile = Rect::from_center_size(
            home.center().lerp(slot.center(), leaving),
            (home.size() + (slot.size() - home.size()) * leaving) * beat,
        );
        if closed {
            for at in [WHOLE, WHOLE + AGAIN, nod] {
                let ring = ramp(t, at, at + 0.55);
                if ring > 0.0 && ring < 1.0 {
                    let grown = home.expand(46.0 * s * ease_out(ring));
                    scene.rect_stroke(
                        grown,
                        egui::CornerRadius::same((grown.width() * 0.225).min(250.0) as u8),
                        Stroke::new(
                            2.0 * s * (1.0 - ring) + 0.5,
                            theme::with_alpha(theme::EMBER, 0.8 * (1.0 - ring)),
                        ),
                        egui::StrokeKind::Middle,
                    );
                }
            }
            icons::tile(&top, tile);
            let mut dot = 0;
            for part in icons::parts() {
                let place = part.rect(tile);
                if part.dash {
                    // The program that was typed is running, and this is its light: on,
                    // off, on, off. Then the caret stays lit, and breathes a little.
                    let since = t - WHOLE;
                    let pulse = 0.5 + 0.5 * (since * 5.0).sin();
                    let glowing = 0.25 * pulse + 0.6 * flash(WHOLE).max(flash(WHOLE + AGAIN)).max(flash(nod));
                    let colour = if lit(since) {
                        theme::mix(theme::EMBER, hot, glowing.min(0.85))
                    } else {
                        theme::mix(Color32::from_rgb(27, 28, 35), theme::EMBER, 0.3)
                    };
                    icons::pill(&top, place, colour);
                    if since < BLINKS + 0.3 && lit(since) {
                        let last = TOGGLES.iter().rev().find(|at| since >= **at).copied().unwrap_or(0.0);
                        glow(
                            &top,
                            place.center(),
                            (70.0 + 50.0 * ramp(since, last, last + 0.14)) * s,
                            theme::with_alpha(theme::EMBER, 0.3 * (1.0 - ramp(since, BLINKS, BLINKS + 0.3))),
                        );
                    }
                    continue;
                }
                let lands = WHOLE - 0.08 + 0.08 * dot as f32;
                dot += 1;
                let grown = overshoot(ramp(t, lands, lands + 0.24));
                if t < lands {
                    continue;
                }
                icons::pill(
                    &top,
                    Rect::from_center_size(place.center(), place.size() * grown),
                    theme::mix(hot, part.colour(), ramp(t, lands, lands + 0.4)),
                );
            }
        }
        let lit_from = pos2(dash.center().x, dash.top());
        burst(&scene, lit_from, dash.width() * 3.0, t - WHOLE, s, 1000);
        burst(&scene, lit_from, dash.width() * 3.0, t - (WHOLE + AGAIN), s, 3000);
        burst(&scene, lit_from, dash.width() * 3.0, t - nod, s, 5000);
        // What it runs, said under the tile each time the light is switched.
        if closed && t < WHOLE + BLINKS + 0.5 {
            let since = t - WHOLE;
            let last = TOGGLES.iter().rev().find(|at| since >= **at).copied().unwrap_or(0.0);
            let said = 1.0 - ramp(since, last + 0.08, last + 0.42);
            if said > 0.0 {
                let words = written(&scene, RUNS, letters(RUNS), 13.0 * s, said);
                scene.galley(
                    pos2(home.center().x - words.size().x / 2.0, home.bottom() + 16.0 * s),
                    words,
                    theme::TEXT,
                );
            }
        }

        // The name in full. Its letters come up one after another, still hot: the word,
        // and after it what kind of thing it is, lighter.
        let font = theme::bold(80.0 * s);
        let kind_font = theme::body(80.0 * s);
        let word = scene.layout_no_wrap(liyab_core::NAME.to_string(), font.clone(), theme::TEXT);
        let kind = scene.layout_no_wrap(liyab_core::KIND.to_string(), kind_font.clone(), theme::TEXT);
        let word_at = pos2(
            home.right() + 38.0 * s,
            home.center().y - word.size().y * 0.66,
        );
        let kind_from = word.size().x + KIND_GAP * s;
        let glyphs = word.rows.first().map(|row| row.glyphs.clone()).unwrap_or_default();
        let kind_glyphs = kind.rows.first().map(|row| row.glyphs.clone()).unwrap_or_default();
        let letters = glyphs
            .iter()
            .map(|glyph| (glyph.pos.x, glyph.chr, &font, theme::TEXT))
            .chain(
                kind_glyphs
                    .iter()
                    .map(|glyph| (kind_from + glyph.pos.x, glyph.chr, &kind_font, theme::TEXT_DIM)),
            );
        for (index, (across, letter, font, rests)) in letters.enumerate() {
            let arrives = WHOLE + 0.06 + 0.07 * index as f32;
            let up = ramp(t, arrives, arrives + 0.34);
            if up <= 0.0 {
                continue;
            }
            // At her nod a light runs along the word, a letter at a time.
            let from = nod + 0.06 * index as f32;
            let lit = ramp(t, from, from + 0.12) * (1.0 - ramp(t, from + 0.12, from + 0.5));
            let cooled = theme::mix(theme::EMBER, rests, ramp(t, arrives + 0.06, arrives + 0.6));
            let colour = theme::mix(cooled, hot, 0.85 * lit);
            let lift = (1.0 - overshoot(up)) * 26.0 * s - 4.0 * s * lit;
            scene.text(
                word_at + vec2(across, lift),
                Align2::LEFT_TOP,
                letter,
                font.clone(),
                theme::with_alpha(colour, ramp(up, 0.0, 0.45)),
            );
        }
        // Under it a dash of ember, and a line that is typed.
        let said_from = WHOLE + 0.3;
        let drawn = ease_out(ramp(t, said_from, said_from + 0.32));
        let underline = Rect::from_min_size(
            word_at + vec2(5.0 * s, word.size().y + 2.0 * s),
            vec2(60.0 * s * drawn, 6.0 * s),
        );
        if drawn > 0.02 {
            icons::pill(&scene, underline, theme::EMBER);
        }
        if t > said_from + 0.1 {
            let typed = (((t - said_from - 0.1) * 46.0).max(0.0) as usize).min(LINE.len());
            let said = spaced(&scene, &LINE[..typed], 12.5 * s, 1.5 * s, theme::TEXT_DIM);
            let said_at = underline.left_bottom() + vec2(0.0, 13.0 * s);
            let end = said_at + vec2(said.size().x + 3.0 * s, 1.0 * s);
            let height = said.size().y.max(15.0 * s) - 3.0 * s;
            scene.galley(said_at, said, theme::TEXT_DIM);
            if typed < LINE.len() || (t * 2.6).fract() < 0.55 {
                scene.rect_filled(
                    Rect::from_min_size(end, vec2(7.0 * s, height)),
                    1,
                    theme::EMBER,
                );
            }
        }

        // Lia, on the side the editor is not. She writes it, sends it, and shows the name.
        if here > 0.0 {
            glow(
                &scene,
                area.center() - vec2(0.0, 30.0 * s),
                250.0 * s,
                theme::with_alpha(theme::VIOLET, 0.075 * here),
            );
            scene.add(egui::Shape::ellipse_filled(
                feet + vec2(0.0, 4.0 * s),
                vec2(figure.x * 0.3, figure.y * 0.022),
                Color32::from_black_alpha((120.0 * here) as u8),
            ));
            self.studio
                .intro_stage
                .paint_at(&scene, area, Camera::Bench, lia(t), here);
        }
        // What she types goes across to the caret, and the keys light her laptop.
        if at_the_keys(t) && !closed {
            let keys = 0.6 + 0.4 * noise(500 + (t * 24.0) as u32);
            glow(&scene, laptop, 44.0 * s, theme::with_alpha(hot, 0.16 * keys));
            stream(&scene, laptop - vec2(0.12 * figure.x, 0.03 * figure.y), typing.center(), t, s, 1.0, hot);
        }
        // Verify is a key of hers: her laptop answers in green when it is pressed.
        let pressed = flash(VERIFIES) * (1.0 - ramp(t, VERIFIES, VERIFIES + 0.4));
        if pressed > 0.0 && !closed {
            glow(&scene, laptop, 58.0 * s, theme::with_alpha(theme::GREEN, 0.3 * pressed));
        }
        // She sends it: a bolt from her hand to the caret, which takes it to the tile.
        let sent = ramp(t, UPLOADS + 0.03, UPLOADS + 0.1) * (1.0 - ramp(t, CLOSES + 0.06, CLOSES + 0.24));
        if sent > 0.0 && !closed {
            glow(&scene, hand, 54.0 * s, theme::with_alpha(hot, 0.2 * sent));
            bolt(&scene, hand, caret.center(), t, s, sent, hot);
        }
        embers(&scene, screen, t, s, 0.1 + 0.32 * built, 90_000);

        // Who made it.
        let said = ramp(t, CREDIT, CREDIT + 0.45);
        if said > 0.0 {
            let rise = (1.0 - ease_out(said)) * 12.0 * s;
            let at = pos2(screen.center().x, screen.bottom() - 82.0 * s + rise);
            let label = spaced(
                &scene,
                "CREATED BY",
                10.5 * s,
                2.4 * s,
                theme::with_alpha(theme::TEXT_FAINT, said),
            );
            scene.galley(
                at - vec2(label.size().x / 2.0, 0.0),
                label,
                theme::TEXT_FAINT,
            );
            scene.text(
                at + vec2(0.0, 30.0 * s),
                Align2::CENTER_CENTER,
                CREATOR,
                theme::heading(17.0 * s),
                theme::with_alpha(theme::TEXT, said),
            );
        }
        scene.text(
            screen.right_bottom() - vec2(22.0, 17.0),
            Align2::RIGHT_BOTTOM,
            "Click to skip",
            theme::body(12.0),
            theme::with_alpha(theme::TEXT_FAINT, ramp(t, 0.3, 0.8)),
        );

        ctx.request_repaint();
        t >= ARRIVES * (self.studio.intro_arrives as u8 as f32) && t < LEAVES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_opening_is_in_order_and_short() {
        let order = [
            0.0, WAVES, OPENS, TYPES, STOPS, RESUMES, TYPED, VERIFIES, VERIFIED, UPLOADS, CLOSES,
            UPLOADED, CHEERS, WHOLE, CREDIT, WHOLE + BLINKS, SHOWS, NODS, LEAVES, LENGTH,
        ];
        assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
        assert!(LENGTH <= 5.5, "nobody waits longer than that for a window");
    }

    #[test]
    fn the_program_that_is_typed_is_a_blink_that_fits_the_editor() {
        let text: Vec<String> = PROGRAM
            .iter()
            .map(|row| row.iter().map(|(words, _)| *words).collect())
            .collect();
        assert_eq!(text[0], "#[main]");
        assert_eq!(text[1], "fn main() -> ! {");
        assert!(text.iter().any(|row| row.contains("led.toggle();")));
        assert!(text.iter().any(|row| row.contains("delay.delay_millis(500);")));
        assert_eq!(text[7], "}");
        for row in &text {
            assert!(row.is_ascii(), "it is typed a byte at a time: {row}");
            assert!(row.len() <= 48, "it has to fit the editor: {row}");
        }
        // Braces that are opened are closed.
        let all = text.join("\n");
        assert_eq!(all.matches('{').count(), all.matches('}').count());
    }

    #[test]
    fn lia_writes_it_sends_it_cheers_and_shows() {
        let at = |t: f32| lia(t).sprite(0.0).pose;
        assert_eq!(at(0.0), Pose::Rest);
        assert_eq!(at(0.3), Pose::Wave);
        assert_eq!(at(0.9), Pose::Type, "she writes the program herself");
        assert_eq!(at(1.3), Pose::Idea, "she stops, and knows how it goes on");
        assert_eq!(at(1.8), Pose::Type, "and writes the rest");
        assert_eq!(at(2.2), Pose::Type, "she is at the keys while it is verified");
        assert_eq!(at(2.7), Pose::Zap, "she sends it");
        assert_eq!(at(3.5), Pose::Cheer, "when it runs");
        assert_eq!(at(4.6), Pose::Point, "and then the name");
    }

    #[test]
    fn she_types_the_first_rows_stops_and_types_the_rest() {
        assert_eq!(typed_share(0.0), 0.0);
        assert_eq!(typed_share(TYPES), 0.0);
        assert!((typed_share(TYPED) - 1.0).abs() < 1e-6);
        assert!((typed_share(LENGTH) - 1.0).abs() < 1e-6);
        // It never goes back, and it stands still while she thinks.
        let mut before = 0.0;
        for step in 0..=545 {
            let share = typed_share(step as f32 / 100.0);
            assert!(share >= before, "at {step}");
            before = share;
        }
        assert_eq!(typed_share(STOPS), typed_share(RESUMES));
        // What stands there when she stops is whole rows, so the caret waits on an empty one.
        let total: usize = PROGRAM.iter().map(|row| letters(row) + 1).sum();
        let first: usize = PROGRAM[..FIRST_ROWS].iter().map(|row| letters(row) + 1).sum();
        assert_eq!((typed_share(STOPS + 0.1) * total as f32 + 0.001) as usize, first);
        assert!(at_the_keys(0.9) && !at_the_keys(1.3) && at_the_keys(1.8) && !at_the_keys(2.2));
        // She writes faster once she knows.
        let rate = |share: f32, from: f32, to: f32| share / (to - from);
        let stopped = typed_share(STOPS);
        assert!(rate(1.0 - stopped, RESUMES, TYPED) > rate(stopped, TYPES, STOPS));
    }

    #[test]
    fn the_light_of_the_mark_blinks_as_the_program_says() {
        assert!(!lit(-0.1), "nothing runs before it is sent");
        assert!(lit(0.0) && lit(0.1));
        assert!(!lit(0.2));
        assert!(lit(AGAIN) && lit(0.4));
        assert!(!lit(0.5));
        assert!(lit(BLINKS) && lit(2.0), "and then it stays lit");
        assert!(TOGGLES.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(TOGGLES[2], AGAIN);
        assert_eq!(TOGGLES[TOGGLES.len() - 1], BLINKS);
        // The line that is shown with it is a line of the program that was typed.
        let shown: String = RUNS.iter().map(|(words, _)| *words).collect();
        assert!(PROGRAM.iter().any(|row| {
            let row: String = row.iter().map(|(words, _)| *words).collect();
            row.trim() == shown
        }));
    }

    #[test]
    fn the_creator_is_named_in_full() {
        assert_eq!(CREATOR, "Jan Clyde T. Talosig");
        assert!(LINE.is_ascii(), "it is typed a byte at a time");
    }
}
