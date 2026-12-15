//! The view behind Lia, her chair, and the things she shares with the crab.
//! Drawn back to front in room pixels. No wall clock, source text or editor
//! state reaches the painter. One same set of cues always gives one picture.

use super::{Canvas, Pose, Sprite, PET, ROOM, SMALL};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Place {
    #[default]
    Ember,
    Blossom,
    Tide,
    Rain,
    Snow,
    Orbit,
}

impl Place {
    pub const ALL: [Self; 6] = [
        Self::Ember,
        Self::Blossom,
        Self::Tide,
        Self::Rain,
        Self::Snow,
        Self::Orbit,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Ember => "Ember bay",
            Self::Blossom => "Cherry hill",
            Self::Tide => "Jellyfish cove",
            Self::Rain => "Rainy pines",
            Self::Snow => "Snow lanterns",
            Self::Orbit => "Moon station",
        }
    }

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    // Zenith, horizon, reflection, near silhouette, accent light.
    fn colors(self) -> [Ink; 5] {
        match self {
            Self::Ember => [0x42346f, 0xff9570, 0x835075, 0x39294e, 0xffb675],
            Self::Blossom => [0x7762a9, 0xffc4b2, 0xb8789e, 0x593764, 0xffaace],
            Self::Tide => [0x329caf, 0x254378, 0x24335d, 0x1d2854, 0x74f5da],
            Self::Rain => [0x2e3a63, 0x75b9b6, 0x355575, 0x1f324e, 0x78daca],
            Self::Snow => [0x384480, 0xf5adc1, 0x7f80b6, 0x363661, 0xc6d9ff],
            Self::Orbit => [0x191b49, 0x7651a7, 0x443972, 0x221e4d, 0xb899ff],
        }
    }
}

/// Beat at twelve frames per second. A desk progress of 0 is standing,
/// 1..9 is walking and 10..12 is settling into the cushion.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Desk {
    pub progress: u8,
    pub writing: bool,
    pub strike: u8,
}

/// Stories use local time. A teacher pointing out a problem, for example,
/// must not start celebrating just because the previous animation did.
#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub enum Moment {
    #[default]
    None,
    Tea,
    Letter,
    Garden,
    Serenade,
    Nap,
    Wish,
    Storybook,
    Chase,
    Kite,
    Picnic,
    Bubbles,
    Headphones,
    Browse,
    Keep,
    Page,
    Build,
    Send,
    Bravo,
    Repair,
    Borrow,
    Mismatch,
    Missing,
    Syntax,
    Cable,
    Step,
    Circuit,
    Hint,
    Question,
    Heart,
    Tap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Picture {
    pub place: Place,
    /// A close-up uses the window as its backdrop. The face is painted
    /// by the live portrait camera, not a stretched copy of the room.
    pub portrait: bool,
    pub tick: u32,
    pub sprite: Sprite,
    pub desk: Desk,
    pub moment: Moment,
    pub age: u8,
    pub pet: [i32; 2],
    pub light: bool,
    pub building: bool,
}

type Ink = u32;
const INK: Ink = 0x171324;
const GOLD: Ink = 0xffc275;
const CREAM: Ink = 0xfff2ca;
const MINT: Ink = 0x8df4d8;
const ROSE: Ink = 0xff859d;

fn rgba(ink: Ink) -> [u8; 4] {
    let [_, r, g, b] = ink.to_be_bytes();
    [r, g, b, 255]
}

// Integer blends keep the bands in the sky fine but still pixel sharp.
fn mix(a: Ink, b: Ink, t: i32) -> Ink {
    let n = t.clamp(0, 256) as u32;
    let rb = ((a & 0xff00ff) * (256 - n) + (b & 0xff00ff) * n) >> 8;
    let g = ((a & 0x00ff00) * (256 - n) + (b & 0x00ff00) * n) >> 8;
    (rb & 0xff00ff) | (g & 0x00ff00)
}

fn wave(t: i32) -> i32 {
    const STEPS: [i32; 16] = [0, 1, 2, 3, 3, 3, 2, 1, 0, -1, -2, -3, -3, -3, -2, -1];
    STEPS[t.rem_euclid(16) as usize]
}

