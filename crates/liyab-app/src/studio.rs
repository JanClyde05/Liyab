//! Lia's little workbench, reactions, stinger and spoken controls. No screen
//! event here opens a port. In particular, a celebration only follows the job's
//! completion; animation time never decides the result of an upload.
mod life;
pub(crate) use life::touched;

use crate::app::{App, Tab};
use crate::icons::{self, Icon};
use crate::motion::{Camera, Gaze, Screen, Shot, Turntable, Want};
use crate::theme;
use crate::voice::{self, Player};
use egui::{
    pos2, vec2, Align2, Color32, CursorIcon, Pos2, Rect, Sense, Stroke, Ui,
};
use liyab_core::answers::Manner;
use liyab_core::{debug::Trace, runner::Kind};
use liyab_mascot::{Mood, Pose};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(test)]
const ASK_PORTRAIT: &[u8] = include_bytes!("../../../assets/lia-ask.png");

/// How high Lia's notification is, and for how many seconds it shows.
pub const POPUP_HEIGHT: f32 = 78.0;
const POPUP_SECONDS: f32 = 3.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Check,
    Built,
    /// It builds, and the compiler has something to say about it. "Clean as a whistle" is not
    /// true then: she is glad, and points at Problems.
    Tip,
    Send,
    Land,
    Problem,
    /// An upload that did not get onto the board. The program is not at fault, since it
    /// built: the Problems tab is empty, and there is no line of the editor to show.
    Lost,
    Finish,
}
impl Cue {
    fn choices(self) -> (&'static str, &'static [Pose]) {
        use Pose::*;
        match self {
            Cue::Check => (
                "check",
                &[Inspect, Type, Read, Tinker, Ponder, Wrench, Magnify, Note],
            ),
            Cue::Built => ("ok", &[Star, Heart, Jump, Wink, Cheer, Thumb, Clap, Yes]),
            Cue::Tip => ("tip", &[Thumb, Wink, Idea, Note, Yes, Point]),
            Cue::Send => ("up", &[Rocket, Send, Fly, Point, Right, Zap, Plug, Signal]),
            Cue::Land => ("sent", &[Jump, Cheer, Star, Heart, Wave, Trophy, Dance, Thumb]),
            Cue::Problem => (
                "oops",
                &[Concern, Ponder, Inspect, Point, Startle, Sorry, Bug],
            ),
            // Her words for a failed build speak of errors and of the Problems tab, and
            // an upload that fails has neither. It has words and poses of its own.
            Cue::Lost => (
                "lost",
                &[Concern, Ponder, Plug, Signal, Sorry, Startle, Inspect],
            ),
            Cue::Finish => ("finish", &[Heart, Jump, Cheer, Star, Trophy, Clap, Bow]),
        }
    }
    /// How long a spoken reaction waits for a line that is sounding, in seconds. Past
    /// that it is shown and not said: late praise is worse than none.
    fn patience(self) -> f32 {
        match self {
            // What a build came to is worth a short wait.
            Cue::Built | Cue::Tip | Cue::Land | Cue::Problem | Cue::Lost => 3.0,
            Cue::Check | Cue::Send => 1.2,
            Cue::Finish => 0.0,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Cue::Check => "Verifying",
            Cue::Built | Cue::Tip => "Verified",
            Cue::Send => "Uploading",
            Cue::Land => "Upload complete",
            Cue::Problem => "Let's fix this",
            Cue::Lost => "Not uploaded yet",
            Cue::Finish => "Lesson complete",
        }
    }
}
#[derive(Clone)]
struct Reaction {
    cue: Cue,
    moment: liyab_mascot::atelier::Moment,
    pose: Pose,
    key: String,
    since: f64,
    preview: bool,
}

/// A gesture she is making, or is about to.
#[derive(Clone, Copy)]
struct Act {
    pose: Pose,
    /// When it was asked for. The face camera plays it from here.
    asked: f64,
    seconds: f64,
    /// When she started it at the workbench. There she first has to be facing
    /// the student, so it may start a little later than it was asked for.
    began: Option<f64>,
    /// She does not turn from the editor for this one: it is a small thing,
    /// made only if she is facing the student anyway.
    aside: bool,
}
impl Act {
    fn over(&self, now: f64) -> bool {
        match self.began {
            Some(began) => now >= began + self.seconds,
            // One she never got to make at the workbench is let go.
            None => now >= self.asked + if self.aside { self.seconds } else { self.seconds.max(1.6) },
        }
    }
}

/// She is answering a question in Ask. She thinks for a moment, then says it with
/// movements that suit what it is about, and ends on a nod, a thumb or a shrug. The
/// owner asked for this on 14 December 2026: her voice in Ask, "so her responses feel
/// alive", with animations of their own.
#[derive(Clone)]
struct Answering {
    asked: f64,
    /// When she stops thinking and begins.
    begins: f64,
    /// When she is done: her voice has ended, or the words have had time to be read.
    ends: f64,
    /// The recording that is played when she begins, if she is to be heard.
    voice: Option<String>,
    /// Whether her voice is heard. Not heard, her mouth moves at its own pace.
    heard: bool,
    moves: [Pose; 3],
    last: Pose,
}

/// How long one movement of an answer takes, and how long the one she ends on.
const MOVE: f64 = 2.6;
const LAST: f64 = 1.5;
/// How long the camera stays back when she is done.
const LINGERS: f64 = 0.7;
/// The longest that one answer is thought about, for the clock of what is around her.
const PONDERS: f64 = 20.0;

/// What she does while she says a thing in a manner, and what she ends on. Each list is
/// drawn from without putting back, so two answers of one kind do not look the same.
fn ways(manner: Manner) -> (&'static [Pose], Pose) {
    use Pose::*;
    match manner {
        Manner::Idea => (&[Idea, Explain, Wide, Point, Pinch], Yes),
        Manner::Code => (&[Explain, Type, Paper, Note, Point], Thumb),
        Manner::Chip => (&[Chip, Tinker, Inspect, Explain], Yes),
        Manner::Wire => (&[Plug, Tinker, Wrench, Explain], Thumb),
        Manner::Radio => (&[Signal, Send, Headset, Explain], Yes),
        Manner::Tool => (&[Point, Magnify, Note, Explain], Thumb),
        Manner::Fix => (&[Wrench, Magnify, Explain, Idea], Thumb),
        Manner::Count => (&[Count, Pinch, Wide, Explain], Yes),
        Manner::Time => (&[Clock, Tap, Explain, Count], Yes),
        Manner::Warn => (&[Warn, Hush, Explain, Nope], Yes),
        Manner::Crate => (&[Crate, Keep, Paper, Explain], Thumb),
        Manner::Look => (&[Magnify, Inspect, Note, Point], Yes),
        Manner::Choose => (&[Ask, Ponder, Pinch, Point, Look], Wink),
        Manner::Unknown => (&[Shrug, Ponder, Look, Ask], Sorry),
        Manner::Hello => (&[Wave, Bow, Bye, Listen], Wink),
        Manner::Glad => (&[Heart, Clap, Cheer, Jump, Star], Thumb),
        Manner::Care => (&[Heart, Sip, Listen, Stretch], Yes),
        Manner::Play => (&[Left, Right, Jump, Walk, Peek], Wink),
    }
}

