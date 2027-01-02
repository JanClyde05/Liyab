//! A quiet event track next to the editor. No keys or sketch contents ever
//! enter the scene. The clock advances on a fixed grid, not once per repaint.
use super::{unit, Bag, Cue, Studio};
use crate::app::App;
use crate::icons::{self, Icon};
use crate::motion::{Shot, Want};
use crate::theme;
use egui::{pos2, vec2, Color32, CursorIcon, Painter, Rect, Sense, Stroke, TextureHandle, Ui};
use liyab_mascot::atelier::{Desk, Moment, Picture, Place};
use liyab_mascot::{Mood, Pose, ROOM};
use std::collections::HashMap;
use std::time::Duration;

const HZ: f64 = 12.0;

#[derive(Clone, Copy)]
struct Beat {
    what: Moment,
    start: f64,
    duration: f64,
}

#[derive(Default)]
pub(super) struct Life {
    beat: Option<Beat>,
    gestures: HashMap<Icon, Bag>,
    stories: Bag,
    last: Option<f64>,
    progress: f64,
    strike: u8,
    /// Only the current 156 by 80 picture lives in video memory.
    room: Option<(Picture, TextureHandle)>,
    serial: u64,
}

impl Life {
    pub(super) fn reset(&mut self) {
        self.progress = 0.0;
        self.beat = None;
        self.last = None;
        self.strike = 0;
    }

    pub(super) fn start(&mut self, what: Moment, now: f64, duration: f64) {
        self.serial = self.serial.wrapping_add(1);
        self.beat = Some(Beat {
            what,
            start: now,
            duration,
        });
    }

    pub(super) fn typed(&mut self) {
        self.strike = self.strike.wrapping_add(1);
        if self.beat.is_some_and(|b| b.what.story(0).is_some()) {
            self.beat = None;
        }
    }

    fn at(&self, now: f64) -> (Moment, u8) {
        let Some(beat) = self.beat else {
            return (Moment::None, 0);
        };
        let elapsed = now - beat.start;
        if (0.0..beat.duration).contains(&elapsed) {
            (beat.what, (elapsed * HZ) as u8)
        } else {
            (Moment::None, 0)
        }
    }

    // Ease out of the chair from her actual position if someone clicks
    // halfway through sitting down. A stall must never replay old input.
    fn desk(&mut self, now: f64, at_work: bool, recent: bool, immediate: bool) -> Desk {
        let dt = self
            .last
            .replace(now)
            .map_or(0.0, |then| (now - then).clamp(0.0, 0.25));
        self.progress = if immediate {
            0.0
        } else if at_work {
            (self.progress + dt * 14.0).min(12.0)
        } else {
            (self.progress - dt * if recent { 32.0 } else { 14.0 }).max(0.0)
        };
        let progress = self.progress.round() as u8;
        if progress == 0 {
            return Desk::default();
        }
        Desk {
            progress,
            writing: progress == 12 && at_work && recent,
            strike: self.strike,
        }
    }

    fn paint(&mut self, draw: &Painter, rect: Rect, picture: Picture, still: bool) {
        if self.room.as_ref().map(|(key, _)| key) != Some(&picture) {
            let pixels = picture.pixels();
            let image = egui::ColorImage::from_rgba_unmultiplied(ROOM, pixels.as_flattened());
            let options = egui::TextureOptions::NEAREST;
            if let Some((key, handle)) = &mut self.room {
                handle.set(image, options);
                *key = picture;
            } else {
                let handle = draw.ctx().load_texture("lia-studio", image, options);
                self.room = Some((picture, handle));
            }
        }
        let texture = &self.room.as_ref().unwrap().1;
        let mut uv = unit();
        if picture.portrait {
            // Crop, don't stretch the sky, including the short Ask card.
            let wanted = rect.aspect_ratio() * 80.0 / 156.0;
            let size = vec2(wanted.min(1.0), wanted.recip().min(1.0));
            uv = Rect::from_center_size(pos2(0.5, 0.5), size);
        }
        draw.image(texture.id(), rect, uv, Color32::WHITE);
        if !still {
            draw.ctx()
                .request_repaint_after(Duration::from_secs_f64(1.0 / HZ));
        }
    }
}