impl Canvas {
    fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        if (0..156).contains(&x) && (0..80).contains(&y) {
            self.data[y as usize * self.width + x as usize] = rgba(ink);
        }
    }

    fn block(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let start = x.max(0) as usize;
        let stop = (x + w).min(self.width as i32).max(0) as usize;
        if stop <= start {
            return;
        }
        for row in y.max(0)..(y + h).min(80) {
            let first = row as usize * self.width;
            self.data[first + start..first + stop].fill(rgba(ink));
        }
    }

    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let mut r = w;
        for dy in 0..=h {
            while r > 0 && r * r * h * h + dy * dy * w * w > w * w * h * h {
                r -= 1;
            }
            self.block(x - r, y + dy, 2 * r + 1, 1, ink);
            if dy != 0 {
                self.block(x - r, y - dy, 2 * r + 1, 1, ink);
            }
        }
    }

    fn rope(&mut self, from: (i32, i32), to: (i32, i32), ink: Ink) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            self.dot(from.0 + dx * i / n, from.1 + dy * i / n, ink);
        }
    }

    fn glow(&mut self, x: i32, y: i32, r: i32, ink: Ink, amount: i32) {
        for row in (y - r).max(0)..=(y + r).min(79) {
            for col in (x - r).max(0)..=(x + r).min(155) {
                let d = (x - col).pow(2) + (y - row).pow(2);
                if d < r * r {
                    let pixel = &mut self.data[row as usize * self.width + col as usize];
                    let old = u32::from_be_bytes(*pixel) >> 8;
                    let light = (r * r - d) * 256 / (r * r);
                    *pixel = rgba(mix(old, ink, light * light * amount / 65536));
                }
            }
        }
    }

    fn shine(&mut self, x: i32, y: i32, size: i32, ink: Ink) {
        self.block(x - size, y, 1 + 2 * size, 1, ink);
        self.block(x, y - size, 1, 1 + 2 * size, ink);
        self.dot(x, y, CREAM);
    }

    fn line_sky(&mut self, y: i32, ink: Ink) {
        self.block(0, y, 156, 1, ink);
    }

    fn clouds(&mut self, t: i32, light: Ink, shadow: Ink) {
        for (x, y, n) in [
            (21, 13, 15),
            (140, 20, 12),
            (40, 22, 12),
            (92, 14, 9),
            (68, 26, 7),
        ] {
            let x = (x + t / 16) % 210 - 20;
            self.block(x - n, y, 2 * n + 4, 1, light);
            self.block(x - n + 4, y - 2, n + 1, 2, light);
            self.block(x - 4, y - 4, n / 2, 3, light);
            self.block(x - n + 3, y + 1, 2 * n - 3, 1, shadow);
            self.block(x + 2, y + 3, n + 6, 1, shadow);
        }
    }

    fn stars(&mut self, t: i32) {
        for i in 0..53 {
            let (x, y) = ((41 * i + 7) % 156, (i * i * 7 + i * 5 + 7) % 34);
            let glint = wave(t / 3 + i * 9);
            if i % 9 == 3 && glint > 0 {
                self.shine(x, y, 1, GOLD);
            } else {
                self.dot(x, y, mix(0x896da7, 0xffdfab, 110 + 35 * glint));
            }
        }
    }

    fn bay(&mut self, t: i32) {
        self.glow(109, 25, 33, 0xff803f, 150);
        self.oval(109, 25, 9, 9, 0xffcf80);
        self.oval(109, 24, 8, 8, 0xffebad);
        self.clouds(t, 0xfda585, 0xc8738b);
        self.block(87, 27, 26, 1, 0xffb481);
        self.block(102, 30, 27, 2, 0xf49480);
        for x in 0..156 {
            let peak = ((x - 28_i32).abs() / 3)
                .min((x - 73).abs() / 2)
                .min((x - 138).abs() / 3);
            let y = 23 + peak + wave(x / 3) / 2;
            self.block(x, y, 1, 38 - y, 0xa55c7f);
        }
        // Lights in the buildings have fixed addresses, not random noise.
        for i in 0..26 {
            let x = i * 6;
            let y = 26 + (i * 7 + i * i * 3) % 9 + if (96..123).contains(&x) { 6 } else { 0 };
            let ink = if i % 2 == 0 { 0x66416d } else { 0x503863 };
            self.block(x, y, 6, 38 - y, ink);
            if i % 4 == 1 {
                self.block(x + 1, y - 2, 4, 2, ink);
                self.block(x + 2, y - 5, 1, 4, ink);
            }
            for j in 0..3 {
                if (i + j) % 3 != 0 && y + j * 3 + 2 < 38 {
                    self.block(x + 1 + (i + j) % 2 * 2, y + j * 3 + 2, 2, 1, 0xf6987b);
                }
            }
        }
        for i in 0..72 {
            let y = 38 + (i * 7) % 13;
            let x = (i * 31 + 3 * wave(t / 5 + i) / 2).rem_euclid(156);
            let ink = if (x - 108).abs() < 13 {
                0xffbb7e
            } else {
                0xc3738e
            };
            self.block(x, y, 2 + i % 6, 1, ink);
        }
        for i in 0..3 {
            let x = 175 - (t / 2 + i * 9) % 200;
            let y = 16 + i % 2 * 5;
            let wing = i32::from(wave(t + i * 3) > 0);
            self.dot(x, y, 0x653c64);
            for s in [-1, 1] {
                self.dot(x + s, y - wing, 0x653c64);
            }
        }
    }

    fn blossom(&mut self, t: i32) {
        self.clouds(t, 0xffd6cd, 0xe69eb2);
        for x in 0..156 {
            let y = 15 + (x - 59_i32).abs() * 2 / 3;
            self.block(x, y, 1, 45 - y, 0x8f75a9);
            self.block(x, y, 1, (23 - y + wave(x)).max(0), 0xffdfe0);
            let y = 32 + wave(x / 4);
            self.block(x, y, 1, 15, 0x9f699a);
        }
        self.block(106, 14, 1, 32, 0x583761);
        for i in 0..3 {
            let y = 22 + 7 * i;
            let w = 4 + 2 * i;
            self.block(106 - w, y, w * 2 + 1, 7, 0x81416a);
            self.block(107 - w, y + 2, w * 2 - 1, 2, 0xffb88a);
            for x in -w - 3..=w + 3 {
                let h = if x.abs() > w + 1 {
                    2
                } else {
                    x.abs().min(w) / 2
                };
                self.block(106 + x, y - 3 + h, 1, 5 - h, 0x46305b);
            }
        }
        for side in [1, -1] {
            let start = if side > 0 { 0 } else { 155 };
            for offset in 0..3 {
                self.rope(
                    (start, 36 + offset),
                    (start + 27 * side, 8 + offset),
                    0x4c2c56,
                );
                self.rope(
                    (start + 15 * side, 23 + offset),
                    (start + 48 * side, 12 + offset),
                    0x4c2c56,
                );
            }
            for i in 0..20 {
                let x = start + side * (i * 19 % 45);
                let y = i * i * 3 % 15 + (8 - x.abs().min((x - 155).abs()) / 3).max(0) - 2;
                self.oval(x, y, 7, 5, 0xcc6089);
                self.oval(x - 1, y - 2, 6, 4, 0xf28cac);
                self.oval(x + 1, y - 4, 4, 2, 0xffc0c6);
                self.block(x + 3, y + 4, 2, 1, 0xffd1c9);
            }
            for i in 0..13 {
                let x = start + side * i * 5;
                let y = 41 + wave(i * 2);
                self.oval(x, y, 6, 5, 0xb85283);
                self.oval(x - 1, y - 3, 4, 2, 0xe87ca4);
            }
        }
        for i in 0..20 {
            let y = (t / 3 + i * 13) % 56;
            let x = (i * 23 + t / 5 + wave(t / 3 + i * 5)).rem_euclid(156);
            self.block(x, y, 2, 1, 0xffdee2);
            self.dot(x + ((t / 5 + i) % 2), y + 1, 0xff8eab);
        }
    }

    fn tide(&mut self, t: i32) {
        for i in [18, 47, 55, 112, 129, 134] {
            for y in 0..42 {
                let x = i + wave(t / 5 + i) - y / 2;
                let hue = mix(0x4dd2c8, 0x254378, y * 6);
                self.block(x, y, 3 + i % 7, 1, hue);
            }
        }
        for i in 0..4 {
            let x = (i * 43 + t / 2) % 176 - 12;
            let y = 26 - (i * 7) % 13 + wave(t / 4 + i * 3);
            self.stamp(
                x,
                y,
                &[
                    ".....mm..",
                    "m..myyym.",
                    "Ommyy:ymO",
                    "O..mmmmm.",
                    ".....OO..",
                ],
                false,
            );
        }
        for (x, y) in [(110, 21), (41, 17)] {
            let y = y + wave(t / 3 + x);
            self.glow(x, y, 20, 0xdaa1ff, 88);
            for i in [-5, -2, 1, 4] {
                for dy in 2..=9 + i % 3 {
                    self.dot(x + i + wave(t / 2 + dy + i) / 2, y + dy, 0xa6baff);
                }
            }
            self.oval(x, y, 7, 6, 0xc785cc);
            self.oval(x, y - 2, 6, 5, 0xf9add5);
            self.block(x - 6, y, 13, 2, 0xffdad6);
            self.stamp(
                x - 4,
                y - 5,
                &[
                    ".fff.....",
                    "f........",
                    "..h...h..",
                    "..h...h..",
                    "t...r...t",
                ],
                false,
            );
        }
        for i in 0..32 {
            let x = i * 5;
            for j in 0..12 + i * i % 11 {
                self.block(
                    x + wave(t / 6 + j / 2 + i) / 2,
                    51 - j,
                    3,
                    1,
                    if i % 3 == 0 { 0x20a69c } else { 0x155c79 },
                );
            }
            self.oval(x, 45 + i % 4, 6, 5, 0x183554);
        }
        for i in 0..17 {
            let y = 54 - (i * 19 + t / 2) % 60;
            let x = i * 37 % 155 + wave(t / 4 + i);
            if i % 3 == 0 {
                self.stamp(x, y, &[".ii.", "i..Q", "Q..Q", ".QQ."], false);
            } else {
                self.dot(x, y, MINT);
            }
        }
    }

    fn woods(&mut self, t: i32, snow: bool) {
        let y = if snow { 18 } else { 17 };
        self.glow(107, y, 20, 0xffcc93, 80);
        self.oval(107, y, 6, 6, 0xffedb5);
        if snow {
            self.stars(t);
        } else {
            self.oval(104, y - 2, 5, 5, 0x507590);
            self.clouds(t, 0x658ca1, 0x4b748a);
        }
        for i in 0..24 {
            let x = i * 7;
            let h = 7 + (i * 13) % 14;
            for j in 0..h {
                self.block(
                    x - j / 2,
                    41 - h + j,
                    j + 1,
                    1,
                    if snow { 0x70669d } else { 0x396681 },
                );
            }
        }
        for i in 0..16 {
            let x = i * 10;
            let h = 13 + (i * 19) % 22;
            let ink = if snow { 0x463e7c } else { 0x214561 };
            self.block(x, 45 - h, 2, h + 4, ink);
            for j in 0..h - 2 {
                let w = j / 5 + (j % 6) / 2;
                self.block(x - w, 44 - h + j, 2 * w + 2, 1, ink);
                if snow && j % 6 == 4 {
                    self.block(x - w, 44 - h + j, w + 1, 1, 0xc8c1eb);
                }
            }
        }
        for x in [40, 109] {
            self.block(x - 8, 35, 17, 11, 0x583558);
            for j in 0..10 {
                self.block(x - 1 - j, 26 + j, 3 + j * 2, 1, 0x853e5b);
                for s in [-1, 1] {
                    self.block(
                        x + s * j - 1,
                        25 + j,
                        3,
                        2,
                        if snow { 0xffe8ef } else { 0x3a304d },
                    );
                }
            }
            self.block(x - 5, 37, 11, 5, GOLD);
            self.block(x - 5, 39, 11, 1, 0x934d45);
            for dx in [-2, 2] {
                self.block(x + dx, 37, 1, 5, 0x783b49);
            }
            self.glow(x, 39, 9, 0xff8a42, 82);
            self.block(x - 6, 27, 3, 6, 0x4b3453);
            for i in 0..3 {
                self.block(
                    x - 5 + wave(t / 5 + i),
                    25 - (t / 3 + i * 3) % 9,
                    3,
                    1,
                    0xdbaeba,
                );
            }
        }
        for i in 0..67 {
            let x = i * 71 % 158;
            if snow {
                let y = (t / 2 + 19 * i) % 55;
                self.block(x + wave(t / 4 + i), y, 1 + i % 2, 1, 0xffedee);
            } else {
                let y = (t * 4 + i * 21) % 60 - 6;
                self.rope(
                    (x, y),
                    (x - 1, y + 3),
                    if i % 3 == 0 { 0x91c3cc } else { 0x597f96 },
                );
            }
        }
    }

    fn orbit(&mut self, t: i32) {
        self.stars(t);
        self.glow(106, 23, 29, 0xe89ccb, 70);
        self.oval(106, 23, 11, 11, 0xea8b95);
        self.oval(104, 21, 9, 9, 0xffbb97);
        self.block(98, 17, 13, 2, 0xffddad);
        self.block(98, 22, 17, 2, 0xff987b);
        self.rope((87, 30), (125, 16), 0xae91ea);
        self.rope((87, 31), (125, 17), 0xffe4d8);
        self.rope((89, 31), (124, 18), 0xbeb0ff);
        self.oval(42, 17, 5, 5, 0x67d2ee);
        self.oval(40, 16, 3, 3, 0xbafff4);
        let tail = t % 128;
        if tail < 32 {
            self.rope((55 + tail * 3, tail), (44 + tail * 3, tail - 4), 0xb78bbe);
            self.shine(55 + tail * 3, tail, 1, CREAM);
        }
        for x in 0..156 {
            let y = 34 + (78_i32 - x).pow(2) / 440 + wave(x / 6) / 2;
            self.block(x, y, 1, 19, 0x534c9c);
            self.dot(x, y, 0x9287ee);
        }
        for i in 0..14 {
            self.oval(9 + i * 11, 41 + i * 7 % 6, 2 + i % 5, 1, 0x3b3a7a);
        }
    }

    fn window(&mut self, place: Place, t: i32) {
        let [top, bottom, water, edge, _] = place.colors();
        for y in 0..52 {
            let ink = if y < 38 {
                mix(top, bottom, y * 7)
            } else {
                mix(water, edge, (y - 38) * 19)
            };
            self.line_sky(y, ink);
        }
        match place {
            Place::Ember => self.bay(t),
            Place::Blossom => self.blossom(t),
            Place::Tide => self.tide(t),
            Place::Orbit => self.orbit(t),
            Place::Rain | Place::Snow => self.woods(t, place == Place::Snow),
        }
    }

    fn bulbs(&mut self, t: i32) {
        let strand = |x: i32| {
            let d = (x + 5) % 52 - 26;
            6 - d * d / 104
        };
        for x in 0..156 {
            self.dot(x, strand(x), 0x312038);
        }
        for i in 0..10 {
            let x = 9 + i * 15;
            let y = strand(x) + 2 + i % 3;
            self.block(x, strand(x), 1, y - strand(x), INK);
            self.block(x - 1, y - 1, 3, 1, 0x49304c);
            let ink = [GOLD, ROSE, MINT, GOLD, GOLD][i as usize % 5];
            self.glow(x, y + 1, 8, ink, 45 + wave(i + t / 4) * 9);
            self.block(x - 1, y, 3, 3, ink);
            self.block(x, y, 1, 2, CREAM);
            self.dot(x, y + 3, ink);
        }
    }

    fn interior(&mut self, place: Place, t: i32) {
        let [sky, _, _, dark, light] = place.colors();
        // Shade the glass and keep the highest contrast for her face.
        for p in &mut self.data[..ROOM[0] * 52] {
            *p = rgba(mix(u32::from_be_bytes(*p) >> 8, 0x231936, 46));
        }
        for x in [0, 26, 62, 91, 128, 153] {
            self.block(x, 0, 3, 50, 0x251c36);
            self.block(x + 1, 0, 1, 50, 0x543554);
        }
        self.block(0, 0, 156, 2, 0x2b1e39);
        self.block(0, 48, 156, 20, mix(dark, 0x291f38, 132));
        self.line_sky(48, mix(light, dark, 100));
        self.block(0, 49, 156, 3, 0x56334b);
        self.block(0, 52, 156, 2, 0x241b31);
        for x in (2..156).step_by(9) {
            self.block(x, 55, 1, 10, mix(sky, INK, 178));
        }
        self.block(0, 64, 156, 5, 0x221a31);
        self.line_sky(65, 0x54334a);
        self.block(0, 68, 156, 12, 0x36243e);
        for y in [68, 71, 75, 79] {
            self.line_sky(y, 0x21192d);
            for i in 0..6 {
                self.block((y * 9 + i * 37) % 156, y + 1, 17, 1, 0x4a2f4d);
            }
        }
        self.oval(79, 73, 46, 6, 0x21162c);
        self.oval(79, 72, 44, 6, mix(dark, 0x712f52, 136));
        self.oval(79, 72, 41, 5, mix(light, 0x512643, 178));
        self.oval(79, 72, 39, 4, mix(dark, 0x76304d, 112));
        for x in [53, 65, 78, 91, 103] {
            self.shine(x, 72, 1, 0xb26973);
        }
        // Velvet curtains, with a colored rim, tied off to either side.
        for s in [-1, 1] {
            for y in 0..48 {
                let w = 6 + (y - 29_i32).pow(2) / 58;
                let x = if s == -1 { 0 } else { 156 - w };
                self.block(x, y, w, 1, 0x2e203e);
                self.block(x + w / 3, y, w / 3, 1, mix(0x453156, sky, 54));
                self.dot(if s < 0 { w - 1 } else { x }, y, mix(0x5f3960, light, 36));
            }
        }
        self.bulbs(t);
    }

    fn chair(&mut self) {
        self.oval(53, 71, 13, 2, 0x1a152a);
        self.block(53, 56, 4, 13, INK);
        self.block(53, 60, 1, 6, 0x976180);
        self.block(46, 68, 18, 2, INK);
        for x in [45, 53, 62] {
            self.block(x, 69, 3, 3, 0x151425);
            self.dot(x + 1, 70, 0x815473);
        }
        self.block(58, 36, 6, 23, INK);
        self.block(59, 37, 4, 17, 0xac526b);
        self.block(60, 38, 2, 14, 0xf38985);
        self.block(44, 55, 20, 5, INK);
        self.block(45, 55, 18, 3, 0xa44461);
        self.block(45, 55, 17, 1, 0xff9c87);
    }

    fn table(&mut self, x: i32, w: i32, light: Ink) {
        self.block(x, 49, w, 5, INK);
        self.block(x, 49, w, 1, mix(0xca7670, light, 112));
        self.block(x, 50, w, 2, 0x7e4054);
        for dx in [1, w - 5] {
            self.block(x + dx, 54, 4, 16, INK);
            self.block(x + dx + 1, 54, 1, 14, 0x633e58);
        }
        let bx = if x == 0 { x + 5 } else { x + w - 28 };
        self.block(bx, 54, 23, 15, 0x271c35);
        for y in [55, 62] {
            self.block(bx, y, 22, 6, 0x59344e);
            self.block(bx + 1, y + 1, 20, 4, 0x492c49);
            self.block(bx + 9, y + 1, 5, 1, 0xb36b70);
        }
    }

    fn console(&mut self, t: i32, light: bool, building: bool, tint: Ink) {
        self.table(114, 42, tint);
        self.block(121, 36, 27, 12, INK);
        self.block(122, 37, 25, 10, 0x165359);
        self.block(122, 37, 25, 1, 0x4eab94);
        self.block(129, 39, 8, 6, 0x112535);
        for i in 0..8 {
            self.block(123 + 3 * i, 45, 1, 2, 0xffb76f);
        }
        self.block(119, 48, 31, 1, 0x361f39);
        for (x, on, ink) in [(132, light, GOLD), (140, building, MINT)] {
            self.block(x - 2, 34, 5, 5, 0x232036);
            self.block(x - 1, 33, 3, 4, if on { ink } else { 0x835168 });
            if on {
                // Do not tint the other indicator, even at the edge of the halo.
                self.glow(x, 35, 7, ink, 120);
                self.block(x - 1, 34, 3, 2, CREAM);
            }
        }
        // A dangling ivy and a little sleeping cat on the shelf.
        self.block(123, 25, 33, 3, INK);
        self.block(123, 25, 33, 1, 0x985964);
        self.stamp(
            126,
            16,
            &[
                ".U....U...........",
                ".YU..UY.....UYYU..",
                ".UUUUUU.....UUUY..",
                "UUUUUUUUUUUUUUUYY.",
                "U!UUU!UUUUUYUUYYYY",
                "fUffUfUUUUUYUUUYUY",
                "ff!!ffUYUUUYUUUYYY",
                "ffUUffYUUUUUUYYYY.",
                ".UUUUYYUUUUYYYY...",
            ],
            false,
        );
        self.block(143, 19 + wave(t / 7) / 3, 2, 5, 0xad5653);
        self.block(143, 18 + wave(t / 7) / 3, 2, 2, 0xffd19d);
        self.stamp(
            146,
            16,
            &[
                ".QQ..Q..", "QiQQQiQ.", "..IQQIQ.", "..QIQ...", "JUUUUUY.", ".JYYYJ..", ".JYYJJ..",
                ".JYYJJ..", "..JJJ...",
            ],
            false,
        );
        for y in 23..41 {
            self.dot(151 + wave(y) / 2, y, 0x377779);
            if y % 4 == 1 {
                self.stamp(149, y, &[".QQQ", "QQQ.", "I..."], y % 8 == 1);
            }
        }
    }

    fn computer(&mut self, t: i32, desk: Desk, tint: Ink) {
        self.table(0, 43, tint);
        self.block(21, 39, 5, 8, 0x202039);
        self.block(22, 40, 1, 6, 0x70445b);
        self.block(15, 46, 15, 2, INK);
        self.block(7, 23, 32, 19, INK);
        self.block(8, 24, 30, 16, 0x171e36);
        self.block(8, 24, 30, 2, 0x55446c);
        for (i, ink) in [ROSE, GOLD, MINT].iter().enumerate() {
            self.dot(10 + i as i32 * 2, 25, *ink);
        }
        self.block(22, 41, 3, 1, 0x714760);
        if desk.progress >= 9 {
            let seq = desk.strike as i32;
            let widths = [16, 9, 13, 11, 18, 7, 10, 15];
            for row in 0..5 {
                let line = (seq / 8 + row) % 8;
                let col = 11 + line % 3 * 2;
                let n = if row == 4 {
                    2 + seq % 8
                } else {
                    widths[line as usize]
                };
                self.block(
                    col,
                    28 + 2 * row,
                    n,
                    1,
                    if line % 2 == 0 { MINT } else { GOLD },
                );
                if n > 8 {
                    self.block(col + 5, 28 + 2 * row, n - 5, 1, 0xada4ff);
                    self.dot(col + 4, 28 + 2 * row, 0x171e36);
                }
                if row == 4 && (desk.writing || t / 6 % 2 == 0) {
                    self.block(col + n + 1, 36, 1, 2, CREAM);
                }
            }
            self.glow(35, 35, 14, MINT, 25);
        } else {
            // A little oscilloscope. The click area still opens the debugger.
            for i in 0..25 {
                let y = if matches!(i,4..=7|13..=16|21..=24) {
                    30
                } else {
                    35
                };
                if matches!(i, 4 | 8 | 13 | 17 | 21) {
                    self.block(10 + i, 30, 1, 6, 0x39a8ac);
                }
                self.dot(10 + i, y, 0x57dcce);
                if i == t % 25 {
                    self.shine(10 + i, y, 1, MINT);
                }
            }
        }
        self.block(27, 47, 18, 2, 0x8c7696);
        for i in 0..6 {
            self.block(
                27 + 3 * i,
                46,
                2,
                1,
                if i == 5 { 0xff9266 } else { 0xe1b7ae },
            );
        }
        self.stamp(
            1,
            36,
            &[
                ".....Q...",
                "....QiQ..",
                "Q...iQQ..",
                "QQQ.QI.QQ",
                ".QQQQQQQ.",
                "...QQIQ..",
                ".QQQII...",
                "..QQI....",
                "JUUUUUUY.",
                ".JYYYYJ..",
                ".JYYYJJ..",
                ".JJYYJJ..",
                "..JJJJ...",
            ],
            false,
        );
    }

    fn stamp_large(&mut self, x: i32, y: i32, art: &[&str]) {
        for (row, line) in art.iter().enumerate() {
            for (col, c) in line.bytes().enumerate() {
                if c != b'.' {
                    let ink = u32::from_be_bytes(super::color(c)) >> 8;
                    self.block(x + 2 * col as i32, y + 2 * row as i32, 2, 2, ink);
                }
            }
        }
    }

    fn actor(&mut self, mut sprite: Sprite, desk: Desk, t: i32) {
        let n = i32::from(desk.progress.min(12));
        let x = 58 - (n * 26 / 10).min(26);
        let walk = (1..10).contains(&n);
        let seated = n >= 10;
        let stride = (n / 2) % 2;
        let mut y = 12;
        if walk {
            sprite.pose = Pose::Walk;
            sprite.beat = (n % 8) as u8;
            sprite.talk = false;
            y -= n % 2;
        } else if seated {
            sprite.pose = if !desk.writing && n == 12 {
                Pose::Rest
            } else {
                Pose::Watch
            };
            sprite.beat = 5;
            sprite.talk = false;
            y = 8 + if n == 10 {
                1
            } else if n == 11 {
                0
            } else {
                2
            };
        }
        if !seated {
            self.oval(x + 20, 70, 15, 2, 0x21172e);
        }
        let small = sprite.drawn();
        let lean = if seated && desk.writing && t % 22 < 7 {
            -1
        } else {
            0
        };
        // All the eyes, expressions, proportions and clothes are the same
        // original sprite. Only the elbows, legs and seat contact are new.
        for row in 0..SMALL[1] {
            for col in 0..SMALL[0] {
                let p = small[row * SMALL[0] + col];
                if p[3] == 0 {
                    continue;
                }
                if seated && (row >= 23 || ((15..21).contains(&row) && (col == 6 || col == 13))) {
                    continue;
                }
                let mut dx = if row <= 16 { lean } else { 0 };
                if walk && row >= 24 {
                    dx = if (col < 10) == (stride == 0) {
                        if stride == 0 {
                            -1
                        } else {
                            1
                        }
                    } else {
                        0
                    };
                }
                self.block(
                    x + col as i32 * 2 + dx,
                    y + row as i32 * 2,
                    2,
                    2,
                    u32::from_be_bytes(p) >> 8,
                );
            }
        }
        if seated {
            let bounce = if desk.writing {
                wave(t / 2) / 2
            } else {
                wave(t / 3) / 2
            };
            self.stamp_large(
                x + 8,
                y + 40,
                &[
                    "...ppppp.",
                    ".pp-pp-pp",
                    "ffccffcff",
                    "SSS.SS...",
                    "SS..SS...",
                ],
            );
            self.stamp_large(x + 8 + bounce, y + 50, &["ww..ww", "ww..ww", "ap..ap"]);
            let left = if desk.writing { t / 2 % 2 } else { 0 };
            let right = if desk.writing { 1 - left } else { 0 };
            self.stamp_large(x + 10, y + 30, &[".-", ".-", "(("]);
            self.stamp_large(x + 4, y + 34 - left * 2, &["...s(", "sSSS."]);
            self.stamp_large(x + 20, y + 30, &["..-", "..-", ".-("]);
            self.stamp_large(x + 10, y + 34 - right * 2, &["......(", "SSSSSS."]);
            self.block(
                x + 9 + 2 * left,
                46,
                3,
                1,
                if desk.writing { MINT } else { CREAM },
            );
            if desk.writing && n == 12 {
                let tap = t % 9;
                self.shine(36 - tap / 3, 44 - tap, i32::from(tap < 4), MINT);
            }
        }
    }

    fn friend(&mut self, [x, y]: [i32; 2], t: i32) {
        self.oval(x, y + 4, 7, 1, 0x20172c);
        self.stamp(x - 7, y - 4, PET, false);
        if t / 3 % 2 == 0 {
            self.block(x - 6, y + 3, 2, 1, 0xf67828);
            self.block(x + 2, y + 3, 2, 1, 0xf67828);
        }
        if t % 83 < 8 {
            self.block(x + 5, y - 5, 2, 2, GOLD);
        }
    }

    fn closeup(&mut self, place: Place, t: i32) {
        // Taller repeat-free lower half for very tall portrait crops.
        let [_, _, water, dark, light] = place.colors();
        for y in 48..80 {
            self.line_sky(y, mix(water, dark, (y - 47) * 9));
        }
        for i in 0..28 {
            let x = i * 19 % 156;
            let y = 48 + i * 7 % 28;
            self.block(
                x,
                y,
                1 + (i * 3) % 8,
                1,
                mix(water, light, 50 + wave(t / 4 + i) * 8),
            );
        }
        for p in &mut self.data {
            *p = rgba(mix(u32::from_be_bytes(*p) >> 8, INK, 117));
        }
        self.bulbs(t);
    }
}