/// Sample without replacement. On a refill, never put the item just played first.
#[derive(Default)]
struct Bag {
    left: Vec<usize>,
    last: Option<usize>,
}
impl Bag {
    fn draw(&mut self, n: usize, random: &mut u64) -> usize {
        if self.left.is_empty() {
            self.left.extend(0..n);
            for j in (1..n).rev() {
                *random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                self.left.swap(j, (*random >> 32) as usize % (j + 1));
            }
            if n > 1 && self.left.last() == self.last.as_ref() {
                self.left.swap(0, n - 1);
            }
        }
        let choice = self.left.pop().unwrap();
        self.last = Some(choice);
        choice
    }
}

#[derive(Default)]
pub struct Debugger {
    pub trace: Trace,
    pub index: usize,
    pub stops: HashSet<usize>,
    pub playing: bool,
    pub advance: f64,
    pub events: Vec<(usize, bool)>,
    /// When it was last started or stepped: Lia watches the editor for a while after.
    pub stepped: f64,
}
impl Debugger {
    pub fn line(&self) -> Option<usize> {
        self.trace.frames.get(self.index).map(|f| f.line)
    }
    pub fn pressed(&self) -> bool {
        self.events
            .iter()
            .rev()
            .find(|(n, _)| *n <= self.index + 1)
            .is_some_and(|(_, held)| *held)
    }
}

/// Which part of the Libraries list is on show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shelf {
    /// The Liyab libraries: short words for the board and the parts on it.
    #[default]
    Liyab,
    /// The crates from crates.io whose versions Liyab knows.
    Crates,
    /// Both, kept to what the sketch uses.
    InUse,
}

impl Shelf {
    /// The part of the list a script names.
    pub fn named(name: &str) -> Option<Shelf> {
        match name {
            "liyab" => Some(Shelf::Liyab),
            "crates" => Some(Shelf::Crates),
            "in use" => Some(Shelf::InUse),
            _ => None,
        }
    }
}

pub struct Studio {
    pub voice: Player,
    /// The sounds that are no speech: those of the opening and the closing.
    pub effects: crate::sound::Effects,
    /// How far into the opening its sounds have been played, in seconds on the wall.
    pub intro_sounded: f32,
    /// When the opening started, while it is on.
    pub intro: Option<f64>,
    /// Whether it comes in over a window that is already open.
    pub intro_arrives: bool,
    /// The moment of the opening it is held at for a picture, when it is.
    pub intro_held: Option<f32>,
    /// Frames it still waits before it starts: a window that has only just been
    /// made is slow with its first pictures, and they should not be of the opening.
    pub intro_waits: u8,
    /// Lia in the opening. The workbench is drawn under its last moments, and
    /// one screen cannot show two pictures.
    pub(crate) intro_stage: Screen,
    pub page: usize,
    pub expanded: bool,
    pub search: String,
    pub chosen: Option<usize>,
    /// The Liyab library whose card is open.
    pub chosen_kit: Option<usize>,
    /// Whether the list still has to come to that card: it was opened from elsewhere.
    pub bring_kit_into_view: bool,
    pub shelf: Shelf,
    pub sandbox_light: bool,
    pub show_plan: bool,
    pub debug: Debugger,
    /// What is being typed in the box of Ask. Only the student writes in it: it is empty
    /// until they type, and empty again as soon as what they typed has been asked.
    pub question: String,
    /// The question the answer in Ask is to, whoever asked it: the student in the box, or
    /// a button such as Explain code. It is shown over its answer.
    pub asked: String,
    pub reply: Option<liyab_core::tutor::Answer>,