impl Cue {
    pub(super) fn moment(self) -> Moment {
        match self {
            Cue::Check => Moment::Build,
            Cue::Built | Cue::Tip | Cue::Finish | Cue::Land => Moment::Bravo,
            Cue::Problem => Moment::Repair,
            Cue::Lost => Moment::Cable,
            Cue::Send => Moment::Send,
        }
    }
}

pub(super) fn accent(pose: Pose) -> Moment {
    match pose {
        Pose::Bug | Pose::Walk => Moment::Step,
        Pose::Chip | Pose::Tinker | Pose::Plug | Pose::Signal => Moment::Circuit,
        Pose::Read | Pose::Note | Pose::Paper | Pose::Point => Moment::Page,
        Pose::Nope | Pose::Warn | Pose::Concern | Pose::Sorry => Moment::Repair,
        Pose::Crate | Pose::Magnify => Moment::Browse,
        Pose::Keep => Moment::Keep,
        Pose::Clap | Pose::Wink | Pose::Thumb | Pose::Cheer | Pose::Heart | Pose::Bow => {
            Moment::Heart
        }
        Pose::Ask | Pose::Ponder => Moment::Question,
        Pose::Inspect | Pose::Idea | Pose::Explain => Moment::Hint,
        _ => Moment::Tap,
    }
}

fn responses(icon: Icon) -> (Moment, &'static [Pose]) {
    use Icon::*;
    match icon {
        Sketch | Examples | Folder | Archive => {
            (Moment::Browse, &[Pose::Paper, Pose::Read, Pose::Crate])
        }
        Lessons | Help => (Moment::Page, &[Pose::Read, Pose::Point, Pose::Explain]),
        Save => (Moment::Keep, &[Pose::Keep, Pose::Note, Pose::Paper]),
        Tools | Motor => (
            Moment::Circuit,
            &[Pose::Wrench, Pose::Inspect, Pose::Tinker],
        ),
        Boards | Plug | Pin | Crate | Link => {
            (Moment::Circuit, &[Pose::Plug, Pose::Crate, Pose::Chip])
        }
        Debug | RunTo | Step | Breakpoint | Back | Reset | GoToLine => {
            (Moment::Step, &[Pose::Walk, Pose::Bug, Pose::Watch])
        }
        Terminal | Radio | Pulse | Wifi => (
            Moment::Circuit,
            &[Pose::Signal, Pose::Headset, Pose::Listen],
        ),
        Search | Symbols | Replace | Info => {
            (Moment::Hint, &[Pose::Inspect, Pose::Magnify, Pose::Idea])
        }
        Copy | Paste | Cut | Undo | Redo | SelectAll | IndentMore | IndentLess | Comment
        | Rename | Format => (Moment::Page, &[Pose::Note, Pose::Type, Pose::Paper]),
        Code | Display => (Moment::Hint, &[Pose::Type, Pose::Count, Pose::Explain]),
        ChevronDown | ChevronRight | ChevronUp | More => {
            (Moment::Tap, &[Pose::Peek, Pose::Look, Pose::Right])
        }
        Plus | Minus | Expand | FitWidth | Restore => {
            (Moment::Browse, &[Pose::Wide, Pose::Pinch, Pose::Magnify])
        }
        Voice | Play => (Moment::Tap, &[Pose::Headset, Pose::Sing, Pose::Listen]),
        Pause | Silent | Stop => (Moment::Tap, &[Pose::Hush, Pose::Listen, Pose::Tap]),
        Chat | Bulb => (Moment::Question, &[Pose::Think, Pose::Ask, Pose::Idea]),
        Spark => (Moment::Heart, &[Pose::Wave, Pose::Wink, Pose::Heart]),
        Door | Cross | Trash => (Moment::Tap, &[Pose::Bow, Pose::Bye, Pose::Wave]),
        Warning => (
            Moment::Repair,
            &[Pose::Ponder, Pose::Inspect, Pose::Concern],
        ),
        Clock => (Moment::Tap, &[Pose::Clock, Pose::Count, Pose::Tap]),
        // Verify and Upload have their own start/result cues. An attempt
        // which is blocked before it starts must not suggest success.
        Verify | Upload => (Moment::Question, &[Pose::Ask, Pose::Ponder, Pose::Look]),
        Breadboard | Dial | Button | Thermometer | Ruler | Scale => {
            (Moment::Circuit, &[Pose::Tinker, Pose::Inspect, Pose::Count])
        }
        Tasks | Keys | Target => (Moment::Hint, &[Pose::Clock, Pose::Type, Pose::Explain]),
        Moon | Sun => (Moment::Tap, &[Pose::Stretch, Pose::Wink, Pose::Look]),
        FullScreen | Windowed | Minimise | Eye => {
            (Moment::Browse, &[Pose::Peek, Pose::Wide, Pose::Look])
        }
        Lock | Unlock => (Moment::Circuit, &[Pose::Wrench, Pose::Inspect, Pose::Plug]),
        Tick => (Moment::Tap, &[Pose::Yes, Pose::Listen, Pose::Note]),
        ThumbUp => (Moment::Heart, &[Pose::Thumb, Pose::Heart, Pose::Clap]),
        ThumbDown => (Moment::Question, &[Pose::Note, Pose::Ponder, Pose::Shrug]),
    }
}

