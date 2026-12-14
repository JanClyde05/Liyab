//! Writes every pose of Lia on one beat, as her crate draws them, for a sheet of pictures.
//!
//!     cargo run --release -p liyab-mascot --example poses -- scratch\poses.bin [BEAT]
//!
//! The file begins with a line of four numbers: how many poses, how wide and how high a
//! picture is, and the beat. Then for each pose a line with its name, and its pixels, four
//! bytes each. `tools/lia_poses.py` puts them on a sheet with their names, which is
//! `docs/pictures/lia-poses.png`.

use liyab_mascot::{Pose, Sprite, HEIGHT, WIDTH};
use std::io::Write;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let file = args.next().unwrap_or_else(|| "poses.bin".to_string());
    let beat: u8 = args.next().and_then(|beat| beat.parse().ok()).unwrap_or(7);
    let mut out = std::io::BufWriter::new(std::fs::File::create(&file)?);
    writeln!(out, "{} {WIDTH} {HEIGHT} {beat}", Pose::ALL.len())?;
    for pose in Pose::ALL {
        writeln!(out, "{pose:?}")?;
        let sprite = Sprite { pose, beat, talk: false, blink: false };
        for pixel in sprite.pixels() {
            out.write_all(&pixel)?;
        }
    }
    println!("{} poses on beat {beat} in {file}", Pose::ALL.len());
    Ok(())
}