    pub(crate) stage: Screen,
    pub turn: Turntable,
    notification: Screen,
    pub close_camera: bool,
    portrait_expanded: bool,
    life: life::Life,
    action: Option<Reaction>,
    poses: HashMap<Cue, Bag>,
    lines: HashMap<Cue, Bag>,
    idles: Bag,
    /// Activities such as quizzes and diagnosis get the attention, not a side story.
    pub free_time: bool,
    /// The answer she is giving in Ask, while she gives it.
    answering: Option<Answering>,
    answers: HashMap<Manner, Bag>,
    /// How far the camera of Ask has drawn back from her face, on its way: nought to one.
    portrait_back: f32,
    /// The gesture she is making, if any.
    act: Option<Act>,
    /// The pose of the last small idle gesture, so the next one differs.
    idle: Pose,
    next_idle: f64,
    /// Where she is between facing the student and showing the editor.
    gaze: Gaze,
    /// Where the student's doing asks her to attend. The window says, every frame.
    pub want: Want,
    /// Until when she holds a hand out to the editor: she is talking about it.
    presenting_until: f64,
    /// Until when she looks over at the editor of her own accord.
    peek_until: f64,
    /// When she next nods, while her hand is out.
    next_nod: f64,
    /// When the editor was last typed in, and when that spell of typing began.
    typed: f64,
    typing_from: f64,
    tricks: Bag,
    random: u64,
    pet_dash: f64,
}
impl Studio {
    pub fn new(intro: bool) -> Self {
        Self {
            intro: intro.then_some(0.0),
            intro_arrives: false,
            intro_waits: 3,
            intro_held: None,
            intro_stage: Screen::default(),
            page: 0,
            expanded: false,
            voice: Player::default(),
            effects: crate::sound::Effects::default(),
            intro_sounded: -1.0,
            search: String::new(),
            chosen: None,
            chosen_kit: None,
            bring_kit_into_view: false,
            shelf: Shelf::default(),
            stage: Screen::default(),
            turn: Turntable::default(),
            notification: Screen::default(),
            close_camera: false,
            portrait_expanded: false,
            life: life::Life::default(),
            action: None,
            poses: HashMap::new(),
            lines: HashMap::new(),
            idles: Bag::default(),
            free_time: true,
            answering: None,
            answers: HashMap::new(),
            portrait_back: 0.0,
            act: None,
            idle: Pose::Wave,
            next_idle: 5.5,
            gaze: Gaze::default(),
            want: Want::Front,
            presenting_until: 0.0,
            peek_until: 0.0,
            next_nod: 0.0,
            typed: -100.0,
            typing_from: -100.0,
            tricks: Bag::default(),
            random: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64,
            sandbox_light: false,
            pet_dash: -10.0,
            show_plan: false,
            debug: Debugger::default(),
            question: String::new(),
            asked: String::new(),
            reply: None,
        }
    }
    fn trigger(&mut self, cue: Cue, now: f64, preview: bool) {
        let (prefix, poses) = cue.choices();
        let pick = self
            .poses
            .entry(cue)
            .or_default()
            .draw(poses.len(), &mut self.random);
        let ways = voice::variants(prefix).max(1);
        let variant = self.lines.entry(cue).or_default().draw(ways, &mut self.random) + 1;
        let key = format!("{prefix}{variant}");
        // A result replaces the performance, not the answer text or its voice.
        // An old answer's cheerful closing move must never mask a build failure.
        self.answering = None;
        self.turn = Turntable::default();
        self.action = Some(Reaction {
            cue,
            moment: cue.moment(),
            pose: poses[pick],
            key,
            since: now,
            preview,
        });
        // Good news she turns to the student with. While a build runs she watches
        // the editor, and when it fails she shows where: the pose is then for the
        // face camera alone.
        let aside = matches!(cue, Cue::Check | Cue::Problem);
        self.perform(poses[pick], now, 2.85, aside);
        self.life.start(cue.moment(), now, 2.85);
        if cue == Cue::Problem {
            self.present(now + 5.0, false);
        } else {
            self.presenting_until = 0.0;
        }
    }
    pub fn clear(&mut self) {
        self.cancel();
        self.typed = -100.0;
        self.typing_from = -100.0;
        self.debug = Debugger::default();
        self.reply = None;
        self.page = 0;
        self.expanded = false;
    }
    pub fn cancel(&mut self) {
        self.life.reset();
        self.action = None;
        self.act = None;
        self.answering = None;
        self.presenting_until = 0.0;
        self.voice.stop();
    }
    /// A question was asked in Ask, and this is how its answer is given: in a manner,
    /// with a recording if she is to be heard, taking so many seconds, after she has
    /// thought for a moment.
    pub fn answer(&mut self, manner: Manner, voice: Option<String>, seconds: f64, thinks_for: f64, now: f64) {
        // She may be thinking already, while the answer was worked out: that time counts.
        let asked = self.answering.as_ref().filter(|_| self.ponders()).map_or(now, |waiting| waiting.asked);
        let begins = now.max(asked + thinks_for);
        let (ways, last) = ways(manner);
        let bag = self.answers.entry(manner).or_default();
        let mut moves = [Pose::Explain; 3];
        for slot in &mut moves {
            *slot = ways[bag.draw(ways.len(), &mut self.random)];
        }
        self.life.start(liyab_mascot::atelier::Moment::Question, now, begins - now);
        self.act = None;
        self.presenting_until = 0.0;
        self.turn = Turntable::default();
        self.answering = Some(Answering {
            asked,
            begins,
            // Long enough for one movement and the one she ends on, however short it is.
            ends: begins + seconds.max(MOVE * 0.6 + LAST),
            heard: voice.is_some(),
            voice,
            moves,
            last,
        });
        self.next_idle = begins + seconds + 4.0;
    }
    /// A question was asked, and what she says to it is being worked out beside the window: she thinks
    /// until it comes, however long that is.
    pub fn ponder(&mut self, now: f64) {
        self.life.start(liyab_mascot::atelier::Moment::Question, now, PONDERS);
        self.act = None;
        self.presenting_until = 0.0;
        self.turn = Turntable::default();
        self.answering = Some(Answering {
            asked: now,
            begins: f64::INFINITY,
            ends: f64::INFINITY,
            voice: None,
            heard: false,
            moves: [Pose::Think; 3],
            last: Pose::Think,
        });
    }
    /// Whether she still thinks about a question whose answer has not come. She does not when a lesson
    /// was opened meanwhile, or another sketch: the answer is then let go.
    pub fn ponders(&self) -> bool {
        self.answering.as_ref().is_some_and(|answer| answer.begins.is_infinite())
    }
    /// Whether she is still thinking about what was asked: the answer is not shown yet.
    pub fn thinking(&self, now: f64) -> bool {
        self.answering.as_ref().is_some_and(|answer| now < answer.begins)
    }
    /// Whether her answer came in this moment: what it offers is brought into view then, and stays
    /// where the student scrolls it afterwards.
    pub fn has_just_answered(&self, now: f64) -> bool {
        self.answering.as_ref().is_some_and(|answer| (answer.begins..answer.begins + 0.25).contains(&now))
    }
    /// Whether the camera of Ask is back from her face: she is answering, or just has.
    pub fn drawn_back(&self, now: f64) -> bool {
        self.answering.as_ref().is_some_and(|answer| now < answer.ends + LINGERS)
    }
    /// Whether her mouth moves though nothing is heard: she answers with the sound off.
    pub fn mouths(&self, now: f64) -> bool {
        self.answering
            .as_ref()
            .is_some_and(|answer| !answer.heard && now >= answer.begins && now < answer.ends - LAST)
    }
    /// To be called every frame: she begins to speak when she has thought, and the
    /// answer is over a little after she is done.
    pub fn answer_tick(&mut self, now: f64) {
        let Some(answer) = &mut self.answering else {
            return;
        };
        if now >= answer.begins {
            if let Some(key) = answer.voice.take() {
                self.voice.play(&key);
            }
        }
        if now > answer.ends + LINGERS + 0.5 {
            self.answering = None;
        }
    }
    /// What she is doing at a moment of an answer.
    fn answer_shot(&self, now: f64) -> Option<Shot> {
        let answer = self.answering.as_ref()?;
        if now < answer.begins {
            // Six beats of thinking: the thought has risen when she begins.
            return Some(Shot::play(Pose::Think, now - answer.asked, 2.0));
        }
        let last_from = answer.ends - LAST;
        if now < last_from {
            let since = now - answer.begins;
            let index = (since / MOVE) as usize % answer.moves.len();
            return Some(Shot::play(answer.moves[index], since % MOVE, MOVE));
        }
        if now < answer.ends + 0.3 {
            return Some(Shot::play(answer.last, now - last_from, LAST + 0.3));
        }
        None
    }
    pub fn reset_caption(&mut self) {
        self.expanded = false;
        self.page = 0;
    }
    fn perform(&mut self, pose: Pose, now: f64, seconds: f64, aside: bool) {
        self.life.start(life::accent(pose), now, seconds);
        self.act = Some(Act {
            pose,
            asked: now,
            seconds,
            began: None,
            aside,
        });
        self.idle = pose;
        self.next_idle = now + seconds + 3.2;
        self.peek_until = 0.0;
    }
    /// A gesture to the student: at the workbench she turns from the editor for it.
    pub fn gesture(&mut self, pose: Pose, now: f64, duration: f64) {
        self.perform(pose, now, duration, false);
    }
    /// A small gesture in passing. She does not turn from the editor for it.
    pub fn fidget(&mut self, pose: Pose, now: f64, duration: f64) {
        self.perform(pose, now, duration, true);
    }
    /// Holds a hand out to the editor until then: what she says is about the code.
    /// With `pleased`, she ends on a nod at it.
    pub fn present(&mut self, until: f64, pleased: bool) {
        self.presenting_until = until;
        self.next_nod = if pleased { until - 1.6 } else { f64::INFINITY };
    }
    /// Looks over at the editor until then, without being asked to by a build.
    pub fn peek(&mut self, until: f64) {
        self.peek_until = until;
    }
    /// A pleased nod at the editor. Whether she gave one: her hand has to be out.
    pub fn nod(&mut self) -> bool {
        self.gaze.nod()
    }
    /// Whether she is holding a hand out to the editor, or is about to.
    pub fn presenting(&self, now: f64) -> bool {
        now < self.presenting_until
    }
    /// The editor was typed in.
    pub fn typed(&mut self, now: f64) {
        if now - self.typed > 3.0 {
            self.typing_from = now;
        }
        self.typed = now;
        self.life.typed();
        self.next_idle = now + 7.0;
    }
    /// Whether the student is in the middle of typing: more than a key or two,
    /// and not long ago. She watches, and looks up when they stop.
    pub fn typing(&self, now: f64) -> bool {
        now - self.typed < 2.6 && self.typed - self.typing_from > 0.7
    }
    /// What she is doing now, for a camera. The workbench camera has the films
    /// of her attending to the editor. The face camera has only the approved
    /// take of her face, so there she keeps to her gestures.
    fn shot(&mut self, now: f64, mood: Mood, speaking: bool, quiet: bool, camera: Camera) -> Shot {
        if let Some(shot) = self.turn.sample(now, quiet) {
            self.gaze.reset(now);
            return shot;
        }
        if quiet {
            self.gaze.reset(now);
            return Shot::still().crisp();
        }
        if let Some(shot) = self.answer_shot(now) {
            self.gaze.reset(now);
            return shot;
        }
        if now >= self.next_idle {
            // Gentle, infrequent idle movement. No victory dance while a build
            // failed, or while the student is reading an explanation.
            let (pose, seconds) = match (mood, speaking) {
                (Mood::Thinking, _) => (
                    if self.idle == Pose::Inspect {
                        Pose::Read
                    } else {
                        Pose::Inspect
                    },
                    2.7,
                ),
                (Mood::Worried, _) => (Pose::Ponder, 2.3),
                (_, true) => (
                    if self.idle == Pose::Point {
                        Pose::Listen
                    } else {
                        Pose::Point
                    },
                    2.7,
                ),
                _ => {
                    let choices = [
                        Pose::Read,
                        Pose::Sip,
                        Pose::Listen,
                        Pose::Left,
                        Pose::Type,
                        Pose::Look,
                        Pose::Tap,
                        Pose::Stretch,
                    ];
                    (
                        choices[self.idles.draw(choices.len(), &mut self.random)],
                        2.1,
                    )
                }
            };
            self.random = self
                .random
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let roll = (self.random >> 40) % 3;
            let until = now + 2.2 + ((self.random >> 44) % 16) as f64 * 0.1;
            // On film most of these poses only shift her weight at the workbench,
            // so there she looks over at the editor instead, two times in three.
            // Drawn, every pose shows: a look takes the place of one in three.
            let looks = if crate::motion::DRAWN {
                roll == 0
            } else {
                !Shot::stirs_the_bench(pose) && roll != 0
            };
            if self.free_time && !looks && matches!(mood, Mood::Calm | Mood::Glad) && !speaking
                && self.want == Want::Front && camera == Camera::Bench && !self.typing(now)
            {
                self.next_story(now);
            } else if looks && crate::motion::DRAWN {
                // Both cameras show her eyes on the editor, not the pose it replaced.
                self.fidget(Pose::Watch, now, until - now);
            } else {
                self.fidget(pose, now, seconds);
            }
            self.next_idle += ((self.random >> 33) % 49) as f64 * 0.08;
            if looks {
                self.peek(until);
            }
        }
        self.act = self.act.filter(|act| !act.over(now));
        let posed = |act: Option<Act>, from: f64| match act {
            Some(act) => Shot::play(act.pose, now - from, act.seconds),
            None => Shot::still(),
        };
        if camera == Camera::Face {
            return posed(self.act, self.act.map_or(now, |act| act.asked));
        }
        // To the student for a gesture, otherwise where the window says, and of
        // her own accord a look at the editor now and then.
        let turns_for = self.act.filter(|act| !act.aside);
        let want = match (turns_for, self.want) {
            (Some(_), _) => Want::Front,
            (None, Want::Front) if now < self.peek_until => Want::Look,
            (None, want) => want,
        };
        let waited_for = turns_for.is_some_and(|act| act.began.is_none());
        self.gaze.advance(now, want, waited_for);
        if self.gaze.presenting() && now >= self.next_nod {
            // Her hand is out for a while: she nods at what she is showing.
            self.gaze.nod();
            self.next_nod = now + 6.5 + ((self.random >> 20) % 40) as f64 * 0.1;
        }
        if want == Want::Front && self.gaze.at_front() {
            if let Some(act) = &mut self.act {
                if !act.aside || Shot::stirs_the_bench(act.pose) {
                    let from = *act.began.get_or_insert(now);
                    self.gaze.rest();
                    return Shot::play(act.pose, now - from, act.seconds);
                }
            }
        }
        Shot::still().beside(self.gaze.cell(now), self.gaze.pace(now, want))
    }
}
fn unit() -> Rect {
    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0))
}
impl App {
    pub fn react(&mut self, cue: Cue) {
        self.studio.trigger(cue, self.now(), false);
        if !self.settings.muted && !self.scripted {
            let key = self.studio.action.as_ref().unwrap().key.clone();
            if cue == Cue::Finish {
                // The student pressed Finish: the lesson's last sentence gives way.
                self.studio.voice.play(&key);
            } else {
                // A sentence of a lesson is never cut in half by a reaction. She says
                // the reaction when the sentence ends soon, and only shows it otherwise.
                self.studio.voice.play_after(&key, cue.patience());
            }
        }
    }
    pub fn preview_landing(&mut self) {
        if self.scripted {
            self.studio.trigger(Cue::Land, self.now(), true);
        }
    }
    pub fn narrate(&mut self) {
        self.studio.reset_caption();
        let step = self
            .lesson
            .as_ref()
            .map(|run| format!("{}/{}", run.lesson.id, run.step));
        match step {
            // One line fades out under the next: no gap of silence, and no click.
            Some(key) if !self.settings.muted && !self.scripted && crate::voice::seconds(&key).is_some() => {
                self.studio.voice.play(&key);
            }
            _ => self.studio.voice.stop(),
        }
    }
    /// A close camera on the same performance, without swallowing the question.
    pub fn ask_portrait(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let expanded = self.studio.portrait_expanded;
        let height = if expanded {
            (width * 0.88).min(240.0)
        } else if self.studio.reply.is_none() && ui.available_height() < 490.0 {
            78.0
        } else if self.studio.reply.as_ref().is_some_and(|answer| answer.more.lines().count() > 3) {
            88.0
        } else if ui.available_height() < 490.0 {
            112.0
        } else {
            154.0
        };
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
        self.studio.turn.drag(&response, self.now());
        if !ui.is_rect_visible(rect) {
            return;
        }
        let quiet = self.settings.reduced_motion;
        let now = self.now();
        let draw = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
        let wanted = if self.studio.drawn_back(now) && !quiet { 1.0 } else { 0.0 };
        let step = ui.input(|input| input.stable_dt).min(0.1) / 0.34;
        let back = self.studio.portrait_back;
        self.studio.portrait_back = if quiet {
            wanted
        } else if back < wanted {
            (back + step).min(wanted)
        } else {
            (back - step).max(wanted)
        };
        let back = self.studio.portrait_back;
        self.studio.stage.back = back * back * (3.0 - 2.0 * back);
        if back != wanted {
            ui.ctx().request_repaint();
        }
        // Her mouth opens on each sound of her voice. With the sound off it moves at a
        // pace of its own for as long as the answer takes.
        let voice = &self.studio.voice;
        let speaking = voice.active() && !voice.paused();
        let level = voice.level();
        let mouths = self.studio.mouths(now);
        let shot = self.studio.shot(now, self.mood(), speaking, quiet, Camera::Face);
        let shot = if speaking { shot.voiced(level) } else { shot.talking(mouths) };
        self.room_frame(&draw, rect, shot, true, false, speaking);
        self.studio.stage.paint(&draw, rect, Camera::Face, shot);
        draw.rect_stroke(rect.expand(2.0), theme::radius(12), Stroke::new(2.5, theme::PANEL), egui::StrokeKind::Inside);
        draw.rect_filled(Rect::from_center_size(rect.right_top() + vec2(-18.0, 18.0), vec2(24.0, 24.0)), 7, Color32::from_black_alpha(145));
        icons::paint(
            &draw,
            Rect::from_center_size(rect.right_top() + vec2(-18.0, 18.0), vec2(13.0, 13.0)),
            if expanded {
                Icon::Restore
            } else {
                Icon::Expand
            },
            theme::TEXT_DIM,
        );
        if response.clicked() {
            self.studio.portrait_expanded = !expanded;
            self.studio.gesture(Pose::Wave, now, 2.4);
        }
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(if expanded {
                "Return to questions"
            } else {
                "Click to enlarge. Drag sideways and she looks that way."
            });
    }