/// Remember a click, not a press, hover, drag, disabled button or key repeat.
/// The window settles it after drawing so a more specific event wins.
pub(crate) fn touched(response: &egui::Response, icon: Icon) {
    if response.clicked() {
        response
            .ctx
            .data_mut(|d| d.insert_temp(egui::Id::new("lia-touch"), Some(icon)));
    }
}

impl Studio {
    pub(crate) fn serial(&self) -> u64 {
        self.life.serial
    }

    pub(crate) fn touch(&mut self, icon: Icon, now: f64) {
        if self.action.as_ref().is_some_and(|a| now - a.since < 2.85)
            || self.answer_shot(now).is_some()
        {
            return;
        }
        let (what, poses) = responses(icon);
        let n = self
            .life
            .gestures
            .entry(icon)
            .or_default()
            .draw(poses.len(), &mut self.random);
        self.fidget(poses[n], now, 1.5);
        self.life.start(what, now, 1.5);
    }

    pub(crate) fn after_click(&mut self, ctx: &egui::Context, serial: u64, now: f64) {
        let icon = ctx.data_mut(|d| {
            d.remove_temp::<Option<Icon>>(egui::Id::new("lia-touch"))
                .flatten()
        });
        if serial != self.serial() {
            return;
        }
        if let Some(icon) = icon {
            self.touch(icon, now);
        } else if ctx.input(|i| i.pointer.primary_clicked())
            && ctx.output(|o| o.cursor_icon == CursorIcon::PointingHand)
        {
            // Controls without pictures, including dialogue choices.
            self.touch(Icon::More, now);
        }
    }

    pub(crate) fn explain_failure(&mut self, code: Option<&str>, message: &str) {
        let Some(action) = self.action.as_mut().filter(|a| a.cue == Cue::Problem) else {
            return;
        };
        action.moment = match code {
            Some(
                "E0382" | "E0499" | "E0502" | "E0505" | "E0596" | "E0597" | "E0515" | "E0507"
                | "E0384",
            ) => Moment::Borrow,
            Some("E0308" | "E0277" | "E0282" | "E0283" | "E0369" | "E0061") => Moment::Mismatch,
            Some("E0412" | "E0425" | "E0432" | "E0433" | "E0599" | "E0609" | "E0463") => {
                Moment::Missing
            }
            None if message.contains("delimiter")
                || message.contains("expected `;")
                || message.contains("expected one of") =>
            {
                Moment::Syntax
            }
            _ => Moment::Repair,
        };
    }

    pub(crate) fn caution(&mut self, now: f64) {
        // Many compiler lines may describe a single problem. Never restart
        // the same motion for every line, and never overwrite a transfer cue.
        if self
            .action
            .as_ref()
            .is_some_and(|a| matches!(a.cue, Cue::Lost | Cue::Problem))
            || self.life.at(now).0 == Moment::Repair
        {
            return;
        }
        self.fidget(Pose::Concern, now, 2.2);
        self.life.start(Moment::Repair, now, 2.2);
    }

