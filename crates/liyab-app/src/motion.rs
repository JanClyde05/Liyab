//! Lia's films, with independent, random-access frame streams. No player
//! process, no video codecs, no audio from the references. A surface owns two
//! small GPU textures, the frame on show and the one it is dissolving from,
//! reusing them between frames and never uploading a hold.
//!
//! Two approved takes show every angle of her and her face. Three more films are
//! what she does beside the editor: she breathes, she looks over at the code, she
//! holds a hand out to it and nods. They join on exact frames, so one runs into
//! the next without a seam.
use egui::{pos2, vec2, Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions};
use liyab_mascot::{Pose, Sprite};
use miniz_oxide::inflate::decompress_to_vec_with_limit;
use std::time::Duration;

/// Frames a second, of every film.
pub const FPS: f32 = 24.0;

/// Which Lia is on show. The films move well, and from one take to the next they are
/// not yet one character. Until they are, she is the sprite that is drawn a pixel at a
/// time, which is the same in every frame by how it is made. The code of the films
/// stays, and everything that asks for a film is answered by the sprite. While this is
/// true nothing reads their frames, so the compiler leaves all five films out of the
/// program file, which is about ten megabytes smaller for it.
pub const DRAWN: bool = true;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum Film {
    /// The approved take of all of her: every angle, a jump, a wink.
    Body,
    /// The approved take of her face.
    Close,
    /// Standing and breathing: the start of the body take, cleaned.
    Idle,
    /// Her head turns to the editor, settles, and she blinks.
    Glance,
    /// Her hand comes up to the editor, stays up, and she nods.
    Present,
}

impl Film {
    #[cfg(test)]
    const ALL: [Film; 5] = [
        Film::Body,
        Film::Close,
        Film::Idle,
        Film::Glance,
        Film::Present,
    ];

    fn pack(self) -> &'static [u8] {
        match self {
            Film::Body => include_bytes!(concat!(env!("OUT_DIR"), "/body")),
            Film::Close => include_bytes!(concat!(env!("OUT_DIR"), "/close")),
            Film::Idle => include_bytes!(concat!(env!("OUT_DIR"), "/idle")),
            Film::Glance => include_bytes!(concat!(env!("OUT_DIR"), "/glance")),
            Film::Present => include_bytes!(concat!(env!("OUT_DIR"), "/present")),
        }
    }

    /// The width and height of a frame.
    pub fn size(self) -> [usize; 2] {
        match self {
            Film::Close => [272, 240],
            _ => [240, 360],
        }
    }

    fn number(pack: &[u8], at: usize) -> usize {
        u32::from_le_bytes(pack[at..at + 4].try_into().unwrap()) as usize
    }

    pub fn frames(self) -> usize {
        Self::number(self.pack(), 768)
    }

    fn image(self, index: usize) -> ColorImage {
        let pack = self.pack();
        let [w, h] = self.size();
        let index = index.min(self.frames() - 1);
        let offset = |i: usize| Self::number(pack, 772 + i * 4);
        let bytes = &pack[offset(index)..offset(index + 1)];
        let indices = decompress_to_vec_with_limit(bytes, w * h).expect("embedded frame");
        assert_eq!(indices.len(), w * h);
        let mut palette = [Color32::TRANSPARENT; 256];
        for (entry, rgb) in palette.iter_mut().zip(pack[..768].chunks_exact(3)).skip(1) {
            *entry = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        }
        let pixels = indices.into_iter().map(|n| palette[n as usize]).collect();
        ColorImage {
            size: [w, h],
            pixels,
        }
    }
}

/// One frame of one film.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Cell {
    pub film: Film,
    pub frame: u16,
}