impl Picture {
    pub fn pixels(self) -> Vec<[u8; 4]> {
        let mut art = Canvas {
            data: vec![rgba(INK); ROOM[0] * ROOM[1]],
            width: ROOM[0],
        };
        let t = (self.tick % 1_000_000) as i32;
        art.window(self.place, t);
        if self.portrait {
            art.closeup(self.place, t);
        } else {
            let light = self.place.colors()[4];
            art.interior(self.place, t);
            art.chair();
            art.computer(t, self.desk, light);
            art.console(t, self.light, self.building, light);
            art.actor(self.sprite, self.desk, t);
            art.friend(self.crab_at(), t);
        }
        art.flourish(&self);
        art.data
    }
}

impl Moment {
    /// Each idle story has a setup, a response and a finish. They are
    /// drawn without replacement by the studio, never over a real result.
    pub const STORIES: [Moment; 12] = [
        Self::Tea,
        Self::Letter,
        Self::Garden,
        Self::Serenade,
        Self::Nap,
        Self::Wish,
        Self::Storybook,
        Self::Chase,
        Self::Kite,
        Self::Picnic,
        Self::Bubbles,
        Self::Headphones,
    ];

    pub fn story(self, age: u8) -> Option<Sprite> {
        use Pose::*;
        let sequence = match self {
            Self::Tea => [Look, Sip, Sip, Wink],
            Self::Letter => [Right, Paper, Read, Heart],
            Self::Garden => [Inspect, Right, Star, Clap],
            Self::Serenade => [Listen, Sing, Dance, Heart],
            Self::Nap => [Stretch, Sleep, Sleep, Peek],
            Self::Wish => [Ponder, Star, Heart, Cheer],
            Self::Storybook => [Read, Read, Explain, Yes],
            Self::Chase => [Right, Startle, Left, Clap],
            Self::Kite => [Look, Right, Right, Bye],
            Self::Picnic => [Peek, Right, Sip, Bow],
            Self::Bubbles => [Tinker, Listen, Jump, Wink],
            Self::Headphones => [Headset, Tap, Dance, Bye],
            _ => return None,
        };
        let pose = sequence[(age / 12).min(3) as usize];
        Some(Sprite {
            pose,
            beat: (age % 12) * 2 / 3,
            talk: matches!(pose, Sing | Explain) && age % 5 < 2,
            blink: age == 7 || age == 31,
        })
    }
}

