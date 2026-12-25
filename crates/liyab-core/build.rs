//! Round 14: the sentence encoder Lia measures questions with is one file of 45 MB,
//! `assets/lia-sense.bin`, which `tools/make_sense.py` makes and which is not in the
//! repository. When it is there it is built into the program, as her voice is. When it is
//! not, Liyab is built without it, looks for `lia-sense.bin` beside the program and in its
//! home when it runs, and without one Lia answers as she did before Round 14. The judge of
//! Round 21, `assets/lia-check.bin`, is handed over the same way.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    hand_over("lia-sense.bin", "LIA_SENSE");
    hand_over("lia-check.bin", "LIA_CHECK");
    println!("cargo:rerun-if-changed=answers/declared.bin");
}

/// A network file of `assets` is built in when it is there; otherwise an empty file stands in, and
/// the program looks for the file beside itself when it runs. A build without them is quiet: a
/// build that warns does not pass verification. Round 16 turned `tutor::ANSWER_GATE` on, which
/// needs the encoder: the verifier refuses a program in which the gate is not at work
/// (`liyab-check gate`), and `liyab --version` says so. The same holds for the judge since Round 21.
///
/// A file that is not there is not named to cargo as one to watch. Cargo takes a file it
/// cannot find for one that has changed, so with `lia-check.bin` named, which no build had then,
/// this script ran at every build, wrote its stand-in again, and with that every program was
/// compiled and linked once more: two builds of the same source never gave the same file, and
/// a verification that was taken up again built everything anew. Found on 21 December 2026.
/// The folder is watched in its place, which is where a file that comes is seen, and the
/// stand-in is written once.
fn hand_over(name: &str, variable: &str) {
    let path = format!("../../assets/{name}");
    let file = Path::new(&path);
    let given = if file.is_file() {
        println!("cargo:rerun-if-changed={path}");
        std::path::absolute(file).unwrap()
    } else {
        println!("cargo:rerun-if-changed=../../assets");
        let empty = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(format!("no-{name}"));
        if fs::read(&empty).map_or(true, |kept| kept != [0u8; 4]) {
            fs::write(&empty, [0u8; 4]).unwrap();
        }
        empty
    };
    println!("cargo:rustc-env={variable}={}", given.display());
}
