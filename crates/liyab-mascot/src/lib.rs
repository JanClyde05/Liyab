//! Lia and her window onto the city. One character in a row is one pixel.
//! Each layer moves on its own: her hands can wave while her eyes blink and her
//! mouth follows the audio. Only integer coordinates reach the texture.
//!
//! She is drawn at the pixel size of Kisla and Rami, her sisters in Kislap and RAMS:
//! twenty-six rows tall and twelve wide, with eyes of two pixels by two. Her room is
//! drawn finer than she is, so each pixel of hers is handed to the window as four.

pub mod atelier;

pub const WIDTH: usize = 40;
pub const HEIGHT: usize = 64;
pub const ROOM: [usize; 2] = [156, 80];
/// How many pixels of the picture one pixel of hers is across.
pub const GRAIN: usize = 2;
/// The picture she is drawn on, before each pixel of it is made into four.
const SMALL: [usize; 2] = [WIDTH / GRAIN, HEIGHT / GRAIN];
/// Where the fourteen columns of her drawing begin on it: her twelve, and one of air
/// on either side.
const LEFT: i32 = 3;
/// The row her hair begins on while she stands still. Her feet are on row 28, and the
/// three rows above her head are for a jump.
const TOP: i32 = 3;

/// The steady expression, when a reaction is not playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mood {
    Calm,
    Glad,
    Worried,
    Thinking,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    Rest,
    Wave,
    Wink,
    Read,
    Sip,
    Sleep,
    Tinker,
    Type,
    Point,
    Inspect,
    Ponder,
    Send,
    Fly,
    Rocket,
    Cheer,
    Heart,
    Jump,
    Concern,
    Star,
    Listen,
    Left,
    Right,
    /// Her eyes on the editor beside her, hands down: she watches what is done there.
    Watch,
    /// Both hands waving: goodbye.
    Bye,
    /// She comes up from under the edge and looks about: back from the taskbar.
    Peek,
    /// A bow, hands together in front of her.
    Bow,
    /// Both arms straight up and a yawn.
    Stretch,
    /// Her hands held wide apart: larger, all of it.
    Wide,
    /// Her hands brought together in front of her: smaller.
    Pinch,
    /// A glass held to her eye.
    Magnify,
    /// A disk held to her chest: kept.
    Keep,
    /// A pad she writes on.
    Note,
    /// A spanner held up, one hand on her hip.
    Wrench,
    /// A plug held out to the side.
    Plug,
    /// Stars in her eyes and lightning beside her: it is going to the chip.
    Zap,
    /// A thumb up and a wink, and a tick beside her.
    Thumb,
    /// She points down at a bug crawling by her feet.
    Bug,
    /// She walks on the spot: a step taken.
    Walk,
    /// A start, off the ground, hands out: something went wrong.
    Startle,
    /// Head down, hands together, a drop of sweat: sorry.
    Sorry,
    /// Her hand at her chin and a question mark beside her.
    Ask,
    /// A finger up and a lamp lit beside her.
    Idea,
    /// Headphones on: she listens to the board.
    Headset,
    /// A cup held up, off the ground.
    Trophy,
    /// She claps.
    Clap,
    /// Her eyes go from side to side: no.
    Nope,
    /// A nod: yes.
    Yes,
    /// A chip held up to be looked at.
    Chip,
    /// A sheet of paper she holds and reads.
    Paper,
    /// A crate carried in both hands.
    Crate,
    /// A finger to her lips.
    Hush,
    /// She sings, and notes go up.
    Sing,
    /// A finger up and the bars of a radio signal filling.
    Signal,
    /// She dances from side to side with both hands up.
    Dance,
    /// Palms up at her sides: who knows.
    Shrug,
    /// Hands on her hips and a foot tapping.
    Tap,
    /// She looks one way and then the other.
    Look,
    /// Her hand at her chin, her eyes aside, and a thought rising beside her: she is
    /// working out what to answer.
    Think,
    /// She talks with her hands: one raised, then the other held out.
    Explain,
    /// A finger up, and bits beside her that change: ones and noughts.
    Count,
    /// A watch held up, its hand going round.
    Clock,
    /// A finger up and a mark of warning beside her: take care with this.
    Warn,
}

impl Pose {
    /// Every pose, in the order they are listed above.
    pub const ALL: [Self; 62] = [
        Self::Rest,
        Self::Wave,
        Self::Wink,
        Self::Read,
        Self::Sip,
        Self::Sleep,
        Self::Tinker,
        Self::Type,
        Self::Point,
        Self::Inspect,
        Self::Ponder,
        Self::Send,
        Self::Fly,
        Self::Rocket,
        Self::Cheer,
        Self::Heart,
        Self::Jump,
        Self::Concern,
        Self::Star,
        Self::Listen,
        Self::Left,
        Self::Right,
        Self::Watch,
        Self::Bye,
        Self::Peek,
        Self::Bow,
        Self::Stretch,
        Self::Wide,
        Self::Pinch,
        Self::Magnify,
        Self::Keep,
        Self::Note,
        Self::Wrench,
        Self::Plug,
        Self::Zap,
        Self::Thumb,
        Self::Bug,
        Self::Walk,
        Self::Startle,
        Self::Sorry,
        Self::Ask,
        Self::Idea,
        Self::Headset,
        Self::Trophy,
        Self::Clap,
        Self::Nope,
        Self::Yes,
        Self::Chip,
        Self::Paper,
        Self::Crate,
        Self::Hush,
        Self::Sing,
        Self::Signal,
        Self::Dance,
        Self::Shrug,
        Self::Tap,
        Self::Look,
        Self::Think,
        Self::Explain,
        Self::Count,
        Self::Clock,
        Self::Warn,
    ];
    pub const IDLES: [Self; 13] = [
        Self::Read,
        Self::Sip,
        Self::Sleep,
        Self::Tinker,
        Self::Type,
        Self::Wink,
        Self::Listen,
        Self::Wave,
        Self::Left,
        Self::Right,
        Self::Look,
        Self::Tap,
        Self::Stretch,
    ];
    pub const TRICKS: [Self; 14] = [
        Self::Wave,
        Self::Heart,
        Self::Wink,
        Self::Star,
        Self::Fly,
        Self::Jump,
        Self::Cheer,
        Self::Rocket,
        Self::Send,
        Self::Dance,
        Self::Bow,
        Self::Sing,
        Self::Clap,
        Self::Thumb,
    ];

    /// Whether its eight beats are one movement from start to end, which is played
    /// through once. The others are a movement that repeats.
    pub fn plays_once(self) -> bool {
        matches!(self, Self::Peek | Self::Bow | Self::Startle | Self::Stretch)
    }
}

/// Where an arm is. It is drawn for the left of the picture and mirrored for the right.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arm {
    Down,
    Hold,
    HoldHigh,
    Wave,
    Raised,
    Reach,
    Chin,
    Hip,
    High,
    Shrug,
    Thumb,
    Lips,
}