    pub(crate) fn start_story(&mut self, story: Moment, now: f64) {
        if let Some(opening) = story.story(0) {
            self.fidget(opening.pose, now, 4.0);
            self.life.start(story, now, 4.0);
            self.next_idle = now + 9.6;
        }
    }

    pub(super) fn next_story(&mut self, now: f64) {
        let n = self
            .life
            .stories
            .draw(Moment::STORIES.len(), &mut self.random);
        self.start_story(Moment::STORIES[n], now);
    }

    fn pet_at(&self, now: f64, still: bool) -> [i32; 2] {
        if still {
            return [113, 71];
        }
        let elapsed = now - self.pet_dash;
        let tick = (now * HZ).floor() / HZ;
        let x = if (0.0..1.5).contains(&elapsed) {
            40.0 + 76.0 * elapsed / 1.5
        } else {
            114.0 + 11.0 * (tick * 0.65).sin()
        };
        [
            x.round() as i32,
            71 - (tick * 6.0).sin().max(0.0).round() as i32,
        ]
    }

    fn picture(&mut self, now: f64, view: View, shot: Shot) -> Picture {
        let View {
            place,
            portrait,
            light,
            building,
            quiet,
            mood,
            speaking,
        } = view;
        let tick = if quiet { 0 } else { (now * HZ) as u32 };
        let (mut moment, mut age) = self.life.at(now);
        let current = self.action.as_ref().filter(|a| now - a.since < 2.85);
        let asking = self.answer_shot(now).is_some();
        let direct = shot.turning();
        let mut sprite = shot.sprite(now);
        if quiet {
            sprite = Shot::still().crisp().sprite(0.0);
        }
        let teaching = self.want == Want::Present || speaking || asking;
        let coding = self.typing(now) && !teaching && !building && current.is_none();
        if moment.story(age).is_some() {
            if !self.free_time
                || quiet
                || direct
                || teaching
                || coding
                || building
                || mood == Mood::Worried
                || self.want != Want::Front
                || portrait
                || current.is_some()
            {
                moment = Moment::None;
            } else if let Some(actor) = moment.story(age) {
                sprite = actor;
            }
        }
        if asking {
            moment = if self.thinking(now) {
                Moment::Question
            } else {
                accent(sprite.pose)
            };
            age = (tick % 24) as u8;
        }
        if let Some(result) = current {
            moment = result.moment;
            age = ((now - result.since) * HZ) as u8;
        }
        if quiet || direct {
            moment = Moment::None;
            age = 0;
        }
        let busy = !matches!(moment, Moment::None | Moment::Tap) && moment.story(age).is_none();
        let desk = self.life.desk(
            now,
            coding && !busy,
            now - self.typed < 0.58,
            quiet || direct || portrait,
        );
        if desk.progress > 0 && coding && !busy {
            moment = Moment::None;
        }
        if moment == Moment::None {
            age = 0;
        }
        Picture {
            place,
            portrait,
            tick,
            sprite,
            desk,
            moment,
            age,
            pet: self.pet_at(now, quiet),
            light,
            building: building && (quiet || tick % 8 < 5),
        }
    }

    pub(crate) fn scene_status(&self) -> String {
        let Some((p, _)) = &self.life.room else {
            return "Hidden".into();
        };
        let state = if p.portrait {
            "portrait"
        } else if p.desk.writing {
            "coding"
        } else if p.desk.progress == 12 {
            "seated"
        } else if p.desk.progress > 0 {
            "walking"
        } else {
            "standing"
        };
        let story = if p.moment.story(p.age).is_some() {
            "story"
        } else {
            "regular"
        };
        let lamp = if p.light { "on" } else { "off" };
        format!(
            "{}: {state}, {:?}, {:?}, tick {}, {story}, lamp {lamp}",
            p.place.name(),
            p.moment,
            p.sprite.pose,
            p.tick
        )
    }
}