impl Picture {
    /// The pet is interactive, so the position used for hit testing and
    /// painting has to agree even when a story moves the pet.
    pub fn crab_at(&self) -> [i32; 2] {
        use Moment::*;
        let t = i32::from(self.age).min(48);
        let travel = t.min(48 - t).min(12);
        let [x, y] = self.pet;
        match self.moment {
            Chase => [x - (x - 46) * travel / 12, y - wave(t).max(0)],
            Letter | Picnic | Storybook | Serenade | Bubbles | Headphones => {
                let hop = if matches!(self.moment, Serenade | Headphones) {
                    wave(2 * t).max(0)
                } else {
                    0
                };
                [x - (x - 96) * travel / 12, y - hop]
            }
            _ => self.pet,
        }
    }
}

impl Canvas {
    fn love(&mut self, x: i32, y: i32) {
        self.stamp(
            x - 3,
            y - 3,
            &[
                ".tt.tt.", "tXttttt", "ttttttt", ".ttttt.", "..tBt..", "...B...",
            ],
            false,
        );
    }
    fn note(&mut self, x: i32, y: i32, ink: Ink) {
        self.block(x + 1, y - 4, 1, 5, ink);
        self.block(x + 1, y - 4, 3, 2, ink);
        self.block(x - 1, y, 3, 2, ink);
    }
    fn envelope(&mut self, x: i32, y: i32) {
        self.stamp(
            x - 5,
            y - 3,
            &[
                "JJJJJJJJJJJ",
                "JufffffffuJ",
                "JfufffffufJ",
                "JffuBtBuffJ",
                "JffftBtfffJ",
                "JffffBffffJ",
                "JJJJJJJJJJJ",
            ],
            false,
        );
    }
    fn flourish(&mut self, p: &Picture) {
        use Moment::*;
        let t = i32::from(p.age);
        let [cx, cy] = p.crab_at();
        let w = wave(t);
        // Keep the center twenty columns of her face unobstructed. In a
        // portrait the camera needs more room, so move the props out too.
        let (left, right) = if p.portrait { (32, 123) } else { (53, 103) };
        match p.moment {
            None => {}
            Tea => {
                for i in 0..3 {
                    let phase = (t + i * 7) % 21;
                    let x = right + wave(phase) + i;
                    if phase > 13 {
                        self.love(x, 41 - phase);
                    } else {
                        self.block(x, 41 - phase, 2, 2, 0xffd4da);
                    }
                }
                self.stamp(
                    cx - 4,
                    cy - 13,
                    &["ffffff..", "fLLLLfff", "fLLyLf.f", "fLLLLfff", ".ffff..."],
                    false,
                );
            }
            Letter => {
                if t < 16 {
                    self.envelope(cx - (t - 9).max(0) * 2, cy - 10 - (t - 9).max(0) * 3);
                }
                if t >= 18 {
                    self.love(right + w, 39 - (t - 18) / 2);
                }
                if t > 33 {
                    self.love(cx + 1, cy - 12 - (t - 33) / 2);
                }
            }
            Garden => {
                let h = (t - 4).min(48 - t).clamp(0, 18);
                self.stamp(
                    right - 5,
                    62,
                    &[
                        "UUUUUUUUUUU",
                        "JJJJJJJJJJJ",
                        ".YUUUUUUUY.",
                        ".JUUfffUYJ.",
                        "..JUUUUUJ..",
                        "..JJJJJJJ..",
                    ],
                    false,
                );
                self.block(right - 1, 62 - h, 2, h, 0x65c998);
                if h > 4 {
                    self.stamp(
                        right - 6,
                        62 - h / 2,
                        &["iiQ....QQii", "QQQQ..QQQQ.", "..IIIQQQ..."],
                        false,
                    );
                }
                if h > 11 {
                    self.stamp(
                        right - 4,
                        57 - h,
                        &[
                            "...ttt...",
                            "...tXt...",
                            "ttXtxtXtt",
                            "tXtyyytXt",
                            ".ttyyytt.",
                            "tXtyyytXt",
                            "ttXtXtXtt",
                            "...ttt...",
                        ],
                        false,
                    );
                    self.shine(right + 7, 53 - h + w, 1, GOLD);
                }
            }
            Serenade | Headphones => {
                if p.moment == Headphones {
                    self.stamp(
                        cx - 8,
                        cy - 9,
                        &[
                            "...VVVVVVVVV...",
                            "..V.........V..",
                            ".V...........V.",
                            "V.............V",
                            "V.............V",
                            "Q.............Q",
                            "Q.............Q",
                        ],
                        false,
                    );
                }
                for i in 0..4 {
                    let n = (t + i * 9) % 32;
                    let x = if i % 2 == 1 { left } else { right };
                    self.note(
                        x + wave(n / 2 + i * 5),
                        49 - n,
                        [MINT, GOLD, ROSE, CREAM][i as usize],
                    );
                }
            }
            Nap => {
                if (9..36).contains(&t) {
                    let n = (t - 9) % 14;
                    self.stamp(right + w, 30 - n, &["ffff", "..f.", ".f..", "ffff"], false);
                    self.stamp(
                        cx - 5,
                        cy - 8,
                        &[".WWWWWWW.", "WWWWWWWWy", "GWGWGWGW.", "GGGGGGGG."],
                        false,
                    );
                    self.glow(right, 24 - n, 8, 0xb59bef, 75);
                } else if t >= 36 {
                    self.shine(right, 22, 2, GOLD);
                }
            }
            Wish => {
                let x = left - 13 + (t.min(20) * 2 / 3);
                let y = 16 + t.min(20);
                self.rope((x, y), (x - 7, y - 6), GOLD);
                self.glow(x, y, 9, GOLD, 120);
                self.shine(x, y, 3, CREAM);
                if t > 20 {
                    self.love(right + w, 51 - (t - 20));
                }
            }
            Storybook => {
                // A little paper castle rises from the book.
                let n = (t - 4).min(48 - t).clamp(0, 12);
                if n > 0 {
                    let x = right - 6;
                    self.block(x, 54 - n, 12, n, 0xf9cfac);
                    self.block(x + 4, 54 - n / 2, 4, n / 2, 0x673659);
                    for i in [0, 8] {
                        self.block(x + i, 50 - n, 4, 6, 0xffebcf);
                        self.stamp(x - 1 + i, 46 - n, &["..tt..", ".tBBt.", "tBBBBt"], false);
                        self.block(x + i + 1, 51 - n, 2, 2, 0x694266);
                    }
                    self.shine(x + 6, 43 - n + w, 2, GOLD);
                }
            }
            Chase => {
                self.stamp(
                    cx - 3,
                    cy - 8,
                    &["..II..", ".QQQQ.", "LQQQQL", "yyyyyy"],
                    false,
                );
                if (8..37).contains(&t) {
                    self.rope((cx + 9, cy - 1), (cx + 15 + w, cy - 1), 0xffdb90);
                    self.rope((cx + 11, cy + 1), (cx + 19 + w, cy + 1), 0xfc9094);
                }
            }
            Kite => {
                let x = right + 6 + w;
                let y = 26 + wave(t / 2);
                self.rope(
                    (x, y + 7),
                    (if p.portrait { right } else { 94 }, 44),
                    0xffdfa3,
                );
                for i in 0..4 {
                    self.block(x + wave(i + t / 3), y + 6 + i * 2, 3, 1, ROSE);
                }
                self.stamp(
                    x - 5,
                    y - 5,
                    &[
                        ".....f.....",
                        "....ffX....",
                        "...ffftX...",
                        "..ffftttX..",
                        ".ffftttttX.",
                        "yyyyyyyyyyy",
                        ".QQQQQQff..",
                        "..QQQQff...",
                        "...QQff....",
                        "....Qf.....",
                        ".....f.....",
                    ],
                    false,
                );
            }
            Picnic => {
                self.stamp(
                    cx - 6,
                    cy - 13,
                    &[
                        ".....Q.....",
                        "....BtB....",
                        "..fffffff..",
                        ".XffXfXffX.",
                        ".fffffffff.",
                        ".JJUUUUUJJ.",
                        ".JYUYYYYYJ.",
                        ".JJJJJJJJJ.",
                    ],
                    false,
                );
                if t > 12 {
                    self.love(right, 43 - (t - 12) % 21);
                }
            }
            Bubbles => {
                for i in 0..5 {
                    let n = (t + i * 12) % 46;
                    let x = right + wave(n / 4 + i) + i;
                    let y = 60 - n;
                    if n < 40 {
                        self.stamp(
                            x,
                            y,
                            &["..ii..", ".if.Q.", "i....Q", "Q....Q", ".Q..Q.", "..QQ.."],
                            false,
                        );
                    } else {
                        self.shine(x + 2, y, 2, MINT);
                    }
                }
            }
            Keep | Page => {
                let y = 46 - t.min(21);
                if p.moment == Keep {
                    self.envelope(right + w, y);
                } else {
                    self.stamp(
                        right - 4,
                        y,
                        &[
                            "ffffdffff",
                            "fvvvvvvvf",
                            "fifvfifvf",
                            "fvvvvvvvf",
                            "fffvfffff",
                            "WWWvWWWWW",
                        ],
                        false,
                    );
                }
                self.shine(right + 7, 31 - w, 1, GOLD);
            }
            Browse => {
                let y = 43 - t.min(16);
                self.stamp(
                    left - 5,
                    y,
                    &[
                        "mmmmm......",
                        "mLLLmmmmm..",
                        "mLLLLLLLm..",
                        "myyyyyyyyy.",
                        "myyyyyyyym.",
                        ".yyyyyyyym.",
                        ".mmmmmmmm..",
                    ],
                    false,
                );
                self.shine(left + 7, y - w, 1, CREAM);
            }
            Step => {
                for i in 0..3 {
                    let x = right - 3;
                    let y = 29 + 6 * i;
                    self.block(x, y, 8, 1, 0x271837);
                    self.block(x, y - 1, 8, 1, if i == t / 4 % 3 { MINT } else { 0x8b91be });
                }
                self.stamp(
                    right - 11,
                    26 + 6 * (t / 4 % 3),
                    &[".m...", ".mmm.", ".myyy", ".mmm.", ".m..."],
                    false,
                );
            }
            Build => {
                let y = 30 + w;
                self.stamp(
                    right - 7,
                    y,
                    &[
                        "..i.....i..",
                        ".i.......i.",
                        "i.........i",
                        ".i.......i.",
                        "..i.....i..",
                    ],
                    false,
                );
                self.block(right - 2, y - 1 + (t % 6), 1, 2, GOLD);
                if !p.portrait {
                    self.block(9, 38, 28, 1, 0x4e365d);
                    self.block(9, 38, 1 + (t * 2) % 28, 1, GOLD);
                }
            }
            Send | Circuit => {
                let x = right + w;
                if p.moment == Send {
                    let a = t % 24;
                    self.envelope(x + a / 3, 48 - a);
                    self.shine(x + 5, 55 - a, 1, GOLD);
                } else {
                    for i in -1..=1 {
                        self.block(x - 6, 36 + 3 * i, 13, 1, GOLD);
                    }
                    self.block(x - 4, 32, 9, 9, INK);
                    self.block(x - 3, 33, 7, 7, 0x296569);
                    self.shine(x, 36, 1 + t / 6 % 2, MINT);
                }
            }
            Bravo => {
                for i in 0..11 {
                    let n = (t + i * 7) % 28;
                    let x = if i % 2 == 0 { right } else { left };
                    let x = x + wave(t / 2 + i * 3) + i - 5;
                    let y = 14 + (n * n / 17);
                    let c = [GOLD, MINT, ROSE][i as usize % 3];
                    if i % 4 == 0 {
                        self.shine(x, y, 1, c);
                    } else {
                        self.block(x, y, 2, 3, c);
                    }
                }
                self.love(cx + 1, cy - 12 - (t / 2) % 14);
            }
            Borrow | Mismatch | Missing | Syntax => {
                // Small hints on the same side of the desk. The diagnostic,
                // never this drawing, tells the student what actually failed.
                let x = right - 7;
                let y = 31 + w / 2;
                self.oval(x + 6, y + 4, 10, 9, 0x30243e);
                match p.moment {
                    Borrow => {
                        self.stamp(
                            x + 2,
                            y,
                            &[
                                "...mmm...",
                                "..m...m..",
                                "..m...m..",
                                "..m......",
                                ".UUUUUUU.",
                                ".Uyy!yyU.",
                                ".Uyy!yyU.",
                                ".UUUUUUU.",
                            ],
                            false,
                        );
                        self.shine(x + 11, y + 2 - w, 1, GOLD);
                    }
                    Mismatch => {
                        let gap = wave(t / 2).max(0);
                        self.block(x + 1 - gap, y + 1, 5, 6, ROSE);
                        self.block(x + 5 - gap, y + 3, 3, 2, ROSE);
                        self.oval(x + 11 + gap, y + 4, 3, 3, MINT);
                        self.dot(x + 3 - gap, y + 2, CREAM);
                        self.dot(x + 11 + gap, y + 3, CREAM);
                    }
                    Missing => {
                        self.block(x + 2, y + 7, 10, 1, ROSE);
                        self.stamp(
                            x + 2 + w,
                            y - 2,
                            &[".ii..", "i..i.", "i..i.", ".ii..", "...my", "....m"],
                            false,
                        );
                    }
                    _ => {
                        self.stamp(
                            x,
                            y,
                            &[
                                "..mm......mm.",
                                ".m..........m",
                                ".m....ff....m",
                                "m.....ff.....",
                                ".m..........m",
                                ".m....ff....m",
                                "..mm.ff...mm.",
                            ],
                            false,
                        );
                        self.block(x + 3 + t % 7, y + 8, 2, 1, GOLD);
                    }
                }
                if !p.portrait {
                    self.stamp(
                        cx - 4,
                        cy - 13,
                        &[
                            "....y....",
                            "...ymy...",
                            "..ym!my..",
                            ".ymm!mmy.",
                            ".ymmmmmy.",
                            "ymmm!mmmy",
                            "yyyyyyyyy",
                        ],
                        false,
                    );
                }
            }
            Repair | Cable => {
                // A helper bringing a tool, not a success tick or an alarm.
                let x = if p.portrait { right } else { cx };
                let y = (if p.portrait { 40 } else { cy - 16 }) - w / 2;
                if p.moment == Cable {
                    self.stamp(
                        x - 5,
                        y,
                        &[
                            ".c.c.......",
                            ".c.c...c.c.",
                            "mmmm...VVVV",
                            ".mm.....VV.",
                            ".GG.....GG.",
                            "..GGG.GGG..",
                        ],
                        false,
                    );
                } else {
                    self.stamp(
                        x - 4,
                        y,
                        &[
                            ".....c..c",
                            ".....c.cc",
                            ".....ccc.",
                            "....cc...",
                            "...cc....",
                            "..yy.....",
                            ".LL......",
                            "LL.......",
                        ],
                        false,
                    );
                    self.shine(x + 6, y - 1, 1, GOLD);
                }
                if !p.portrait {
                    self.block(12, 38, 21, 1, 0xb56170);
                    self.block(12 + (t % 18), 37, 3, 2, GOLD);
                }
            }
            Hint | Question => {
                let y = 40 - t.min(14);
                self.oval(left, y, 7, 6, 0x382440);
                self.dot(left + 6, y + 5, 0xf6e7b8);
                if p.moment == Hint {
                    self.stamp(
                        left - 3,
                        y - 4,
                        &[
                            "..yyy..", ".yyyyy.", ".yffyy.", ".yyfyy.", "..yyy..", "..mm...",
                            "..ff...",
                        ],
                        false,
                    );
                } else {
                    self.stamp(
                        left - 2,
                        y - 3,
                        &[
                            ".iii.", "i...i", "...i.", "..i..", "..i..", ".....", "..i..",
                        ],
                        false,
                    );
                }
            }
            Heart => {
                self.love(right + w, 46 - t.min(27));
                if t >= 5 {
                    self.love(left - w, 51 - t.min(27));
                }
            }
            Tap => {
                for i in 0..3 {
                    self.shine(
                        right - 4 + i * 4,
                        35 + w - i * 3,
                        i32::from((t / 2) % 3 == i),
                        GOLD,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(place: Place) -> Picture {
        Picture {
            place,
            portrait: false,
            tick: 0,
            sprite: Sprite {
                pose: Pose::Rest,
                beat: 5,
                blink: false,
                talk: false,
            },
            desk: Desk::default(),
            moment: Moment::None,
            age: 0,
            pet: [113, 71],
            light: false,
            building: false,
        }
    }

    #[test]
    fn all_views_are_distinct_and_animated_behind_a_still_actor() {
        for place in Place::ALL {
            let mut p = room(place);
            let first = p.pixels();
            assert_eq!(first.len(), ROOM[0] * ROOM[1]);
            assert!(first.iter().all(|ink| ink[3] == 255));
            assert_eq!(first, p.pixels(), "no random noise between repaints");
            for other in Place::ALL {
                if place != other {
                    assert_ne!(first[..156 * 48], room(other).pixels()[..156 * 48]);
                }
            }
            p.tick = 30;
            assert_ne!(
                first[..156 * 48],
                p.pixels()[..156 * 48],
                "{place:?}: the view must move"
            );
            p.portrait = true;
            let backdrop = p.pixels();
            p.sprite.pose = Pose::Clap;
            p.pet = [100, 71];
            assert_eq!(
                backdrop,
                p.pixels(),
                "no second Lia or crab in the face camera"
            );
        }
    }

    #[test]
    fn the_standing_actor_is_the_unedited_sprite_in_every_pose() {
        for pose in Pose::ALL {
            for beat in 0..8 {
                let mut p = room(Place::Ember);
                p.sprite = Sprite {
                    pose,
                    beat,
                    blink: beat == 2,
                    talk: beat % 2 == 1,
                };
                let scene = p.pixels();
                for (i, px) in p.sprite.pixels().into_iter().enumerate() {
                    if px[3] != 0 {
                        let index =
                            (12 + i / super::super::WIDTH) * ROOM[0] + 58 + i % super::super::WIDTH;
                        assert_eq!(scene[index], px, "{pose:?} beat {beat} pixel {i}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_walk_moves_the_actor_and_typing_reaches_the_keys_and_monitor() {
        let mut p = room(Place::Tide);
        let mut previous = p.pixels();
        for step in 1..=12 {
            p.desk.progress = step;
            let next = p.pixels();
            assert_ne!(next, previous, "motion stopped at {step}");
            previous = next;
        }
        p.desk.writing = true;
        let stroke = p.pixels();
        p.desk.strike += 1;
        let after = p.pixels();
        assert_ne!(stroke[35 * 156..38 * 156], after[35 * 156..38 * 156]);
        p.tick += 2;
        let alternate = p.pixels();
        let hand = |pixels: &Vec<[u8; 4]>| pixels[46 * 156 + 35..46 * 156 + 50].to_vec();
        assert_ne!(hand(&alternate), hand(&after));
    }

    #[test]
    fn every_story_is_safe_on_every_frame_in_every_room() {
        for place in Place::ALL {
            for story in Moment::STORIES {
                let mut p = room(place);
                p.moment = story;
                let mut poses = std::collections::HashSet::new();
                for age in 0..48 {
                    p.age = age;
                    p.tick = u32::from(age);
                    p.sprite = story.story(age).unwrap();
                    poses.insert(p.sprite.pose);
                    let [x, y] = p.crab_at();
                    assert!((7..149).contains(&x) && (4..76).contains(&y));
                    let output = p.pixels();
                    assert!(output.iter().all(|px| px[3] == 255));
                }
                assert!(poses.len() >= 3, "incomplete story: {story:?}");
            }
        }
    }

    #[test]
    fn only_the_two_inputs_light_the_virtual_leds() {
        let mut p = room(Place::Snow);
        let read = |pic: Picture| {
            let pixels = pic.pixels();
            (pixels[35 * 156 + 132], pixels[35 * 156 + 140])
        };
        let off = read(p);
        p.light = true;
        assert_eq!(read(p), (rgba(CREAM), off.1));
        p.light = false;
        p.building = true;
        assert_eq!(read(p), (off.0, rgba(CREAM)));
    }
}