impl Cell {
    pub fn new(film: Film, frame: f32) -> Self {
        let last = film.frames() as f32 - 1.0;
        Self {
            film,
            frame: frame.round().clamp(0.0, last) as u16,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Camera {
    /// All of her, at the workbench.
    Bench,
    /// Her face.
    Face,
}

/// Where things are in the three films of her beside the editor, in frames.
/// `assets/lia/character.json` has the same numbers under `motion.interaction`.
pub mod marks {
    /// The last frame of the breath: it plays forward to here, then backward.
    pub const BREATH: f32 = 28.0;
    /// By this frame of the glance her head is turned. What follows is her settling.
    pub const TURNED: f32 = 30.0;
    /// The frame of the glance she holds, looking at the editor.
    pub const HOLD: f32 = 90.0;
    /// The two frames of the glance with her eyes shut, for a blink on the hold.
    pub const BLINK: [f32; 2] = [91.0, 92.0];
    /// By this frame of the present her hand is up. A loop starts here.
    pub const RAISED: f32 = 64.0;
    /// The last frame of the loop, which is followed by `RAISED` again.
    pub const LOOP_END: f32 = 123.0;
    /// The nod, first and last frame. It ends where the loop starts.
    pub const NOD: [f32; 2] = [124.0, 156.0];
}

/// What the student is doing decides where Lia attends.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
pub enum Want {
    /// To the student.
    #[default]
    Front,
    /// She watches the editor: a build is running, the debugger steps, code is typed.
    Look,
    /// She holds a hand out to the editor: this is what she is talking about.
    Present,
}

/// Where Lia is between facing the student and showing the editor. It moves a
/// frame of film at a time and never jumps, so whatever is asked of her next,
/// she gets there by moving.
pub struct Gaze {
    /// When it was last moved on.
    at: f64,
    /// The frame of the glance: nought is facing front.
    look: f32,
    /// The frame of the present: nought is her arm down.
    reach: f32,
    /// A nod is asked for and not yet given.
    nod: bool,
    /// When she next blinks, on the hold.
    blink: f64,
    /// How long she has been breathing, facing front.
    breath: f32,
    random: u64,
}

impl Default for Gaze {
    fn default() -> Self {
        Self {
            at: 0.0,
            look: 0.0,
            reach: 0.0,
            nod: false,
            blink: 0.0,
            breath: 0.0,
            random: 0x9E37_79B9_7F4A_7C15,
        }
    }
}

impl Gaze {
    /// How long her eyes are shut for a blink, in seconds.
    const BLINK_FOR: f64 = 0.13;
    /// The breath is played at half the speed it was filmed at.
    const BREATH_SPEED: f32 = 0.5;

    /// Facing the student, arm down.
    pub fn at_front(&self) -> bool {
        self.look == 0.0 && self.reach == 0.0
    }

    /// Her hand is up at the editor.
    pub fn presenting(&self) -> bool {
        self.reach >= marks::RAISED
    }

    /// Asks for a nod. She only nods with her hand up: it is whether she got one.
    pub fn nod(&mut self) -> bool {
        if self.reach > 0.0 {
            self.nod = true;
        }
        self.nod
    }

    /// Back to facing front at once, for when something else has the picture.
    pub fn reset(&mut self, now: f64) {
        self.at = now;
        self.look = 0.0;
        self.reach = 0.0;
        self.nod = false;
        self.breath = 0.0;
    }

    /// Starts the breath again from its first frame, which is how she stands.
    pub fn rest(&mut self) {
        self.breath = 0.0;
    }

    /// A number from nought to one, different each time.
    fn chance(&mut self) -> f64 {
        self.random = self
            .random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.random >> 40) as f64 / (1u64 << 24) as f64
    }

    /// Moves her on to `now` towards what is wanted. `urgent` is for when a
    /// reaction is waiting for her to face the student: she comes round fast.
    pub fn advance(&mut self, now: f64, want: Want, urgent: bool) {
        let seconds = ((now - self.at) as f32).clamp(0.0, 0.1);
        self.at = now;
        let step = seconds * FPS;
        match want {
            Want::Present => {
                if self.reach > 0.0 {
                    self.keep_presenting(step);
                } else if self.look < marks::TURNED {
                    self.look = (self.look + step * 1.5).min(marks::TURNED);
                } else {
                    // Her head is turned: the hand comes up. The film of it starts
                    // on the frame she holds.
                    self.look = marks::HOLD;
                    self.reach = 0.01;
                }
            }
            Want::Look => {
                if self.reach > 0.0 {
                    // What she was showing gives way to what is happening now: a build
                    // that has started is watched within about a second.
                    self.lower(step * if urgent { 5.0 } else { 2.4 });
                    if self.reach == 0.0 {
                        self.look = marks::HOLD;
                        self.blink = now + 0.9 + self.chance() * 2.0;
                    }
                } else if self.look < marks::HOLD {
                    // Fast while she turns, then at the speed it was filmed.
                    let speed = if self.look < marks::TURNED { 1.5 } else { 1.0 };
                    self.look = (self.look + step * speed).min(marks::HOLD);
                    if self.look == marks::HOLD {
                        self.blink = now + 0.9 + self.chance() * 2.0;
                    }
                } else if now > self.blink + Self::BLINK_FOR {
                    self.blink = now + 3.5 + self.chance() * 3.0;
                }
            }
            Want::Front => {
                if self.reach > 0.0 {
                    self.lower(step * if urgent { 6.0 } else { 2.0 });
                    if self.reach == 0.0 {
                        self.look = marks::TURNED;
                    }
                } else if self.look > 0.0 {
                    // The settling is not played backward: it is two seconds of
                    // standing still. She turns back from where her head was turned.
                    let speed = if urgent { 3.0 } else { 1.7 };
                    self.look = (self.look.min(marks::TURNED) - step * speed).max(0.0);
                    if self.look == 0.0 {
                        self.breath = 0.0;
                    }
                } else {
                    self.breath += seconds;
                }
            }
        }
    }

    /// Her arm comes down the way it went up, from wherever in the loop it was.
    fn lower(&mut self, step: f32) {
        self.nod = false;
        self.reach = (self.reach.min(marks::RAISED) - step).max(0.0);
    }

    fn keep_presenting(&mut self, step: f32) {
        if self.reach < marks::RAISED {
            self.reach = (self.reach + step * 1.15).min(marks::RAISED);
        } else if self.reach >= marks::NOD[0] {
            self.reach += step;
            if self.reach >= marks::NOD[1] + 1.0 {
                self.reach = marks::RAISED;
            }
        } else if self.nod {
            self.nod = false;
            self.reach = marks::NOD[0];
        } else {
            self.reach += step;
            if self.reach >= marks::LOOP_END + 1.0 {
                self.reach = marks::RAISED;
            }
        }
    }

    /// The frame to show.
    pub fn cell(&self, now: f64) -> Cell {
        if self.reach > 0.0 {
            let frame = if self.reach < marks::RAISED {
                self.reach.round()
            } else {
                self.reach.floor().min(marks::NOD[1])
            };
            return Cell::new(Film::Present, frame);
        }
        if self.look > 0.0 {
            let since = now - self.blink;
            let shut = self.look >= marks::HOLD && (0.0..Self::BLINK_FOR).contains(&since);
            let frame = if shut {
                marks::BLINK[(since > Self::BLINK_FOR / 2.0) as usize]
            } else {
                self.look
            };
            return Cell::new(Film::Glance, frame);
        }
        let through = (self.breath * FPS * Self::BREATH_SPEED) % (2.0 * marks::BREATH);
        let frame = if through <= marks::BREATH {
            through
        } else {
            2.0 * marks::BREATH - through
        };
        Cell::new(Film::Idle, frame)
    }

    /// Seconds until the frame to show changes.
    pub fn pace(&self, now: f64, want: Want) -> f32 {
        let holding = self.reach == 0.0 && self.look >= marks::HOLD && want == Want::Look;
        if holding {
            let until_blink = (self.blink - now) as f32;
            if until_blink > 0.0 {
                return until_blink.min(0.25);
            }
            1.0 / 30.0
        } else if self.at_front() && want == Want::Front {
            1.0 / (FPS * Self::BREATH_SPEED)
        } else {
            1.0 / 30.0
        }
    }
}

/// Position in the reference turn, not a fabricated 3D camera angle. Moving
/// right scrubs the other way on the original film, never mirrors the hairclip.
#[derive(Default)]
pub struct Turntable {
    position: f32,
    release: Option<f64>,
    active: bool,
}

impl Turntable {
    pub fn set(&mut self, position: f32, now: f64) {
        self.position = position.rem_euclid(1.0);
        self.release = Some(now);
        self.active = true;
    }

    pub fn drag(&mut self, hit: &egui::Response, now: f64) {
        if hit.dragged() {
            let sweep = (hit.rect.width() * 0.65).max(100.0);
            self.set(self.position - hit.drag_delta().x / sweep, now);
            self.release = None;
        } else if self.active && self.release.is_none() {
            // Also settles if capture was lost when a menu opened.
            self.release = Some(now);
        }
    }

    pub fn sample(&mut self, now: f64, quiet: bool) -> Option<Shot> {
        if !self.active {
            return None;
        }
        let mut position = self.position;
        if let Some(released) = self.release {
            let age = (now - released) as f32;
            let nearest = position.round();
            let duration = 0.18 + 1.4 * (nearest - position).abs();
            let t = ((age - 0.38) / duration).clamp(0.0, 1.0);
            if t >= 1.0 || (quiet && age >= 0.38) {
                *self = Self::default();
                return None;
            }
            position += (nearest - position) * t * t * (3.0 - 2.0 * t);
        }
        let moving = !quiet && self.release.is_some();
        Some(Shot {
            turn: Some(position),
            pace: if moving { 1.0 / 30.0 } else { 0.0 },
            ..Shot::still()
        })
    }
}

/// What a camera is asked to show.
#[derive(Clone, Copy)]
pub struct Shot {
    turn: Option<f32>,
    pose: Pose,
    phase: f32,
    /// Seconds until the picture changes again. Nought while she holds still.
    pace: f32,
    /// What the bench camera shows instead of the pose, and its pace: a frame
    /// of one of the films of her beside the editor.
    beside: Option<(Cell, f32)>,
    /// A change of picture is shown at once, not dissolved into.
    crisp: bool,
    /// Her mouth is moving.
    talk: bool,
    /// Whether her mouth is open at this very moment, when it follows the sound of her
    /// voice. Without it a mouth that is moving opens and shuts at a steady pace.
    voiced: Option<bool>,
}

impl Shot {
    /// How loud her voice has to be for her mouth to open, in thousandths of full scale.
    /// Her recordings peak at 850, and the quiet between two words is under 40.
    const HEARD: usize = 110;

    pub fn play(pose: Pose, elapsed: f64, seconds: f64) -> Self {
        let phase = (elapsed / seconds.max(0.05)).clamp(0.0, 1.0) as f32;
        Self {
            pose,
            phase,
            pace: if phase < 1.0 { 1.0 / 30.0 } else { 0.0 },
            ..Self::still()
        }
    }

    pub fn still() -> Self {
        Self {
            turn: None,
            pose: Pose::Rest,
            phase: 0.0,
            pace: 0.0,
            beside: None,
            crisp: false,
            talk: false,
            voiced: None,
        }
    }

    /// The same shot, with her mouth as loud as her voice is at this moment: open on a
    /// sound, shut between words. `level` is the loudest of the last moment of what is
    /// heard, in thousandths of full scale.
    pub fn voiced(mut self, level: usize) -> Self {
        self.talk = true;
        self.voiced = Some(level > Self::HEARD);
        self
    }

    /// The same shot, with her mouth moving or still.
    pub fn talking(mut self, talk: bool) -> Self {
        self.talk = talk;
        self
    }

    /// A frame of a film, for the bench camera: `pace` seconds until the next.
    /// Nothing asks for one while she is the sprite; it is kept with the films.
    #[allow(dead_code)]
    pub fn film(cell: Cell, pace: f32) -> Self {
        Self::still().beside(cell, pace)
    }

    /// The same shot, with this on the bench camera instead of the pose.
    pub fn beside(mut self, cell: Cell, pace: f32) -> Self {
        self.beside = Some((cell, pace));
        self
    }

    /// The same shot, never dissolved into: for when motion is to be reduced.
    pub(crate) fn turning(&self) -> bool {
        self.turn.is_some()
    }

    pub fn crisp(mut self) -> Self {
        self.crisp = true;
        self
    }

    /// Whether the pose moves her on the bench camera at all. Half of the small
    /// idle poses only scrub through her standing there, which the breath does better.
    pub fn stirs_the_bench(pose: Pose) -> bool {
        if DRAWN {
            // The sprite has every pose on both cameras.
            pose != Pose::Rest
        } else {
            Self::film_stirs(pose)
        }
    }

    /// Whether the film of a pose takes her off the frames she breathes on.
    fn film_stirs(pose: Pose) -> bool {
        let (body, _) = Self::keys(pose);
        body.iter().any(|frame| *frame > 33)
    }

    // These are matching gestures, not matching timecodes. The body camera
    // pushes through the subject around 110..121: never include that cut.
    fn keys(pose: Pose) -> (&'static [u8], &'static [u8]) {
        use Pose::*;
        match pose {
            Rest => (&[28], &[216]),
            Wave => (
                &[192, 201, 209, 214, 226, 237],
                &[161, 170, 181, 191, 201, 212],
            ),
            Wink => (&[192, 209, 216, 230, 239], &[147, 155, 161, 166, 174, 183]),
            Read => (&[27, 15, 7, 0], &[197, 191, 183, 185, 193, 205]),
            Sip => (&[31, 21, 11, 14, 27], &[206, 195, 187, 196, 213]),
            Sleep => (&[141, 147, 149, 146, 142], &[169, 162, 158, 161, 168]),
            Tinker => (&[30, 40, 46, 44, 38, 32], &[125, 132, 140, 143, 151]),
            Type => (&[0, 12, 18, 25, 33], &[195, 181, 192, 199]),
            Point => (&[32, 39, 43, 43, 37, 33], &[167, 178, 184, 187, 197]),
            Inspect => (&[34, 42, 50, 50, 43, 34], &[126, 116, 106, 110, 119, 125]),
            Ponder => (&[31, 24, 16, 9, 2], &[194, 181, 176, 182, 195]),
            Send => (
                &[33, 44, 56, 68, 80, 92, 103],
                &[170, 177, 184, 187, 193, 200],
            ),
            Fly => (
                &[189, 196, 203, 207, 213, 222],
                &[138, 149, 161, 172, 183, 195],
            ),
            Rocket => (&[140, 151, 162, 174, 184, 191], &[148, 160, 170, 182, 190]),
            Cheer => (&[193, 202, 210, 222, 238], &[129, 142, 156, 163, 175, 186]),
            Heart => (
                &[141, 146, 147, 143, 136, 131],
                &[124, 139, 151, 160, 166, 172],
            ),
            Jump => (
                &[139, 149, 160, 171, 181, 191],
                &[155, 165, 175, 187, 197, 211],
            ),
            Concern => (&[26, 12, 6, 19, 31], &[16, 24, 32, 39, 38]),
            Star => (
                &[28, 42, 55, 68, 81, 94, 103],
                &[125, 135, 145, 155, 165, 176, 187, 198],
            ),
            Listen => (&[0, 9, 17, 25, 32], &[222, 209, 197, 203, 215]),
            Left => (&[31, 40, 44, 40, 32], &[120, 112, 109, 115, 123]),
            Right => (&[191, 197, 202, 199, 193], &[162, 170, 180, 190, 199]),
            // The films have their own take of her watching: here she only stands.
            Watch => (&[28], &[216]),
            // The poses drawn after the films were made have no film: she stands.
            _ => (&[28], &[216]),
        }
    }

    /// The sprite for this shot at a moment: what the films would show, drawn.
    pub fn sprite(self, time: f64) -> Sprite {
        let mut pose = self.pose;
        let mut nodding = false;
        if let Some(position) = self.turn {
            // The sprite has no back. Dragged, she looks the way she is pulled.
            pose = if position < 0.4 {
                Pose::Left
            } else if position > 0.6 {
                Pose::Right
            } else {
                Pose::Rest
            };
        } else if let Some((cell, _)) = self.beside {
            let frame = cell.frame as f32;
            pose = match cell.film {
                Film::Glance if frame >= 8.0 => Pose::Watch,
                Film::Present if frame >= 14.0 => Pose::Point,
                Film::Present => Pose::Watch,
                _ => Pose::Rest,
            };
            nodding = cell.film == Film::Present && frame >= marks::NOD[0];
        }
        if self.crisp {
            // Motion is to be reduced: the pose, and nothing that moves.
            return Sprite {
                pose,
                beat: 4,
                talk: false,
                blink: false,
            };
        }
        let held = matches!(pose, Pose::Rest | Pose::Watch | Pose::Point);
        let beat = if nodding {
            // A nod is the breath taken quickly: her head dips and comes up.
            (time * 9.0) as u64 % 8
        } else if held {
            (time * 2.5) as u64 % 8
        } else if pose.plays_once() {
            // One movement from its start to its end: a bow, a start, a stretch.
            (self.phase * 7.99) as u64 % 8
        } else {
            // Twice through the eight beats of a gesture.
            (self.phase * 15.99) as u64 % 8
        };
        Sprite {
            pose,
            beat: beat as u8,
            talk: match self.voiced {
                Some(open) => self.talk && open,
                None => self.talk && (time * 7.0) as u64 % 2 == 0,
            },
            blink: (time + 1.3) % 3.9 < 0.13,
        }
    }

    /// The frame a camera shows of it.
    pub fn cell(self, camera: Camera) -> Cell {
        let take = match camera {
            Camera::Bench => Film::Body,
            Camera::Face => Film::Close,
        };
        if let Some(position) = self.turn {
            // Corresponding visual landmarks from the approved character record.
            let marks: [u8; 25] = match camera {
                Camera::Bench => [
                    34, 38, 41, 44, 47, 50, 52, 54, 55, 57, 59, 61, 63, 65, 66, 68, 69, 71, 72, 74,
                    77, 80, 83, 86, 89,
                ],
                Camera::Face => [
                    28, 39, 47, 54, 60, 66, 70, 74, 77, 80, 83, 86, 89, 92, 96, 99, 101, 104, 106,
                    109, 112, 114, 117, 120, 123,
                ],
            };
            let point = position.clamp(0.0, 1.0) * 24.0;
            let i = (point as usize).min(23);
            let first = marks[i] as f32;
            return Cell::new(
                take,
                first + (marks[i + 1] as f32 - first) * (point - i as f32),
            );
        }
        if camera == Camera::Bench {
            if let Some((cell, _)) = self.beside {
                return cell;
            }
            if self.pose == Pose::Rest {
                // How she stands: the first frame of the breath.
                return Cell::new(Film::Idle, 0.0);
            }
        }
        let (body, close) = Self::keys(self.pose);
        let keys = if camera == Camera::Bench { body } else { close };
        if keys.len() == 1 {
            return Cell::new(take, keys[0] as f32);
        }
        let at = self.phase * (keys.len() - 1) as f32;
        let i = (at as usize).min(keys.len() - 2);
        let a = keys[i] as f32;
        Cell::new(take, a + (keys[i + 1] as f32 - a) * (at - i as f32))
    }

    fn pace(self, camera: Camera) -> f32 {
        match self.beside {
            Some((_, pace)) if camera == Camera::Bench && self.turn.is_none() => pace,
            _ => self.pace,
        }
    }
}

/// Whether going from one frame to another is a cut: another film, or the same
/// film somewhere else. Film that is only playing moves a few frames at a time,
/// even when it is hurried and the window is slow.
fn is_cut(from: Cell, to: Cell) -> bool {
    if from.film != to.film {
        return true;
    }
    // The nod follows the loop on the sheet, and is somewhere else in the take.
    let nodding = |cell: Cell| cell.film == Film::Present && cell.frame as f32 >= marks::NOD[0];
    nodding(from) != nodding(to) || (from.frame as i32 - to.frame as i32).abs() > 12
}

#[derive(Default)]
pub struct Screen {
    /// The frame on show, and the frame that was on show before the last cut.
    textures: [Option<TextureHandle>; 2],
    front: usize,
    shown: Option<Cell>,
    /// When the last cut was made, while it is still being dissolved.
    cut: Option<f64>,
    /// The sprite on show and its camera, and the texture it is in.
    drawn: Option<((Sprite, Camera), TextureHandle)>,
    /// How far the face camera has drawn back, from nought, her head and shoulders, to
    /// one, all of her to the waist with what is in the air beside her. It draws back
    /// while she answers in Ask, so that her hands can be seen.
    pub back: f32,
}

impl Screen {
    /// How long a cut takes to dissolve, in seconds.
    const DISSOLVE: f64 = 0.2;

    /// Forgets what it showed, so that the next picture is not dissolved into.
    pub fn wipe(&mut self) {
        self.shown = None;
        self.cut = None;
    }

    pub fn paint(&mut self, painter: &Painter, area: Rect, camera: Camera, shot: Shot) {
        self.paint_at(painter, area, camera, shot, 1.0);
    }

    /// Paints her standing on the bottom of `area`, as large as fits it.
    pub fn paint_at(
        &mut self,
        painter: &Painter,
        area: Rect,
        camera: Camera,
        shot: Shot,
        opacity: f32,
    ) {
        if DRAWN {
            self.paint_drawn(painter, area, camera, shot, opacity);
            return;
        }
        let ctx = painter.ctx();
        let time = ctx.input(|input| input.time);
        let cell = shot.cell(camera);
        if self.shown != Some(cell) {
            if let Some(before) = self.shown.filter(|before| is_cut(*before, cell)) {
                // A cut between two poses is softened; a change of camera, a turn
                // by hand and reduced motion are not.
                let soft = !shot.crisp && shot.turn.is_none() && before.film.size() == cell.film.size();
                if soft {
                    self.front = 1 - self.front;
                    self.cut = Some(time);
                } else {
                    self.cut = None;
                }
            }
            let picture = cell.film.image(cell.frame as usize);
            match &mut self.textures[self.front] {
                Some(texture) => texture.set(picture, TextureOptions::LINEAR),
                empty => {
                    *empty = Some(ctx.load_texture("lia-take", picture, TextureOptions::LINEAR));
                }
            }
            self.shown = Some(cell);
        }
        let [w, h] = cell.film.size();
        let scale = (area.width() / w as f32).min(area.height() / h as f32);
        let size = vec2(w as f32, h as f32) * scale;
        let center = area.center_bottom() - vec2(0.0, size.y * 0.5);
        let dest = Rect::from_center_size(center, size);
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let tint = |alpha: f32| Color32::WHITE.gamma_multiply((alpha * opacity).clamp(0.0, 1.0));
        let through = self
            .cut
            .map(|since| ((time - since) / Self::DISSOLVE) as f32)
            .filter(|through| *through < 1.0);
        let now_showing = self.textures[self.front].as_ref().unwrap().id();
        match (through, &self.textures[1 - self.front]) {
            (Some(through), Some(before)) => {
                // The frame before the cut stays whole while the new one comes in
                // over it, and only then goes: she is never seen through.
                let (old, new) = if through < 0.5 {
                    (1.0, through * 2.0)
                } else {
                    (2.0 - through * 2.0, 1.0)
                };
                painter.image(before.id(), dest, uv, tint(old));
                painter.image(now_showing, dest, uv, tint(new));
                ctx.request_repaint_after(Duration::from_millis(16));
            }
            _ => {
                self.cut = None;
                painter.image(now_showing, dest, uv, tint(1.0));
            }
        }
        let pace = shot.pace(camera);
        if pace > 0.0 {
            ctx.request_repaint_after(Duration::from_secs_f32(pace.max(1.0 / 60.0)));
        }
    }
}

/// The part of the sprite the face camera shows: her head and her shoulders,
/// fourteen of her pixels each way. Its top is one row of hers above her hair while
/// she stands still, and its edges fall between pixels of hers, never through one.
const BUST: [usize; 4] = [6, 4, 34, 32];
/// What the face camera shows when it has drawn back: all twenty columns of her picture,
/// so that what she holds up and what is in the air beside her are in it, from the row
/// under the top one down to her waist. Nineteen of her rows: in the panel of Ask, which
/// is a hundred and fifty-four points high, a pixel of hers is then four points and not
/// three, and she is not small in it.
const HALF: [usize; 4] = [0, 2, 40, 40];

impl Screen {
    /// Paints the sprite: all of her standing on the bottom of `area`, or her head
    /// and shoulders. A pixel of her is a whole number of pixels of the window where
    /// she is large, so that no row of her is thicker than the next.
    fn paint_drawn(
        &mut self,
        painter: &Painter,
        area: Rect,
        camera: Camera,
        shot: Shot,
        opacity: f32,
    ) {
        let ctx = painter.ctx();
        let time = ctx.input(|input| input.time);
        let sprite = shot.sprite(time);
        // The whole of her picture is the texture, and a camera shows a part of it.
        let whole = [liyab_mascot::WIDTH as f32, liyab_mascot::HEIGHT as f32];
        let back = if camera == Camera::Face { self.back.clamp(0.0, 1.0) } else { 0.0 };
        let [left, top, right, bottom] = match camera {
            Camera::Bench => [0.0, 0.0, whole[0], whole[1]],
            Camera::Face => {
                let between = |index: usize| BUST[index] as f32 + (HALF[index] as f32 - BUST[index] as f32) * back;
                [between(0), between(1), between(2), between(3)]
            }
        };
        let size = [right - left, bottom - top];
        if self.drawn.as_ref().map(|(key, _)| *key) != Some((sprite, camera)) {
            let pixels: Vec<u8> = sprite.pixels().into_iter().flatten().collect();
            let picture = ColorImage::from_rgba_unmultiplied(
                [liyab_mascot::WIDTH, liyab_mascot::HEIGHT],
                &pixels,
            );
            match &mut self.drawn {
                Some((key, texture)) => {
                    texture.set(picture, TextureOptions::NEAREST);
                    *key = (sprite, camera);
                }
                empty => {
                    let texture = ctx.load_texture("lia-drawn", picture, TextureOptions::NEAREST);
                    *empty = Some(((sprite, camera), texture));
                }
            }
        }
        let per_point = painter.pixels_per_point();
        // A pixel of hers is a whole number of pixels of the window, where she is large.
        let whole_pixels = |size: [f32; 2]| {
            let fits = (area.width() / size[0]).min(area.height() / size[1]);
            if fits * per_point >= 2.5 {
                (fits * per_point).floor() / per_point
            } else {
                fits
            }
        };
        let scale = if camera == Camera::Face && back > 0.0 && back < 1.0 {
            // On its way back the camera goes evenly from the one whole size to the other.
            let near = whole_pixels([(BUST[2] - BUST[0]) as f32, (BUST[3] - BUST[1]) as f32]);
            let far = whole_pixels([(HALF[2] - HALF[0]) as f32, (HALF[3] - HALF[1]) as f32]);
            near + (far - near) * back
        } else {
            whole_pixels(size)
        };
        let drawn = vec2(size[0], size[1]) * scale;
        let dest = Rect::from_center_size(area.center_bottom() - vec2(0.0, drawn.y * 0.5), drawn);
        let uv = Rect::from_min_max(
            pos2(left / whole[0], top / whole[1]),
            pos2(right / whole[0], bottom / whole[1]),
        );
        let texture = &self.drawn.as_ref().expect("just made").1;
        painter.image(
            texture.id(),
            dest,
            uv,
            Color32::WHITE.gamma_multiply(opacity.clamp(0.0, 1.0)),
        );
        if !shot.crisp {
            // She breathes and blinks, so the picture is looked at again soon.
            let pace = shot.pace(camera);
            let wait = if pace > 0.0 { pace.clamp(1.0 / 30.0, 0.1) } else { 0.1 };
            ctx.request_repaint_after(Duration::from_secs_f32(wait));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_film_decodes_one_transparent_frame_at_a_time() {
        for (film, frames) in [
            (Film::Body, 240),
            (Film::Close, 240),
            (Film::Idle, 29),
            (Film::Glance, 93),
            (Film::Present, 157),
        ] {
            assert_eq!(film.frames(), frames, "{film:?}");
            for n in 0..frames {
                let image = film.image(n);
                assert_eq!(image.size, film.size());
                assert_eq!(image.pixels[0], Color32::TRANSPARENT);
                assert!(image.pixels.iter().any(|pixel| pixel.a() == 255));
            }
        }
        assert_eq!(Film::ALL.len(), 5);
    }

    #[test]
    fn the_films_run_into_each_other_on_the_same_picture() {
        // She looks over from how she stands, and her hand comes up from the hold.
        assert_eq!(Film::Idle.image(0), Film::Glance.image(0));
        assert_eq!(
            Film::Glance.image(marks::HOLD as usize),
            Film::Present.image(0)
        );
        // A blink changes her eyes and nothing else.
        let hold = Film::Glance.image(marks::HOLD as usize);
        for frame in marks::BLINK {
            let shut = Film::Glance.image(frame as usize);
            let changed = hold
                .pixels
                .iter()
                .zip(&shut.pixels)
                .filter(|(a, b)| a != b)
                .count();
            assert!((20..1500).contains(&changed), "{changed} pixels");
        }
        // The marks are frames the films have.
        assert_eq!(Film::Idle.frames() as f32, marks::BREATH + 1.0);
        assert_eq!(Film::Glance.frames() as f32, marks::BLINK[1] + 1.0);
        assert_eq!(Film::Present.frames() as f32, marks::NOD[1] + 1.0);
    }

    #[test]
    fn drag_reaches_both_profiles_and_the_back_on_both_cameras() {
        let mut turn = Turntable::default();
        for (position, body, face) in [(0.25, 52, 70), (0.5, 63, 89), (-0.25, 72, 106)] {
            turn.set(position, 1.0);
            let shot = turn.sample(1.1, false).unwrap();
            assert_eq!(shot.cell(Camera::Bench), Cell::new(Film::Body, body as f32));
            assert_eq!(shot.cell(Camera::Face), Cell::new(Film::Close, face as f32));
            assert!(turn.sample(3.0, false).is_none());
        }
        turn.set(0.5, 1.0);
        assert_eq!(turn.sample(1.1, true).unwrap().pace, 0.0);
        assert!(turn.sample(1.6, true).is_none());
    }

    #[test]
    fn gestures_stay_clear_of_the_camera_cut() {
        for pose in Pose::TRICKS.into_iter().chain(Pose::IDLES).chain([
            Pose::Point,
            Pose::Inspect,
            Pose::Ponder,
            Pose::Concern,
        ]) {
            for tick in 0..=100 {
                let shot = Shot::play(pose, tick as f64, 100.0);
                let bench = shot.cell(Camera::Bench);
                assert_eq!(bench.film, Film::Body);
                assert!(!(108..=125).contains(&bench.frame));
                assert_eq!(shot.cell(Camera::Face).film, Film::Close);
            }
        }
        // How she stands is the first frame of the breath, on the bench.
        assert_eq!(
            Shot::still().cell(Camera::Bench),
            Cell::new(Film::Idle, 0.0)
        );
        assert_eq!(
            Shot::still().cell(Camera::Face),
            Cell::new(Film::Close, 216.0)
        );
        // The films of her beside the editor are the bench camera's alone.
        let looking = Shot::play(Pose::Read, 0.5, 1.0).beside(Cell::new(Film::Glance, 90.0), 0.1);
        assert_eq!(looking.cell(Camera::Bench).film, Film::Glance);
        assert_eq!(looking.cell(Camera::Face).film, Film::Close);
        // On film, reading only scrubs through her standing there. Drawn, every
        // pose but standing shows.
        assert!(Shot::film_stirs(Pose::Left));
        assert!(!Shot::film_stirs(Pose::Read));
        assert!(Shot::stirs_the_bench(Pose::Left));
        assert_eq!(Shot::stirs_the_bench(Pose::Read), DRAWN);
        assert!(!Shot::stirs_the_bench(Pose::Rest));
    }

    /// Plays the gaze at thirty pictures a second and gives back every frame shown.
    fn play(gaze: &mut Gaze, from: f64, seconds: f64, want: Want, urgent: bool) -> Vec<Cell> {
        let mut shown = Vec::new();
        let mut now = from;
        while now < from + seconds {
            now += 1.0 / 30.0;
            gaze.advance(now, want, urgent);
            shown.push(gaze.cell(now));
        }
        shown
    }

    #[test]
    fn she_looks_shows_and_comes_back_without_a_jump() {
        let mut gaze = Gaze::default();
        // Breathing, facing front: forward and backward through the idle film.
        let breath = play(&mut gaze, 0.0, 6.0, Want::Front, false);
        assert!(breath.iter().all(|cell| cell.film == Film::Idle));
        assert!(breath.iter().any(|cell| cell.frame == 28));
        assert!(breath
            .windows(2)
            .all(|pair| !is_cut(pair[0], pair[1]) && pair[0].frame.abs_diff(pair[1].frame) <= 1));

        // She looks at the editor: the turn in under a second, then the hold.
        let look = play(&mut gaze, 6.0, 4.0, Want::Look, false);
        assert_eq!(look[0].film, Film::Glance);
        assert!(look[26].frame >= 30, "turned in 0.9 s: {:?}", look[26]);
        assert!(look.iter().all(|cell| cell.film == Film::Glance));
        assert!(look.windows(2).all(|pair| !is_cut(pair[0], pair[1])));
        assert_eq!(gaze.look, marks::HOLD);

        // On the hold she blinks now and then, and otherwise is still.
        let hold = play(&mut gaze, 10.0, 14.0, Want::Look, false);
        let shut = hold.iter().filter(|cell| cell.frame > 90).count();
        assert!((6..=32).contains(&shut), "{shut} frames with her eyes shut");
        assert!(hold.iter().all(|cell| (90..=92).contains(&cell.frame)));

        // Her hand comes up, loops, and a nod is given when asked for.
        let raise = play(&mut gaze, 24.0, 3.0, Want::Present, false);
        assert_eq!(raise[0], Cell::new(Film::Present, 0.0));
        assert!(raise.iter().all(|cell| cell.film == Film::Present));
        assert!(gaze.presenting());
        assert!(gaze.nod());
        let nod = play(&mut gaze, 27.0, 1.5, Want::Present, false);
        assert_eq!(nod[0].frame, 124);
        assert!(nod.iter().any(|cell| cell.frame == 156));
        assert!((64..=123).contains(&nod.last().unwrap().frame));
        let looped = play(&mut gaze, 28.5, 6.0, Want::Present, false);
        assert!(looped.iter().all(|cell| (64..=123).contains(&cell.frame)));
        assert!(looped.iter().any(|cell| cell.frame == 123));

        // Back to the student: arm down, head round, and breathing again.
        let back = play(&mut gaze, 34.5, 3.0, Want::Front, false);
        assert!(gaze.at_front());
        assert_eq!(*back.last().unwrap(), gaze.cell(37.5));
        assert_eq!(back.last().unwrap().film, Film::Idle);
        let arrived = back.iter().position(|cell| cell.film == Film::Idle).unwrap();
        assert!(arrived as f64 / 30.0 < 2.4, "{arrived} pictures");
    }

    #[test]
    fn a_reaction_does_not_wait_long_for_her_to_face_the_student() {
        // From the worst place: her hand up, in the middle of the loop.
        let mut gaze = Gaze::default();
        play(&mut gaze, 0.0, 8.0, Want::Present, false);
        assert!(gaze.presenting());
        let round = play(&mut gaze, 8.0, 2.0, Want::Front, true);
        let pictures = round.iter().position(|cell| cell.film == Film::Idle).unwrap();
        assert!(pictures as f64 / 30.0 < 1.0, "{pictures} pictures");
        // From looking, it is under half a second.
        play(&mut gaze, 10.0, 5.0, Want::Look, false);
        let round = play(&mut gaze, 15.0, 2.0, Want::Front, true);
        let pictures = round.iter().position(|cell| cell.film == Film::Idle).unwrap();
        assert!(pictures as f64 / 30.0 < 0.5, "{pictures} pictures");
        // A nod is not given with her arm down.
        assert!(!gaze.nod());
    }

    #[test]
    fn only_a_change_of_place_is_a_cut() {
        let frame = |film, frame: u16| Cell { film, frame };
        assert!(!is_cut(frame(Film::Glance, 90), frame(Film::Glance, 92)));
        assert!(!is_cut(frame(Film::Body, 40), frame(Film::Body, 44)));
        assert!(!is_cut(frame(Film::Present, 60), frame(Film::Present, 52)));
        assert!(is_cut(frame(Film::Present, 123), frame(Film::Present, 64)));
        assert!(is_cut(frame(Film::Present, 120), frame(Film::Present, 124)));
        assert!(is_cut(frame(Film::Glance, 90), frame(Film::Glance, 30)));
        assert!(is_cut(frame(Film::Idle, 0), frame(Film::Glance, 0)));
    }
}
