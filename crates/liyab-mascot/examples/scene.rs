//! Writes one picture of Lia's room, and Lia alone, as her crate draws them: what the pictures of the Microsoft Store are made of.
//!
//!     cargo run --release -p liyab-mascot --example scene -- FILE PLACE POSE MOMENT TICK [alone|portrait]
//!
//! The file begins with a line that says how wide and how high the picture is. Then come its pixels, four bytes each. `tools/store_art.py` asks for them.

use liyab_mascot::atelier::{Desk, Moment, Picture, Place};
use liyab_mascot::{Pose, Sprite, HEIGHT, ROOM, WIDTH};
use std::io::Write;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = |at: usize| args.get(at).map(String::as_str).unwrap_or_default();
    let place = Place::ALL.into_iter().find(|place| format!("{place:?}").eq_ignore_ascii_case(word(1))).unwrap_or_default();
    let pose = Pose::ALL.into_iter().find(|pose| format!("{pose:?}").eq_ignore_ascii_case(word(2))).unwrap_or(Pose::Wave);
    let moment = Moment::STORIES.into_iter().chain([Moment::Bravo, Moment::Heart]).find(|moment| format!("{moment:?}").eq_ignore_ascii_case(word(3))).unwrap_or_default();
    let tick: u32 = word(4).parse().unwrap_or(7);
    let sprite = Sprite { pose, beat: (tick % 8) as u8, talk: false, blink: false };
    let (size, pixels) = if word(5) == "alone" {
        ([WIDTH, HEIGHT], sprite.pixels())
    } else {
        let desk = Desk { progress: if pose == Pose::Type { 12 } else { 0 }, writing: pose == Pose::Type, strike: 0 };
        let picture = Picture { place, portrait: word(5) == "portrait", tick, sprite, desk, moment, age: 14, pet: [112, 66], light: true, building: false };
        (ROOM, picture.pixels())
    };
    let mut out = std::io::BufWriter::new(std::fs::File::create(word(0))?);
    writeln!(out, "{} {}", size[0], size[1])?;
    for pixel in pixels {
        out.write_all(&pixel)?;
    }
    Ok(())
}