/// Her arm on the left of the picture and her arm on the right of it, at a beat of the
/// pose. Nearly every pose holds its arms where they are; she moves them as she explains.
fn arms(pose: Pose, beat: usize) -> (Arm, Arm) {
    use Arm as A;
    use Pose::*;
    match pose {
        // One hand up to make the point, then the other held out with it.
        Explain if beat < 4 => (A::Down, A::Raised),
        Explain => (A::Reach, A::Down),
        Think => (A::Chin, A::Down),
        Count | Warn => (A::Down, A::Raised),
        Clock => (A::Hip, A::Raised),
        Ponder | Concern | Ask => (A::Chin, A::Down),
        Heart | Read | Tinker | Type | Keep | Note | Paper | Crate | Bow | Pinch | Clap | Sorry => {
            (A::Hold, A::Hold)
        }
        Sip => (A::HoldHigh, A::HoldHigh),
        Jump | Cheer | Star | Fly | Bye | Zap | Dance => (A::Wave, A::Wave),
        Wave | Rocket | Wink | Send | Sing => (A::Down, A::Wave),
        Point | Left | Inspect => (A::Reach, A::Down),
        Right | Listen | Plug => (A::Down, A::Reach),
        Bug => (A::Reach, A::Hip),
        Wide => (A::Reach, A::Reach),
        Stretch => (A::High, A::High),
        Magnify => (A::Down, A::Chin),
        Idea | Signal => (A::Down, A::Raised),
        Wrench | Chip | Trophy => (A::Hip, A::Raised),
        Thumb => (A::Hip, A::Thumb),
        Startle | Shrug => (A::Shrug, A::Shrug),
        Headset | Tap => (A::Hip, A::Hip),
        Hush => (A::Down, A::Lips),
        _ => (A::Down, A::Down),
    }
}

fn color(ch: u8) -> [u8; 4] {
    let code: u32 = match ch {
        b',' => 0xF1AC8B,
        b'p' => 0x282A36,
        b'-' => 0x393C4B,
        b'+' => 0x51576B,
        b'_' => 0x13151F,
        b'k' => 0x171324,
        b'K' => 0x291C34,
        b'h' => 0x352642,
        b'H' => 0x4A344F,
        b'r' => 0x684157,
        b'd' => 0x8D5057,
        b'z' => 0xBA5350,
        b'Z' => 0xE2694F,
        b'R' => 0x982D36,
        b'o' => 0xE54D25,
        b'O' => 0xFF792E,
        b'm' => 0xFFAD48,
        b'y' => 0xFFE88E,
        b'S' => 0xFBD0B2,
        b's' => 0xEF997C,
        b'n' => 0xC86053,
        b'b' => 0xFF9587,
        b'B' => 0xED6B72,
        b'f' => 0xFFF1DA,
        b'E' => 0x34192B,
        b'u' => 0x773239,
        b'A' => 0xC05038,
        b'a' => 0xFF943C,
        b'w' => 0xFFFCED,
        b'T' => 0xA03149,
        b't' => 0xFF7080,
        b'c' => 0xDAD4D5,
        b'g' => 0x998499,
        b'j' => 0x1E253B,
        b'v' => 0x314365,
        b'V' => 0x456489,
        b'C' => 0x75A8BB,
        b'q' => 0x184650,
        b'Q' => 0x32A9A3,
        b'i' => 0x85FFE0,
        b'I' => 0x32737A,
        b'X' => 0xFFA6B2,
        b'L' => 0xFFCA63,
        b'0' => 0x10101F,
        b'1' => 0x191828,
        b'2' => 0x211E33,
        b'3' => 0x302A44,
        b'4' => 0x3D344F,
        b'5' => 0x574463,
        b'6' => 0x71556E,
        b'7' => 0x825B70,
        b'8' => 0xAF6368,
        b'9' => 0xC88171,
        b'l' => 0xEAA06E,
        b'D' => 0x3B4162,
        b'G' => 0x495279,
        b'W' => 0x7177A0,
        b'F' => 0x574A6A,
        b'e' => 0x2B304C,
        b'J' => 0xA45140,
        b'U' => 0xEE9665,
        b'P' => 0x794044,
        b'Y' => 0xDD684A,
        b'x' => 0x604055,
        b'M' => 0xC26E5B,
        b'N' => 0x9E5050,
        b'!' => 0x51283A,
        b'@' => 0x8D3A36,
        b'#' => 0xB35737,
        b'$' => 0xD37345,
        b'%' => 0xF29F5D,
        b'^' => 0xC45460,
        b'&' => 0xFF8FA3,
        b'*' => 0xF6F4F7,
        b'(' => 0xCAC6D4,
        b')' => 0xA4A0B4,
        b':' => 0x221C29,
        b';' => 0xFF6653,
        b'?' => 0xE74C29,
        b'=' => 0xB0362C,
        b'~' => 0xFFB048,
        b'.' => return [0; 4],
        _ => panic!("Missing colour {}", char::from(ch)),
    };
    [(code >> 16) as u8, (code >> 8) as u8, code as u8, 255]
}

struct Canvas {
    data: Vec<[u8; 4]>,
    width: usize,
}
impl Canvas {
    fn stamp(&mut self, x: i32, y: i32, art: &[&str], flip: bool) {
        for (dy, row) in art.iter().enumerate() {
            for (pos, ch) in row.bytes().enumerate() {
                if ch == b'.' {
                    continue;
                }
                let dx = if flip { row.len() - 1 - pos } else { pos };
                let col = x + dx as i32;
                let line = y + dy as i32;
                if col >= 0 && line >= 0 && (col as usize) < self.width {
                    if let Some(p) = self.data.get_mut(line as usize * self.width + col as usize) {
                        *p = color(ch);
                    }
                }
            }
        }
    }
}

pub fn room() -> Vec<[u8; 4]> {
    let mut bg = Canvas {
        data: vec![[0; 4]; ROOM[0] * ROOM[1]],
        width: ROOM[0],
    };
    bg.stamp(0, 0, LAB, false);
    bg.data
}

pub fn crab() -> Vec<[u8; 4]> {
    let mut pin = Canvas {
        data: vec![[0; 4]; 14 * 8],
        width: 14,
    };
    pin.stamp(0, 0, PET, false);
    pin.data
}

/// Eight small keyframes, plus speech and blink tracks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sprite {
    pub pose: Pose,
    pub beat: u8,
    pub talk: bool,
    pub blink: bool,
}

impl Sprite {
    /// The picture the window is handed: each pixel of hers as four.
    pub fn pixels(self) -> Vec<[u8; 4]> {
        let small = self.drawn();
        let mut picture = vec![[0; 4]; WIDTH * HEIGHT];
        for (index, pixel) in small.iter().enumerate() {
            let (x, y) = (index % SMALL[0], index / SMALL[0]);
            for down in 0..GRAIN {
                for across in 0..GRAIN {
                    picture[(y * GRAIN + down) * WIDTH + x * GRAIN + across] = *pixel;
                }
            }
        }
        picture
    }