#[derive(Clone, Copy)]
struct View {
    place: Place,
    portrait: bool,
    light: bool,
    building: bool,
    quiet: bool,
    mood: Mood,
    speaking: bool,
}

impl App {
    pub(crate) fn landscape(&self) -> Place {
        Place::ALL
            .get(self.settings.landscape as usize)
            .copied()
            .unwrap_or_default()
    }
    pub(crate) fn choose_view(&mut self, place: Place) {
        if place == self.landscape() {
            return;
        }
        self.settings.landscape = place as u8;
        let now = self.now();
        self.studio.touch(Icon::Spark, now);
    }

    pub(super) fn room_frame(
        &mut self,
        draw: &Painter,
        rect: Rect,
        shot: Shot,
        portrait: bool,
        light: bool,
        speaking: bool,
    ) -> Picture {
        let view = View {
            place: self.landscape(),
            portrait,
            light,
            building: self.building(),
            quiet: self.settings.reduced_motion,
            mood: self.mood(),
            speaking,
        };
        let now = self.now();
        let picture = self.studio.picture(now, view, shot);
        self.studio.life.paint(draw, rect, picture, view.quiet);
        picture
    }

    pub(super) fn view_strip(&mut self, ui: &mut Ui, desk: Desk) {
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
        let draw = ui.painter();
        let place = self.landscape();
        let step = ((bar.width() - 114.0) / 6.0).clamp(20.0, 26.0);
        let x0 = bar.right() - step * 6.0;
        let name = Rect::from_min_max(bar.min, pos2(x0, bar.bottom()));
        if ui.clip_rect().contains(name.center()) {
            self.places.insert("lia.view", name);
        }
        let label = ui.interact(name, ui.id().with("room-label"), Sense::click());
        let tint = if label.hovered() {
            theme::TEXT
        } else {
            theme::TEXT_DIM
        };
        let icon = if desk.progress > 0 {
            Icon::Code
        } else {
            Icon::Spark
        };
        icons::paint(
            draw,
            Rect::from_center_size(name.left_center() + vec2(7., 0.), vec2(14., 14.)),
            icon,
            theme::EMBER,
        );
        let status = match (desk.progress, desk.writing) {
            (_, true) => "Coding with you",
            (12, false) => "Thinking...",
            _ => place.name(),
        };
        crate::widgets::paint_line(
            ui,
            name.left_center() + vec2(19., 0.),
            status,
            theme::medium(11.0),
            tint,
            name.width() - 20.0,
        );
        if label
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(format!(
                "{} · Next view: {}",
                place.name(),
                place.next().name()
            ))
            .clicked()
        {
            self.choose_view(place.next());
        }
        let inks = [
            theme::EMBER,
            Color32::from_rgb(255, 147, 189),
            Color32::from_rgb(93, 220, 207),
            Color32::from_rgb(119, 159, 181),
            Color32::from_rgb(208, 225, 255),
            theme::VIOLET,
        ];
        for (i, candidate) in Place::ALL.into_iter().enumerate() {
            let point = pos2(x0 + step * (i as f32 + 0.5), bar.center().y);
            let area = Rect::from_center_size(point, vec2(step, bar.height()));
            let hit = ui.interact(area, ui.id().with(("window-view", i)), Sense::click());
            let active = place == candidate;
            let r = if hit.hovered() { 6.0 } else { 4.5 };
            draw.circle_filled(point, r, inks[i]);
            if active {
                draw.circle_stroke(point, 8.0, Stroke::new(1.2, inks[i]));
            }
            if hit
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(candidate.name())
                .clicked()
            {
                self.choose_view(candidate);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::Camera;
    use liyab_core::answers::Manner;

    fn view() -> View {
        View {
            place: Place::Tide,
            portrait: false,
            light: false,
            building: false,
            quiet: false,
            mood: Mood::Calm,
            speaking: false,
        }
    }

    fn sample(stage: &mut Studio, at: f64, frame: View) -> Picture {
        let camera = if frame.portrait {
            Camera::Face
        } else {
            Camera::Bench
        };
        let shot = stage.shot(at, frame.mood, frame.speaking, frame.quiet, camera);
        stage.picture(at, frame, shot)
    }

    #[test]
    fn a_keystroke_is_not_a_session_and_a_short_pause_keeps_the_seat() {
        for fps in [10, 24, 60] {
            let mut stage = Studio::new(false);
            stage.typed(0.);
            assert_eq!(sample(&mut stage, 0.5, view()).desk, Desk::default());
            let mut walking = false;
            let mut writing = false;
            for f in 0..=3 * fps {
                let now = 5.0 + f as f64 / fps as f64;
                if f % (fps / 5) == 0 {
                    stage.typed(now);
                }
                let pic = sample(&mut stage, now, view());
                walking |= (1..12).contains(&pic.desk.progress);
                writing |= pic.desk.writing;
            }
            assert!(walking && writing);
            let seated = sample(&mut stage, 9., view()).desk;
            assert_eq!(seated.progress, 12);
            assert!(!seated.writing);
            stage.typed(9.1);
            assert!(sample(&mut stage, 9.11, view()).desk.writing);
            for f in 0..=15 {
                sample(&mut stage, 11.8 + f as f64 / 10., view());
            }
            assert_eq!(sample(&mut stage, 13.4, view()).desk, Desk::default());
            stage.typed(16.);
            stage.typed(17.);
            stage.clear();
            assert_eq!(sample(&mut stage, 17.1, view()).desk, Desk::default());
        }
    }

    #[test]
    fn interrupt_a_walk_and_reverse_it_without_jumping_back() {
        let mut life = Life::default();
        life.desk(0., true, true, false);
        let mut last = 0;
        for i in 1..=5 {
            let d = life.desk(i as f64 * 0.1, true, true, false);
            assert!((1..=2).contains(&(d.progress - last)));
            last = d.progress;
        }
        let stop = life.desk(0.6, false, true, false);
        assert!(stop.progress > 0 && stop.progress < last);
        assert_eq!(life.desk(0.61, true, true, true), Desk::default());
    }

    #[test]
    fn twelve_stories_before_a_repeat_and_not_over_teaching_or_bad_news() {
        let mut stage = Studio::new(false);
        stage.random = 23;
        let mut previous = Moment::None;
        for round in 0..5 {
            let mut seen = vec![];
            for i in 0..12 {
                let now = ((round * 12 + i) * 10) as f64;
                stage.next_story(now);
                let picture = sample(&mut stage, now + 1.25, view());
                assert_ne!(previous, picture.moment);
                assert!(!seen.contains(&picture.moment));
                assert_eq!(picture.moment.story(15), Some(picture.sprite));
                seen.push(picture.moment);
                previous = picture.moment;
            }
        }
        stage.start_story(Moment::Garden, 600.);
        stage.free_time = false;
        assert_eq!(sample(&mut stage, 600.1, view()).moment, Moment::None);
        stage.free_time = true;
        for frame in [
            View {
                speaking: true,
                ..view()
            },
            View {
                mood: Mood::Worried,
                ..view()
            },
            View {
                building: true,
                ..view()
            },
            View {
                portrait: true,
                ..view()
            },
        ] {
            assert_eq!(sample(&mut stage, 600.3, frame).moment, Moment::None);
        }
        stage.start_story(Moment::Serenade, 601.);
        stage.typed(601.1);
        assert_eq!(sample(&mut stage, 601.2, view()).moment, Moment::None);
        stage.start_story(Moment::Tea, 602.);
        stage.trigger(Cue::Problem, 602.1, false);
        stage.touch(Icon::Copy, 602.2);
        assert_eq!(sample(&mut stage, 602.4, view()).moment, Moment::Repair);
    }

    #[test]
    fn real_results_win_over_clicks_and_an_unfinished_answer() {
        let mut stage = Studio::new(false);
        for (cue, wanted) in [
            (Cue::Check, Moment::Build),
            (Cue::Problem, Moment::Repair),
            (Cue::Built, Moment::Bravo),
            (Cue::Send, Moment::Send),
            (Cue::Lost, Moment::Cable),
            (Cue::Land, Moment::Bravo),
            (Cue::Finish, Moment::Bravo),
        ] {
            stage.answer(Manner::Time, None, 10., 0.4, 20.);
            stage.trigger(cue, 21., false);
            assert!(stage.answer_shot(21.2).is_none());
            stage.touch(Icon::Save, 21.3);
            assert_eq!(sample(&mut stage, 21.5, view()).moment, wanted);
            assert_eq!(sample(&mut stage, 24., view()).moment, Moment::None);
            stage.clear();
        }
    }

    #[test]
    fn diagnostics_use_specific_helpers_never_a_success_signal() {
        let mut stage = Studio::new(false);
        for (code, line, wanted) in [
            (Some("E0382"), "", Moment::Borrow),
            (Some("E0596"), "", Moment::Borrow),
            (Some("E0433"), "", Moment::Missing),
            (Some("E0308"), "", Moment::Mismatch),
            (None, "unclosed delimiter", Moment::Syntax),
            (None, "something else", Moment::Repair),
        ] {
            stage.trigger(Cue::Problem, 5., false);
            stage.explain_failure(code, line);
            assert_eq!(sample(&mut stage, 5.4, view()).moment, wanted);
            stage.trigger(Cue::Lost, 6., false);
            stage.explain_failure(code, line);
            assert_eq!(sample(&mut stage, 6.4, view()).moment, Moment::Cable);
        }
    }

    #[test]
    fn reduce_motion_stills_every_layer_but_the_led_is_still_truthful() {
        let mut stage = Studio::new(false);
        let calm = View {
            quiet: true,
            ..view()
        };
        let still = sample(&mut stage, 2., calm);
        stage.typed(3.);
        stage.typed(4.);
        stage.start_story(Moment::Headphones, 4.);
        assert_eq!(sample(&mut stage, 5., calm), still);
        stage.trigger(Cue::Built, 6., false);
        assert_eq!(sample(&mut stage, 6.3, calm), still);
        let on = sample(
            &mut stage,
            6.4,
            View {
                light: true,
                ..calm
            },
        );
        assert_eq!(
            on,
            Picture {
                light: true,
                ..still
            }
        );
    }

    #[test]
    fn every_menu_icon_gets_different_gestures_without_replacement() {
        let mut stage = Studio::new(false);
        for line in crate::menus::LINES {
            let mut previous = None;
            for i in 0..9 {
                let now = i as f64 * 3.0;
                stage.touch(line.icon, now);
                let sample = sample(
                    &mut stage,
                    now + 0.3,
                    View {
                        portrait: true,
                        ..view()
                    },
                );
                assert_ne!(Some(sample.sprite.pose), previous, "{}", line.key);
                assert_ne!(sample.moment, Moment::Bravo);
                previous = Some(sample.sprite.pose);
            }
        }
    }

    #[test]
    fn only_a_real_enabled_button_click_reaches_the_studio() {
        use egui::{Event, PointerButton, RawInput};
        let ctx = egui::Context::default();
        let mut stage = Studio::new(false);
        let center = pos2(30., 20.);
        let press = |pressed| Event::PointerButton {
            pos: center,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut tick = 0.;
        let mut draw = |events: Vec<Event>, enabled: bool| {
            tick += 0.05;
            let input = RawInput {
                time: Some(tick),
                events,
                ..Default::default()
            };
            let before = stage.serial();
            let _ = ctx.run(input, |c| {
                egui::CentralPanel::default().show(c, |ui| {
                    let _ = crate::widgets::button(
                        ui,
                        Some(Icon::Save),
                        "Save",
                        crate::widgets::Look::Quiet,
                        enabled,
                    );
                });
                stage.after_click(c, before, tick);
            });
            stage.life.at(tick).0
        };
        crate::theme::apply(&ctx);
        assert_eq!(draw(vec![], false), Moment::None);
        assert_eq!(
            draw(vec![Event::PointerMoved(center), press(true)], false),
            Moment::None
        );
        assert_eq!(draw(vec![press(false)], false), Moment::None);
        assert_eq!(draw(vec![Event::PointerMoved(center)], true), Moment::None);
        assert_eq!(draw(vec![press(true)], true), Moment::None);
        assert_eq!(draw(vec![press(false)], true), Moment::Keep);
    }
}