    /// Keep a tiny responsive portrait in the Lia tab when a quiz or a
    /// board map needs the room. It never floats over the student’s code.
    pub fn small_lia(&mut self, painter: &egui::Painter, face: Rect) {
        let now = self.now();
        let quiet = self.settings.reduced_motion;
        let speaking = self.studio.voice.active() && !self.studio.voice.paused();
        let shot = self.studio.shot(now, self.mood(), speaking, quiet, Camera::Face);
        let shot = if speaking { shot.voiced(self.studio.voice.level()) } else { shot };
        self.studio.stage.back = 0.0;
        self.studio.stage.paint(painter, face, Camera::Face, shot);
    }

    pub fn workbench(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let height = (width * 80.0 / 156.0).round();
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
        self.studio.turn.drag(&response, self.now());
        self.places.insert("lia.picture", rect);
        if !ui.is_rect_visible(rect) {
            return;
        }
        let draw = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
        let now = self.now();
        let quiet = self.settings.reduced_motion;
        let scale = width / 156.0;
        let point = |x: f32, y: f32| {
            pos2(
                (rect.left() + x * scale).round(),
                (rect.top() + y * scale).round(),
            )
        };
        let zoomed = self.studio.close_camera;
        let led = self
            .studio
            .debug
            .trace
            .frames
            .get(self.studio.debug.index)
            .and_then(|f| f.led)
            .filter(|_| self.tab == Tab::Debug && self.workspace.dock_open);
        let light = led.unwrap_or(self.studio.sandbox_light);
        let talking = if self.studio.voice.active() {
            self.studio.voice.level() > 10
        } else {
            self.talking()
        };
        let mood = self.mood();
        let lens = if zoomed { Camera::Face } else { Camera::Bench };
        let shot = self.studio.shot(now, mood, talking, quiet, lens).talking(talking);
        let scene = self.room_frame(&draw, rect, shot, zoomed, light, talking);
        if zoomed {
            self.studio.stage.back = 0.0;
            self.studio.stage.paint(&draw, rect, lens, shot);
        }
        let [x, y] = scene.crab_at();
        let pet = Rect::from_center_size(point(x as f32, y as f32), vec2(14.0, 8.0) * scale);
        let trick = Rect::from_min_size(rect.right_top() + vec2(-30.0, 6.0), vec2(24.0, 24.0));
        let play = self.studio.free_time && !quiet && !zoomed && !self.building() && !talking
            && mood != Mood::Worried && self.studio.want == Want::Front
            && self.popup_shown() == 0.0;
        let camera = Rect::from_min_size(rect.left_bottom() + vec2(6.0, -30.0), vec2(24.0, 24.0));
        if ui.clip_rect().contains(camera.center()) {
            self.places.insert("lia.camera", camera);
        }
        if play && ui.clip_rect().contains(trick.center()) {
            self.places.insert("lia.spark", trick);
        }
        let lamp = Rect::from_center_size(point(132.0, 35.0), vec2(12., 12.));
        if !zoomed && ui.clip_rect().contains(lamp.center()) {
            self.places.insert("lia.lamp", lamp);
        }
        let pointer = response.hover_pos();
        let zone = pointer
            .map(|at| {
                if play && trick.contains(at) {
                    5
                } else if camera.contains(at) {
                    4
                } else if !zoomed && pet.expand(6.0).contains(at) {
                    3
                } else if scene.desk.progress > 0 && at.x >= point(39.0, 0.0).x
                    && at.x < point(69.0, 0.0).x {
                    // Lia sits partly over the desk. Tapping her sleeve should
                    // never open the simulator.
                    0
                } else if at.x < point(if zoomed { 34.0 } else { 50.0 }, 0.0).x {
                    1
                } else if at.x > point(if zoomed { 123.0 } else { 108.0 }, 0.0).x {
                    2
                } else {
                    0
                }
            })
            .unwrap_or(0);
        if response.clicked() && zone == 5 {
            self.studio.next_story(now);
        } else if response.clicked() {
            // Whether she turns to the student for it. Stepping the simulator she
            // watches the editor, which is where the step is shown.
            let (pose, to_the_student) = match zone {
                4 => {
                    self.studio.close_camera = !zoomed;
                    (Pose::Wave, true)
                }
                1 => {
                    self.start_debug();
                    if self.studio.debug.trace.frames.is_empty() {
                        (Pose::Concern, false)
                    } else {
                        (Pose::Inspect, false)
                    }
                }
                2 => {
                    if led.is_none() {
                        self.studio.sandbox_light = !light;
                        (Pose::Right, true)
                    } else {
                        self.debug_step(1);
                        (Pose::Right, false)
                    }
                }
                3 => {
                    self.studio.pet_dash = now;
                    (Pose::Jump, true)
                }
                _ => {
                    let i = self
                        .studio
                        .tricks
                        .draw(Pose::TRICKS.len(), &mut self.studio.random);
                    (Pose::TRICKS[i], true)
                }
            };
            if to_the_student {
                self.studio.gesture(pose, now, 2.3);
            } else {
                self.studio.fidget(pose, now, 2.3);
            }
        }
        let tip = match zone {
            1 => "Step through your sketch in the simulator",
            2 if led.is_some() => "Follow the simulated LED one step forward",
            2 => "Switch the workbench LED. No board is connected to this light.",
            3 => "Catch the little crab!",
            4 if zoomed => "Show the whole workbench",
            4 => "Switch to the close camera",
            5 => "Play one of Lia's little stories",
            _ => "Click for a gesture. Drag sideways and she looks that way.",
        };
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tip);
        if play {
            draw.rect_filled(trick, 7, Color32::from_black_alpha(165));
            icons::paint(&draw, trick.shrink(4.0), Icon::Spark,
                if zone == 5 { theme::TEXT } else { theme::AMBER });
        }
        draw.rect_filled(camera, 7, Color32::from_black_alpha(165));
        icons::paint(
            &draw,
            camera.shrink(5.0),
            if zoomed { Icon::Restore } else { Icon::Expand },
            if zone == 4 { theme::EMBER } else { theme::TEXT },
        );
        if pointer.is_some() && (zone == 1 || zone == 2) {
            let area = if zone == 1 {
                Rect::from_min_max(point(8.0, 25.0), point(41.0, 43.0))
            } else {
                Rect::from_min_max(point(120.0, 32.0), point(149.0, 48.0))
            };
            draw.rect_stroke(
                area,
                5,
                Stroke::new(1.0, theme::AMBER),
                egui::StrokeKind::Outside,
            );
        }
        // Darken only the corners for a flush inset without blurring the pixel art.
        draw.rect_stroke(
            rect.expand(2.0),
            theme::radius(12),
            Stroke::new(2.5, theme::PANEL),
            egui::StrokeKind::Inside,
        );
        draw.rect_stroke(
            rect,
            theme::radius(10),
            Stroke::new(1.0, theme::with_alpha(theme::TEXT, 0.07)),
            egui::StrokeKind::Inside,
        );
        if self.lesson.is_none() && self.trouble.is_none() && !self.debug_visible() {
            self.view_strip(ui, scene.desk);
        }
    }

    /// How much of itself Lia's notification shows now, from nought to one. Nought is
    /// none: what is under it has all its room.
    pub fn popup_shown(&self) -> f32 {
        let Some(action) = &self.studio.action else {
            return 0.0;
        };
        let age = (self.now() - action.since) as f32;
        if !(0.0..=POPUP_SECONDS).contains(&age) {
            0.0
        } else if self.settings.reduced_motion {
            1.0
        } else {
            (age * 7.0).min(1.0).min((POPUP_SECONDS - age) * 4.0)
        }
    }

    pub fn popup(&mut self, ctx: &egui::Context) {
        let Some(action) = self.studio.action.clone() else {
            return;
        };
        let age = (self.now() - action.since) as f32;
        if age > POPUP_SECONDS {
            self.studio.action = None;
            return;
        }
        let quiet = self.settings.reduced_motion;
        let opacity = self.popup_shown();
        // With the panel on the right open it stands at the foot of that panel, which
        // has made room for it. Without the panel it floats in the corner of the window.
        let screen = ctx.screen_rect();
        let place = self.places.get("notification").copied().unwrap_or_else(|| {
            Rect::from_min_size(
                pos2(screen.right() - 323.0, screen.bottom() - 119.0),
                vec2(308.0, POPUP_HEIGHT),
            )
        });
        let width = place.width();
        let x = place.left();
        let y = place.top() + 18.0 * (1.0 - opacity);
        let ink = match action.cue {
            Cue::Built | Cue::Tip | Cue::Land | Cue::Finish => theme::GREEN,
            Cue::Problem | Cue::Lost => theme::AMBER,
            _ => theme::EMBER,
        };
        let label = if action.preview {
            "Animation preview"
        } else {
            action.cue.label()
        };
        let text = voice::words(&action.key).unwrap_or(label);
        egui::Area::new(egui::Id::new("Lia notification"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(x, y))
            .show(ctx, |ui| {
                ui.set_opacity(opacity);
                let (rect, response) =
                    ui.allocate_exact_size(vec2(width, POPUP_HEIGHT), Sense::click());
                let draw = ui.painter();
                draw.rect_filled(
                    rect,
                    theme::radius(14),
                    theme::mix(theme::PANEL_RAISED, ink, 0.045),
                );
                draw.rect_stroke(
                    rect,
                    theme::radius(14),
                    Stroke::new(1.0, theme::with_alpha(ink, 0.34)),
                    egui::StrokeKind::Inside,
                );
                let shot = if quiet {
                    Shot::still()
                } else {
                    Shot::play(action.pose, age as f64, 2.85)
                };
                let portrait =
                    Rect::from_center_size(rect.left_center() + vec2(43.0, 2.0), vec2(80.0, 73.0));
                self.studio
                    .notification
                    .paint(draw, portrait, Camera::Face, shot);
                draw.text(
                    rect.left_top() + vec2(88.0, 11.0),
                    Align2::LEFT_TOP,
                    label,
                    theme::heading(12.0),
                    ink,
                );
                let galley = ui.fonts(|fonts| {
                    fonts.layout(
                        text.to_owned(),
                        theme::medium(12.5),
                        theme::TEXT,
                        width - 107.0,
                    )
                });
                draw.galley(rect.left_top() + vec2(88.0, 31.0), galley, theme::TEXT);
                icons::paint(
                    draw,
                    Rect::from_center_size(rect.right_top() + vec2(-16.0, 16.0), vec2(11.0, 11.0)),
                    Icon::Cross,
                    theme::TEXT_DIM,
                );
                if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.studio.action = None;
                }
            });
        ctx.request_repaint_after(if quiet {
            Duration::from_secs_f32((POPUP_SECONDS - age).max(0.0))
        } else {
            Duration::from_millis(32)
        });
    }

    /// Progress is intentionally an indeterminate orbit, never a made-up percent.
    pub fn job_button(&self, ui: &mut Ui, upload: bool, primary: bool) -> egui::Response {
        let sending = self.job.as_ref().is_some_and(|j| j.kind == Kind::Upload);
        let running = self.building() && upload == sending;
        let can_click = !self.building() || (running && !sending);
        let size = vec2(if upload { 99.0 } else { 94.0 }, 32.0);
        let (area, response) = ui.allocate_exact_size(
            size,
            if can_click {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let quiet = self.settings.reduced_motion;
        let hover = if quiet {
            0.0
        } else {
            ui.ctx()
                .animate_bool_with_time(response.id, response.hovered() && can_click, 0.13)
        };
        let rect = area.translate(vec2(0.0, -1.0 * hover));
        let draw = ui.painter();
        let accent = running || primary;
        let fill = if accent {
            theme::mix(theme::EMBER, Color32::WHITE, hover * 0.13)
        } else {
            theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover)
        };
        let ink = if accent {
            theme::CANVAS
        } else if self.building() {
            theme::TEXT_FAINT
        } else {
            theme::TEXT
        };
        draw.rect_filled(rect, theme::radius(10), fill);
        let center = rect.left_center() + vec2(18.0, 0.0);
        let now = self.now() as f32;
        let recent = self
            .studio
            .action
            .as_ref()
            .filter(|a| !a.preview && self.now() - a.since < 1.35);
        let success = recent.is_some_and(|a| if upload { a.cue == Cue::Land } else { matches!(a.cue, Cue::Built | Cue::Tip) });
        if running {
            let phase = if quiet { 0.0 } else { now * 5.5 };
            let points = (0..23)
                .map(|i| center + egui::Vec2::angled(phase + 0.225 * i as f32) * 8.0)
                .collect();
            draw.add(egui::Shape::line(points, Stroke::new(1.6, ink)));
            if !sending {
                icons::paint(
                    draw,
                    Rect::from_center_size(center, vec2(10.0, 10.0)),
                    Icon::Stop,
                    ink,
                );
            }
            if !quiet {
                ui.ctx().request_repaint_after(Duration::from_millis(26));
            }
        } else {
            let bounce = if success && !quiet {
                (now * 11.0).sin() * 1.8
            } else {
                0.0
            };
            let icon = if success || !upload {
                Icon::Verify
            } else {
                Icon::Upload
            };
            let x = if upload { hover * 2.0 } else { 0.0 };
            icons::paint(
                draw,
                Rect::from_center_size(center + vec2(x, bounce), vec2(16.0, 16.0)),
                icon,
                ink,
            );
            if success {
                draw.rect_stroke(
                    rect,
                    theme::radius(10),
                    Stroke::new(1.6, theme::GREEN),
                    egui::StrokeKind::Inside,
                );
            }
        }
        let label = match (running, upload, success) {
            (true, true, _) => "Sending",
            (true, false, _) => "Stop",
            (false, true, true) => "Sent",
            (false, true, _) => "Upload",
            _ => "Verify",
        };
        draw.text(
            rect.left_center() + vec2(34.0, 0.0),
            Align2::LEFT_CENTER,
            label,
            theme::heading(12.5),
            ink,
        );
        if can_click {
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ask_portrait_is_square_at_double_display_resolution() {
        let portrait =
            image::load_from_memory_with_format(ASK_PORTRAIT, image::ImageFormat::Png).unwrap();
        assert_eq!((portrait.width(), portrait.height()), (336, 336));
    }

    #[test]
    fn she_thinks_answers_in_a_manner_and_ends_as_the_answer_does() {
        let mut stage = Studio::new(false);
        stage.next_idle = 1000.0;
        let pose_at = |stage: &mut Studio, now: f64| stage.shot(now, Mood::Calm, false, false, Camera::Face).sprite(now).pose;
        // A question about a radio, answered in nine seconds after she has thought.
        stage.answer(Manner::Radio, None, 9.0, 0.65, 100.0);
        assert!(stage.thinking(100.3) && !stage.thinking(100.7));
        assert_eq!(pose_at(&mut stage, 100.3), Pose::Think);
        // The camera is back from her face from the question on, and a little after.
        assert!(stage.drawn_back(100.1) && stage.drawn_back(109.9) && !stage.drawn_back(110.5));
        // While she says it she makes three movements of that manner, one after another.
        let (radio, last) = ways(Manner::Radio);
        let first = pose_at(&mut stage, 100.8);
        let second = pose_at(&mut stage, 100.65 + MOVE + 0.2);
        assert!(radio.contains(&first) && radio.contains(&second), "{first:?} and {second:?}");
        assert_ne!(first, second, "the same movement twice running");
        // She ends on the one that manner ends on, and then stands as she always does.
        assert_eq!(pose_at(&mut stage, 109.0), last);
        assert_eq!(pose_at(&mut stage, 111.0), Pose::Rest);
        stage.answer_tick(111.0);
        assert!(stage.answering.is_none());
        // With the sound off her mouth moves at its own pace, but not while she thinks or
        // while she nods at the end.
        stage.answer(Manner::Unknown, None, 5.0, 0.65, 200.0);
        assert!(!stage.mouths(200.3) && stage.mouths(201.5) && !stage.mouths(205.0));
        assert_eq!(pose_at(&mut stage, 205.0), Pose::Sorry, "she is sorry she has no note");
        // A recording is begun when she has thought, and not before.
        stage.voice = Player::default();
        stage.answer(Manner::Idea, Some("ask/variables".to_string()), 6.0, 0.65, 300.0);
        stage.answer_tick(300.3);
        assert!(stage.answering.as_ref().unwrap().voice.is_some(), "she spoke while thinking");
        assert!(!stage.mouths(301.0), "a mouth that is heard follows the sound");
        // An answer that is worked out beside the window: she thinks until it comes, and the time that
        // took is not thought over again. One that a lesson cut short is let go.
        stage.ponder(350.0);
        assert!(stage.ponders() && stage.thinking(353.0) && stage.drawn_back(353.0));
        assert_eq!(pose_at(&mut stage, 351.0), Pose::Think);
        stage.answer_tick(353.0);
        stage.answer(Manner::Idea, None, 6.0, 0.65, 351.2);
        assert!(!stage.ponders() && !stage.thinking(351.2), "it took longer than she thinks");
        stage.ponder(360.0);
        stage.answer(Manner::Idea, None, 6.0, 0.65, 360.2);
        assert!(stage.thinking(360.6) && !stage.thinking(360.7), "it came sooner than she thinks");
        stage.ponder(370.0);
        stage.cancel();
        assert!(!stage.ponders() && !stage.thinking(370.1));
        // Every manner has enough movements to draw three from, all of them poses she
        // has, and no two answers of a manner begin the same way twice running.
        for manner in Manner::ALL {
            let (moves, _) = ways(manner);
            assert!(moves.len() >= 4, "{manner:?}");
        }
        for round in 0..12 {
            stage.answer(Manner::Code, None, 9.0, 0.0, 400.0 + round as f64 * 20.0);
            let moves = stage.answering.as_ref().unwrap().moves;
            assert!(moves.windows(2).all(|pair| pair[0] != pair[1]), "{moves:?}");
        }
    }

    /// What the workbench camera shows at thirty pictures a second, from `from` on.
    fn bench(stage: &mut Studio, from: f64, seconds: f64) -> Vec<crate::motion::Cell> {
        (1..=(seconds * 30.0) as usize)
            .map(|picture| {
                let now = from + picture as f64 / 30.0;
                stage
                    .shot(now, Mood::Calm, false, false, Camera::Bench)
                    .cell(Camera::Bench)
            })
            .collect()
    }

    #[test]
    fn she_watches_a_build_and_turns_to_the_student_with_the_news() {
        use crate::motion::Film;
        let mut stage = Studio::new(false);
        stage.next_idle = 1000.0;
        // Nothing asked of her: she breathes.
        assert!(bench(&mut stage, 0.0, 1.0)
            .iter()
            .all(|cell| cell.film == Film::Idle));
        // A build starts. The checking pose is for her face: at the workbench she
        // looks over at the editor, and stays looking.
        stage.trigger(Cue::Check, 1.0, false);
        stage.want = Want::Look;
        let watching = bench(&mut stage, 1.0, 5.0);
        assert!(watching.iter().all(|cell| cell.film == Film::Glance));
        assert_eq!(watching.last().unwrap().frame, 90);
        // It built. She comes round to the student, and only then is glad.
        stage.trigger(Cue::Built, 6.0, false);
        stage.want = Want::Front;
        let news = bench(&mut stage, 6.0, 3.6);
        let glad = news.iter().position(|cell| cell.film == Film::Body).unwrap();
        assert!(news[..glad].iter().all(|cell| cell.film == Film::Glance));
        assert!(glad as f64 / 30.0 < 0.5, "round in {glad} pictures");
        assert!(
            news[glad..glad + 80].iter().all(|cell| cell.film == Film::Body),
            "the whole gesture, from its start"
        );
        assert_eq!(news.last().unwrap().film, Film::Idle, "and breathing after");
        // On the face camera the same gesture started when the news came.
        stage.trigger(Cue::Built, 20.0, false);
        let face = stage.shot(20.1, Mood::Glad, false, false, Camera::Face);
        assert_eq!(face.cell(Camera::Face).film, Film::Close);
    }

    #[test]
    fn a_failed_build_has_her_show_the_editor_not_turn_away() {
        use crate::motion::Film;
        let mut stage = Studio::new(false);
        stage.next_idle = 1000.0;
        stage.want = Want::Look;
        bench(&mut stage, 0.0, 4.0);
        stage.trigger(Cue::Problem, 4.0, false);
        assert!(stage.presenting(4.1));
        stage.want = Want::Present;
        let showing = bench(&mut stage, 4.0, 4.0);
        assert!(showing.iter().all(|cell| cell.film != Film::Body));
        assert_eq!(showing.last().unwrap().film, Film::Present);
        assert!(
            showing.iter().all(|cell| cell.frame < 124 || cell.film != Film::Present),
            "no pleased nod at an error"
        );
        // Stopping lets all of it go.
        stage.cancel();
        assert!(!stage.presenting(4.1));
    }

    #[test]
    fn a_lesson_step_is_shown_with_a_hand_and_ends_on_a_nod() {
        use crate::motion::Film;
        let mut stage = Studio::new(false);
        stage.next_idle = 1000.0;
        stage.present(8.0, true);
        stage.want = Want::Present;
        let shown = bench(&mut stage, 0.0, 8.0);
        assert!(shown.iter().any(|cell| cell.film == Film::Present && cell.frame == 64));
        let nod = shown
            .iter()
            .position(|cell| cell.film == Film::Present && cell.frame >= 124)
            .expect("a nod");
        assert!((6.3..7.0).contains(&(nod as f64 / 30.0)), "{nod}");
        // Asked for by name, a nod comes at once, and is refused with her arm down.
        assert!(stage.nod());
        stage.want = Want::Front;
        bench(&mut stage, 8.0, 3.0);
        assert!(!stage.nod());
    }

    #[test]
    fn she_looks_while_the_student_types_and_up_when_they_stop() {
        let mut stage = Studio::new(false);
        assert!(!stage.typing(10.0));
        stage.typed(10.0);
        assert!(!stage.typing(10.1), "one key is not typing");
        for tenth in 1..=12 {
            stage.typed(10.0 + tenth as f64 / 10.0);
        }
        assert!(stage.typing(11.3));
        assert!(stage.typing(13.0), "a pause to think");
        assert!(!stage.typing(14.0), "they stopped");
        stage.typed(20.0);
        assert!(!stage.typing(20.1), "a new spell starts from its first key");
    }

    #[test]
    fn of_her_own_accord_she_looks_at_the_editor_now_and_then() {
        use crate::motion::Film;
        let mut stage = Studio::new(false);
        stage.random = 7;
        let minute = bench(&mut stage, 0.0, 60.0);
        let looking = minute.iter().filter(|cell| cell.film == Film::Glance).count();
        assert!(looking > 60, "{looking} pictures of sixty seconds");
        assert!(looking < 1100, "{looking}: mostly she faces the student");
        assert!(minute.iter().all(|cell| cell.film != Film::Present));
        if crate::motion::DRAWN {
            // Drawn, that look is the pose with her eyes on the editor, and the
            // small poses between are all hers to play.
            let mut stage = Studio::new(false);
            stage.random = 7;
            let poses: Vec<Pose> = (1..=1800)
                .map(|picture| {
                    let now = picture as f64 / 30.0;
                    stage
                        .shot(now, Mood::Calm, false, false, Camera::Bench)
                        .sprite(now)
                        .pose
                })
                .collect();
            let count = |wanted: fn(Pose) -> bool| poses.iter().filter(|pose| wanted(**pose)).count();
            let watching = count(|pose| pose == Pose::Watch);
            let standing = count(|pose| pose == Pose::Rest);
            let playing = count(|pose| !matches!(pose, Pose::Rest | Pose::Watch));
            assert!(watching > 60, "{watching} pictures watching the editor");
            assert!(playing > 60, "{playing} pictures of a small pose");
            assert!(standing > watching, "{standing} standing, {watching} watching");
        }
    }

    #[test]
    fn an_upload_that_fails_is_not_spoken_of_as_an_error_in_the_program() {
        // After a real upload that could not open its port she said "We have a clue.
        // Take a look at Problems." The Problems tab was empty: the program had built.
        // Seen in the real window on 14 December 2026.
        let (prefix, _) = Cue::Lost.choices();
        let ways = voice::variants(prefix);
        assert!(ways >= 3, "only {ways} ways to say that an upload failed");
        for way in 1..=ways {
            let words = voice::words(&format!("{prefix}{way}")).unwrap();
            for wrong in ["Problems", "error", "Error", "compiler", "line"] {
                assert!(!words.contains(wrong), "`{words}` speaks of `{wrong}`");
            }
        }
        // And she does not turn to the editor to show a place in it: there is none.
        let mut stage = Studio::new(false);
        stage.next_idle = 1000.0;
        stage.trigger(Cue::Lost, 4.0, false);
        assert!(!stage.presenting(4.1));
        stage.trigger(Cue::Problem, 8.0, false);
        assert!(stage.presenting(8.1));
    }

    #[test]
    fn repeated_events_change_pose_and_line_even_across_a_refill() {
        let mut stage = Studio::new(false);
        for cue in [Cue::Built, Cue::Tip, Cue::Send, Cue::Check, Cue::Problem, Cue::Lost, Cue::Land] {
            let mut previous: Option<Reaction> = None;
            for i in 0..36 {
                stage.trigger(cue, i as f64, false);
                let action = stage.action.take().unwrap();
                assert!(voice::words(&action.key).is_some());
                if let Some(prior) = previous {
                    assert_ne!(prior.pose, action.pose);
                    assert_ne!(prior.key, action.key);
                }
                previous = Some(action);
            }
        }
    }
}