    /// Her picture at her own pixel size, twenty columns by thirty-two rows.
    fn drawn(self) -> Vec<[u8; 4]> {
        use Pose::*;
        let mut canvas = Canvas {
            data: vec![[0; 4]; SMALL[0] * SMALL[1]],
            width: SMALL[0],
        };
        let t = usize::from(self.beat % 8);
        let p = self.pose;
        // How far she is off the ground. Under it, she is coming up from below the edge.
        let lift: i32 = match p {
            Jump | Cheer => [0, 1, 2, 3, 3, 2, 1, 0][t],
            Fly | Rocket => [1, 1, 2, 2, 2, 2, 1, 1][t],
            Trophy => [0, 1, 2, 2, 2, 2, 1, 0][t],
            Startle => [2, 3, 2, 1, 0, 0, 0, 0][t],
            Zap => [0, 0, 1, 1, 1, 1, 0, 0][t],
            Peek => [-7, -5, -3, -1, 0, 0, 0, 0][t],
            _ => 0,
        };
        // How far her head and shoulders are bent down: a bow, a nod.
        let dip: i32 = match p {
            Bow => [0, 1, 2, 2, 2, 2, 1, 0][t],
            Yes => [0, 1, 0, 1, 0, 0, 0, 0][t],
            Sorry => 1,
            _ => 0,
        };
        // A step to one side and back, for a dance. Her feet stay where they are.
        let step: i32 = if p == Dance {
            [0, 1, 1, 0, 0, -1, -1, 0][t]
        } else {
            0
        };
        // Feet stay planted while she breathes: her head, her shoulders, her arms and
        // what she holds go down a pixel, and her skirt and legs stay where they are.
        let base = TOP - lift;
        let still = lift == 0 && !matches!(p, Bow | Yes | Sorry | Dance | Walk);
        let breath = i32::from(t < 3 && still);
        let top = base + breath + dip;
        let left = LEFT + step;
        let gaze = match p {
            Left | Inspect | Point | Watch | Bug => -1,
            Right | Sip | Send | Plug | Chip | Signal | Ask | Clock | Count => 1,
            // Thinking, her eyes go aside and stay there, and come back with the answer.
            Think => [0, 1, 1, 1, 1, 1, 1, 1][t],
            Peek => [0, 0, 0, -1, -1, 1, 1, 0][t],
            Look => [-1, -1, -1, 0, 1, 1, 1, 0][t],
            Nope => [-1, 1, -1, 1, -1, 1, 0, 0][t],
            Tap => [0, 0, 1, 1, 1, 1, 0, 0][t],
            _ => 0,
        };
        let sway: i32 = [0, 1, 1, 0, 0, -1, -1, 0][t];
        canvas.stamp(left, top + 11, TORSO, false);
        canvas.stamp(LEFT, base + 18, LEGS, false);
        // A foot off the ground: her leg is a row shorter and her shoe a row higher.
        match p {
            Walk if t % 4 < 2 => canvas.stamp(LEFT + 5, base + 21, STEP, false),
            Walk => canvas.stamp(LEFT + 8, base + 21, STEP, true),
            Tap if t % 4 < 2 => canvas.stamp(LEFT + 8, base + 24, TOE, false),
            _ => {}
        }
        canvas.stamp(left, top, HEAD, false);
        let shut = matches!(p, Sleep | Stretch) || (p == Bow && dip > 0);
        for (right, col) in [(false, 4), (true, 8)] {
            let caret = left + if right { 8 } else { 3 };
            if self.blink || shut {
                canvas.stamp(left + col + gaze, top + 6, SHUT, false);
            } else if matches!(
                p,
                Jump | Cheer | Heart | Bye | Keep | Trophy | Clap | Yes | Crate | Sing | Dance
            ) || (right && matches!(p, Wink | Thumb))
            {
                // Glad, she shuts her eyes into a caret, as Kisla and Rami do. A caret
                // is three pixels wide and reaches a pixel outward of the open eye.
                canvas.stamp(caret, top + 6, GLAD, false);
            } else if matches!(p, Star | Zap) {
                canvas.stamp(left + col + gaze, top + 6, STAR, false);
            } else if p == Sorry {
                canvas.stamp(caret, top + 6, WINCE, false);
            } else {
                canvas.stamp(left + col + gaze, top + 6, EYE, false);
            }
        }
        // Her mouth is one row. Open, it is dark: she shows no tongue. Worried, its
        // corners are all that is drawn and her cheeks lose their colour, as Kisla's do.
        // Only a yawn, a start and a song open it two rows.
        let (mouth_col, mouth): (i32, &[&str]) = if matches!(p, Stretch | Startle | Sing) {
            (6, &["TT", "TT"])
        } else if self.talk
            || matches!(p, Jump | Star | Cheer | Bye | Wide | Zap | Idea | Trophy | Dance)
        {
            (6, &["TT"])
        } else if matches!(p, Concern | Ponder | Sorry | Nope) {
            canvas.stamp(left + 3, top + 8, &["S......S"], false);
            (5, &["^..^"])
        } else if matches!(
            p,
            Sleep | Sip | Listen | Magnify | Note | Bug | Ask | Headset | Paper | Tap | Shrug
                | Hush | Look | Think | Warn
        ) {
            (7, &["T"])
        } else {
            (6, &["^^"])
        };
        canvas.stamp(left + mouth_col, top + 8, mouth, false);
        let (on_left, on_right) = arms(p, t);
        for (right, arm) in [(false, on_left), (true, on_right)] {
            // An arm is drawn for the left of the picture and mirrored for the right,
            // about the middle of her fourteen columns.
            let side = |col: i32, wide: i32| left + if right { 13 - (col + wide - 1) } else { col };
            match arm {
                Arm::Chin => canvas.stamp(side(3, 2), top + 10, CHIN, right),
                Arm::Hold => canvas.stamp(side(3, 1), top + 12, HOLD, right),
                // A mug is held by its middle, so her hands are a row higher.
                Arm::HoldHigh => canvas.stamp(side(3, 1), top + 12, &HOLD[1..], right),
                Arm::Wave | Arm::Raised => {
                    // Only the hand swings: moving the sleeve would take it off her shoulder.
                    // It goes from above her wrist, to out and up, to out: never off her arm.
                    canvas.stamp(side(1, 3), top + 10, UP, right);
                    let (col, row) = match (arm, sway) {
                        (Arm::Wave, 1) => (0, 10),
                        (Arm::Wave, -1) => (1, 9),
                        _ => (0, 9),
                    };
                    canvas.stamp(side(col, 1), top + row, &["S"], false);
                }
                Arm::Reach => {
                    canvas.stamp(side(-1, 5), top + 12, REACH, right);
                    // Held wide, her hands go out a pixel further and come back.
                    if p == Wide && sway == 1 {
                        canvas.stamp(side(-2, 1), top + 13, &["S"], false);
                    }
                }
                Arm::Hip => canvas.stamp(side(2, 2), top + 12, HIP, right),
                Arm::High => canvas.stamp(side(0, 4), top + 8, HIGH, right),
                Arm::Shrug => canvas.stamp(side(1, 3), top + 12, SHRUG, right),
                Arm::Thumb => canvas.stamp(side(0, 4), top + 11, THUMB, right),
                Arm::Lips => canvas.stamp(side(3, 4), top + 7, LIPS, right),
                Arm::Down => canvas.stamp(side(3, 1), top + 12, DOWN, right),
            }
        }
        // What she holds, and what is in the air beside her. Beside her there are
        // three columns on either side, and three rows above her hair.
        let beside = (LEFT + 14) as i32;
        match p {
            Read => canvas.stamp(left + 3, top + 13, BOOK, false),
            Sleep => canvas.stamp(16, base - 2 + sway, DOZE, false),
            Heart => canvas.stamp(left + 3, top + 12, HEART, false),
            Sip => canvas.stamp(left + 3, top + 13, MUG, false),
            Type => canvas.stamp(left + 3, top + 13, LAPTOP, false),
            Tinker => {
                canvas.stamp(left + 3, top + 13, BOARD, false);
                // The light on her board blinks, half the beats on and half off.
                if t >= 4 {
                    canvas.stamp(left + 8, top + 13, &["m"], false);
                }
            }
            Inspect => canvas.stamp(0, top + 9, GLASS, false),
            Send => canvas.stamp(15, base + 8 - t as i32, PLANE, false),
            Rocket => canvas.stamp(16, base + 3 - sway, SHIP, false),
            Star | Cheer | Jump => {
                canvas.stamp(1, 5 + sway, SPARK, false);
                canvas.stamp(17, 4 - sway, SPARK, false);
                canvas.stamp(15, 17 + sway, SPARK, false);
            }
            Keep => canvas.stamp(left + 3, top + 13, DISK, false),
            Note => {
                canvas.stamp(left + 3, top + 13, PAD, false);
                // Her pencil goes along the line and back to its start.
                canvas.stamp(left + 5 + (t as i32 / 2) % 4, top + 14, &["y"], false);
            }
            Paper => canvas.stamp(left + 3, top + 12, SHEET, false),
            Crate => canvas.stamp(left + 3, top + 12, BOX, false),
            Trophy => {
                canvas.stamp(left + 12, top + 5, CUP, false);
                canvas.stamp(1, 6 + sway, SPARK, false);
                canvas.stamp(0, 15 - sway, SPARK, false);
            }
            Bow | Sorry => {
                canvas.stamp(left + 5, top + 15, &["SSSS"], false);
                if p == Sorry {
                    // A drop runs down beside her temple.
                    canvas.stamp(left + 13, top + 3 + t as i32 / 2, &["C"], false);
                }
            }
            Clap => {
                if t % 2 == 0 {
                    canvas.stamp(left + 4, top + 15, &["SS..SS"], false);
                } else {
                    canvas.stamp(left + 4, top + 15, &["..SS.."], false);
                    canvas.stamp(left + 5, top + 13, &["y..y"], false);
                }
            }
            Pinch => {
                let hands: &[&str] = match t {
                    0 | 7 => &["S....S"],
                    1 | 6 => &[".S..S."],
                    _ => &["..SS.."],
                };
                canvas.stamp(left + 4, top + 15, hands, false);
            }
            Magnify => canvas.stamp(left + 7, top + 5, LENS, false),
            Wrench => {
                // It turns a little, as a nut is tightened.
                let turned = t % 4 >= 2;
                canvas.stamp(left + 12, top + 5, if turned { SPANNER_TURNED } else { SPANNER }, false);
            }
            Chip => {
                canvas.stamp(left + 12, top + 6, PART, false);
                if t % 4 == 0 {
                    canvas.stamp(left + 12, top + 5, &["y"], false);
                }
            }
            Plug => {
                canvas.stamp(left + 14, top + 12, PLUG, false);
                if t % 2 == 1 {
                    canvas.stamp(beside + 2, top + 10, &["y", "."], false);
                    canvas.stamp(beside + 1, top + 9, &["y"], false);
                }
            }
            Zap => {
                if t % 2 == 0 {
                    canvas.stamp(beside, base + 2, BOLT, false);
                } else {
                    canvas.stamp(0, base + 7, BOLT, true);
                }
            }
            Thumb => {
                if t >= 2 {
                    canvas.stamp(beside - 1, base + 1, TICK, false);
                }
            }
            Bug => {
                // It crawls along the floor by her feet, and back.
                let along = [0, 0, 1, 1, 2, 2, 1, 1][t];
                canvas.stamp(along, base + 24, LADYBIRD, false);
            }
            Startle => {
                if t < 6 {
                    canvas.stamp(beside + 1, base + 2, BANG, false);
                }
            }
            Ask => canvas.stamp(beside, base + 1 + sway.abs(), QUERY, false),
            Idea => {
                canvas.stamp(beside, base + 1, BULB, false);
                if t % 2 == 0 {
                    canvas.stamp(beside - 1, base + 2, &["m"], false);
                    canvas.stamp(beside + 1, base - 1, &["m"], false);
                }
            }
            Headset => {
                canvas.stamp(left, top - 1, BAND, false);
                // What the board says comes in as bars that rise and fall.
                for (bar, height) in [[1, 2, 3, 2, 1, 2, 3, 1][t], [2, 3, 1, 3, 2, 1, 2, 3][t], [3, 1, 2, 1, 3, 3, 1, 2][t]]
                    .into_iter()
                    .enumerate()
                {
                    for up in 0..height {
                        canvas.stamp(beside + bar as i32, base + 7 - up, &["i"], false);
                    }
                }
            }
            Signal => {
                // The bars of a signal fill from the shortest to the tallest.
                let lit = [0, 1, 1, 2, 2, 3, 3, 3][t];
                for bar in 0..3i32 {
                    for up in 0..=bar {
                        let ink: &[&str] = if bar < lit { &["i"] } else { &["I"] };
                        canvas.stamp(beside + bar, base + 4 - up, ink, false);
                    }
                }
            }
            Nope => canvas.stamp(beside, base + 2, WRONG, false),
            Think => {
                // A thought rises beside her: a dot, a second, and then the thought.
                canvas.stamp(beside, base + 7, &["c"], false);
                if t >= 2 {
                    canvas.stamp(beside + 1, base + 5, &["c"], false);
                }
                if t >= 4 {
                    canvas.stamp(beside, base + 1, CLOUD, false);
                    // What is in it comes and goes while she thinks.
                    if t % 2 == 0 {
                        canvas.stamp(beside + 1, base + 2, &["m"], false);
                    }
                }
            }
            Count => {
                // A one and a nought, and they change places.
                let (upper, lower) = if t % 4 < 2 { (ONE, NOUGHT) } else { (NOUGHT, ONE) };
                canvas.stamp(beside, base, upper, false);
                canvas.stamp(beside, base + 6, lower, false);
            }
            Clock => {
                canvas.stamp(left + 12, top + 5, WATCH, false);
                // Its hand goes round: up, right, down, left.
                let (col, row) = [(1, 0), (2, 1), (1, 2), (0, 1)][(t / 2) % 4];
                canvas.stamp(left + 12 + col, top + 5 + row, &["o"], false);
            }
            Warn => {
                // The mark is there for six beats in eight: it is not an alarm.
                if t % 4 != 3 {
                    canvas.stamp(beside + 1, base + 1, CARE, false);
                }
            }
            Sing | Dance => {
                canvas.stamp(beside, base + 5 - (t as i32 % 4), TUNE, false);
                if p == Dance {
                    canvas.stamp(0, base + 8 - ((t as i32 + 2) % 4), TUNE, false);
                }
            }
            _ => {}
        }
        canvas.data
    }
}

// Her eyes: open with a light in them, shut, glad, and full of stars.
const EYE: &[&str] = &["w:", "::"];
const SHUT: &[&str] = &["..", "::"];
const GLAD: &[&str] = &[".:.", ":.:"];
const STAR: &[&str] = &["ym", "mm"];
// Shut tight, the way a face is pulled when something went wrong: a caret upside down.
const WINCE: &[&str] = &[":.:", ".:."];
// Her hair to her shoulders with the fringe down to her eyes, the crab of Rust on it
// with its two eyes, her face without its eyes and mouth, and the hair behind her
// neck in shade. The last two rows are the ends of her hair on her shoulders.
const HEAD: &[&str] = &[
    "....######....",
    "..#$$$####a#a.",
    "..$$#####aOOO.",
    ".#$#####O:O:O.",
    ".########OOOo.",
    ".###S##S#o#o#.",
    ".##SSSSSSSS##.",
    ".##SSSSSSSS##.",
    ".##&SSSSSS&##.",
    ".###SSSSSS###.",
    ".##!!SSSS!!##.",
    ".##........##.",
    "..@........@..",
];
// Charcoal sailor blouse without its sleeves: an ivory collar round an open neck,
// the ember bow, and a lighter hem.
const TORSO: &[&str] = &[
    ".....ffff.....",
    "....ppffpp....",
    "....pOmmOp....",
    "....ppoopp....",
    "....-pppp-....",
    "....-pppp-....",
    "....+----+....",
];
// Her pleated skirt with its ivory stripe, her legs, her socks and her shoes.
const LEGS: &[&str] = &[
    "....pppppp....",
    "...pp-pp-pp...",
    "...ffcffcff...",
    ".....SS.SS....",
    ".....SS.SS....",
    ".....ww.ww....",
    ".....ww.ww....",
    ".....pa.ap....",
];
// Her arm on the left of the picture: a sleeve, a cuff, and her hand.
const DOWN: &[&str] = &["-", "-", "(", "S", "S", "S"];
const HOLD: &[&str] = &["-", "-", "("];
const UP: &[&str] = &["S..", ".(.", "..-"];
const REACH: &[&str] = &["....-", "SSS(-"];
// Her hand at her chin: the sleeve stays on her shoulder and her forearm comes up
// in front of it from the cuff at her elbow.
const CHIN: &[&str] = &["SS", ".S", "-S", "-S", "(."];
// Her hand on her hip: the elbow out, the hand back on her waist.
const HIP: &[&str] = &[".-", "-.", "(.", ".S"];
// Her arm straight up, outside her hair: a stretch.
const HIGH: &[&str] = &["S...", "S...", ".S..", "..(.", "...-"];
// Her palm up at her side: a shrug, a start.
const SHRUG: &[&str] = &["S.-", ".(."];
// A fist held out with the thumb above it.
const THUMB: &[&str] = &["S...", "SS(-"];
// A finger to her lips: the forearm comes up across her collar, drawn in the shade of
// her skin so that it shows against her face.
const LIPS: &[&str] = &["...s", "...s", "..s.", ".(..", "-...", "-..."];
// A leg with its foot off the ground, and a shoe with its toe up.
const STEP: &[&str] = &["ww", "ww", "pa", ".."];
const TOE: &[&str] = &["wp", "a."];
// What she holds, with her hands where they hold it.
const BOOK: &[&str] = &[".ffqqff.", ".QQqqQQ.", "SSQqqQSS"];
const HEART: &[&str] = &[".Xt..tt.", ".tttttt.", "..tttt..", ".SSttSS."];
const MUG: &[&str] = &["..wwww..", "SSwOOwSS", "..wwww.."];
const LAPTOP: &[&str] = &["gCCCCCCg", "gVVOOVVg", "gVVVVVVg", "CCCCCCCC"];
const BOARD: &[&str] = &[".QQQQRQ.", ".QkkQQQ.", "SSQQQQSS"];
const GLASS: &[&str] = &["VCV", "CwC", "VCV", "..o"];
const PLANE: &[&str] = &["..ww", ".wwc", "wwc.", ".g.."];
const SHIP: &[&str] = &[".o.", "www", "wCw", "owo", ".m."];
const SPARK: &[&str] = &[".y.", "ywy", ".y."];
const DOZE: &[&str] = &["www", ".w.", "www"];
const DISK: &[&str] = &[".VVVVVV.", ".VwwwwV.", "SSVVVVSS"];
const PAD: &[&str] = &[".+wwww+.", ".+wccw+.", "SS+ww+SS"];
const SHEET: &[&str] = &[".wwwwww.", ".wccccw.", ".wccccw.", "SSwwwwSS"];
const BOX: &[&str] = &[".OOOOOO.", ".OmOOmO.", ".OOOOOO.", "SSOooOSS"];
// A cup with two handles, on its foot.
const CUP: &[&str] = &["ymy", "yym", ".m.", "mmm"];
// A glass round her eye, with its handle down to her hand.
const LENS: &[&str] = &[".CC.", "C..C", "C..C", ".CCo"];
const SPANNER: &[&str] = &["c.c", "ccc", ".g.", ".g."];
const SPANNER_TURNED: &[&str] = &["cc.", "ccc", ".g.", ".g."];
const PART: &[&str] = &["gQg", "QkQ", "gQg"];
const PLUG: &[&str] = &["ccg", "ccg"];
const BOLT: &[&str] = &["..y", ".y.", "yyy", ".y.", "y.."];
const TICK: &[&str] = &["...i", "i.i.", ".i.."];
const WRONG: &[&str] = &[";.;", ".;.", ";.;"];
const LADYBIRD: &[&str] = &[";;;", "k.k"];
const BANG: &[&str] = &[";", ";", ".", ";"];
const QUERY: &[&str] = &["mm.", "..m", ".m.", "...", ".m."];
const BULB: &[&str] = &[".y.", "yyy", "yyy", ".g."];
const TUNE: &[&str] = &[".ii", ".i.", "ii.", "ii."];
// A thought, a one and a nought, the face of a watch, and a mark that says take care.
const CLOUD: &[&str] = &[".ww", "www", "www", "ww."];
const ONE: &[&str] = &[".i.", "ii.", ".i.", ".i.", "iii"];
const NOUGHT: &[&str] = &["iii", "i.i", "i.i", "i.i", "iii"];
const WATCH: &[&str] = &["ccc", "cwc", "ccc"];
const CARE: &[&str] = &["m", "m", "m", ".", "m"];
// Headphones: a band over her hair and a cup at each ear.
const BAND: &[&str] = &[
    "....gggggg....",
    "...g......g...",
    ".g..........g.",
    ".g..........g.",
    "g............g",
    "g............g",
    "c............c",
    "c............c",
    "c............c",
];
const PET: &[&str] = &[
    "O.O........O.O",
    "mmO..O..O..Omm",
    ".oO.OmOOmO.Oo.",
    "..OO:OOOO:OO..",
    ".OmO:OOOO:OmO.",
    ".oOOOOooOOOOo.",
    "..o.oooooo.o..",
    ".o..o....o..o.",
];
const LAB: &[&str] = &[
    "2222222220022222222222222222222200411eeeeeeeeeeeeeeeeeeeeeeee40000eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee411eeeeeeeeeeeeeeeeeeeeeeeeeee4110022222222222222222222",
    "2222222222200002222222222222222200411eeeeeeeeeeeeeeeeeeee0000011ee000eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee411ee0000eeeeeeeeeeeeeeeeeeeee4110022222222222222222222",
    "2222222222222000000222222222222200411DDDDDDDDDDDDDDD00000DDDD411DDDDD0000DDDDDDDDDDDDDDDDDDDDDDDDDDD000000DDDD0000DDDDDDDDDDDDDDDDD4110022222222222222222200",
    "2211111111111ll1111000002222222200411DDDDDDDDDD00000DDD00DDDD411DDDDDD00D000DDDDDDDDDDDDDDDDDD000000D411DDDDDDDDDD000DDDDDDDDDDDDDD4110011111111111111000022",
    "2211111111118yy8111122000002222200411DDDDD00000DDDDDDDDllDDDD411DDDDDDllDDDD000000000000000000DDDD00D411DDDDDDDDDD00D000DDDDDDDDDDD4110011111111110000001122",
    "22111111111x8yy8111122ll222000000000000000DD00DDDDDDDD8yy8DDD411DDDDD8yy8DDDDDDDDDDD00DDDDDDDDDDDDllD411DDDDDDDDDDllDDDD0000DDDDDDD4110011111550001111001122",
    "2211111111177ll1111128yy8222222200411DDDDDDDllDDDDDDDD8yy8DDD411DDDDD8yy8DDDDDDDDDDDllDDDDDDDDDDD8yy8411DDDDDDDDD8yy8DDDDDDD00000004110011100007111111ll1122",
    "22111111111xxx11111128yy82222222ll411GGGGGG8yy8GGGGGGGGllGGGG411GGGGGGllGGGGGGGGGGG8yy8GGGGGGGGGG8yy8411GGGGGGGGG8yy8GGGGGGGGG00GGG0000000000555111118yy8122",
    "22111111111xxx11111122ll22222228yy811GGGGGG8yy8GGGGGGGGGGGGGG411GGGGGGGGGGGGGGGGGGG8yy8GGGGGGGGGGGllG411GGGGGGGGGGllGGGGGGGGGGllGGG411001xx00555144418yy8122",
    "221GGG11111xxx111111222222222228yy811GGGGGGGllGGGGGGGGGGGGGGG411GGGGGGGGGGGGGGGGGGGGllGGGGGGGGGGGGGGG411GGGGGGGGGGGGGGGGGGGGG8yy8GG41100177ll555177714ll1122",
    "2217771PPP1xxx111111222222222222ll22222222222222222222222222222222222222222222222222222222222222222222222222222222222222222228yy822211001x8yy855144414441122",
    "221GGG17771xxx1xxx112222222222220022222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222ll222211001x8yy855144414441122",
    "221GGG1PPP1xxx17771122222222222200411GGGGGGGGGGGGGGGGGGGGGGGG411GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG411GGGGGGGGGGGGGGGGGGGGGGGGGGG411001xxll555144414441122",
    "221GGG1PPP1xxx1xxx1122222222222200411FFFFFFFFFFFFFFFFFFFFFFFF411FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF411FFFFFFFFFFFFFFFFFFFFFFFFFFF411001xxx1555144414441122",
    "221GGG1PPP1xxx1xxx1122222222222200411FFFFFFFFFFFFFFFFFFFFFFFF411FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF411FFFFFFFFFFFFFFFFFFFFFFFFFFF411001xxx1555144414441122",
    "2216661666166616661122222222222200411FFFFFFFFFFFFFFFFFFFFFFFF411FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF411FFFFFFFFFFFFFFFFFFFFFFFFFFF4110016661666166616661122",
    "221GGG1PPP1xxx1xxx1122222222222200411FFFFFFFFFFFFFFFFFFFFFFFF411FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF411888FFFFFFFFFFFFFFFFFFFFFFFF411001xxx1555144414441122",
    "221GGG1PPP1xxx1xxx11222222222222004115555555555555555555555554115555555555555555555555555555555558888411888888885555555555555555555411001xxx1555144414441122",
    "555555555555555555555522222222220041155558888885555555555555541155555555555555555555555555555555555594119955555555555555555555555554115555555555555555555555",
    "5555555555555555555555222222222200411888888888888888555555555411555555555555555555555555555555555555541155555555mmmmmm55555555555554115555555555555555555555",
    "000000000000000000000022222222220041155599999955555555555555541155555555555555555555555555555555555554115555555mmLLLLmm5555555555884110000000000000000000000",
    "0000000000000000000000222222222200411555555555555555555555555411555588888855555555555555555555555555541155555mmLLyyyyLLmm55558888884110000000000000000000000",
    "2211111111111111111122222222222200411555555555555555555555555411888888888888888555555555555555555555541155555mLyyyyyyyyLm55555559994110011111111111111111122",
    "221111110555555555555555555555555555555550666666666666666666641166699999966666666666666666666666666664116666mLyyyyyyyyyyLm6666666664110011111111111111111122",
    "22111110000000000000000000000000000000000006666666666888888664116666666666666666666666666666666666666411666mmLyyyyyyyyyyLmm66666666411001111111111111xxx1122",
    "221111100DDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD006666668888888888884116666666666666666666666666666666666666411666mLyyyyyyyyyyyyLm666666664110011111111111117771122",
    "221111100DDoDmDQDDDDDDDDDDDDDDDDDDDDDDDDD006666666669999996664116666666666666666666666666666666666666411666mLyyyyyyyyyyyyLm6666666641100111111111PPP1xxx1122",
    "221111100DDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD006666666666666666664116666666666666666666666666666666666666411666mLyyyyyyyyyyyyLm66666666411001111111117771xxx1122",
    "221444100eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee006666666666666666664116666666666666666666666666666666666666411666mLyyyyyyy888888m66666666411001PPP11111PPP1xxx1122",
    "221777100eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee007777777777777777774117777777777757377777777777777777777777411777mmLyy388883888888888777741100177714441PPP1xxx1122",
    "221444100eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee0077777777777577777741177777777355553577777777777777777777774117777mLyy3yy993999m757777777411001PPP17771PPP1xxx1122",
    "221444100eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee00777737777555555777411777777553555535555777777777777777777741177777mLy3yyyy3y855555555555411001PPP14441PPP1xxx1122",
    "221444100eeeeeeeQQQQQeeeeQQQQQeeeQQQQQeee00777737744443555555411777555553554434355555777777777777775541157777m443434434355555555555411001PPP14441PPP1xxx1122",
    "221666100eeeeeeeQeeeQeeeeQeeeQeeeQeeeeeee0057773553333355555541155555544343333335555555577777755555554115577773333333333555555555554110016661666166616661122",
    "221444100eeeeeeeQeeeQeeeeQeeeQeeeQeeeeeee00554434333333555554411355555333333777355355555554444355555541155538833l333333355555555555411001PPP14441PPP1xxx1122",
    "221444100eeeeeeeQeeeQeeeeQeeeQeeeQeeeeeee005533333333335555534113555553777333333553555555533333553555411555355333333333355555444435YYY001QQQ14441PPP1xxx1122",
    "555555500eeeQQQQQeeeQQQQQQeeeQQQQQeeeeeee005537l73333335555534113555553333333333553555535537l7355355541155535533333333335555533333YwYYY5QwQQQ555555555555555",
    "555555500eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee00553333333l335555534113555553333333l3344343553553333355355541154434333l33333335555537773YwYYY5QwQQQ555555555555555",
    "0Q0I00000eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee005I3Q3333333355555341135555533l333333333333553553333344343541153333333333333335555533333YYYYY0QQQQQ000000000000000",
    "0QQQI0000eeeGGGGGGGGGGGeIIIIeeeeeeeeeeeee00IQQQl3I33333553553411355555333333333337773443433777333333441133333333333333335555533333YYYYY0QQQQQ000000000000000",
    "22III11Q0eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeQ00III33QQ37l7355355341134444333333333333333333333333333333334113333333777333333444433777355555055555111111111111122",
    "I21I1IQI0eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeIQI7I33IQ33333355355341133333333l3333333333333333333333333333411333333333300000000000000000g05000g050000001111111122",
    "QI1IQQI00eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeIQQI3IQ3333333443433411333l333333333333333333333337l7333333341133777333330II9II9II9II9II9Ig95I9Ig95IIIII01111111122",
    "2IIIIIQQ00000000000000000000000000000000QQIIIII33337l733333334113333333333333l3333333333333333337l73341133333333330IIIIIIIIIIIIIIIIgI5IIIgI5IIIII01111111122",
    "22qIqq10000000000000000000000000000000Q000qqIq33QQ3333333l33341133333333333333333333333l333333333333341133333333330qqqqqq1111111qqqgq5qqqgq5qqggggg111111122",
    "QIIq1111000000000000000000000000000000000055qIIQ5555555555555555555555555555555555555555555555555555555555555555550qqqqqq1111111qqqqqqqqqqqqqqggggg111111122",
    "llllllM1111111111111222004442222000000000Mllllll0000000000000000000000000000000000000000000000000000000000000000000qqqqqq1111111qqqqqqqqqqqqqqggggg111111122",
    "MMMMMMU1111111111111222004442222000000000UMMMMMM0000000000000000000000000000000000000000000000000000000000000000000qqqqqq1111111qqqqqqqqqqqqqqggggg666111122",
    "3MYMM81111111111111133300444333333333333338MMYM33333333333333333333333333333333333333333333333333333333333333333330qqqqqqqqqqqqqqqqqqqqqqqqqqqqqq00000611133",
    "3MMYN83333333333300444444444444400333333338NYMM33333333333333333333333333333333333333333333333333333333333333333330qq9qq9qq9qq9qq9qq9qq9qq9qqqqqq03333063333",
    "6NNNNN666666666660000000000000000066666666NNNNN6666333333333333333333333333333333333333333333333333333333333333333000000000000000000000000000000003333306333",
    "999999999999999999999999999999999999999999999999999933333333333333333333333333333333333333333333333333333335555555000000000000000000000000000000005555550655",
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx03333333333333333333333333333333333333333333333333333339999999999999999999999999999999999999999999999699",
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx6xx0333333333333333333333333333333333333333333333333333333xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx06x",
    "00000000000000000000000000000000000000000000000000000333333333333333333333333333333333333333333333333333333xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx6x",
    "444444444444444444444444444444444444444444444444400003333333333333333333333333333333333333333333333333333330004444444444444444444444444444444444444444444406",
    "333333355555553333333021111111111111111111111114400003333333333333333333333333333333333333333333333333333330004211111111111111111111222222222222222222222220",
    "333333333333333333333021111111111111111111111114400003333333333333333333333333333333333333333333333333333330004211111111111111111111223333333555555533333333",
    "333333333333333333333021111111111111111111111114400003333333333333333333333333333333333333333333333333333330004211111111111111111111223333333333333333333333",
    "000000000000000000000021111111111111111111111114400001111111111111111111111111111111111111111111111111111110004211111111111111111111223333333333333333333333",
    "333333355555553333333021111111111111111111111114400001111111111111111111111111111111111111111111111111111110004211111111111111111111220000000000000000000000",
    "333333333333333333333021111111111111111111111114400001111111111111111111111111111111111111111111111111111110004211111111111111111111223333333555555533333333",
    "333333333333333333333021111111111111111111111114400001111111111111111111111111111111111111111111111111111110004211111111111111111111223333333333333333333333",
    "000000000000000000000021111111111111111111111114400001111111111111111111111111111111111111111111111111111110004211111111111111111111223333333333333333333333",
    "333333355555553333333021111111111111111111111114400000000000000000000000000000000000000000000000000000000000004211111111111111111111220000000000000000000000",
    "333333333333333333333021111111111111111111111114400003333333333333333133333333333333333333333333333333133330004211111111111111111111223333333555555533333333",
    "333333333333333333333021111111111111111111111114400002222233332222222122223333222222222223333222222222122220004211111111111111111111223333333333333333333333",
    "000000000000000000000021111111111111111111111114400002222222222222221222222222222222222222222222222221222220004211111111111111111111223333333333333333333333",
    "222222222222222222222221111111111111111111111114400002222222222222221222222222222222222222222222222221222220000211111111111111111111220000000000000000000000",
    "000000000000000000000001111111111111111111111114400003333333333333133333333333333333333333333333333133333330000011111111111111111111000000000000000000000000",
    "000000000000000000000000000000000000000000000000000002222222222222122222222222222223333222222222222122333320000000000000000000000000000000000000000000000000",
    "222222222222222222222222222222221222222222222222222222222222222221222222222222222222222222222222221222222222222222222222222222222221222222222222222222222222",
    "222222222222222222222222222222221222222222222222222222222222222221222222222222222222222222222222221222222222222222222222222222222221222222222222222222222222",
    "000000000000000000000000000000001000000000000000000000000000000001000000000000000000000000000000001000000000000000000000000000000001000000000000000000000000",
    "331333333333333333333333333333333331333333333333333333333333333333331333333333333333333333333333333331333333333333333333333333333333331333333333333333333333",
    "221222222222222222222222222222333333222222222333322222222222222222221222333322222222222222222222222221222223333233332222222222222222221222222222222222222222",
    "212222222222222222222222222222222212222222222222222222222222222222212222222222222222222222222222222212222222222222222222222222222222212222222222222222222222",
    "212222222222222222222222222222222212222222222222222222222222222222212222222222222222222222222222222212222222222222222222222222222222212222222222222222222222",
    "010000000000000000000000000000000010000000000000000000000000000000010000000000000000000000000000000010000000000000000000000000000000010000000000000000000000",
    "333313333333333333333333333333333333313333333333333333333333333333333313333333333333333333333333333333313333333333333333333333333333333313333333333333333333",

];


#[cfg(test)]
mod tests {
    use super::*;
    use Pose::*;
    const ALL: [Pose; 62] = Pose::ALL;
    /// A pose on a beat on which she neither breathes in nor is off the ground.
    fn sprite(pose: Pose) -> Sprite {
        Sprite {
            pose,
            beat: 7,
            talk: false,
            blink: false,
        }
    }
    /// A pixel of her drawing: a column of her fourteen, and a row counted from the
    /// top of her hair while she stands still.
    fn at(small: &[[u8; 4]], col: i32, row: i32) -> [u8; 4] {
        small[(TOP + row) as usize * SMALL[0] + (LEFT + col) as usize]
    }
    fn rows_with_something(small: &[[u8; 4]]) -> Vec<usize> {
        (0..SMALL[1])
            .filter(|row| small[row * SMALL[0]..(row + 1) * SMALL[0]].iter().any(|p| p[3] == 255))
            .collect()
    }

    #[test]
    fn every_pose_has_its_colours_and_stays_in_the_picture() {
        // A letter without a colour stops the drawing, so drawing them all finds one.
        for pose in ALL {
            for beat in 0..8 {
                for talk in [false, true] {
                    for blink in [false, true] {
                        let pixels = Sprite {
                            pose,
                            beat,
                            talk,
                            blink,
                        }
                        .pixels();
                        assert_eq!(pixels.len(), WIDTH * HEIGHT);
                        assert!(pixels.iter().filter(|p| p[3] == 255).count() > 600);
                    }
                }
            }
        }
    }
    #[test]
    fn each_pixel_of_hers_is_four_of_the_picture() {
        for pose in ALL {
            let pixels = sprite(pose).pixels();
            for y in (0..HEIGHT).step_by(GRAIN) {
                for x in (0..WIDTH).step_by(GRAIN) {
                    let first = pixels[y * WIDTH + x];
                    assert_eq!(first, pixels[y * WIDTH + x + 1]);
                    assert_eq!(first, pixels[(y + 1) * WIDTH + x]);
                    assert_eq!(first, pixels[(y + 1) * WIDTH + x + 1]);
                }
            }
        }
    }
    #[test]
    fn she_is_as_tall_and_as_wide_as_rami() {
        // Rami is 26 rows tall and 12 wide in a frame of her sheet, and Kisla 27 and 12.
        let small = sprite(Rest).drawn();
        let rows = rows_with_something(&small);
        assert_eq!((rows[0], rows.len()), (TOP as usize, 26));
        let columns: Vec<usize> = (0..SMALL[0])
            .filter(|col| (0..SMALL[1]).any(|row| small[row * SMALL[0] + col][3] == 255))
            .collect();
        assert_eq!((columns[0], columns.len()), (LEFT as usize + 1, 12));
        assert_eq!((HEAD.len(), TORSO.len(), LEGS.len()), (13, 7, 8));
        assert!(HEAD.iter().chain(TORSO).chain(LEGS).all(|row| row.len() == 14));
    }
    #[test]
    fn her_feet_stay_planted_while_she_breathes() {
        let out = rows_with_something(&sprite(Rest).drawn());
        let breathing_in = Sprite {
            beat: 1,
            ..sprite(Rest)
        };
        let within = rows_with_something(&breathing_in.drawn());
        // Her hair is a pixel lower and her shoes are where they were.
        assert_eq!(within[0], out[0] + 1);
        assert_eq!(within.last(), out.last());
        assert_eq!(*out.last().unwrap(), (TOP + 25) as usize);
    }
    #[test]
    fn her_eyes_are_two_pixels_by_two_with_a_light_in_them() {
        let small = sprite(Rest).drawn();
        let (light, dark, skin) = (color(b'w'), color(b':'), color(b'S'));
        for col in [4, 8] {
            assert_eq!(at(&small, col, 6), light);
            assert_eq!(at(&small, col + 1, 6), dark);
            assert_eq!(at(&small, col, 7), dark);
            assert_eq!(at(&small, col + 1, 7), dark);
        }
        // Two pixels of her face are between them, and one on either side.
        for col in [3, 6, 7, 10] {
            assert_eq!(at(&small, col, 6), skin);
        }
    }
    #[test]
    fn the_fringe_reaches_her_eyes() {
        // The row above her eyes is her fringe, with two gaps where her face shows.
        let small = sprite(Rest).drawn();
        let skin = color(b'S');
        let showing: Vec<i32> = (1..13).filter(|col| at(&small, *col, 5) == skin).collect();
        assert_eq!(showing, [4, 7]);
        assert!((1..13).all(|col| at(&small, col, 5)[3] == 255));
    }
    #[test]
    fn glad_she_shuts_her_eyes_as_her_sisters_do_and_shows_no_tongue() {
        // Kisla and Rami: a caret of three pixels for each eye, and a dark mouth.
        let small = sprite(Cheer).drawn();
        let (dark, skin, mouth) = (color(b':'), color(b'S'), color(b'T'));
        for left in [3, 8] {
            assert_eq!(at(&small, left + 1, 6), dark);
            assert_eq!(at(&small, left, 7), dark);
            assert_eq!(at(&small, left + 2, 7), dark);
            assert_eq!(at(&small, left + 1, 7), skin);
        }
        assert_eq!((at(&small, 6, 8), at(&small, 7, 8)), (mouth, mouth));
        // The pink of a tongue is in the heart she holds and nowhere in her face.
        for pose in [Cheer, Jump, Star] {
            assert!(!sprite(pose).pixels().contains(&color(b't')));
        }
        let talking = Sprite {
            talk: true,
            ..sprite(Rest)
        };
        assert!(!talking.pixels().contains(&color(b't')));
    }
    #[test]
    fn a_complete_room() {
        assert!(LAB.iter().all(|row| row.len() == ROOM[0]));
        assert!(room().iter().all(|p| p[3] == 255));
    }
    #[test]
    fn a_red_crab_with_two_eyes_on_her_fringe() {
        assert_eq!(crab().len(), 112);
        let small = sprite(Rest).drawn();
        let shell = color(b'O');
        assert!(small.iter().filter(|p| **p == shell).count() >= 9);
        // Its eyes are on the row of its shell, with a pixel of shell between them.
        assert_eq!((at(&small, 9, 3), at(&small, 11, 3)), (color(b':'), color(b':')));
        assert_eq!(at(&small, 10, 3), shell);
        // It sits above her eye and never touches it.
        assert!((4..6).all(|row| at(&small, 8, row) != color(b':')));
    }
    #[test]
    fn cheeks_and_skin_tone() {
        assert_eq!(color(b'S'), [251, 208, 178, 255]);
        let small = sprite(Rest).drawn();
        // Twenty-four pixels of her face, six of her hands and eight of her legs.
        assert_eq!(small.iter().filter(|p| **p == color(b'S')).count(), 38);
        assert_eq!((at(&small, 3, 8), at(&small, 10, 8)), (color(b'&'), color(b'&')));
    }
    #[test]
    fn speech_and_blink_are_independent() {
        let still = sprite(Rest);
        let talk = Sprite {
            talk: true,
            ..still
        };
        let blink = Sprite {
            blink: true,
            ..talk
        };
        assert_ne!(talk.pixels(), still.pixels());
        assert_ne!(talk.pixels(), blink.pixels());
    }
    #[test]
    fn her_hand_moves_while_she_waves() {
        let one_way = Sprite {
            beat: 1,
            ..sprite(Wave)
        };
        let other_way = Sprite {
            beat: 5,
            ..sprite(Wave)
        };
        // Both beats breathe differently, so only her arm side is compared: the
        // columns to the right of her head.
        let hand = |sprite: Sprite| -> Vec<usize> {
            let small = sprite.drawn();
            (0..SMALL[1])
                .flat_map(|row| (LEFT as usize + 12..SMALL[0]).map(move |col| (row, col)))
                .filter(|(row, col)| small[row * SMALL[0] + col] == color(b'S'))
                .map(|(_, col)| col)
                .collect()
        };
        assert_ne!(hand(one_way), hand(other_way));
    }
}
