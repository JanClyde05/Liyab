//! Round 14: what a question means, as a small network reads it.
//!
//! Lia matches a question to a note by its words (`tutor.rs`). In Rounds 11 to 13 that
//! found the right subject and still missed the point: "How do I configure a UART with the
//! embedded HAL" shares its words with the card of a crate and is not answered by it. So
//! each note now declares the questions it answers (`points` in `answers/*.toml`, its ways
//! of being asked and its title), and she answers with a note only when the question means
//! nearly what one of them means.
//!
//! What "means nearly" is measured with is all-MiniLM-L6-v2 of sentence-transformers (Apache
//! License 2.0). Its 22.7 million weights are one file, `assets/lia-sense.bin`
//! (`tools/make_sense.py`), kept as float16: no similarity between two sentences moved by more
//! than 0.0004 against the float32 network. Without that file Liyab still builds and Lia
//! answers as she did in Round 13. How the network is worked out, and how the tables it made
//! are kept, is the crate `liyab-sense`. Here are the files of this program.
//!
//! The numbers of every declared question are worked out beforehand, by
//! `liyab-check declared`, into `answers/declared.bin`, which is in the repository. A test
//! holds it to the notes as they are now.
pub use liyab_sense::{
    dot, graded_of, lines_sha256, taught_sha256, texts_sha256, words, Declared, Encoder, Graded, Lines, Spoken, Step, Subjects, Taught,
    CHECKED_PIECES, WIDTH,
};
use std::sync::OnceLock;

/// The encoder as it is built into the program: `build.rs` hands over
/// `assets/lia-sense.bin` when it is there, and four noughts when it is not.
static BUILT_IN: &[u8] = include_bytes!(env!("LIA_SENSE"));

/// The numbers of every declared question, made by `liyab-check declared`.
static DECLARED: &[u8] = include_bytes!("../answers/declared.bin");

/// Round 20: the numbers of the notes and of the graded questions, made by `liyab-check taught`.
static TAUGHT: &[u8] = include_bytes!("../answers/taught.bin");
/// Round 20: the numbers of what every step of the lessons says, worked out by `liyab-check steps`.
static IN_LESSONS: &[u8] = include_bytes!("../answers/in-lessons.bin");
/// Round 24: which note of the window a question is about, made by `docs/research/round24/in_window.py`.
static IN_WINDOW: &[u8] = include_bytes!("../answers/in-window.bin");
/// Round 25: what is wanted of the answer before, made by `docs/research/round25/goes_on.py`.
static GOES_ON: &[u8] = include_bytes!("../answers/goes-on.bin");
/// Round 25: the numbers of the questions that are asked next about a thing, worked out by `liyab-check usual`.
static NEXT: &[u8] = include_bytes!("../answers/next.bin");
/// Round 26: the same questions with the name of their thing in them, worked out by `liyab-check spelled`.
static NEXT_SPELLED: &[u8] = include_bytes!("../answers/next-spelled.bin");
/// Round 28: the numbers of every way the bank of answers is asked, worked out by `liyab-check known`.
static KNOWN: &[u8] = include_bytes!("../answers/known.bin");
/// Round 29: from the numbers of a whole sentence to those of the question in it, made by `docs/research/round29/sentences.py`.
static SENTENCE_STEP: &[u8] = include_bytes!("../answers/sentence-step.bin");

/// A network file that is used: the one built in, or the file of that name beside the program
/// or in Liyab's home.
fn asset(built_in: &'static [u8], name: &str) -> Option<&'static [u8]> {
    if built_in.len() > 4 {
        return Some(built_in);
    }
    let beside = std::env::current_exe()
        .ok()
        .and_then(|program| program.parent().map(|folder| folder.join(name)));
    let at_home = Some(crate::paths::Paths::find().home.join(name));
    for place in [beside, at_home].into_iter().flatten() {
        if let Ok(bytes) = std::fs::read(&place) {
            if bytes.len() > 4 {
                // It is read once and kept for as long as the program runs.
                return Some(Box::leak(bytes.into_boxed_slice()));
            }
        }
    }
    None
}

/// The encoder, read once; `None` when this Liyab has none, or it does not read.
pub fn encoder() -> Option<&'static Encoder> {
    static READ: OnceLock<Option<Encoder>> = OnceLock::new();
    READ.get_or_init(|| asset(BUILT_IN, "lia-sense.bin").and_then(|bytes| Encoder::read(bytes).ok()))
        .as_ref()
}

/// Round 21: the judge as it is built into the program: `build.rs` hands over
/// `assets/lia-check.bin` when it is there, and four noughts when it is not.
static JUDGE_BUILT_IN: &[u8] = include_bytes!(env!("LIA_CHECK"));

/// Round 21: the judge, read once: a network that reads a question and a note together and says how
/// well the note answers it. `None` when this Liyab has none. (Round 15 tried one and left it out:
/// it had learned from 8,800 pairs, and this one from a hundred thousand.)
pub fn judge() -> Option<&'static Encoder> {
    static READ: OnceLock<Option<Encoder>> = OnceLock::new();
    READ.get_or_init(|| {
        asset(JUDGE_BUILT_IN, "lia-check.bin")
            .and_then(|bytes| Encoder::read(bytes).ok())
            .filter(|network| network.is_a_judge())
    })
    .as_ref()
}

/// Round 15: a network read from a file that is named, for study and for checks from outside
/// (`liyab-check check-each --checker FILE`). The file is kept for as long as the program runs.
pub fn open(path: &std::path::Path) -> Result<Encoder, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Encoder::read(Box::leak(bytes.into_boxed_slice()))
}

/// The declared questions as they were worked out, when the file reads.
pub fn declared() -> Option<&'static Declared> {
    static READ: OnceLock<Option<Declared>> = OnceLock::new();
    READ.get_or_init(|| Declared::read(DECLARED)).as_ref()
}

/// The usual next questions (`answers/next.toml`) as they were worked out, when the file reads.
pub fn next() -> Option<&'static Declared> {
    static READ: OnceLock<Option<Declared>> = OnceLock::new();
    READ.get_or_init(|| Declared::read(NEXT)).as_ref()
}

/// The usual next questions with the name of their thing spelled out, when the file reads.
pub fn next_spelled() -> Option<&'static Declared> {
    static READ: OnceLock<Option<Declared>> = OnceLock::new();
    READ.get_or_init(|| Declared::read(NEXT_SPELLED)).as_ref()
}

/// The ways the bank of answers is asked, when the file reads and the encoder made it.
pub fn known() -> Option<&'static Lines> {
    static READ: OnceLock<Option<Lines>> = OnceLock::new();
    READ.get_or_init(|| Lines::read(KNOWN)).as_ref().filter(|lines| encoder().is_some_and(|encoder| encoder.weights_sha256 == lines.model))
}

/// The step from the numbers of a whole sentence to those of the short question in it, when the file reads and belongs to the encoder.
pub fn sentence_step() -> Option<&'static Step> {
    static READ: OnceLock<Option<Step>> = OnceLock::new();
    READ.get_or_init(|| Step::read(SENTENCE_STEP)).as_ref().filter(|step| encoder().is_some_and(|encoder| encoder.weights_sha256 == step.model))
}

/// What was learned from graded questions, when the file reads and the encoder made it.
pub fn taught() -> Option<&'static Taught> {
    static READ: OnceLock<Option<Taught>> = OnceLock::new();
    READ.get_or_init(|| Taught::read(TAUGHT))
        .as_ref()
        .filter(|taught| encoder().is_some_and(|encoder| encoder.weights_sha256 == taught.model))
}

/// What the lessons say, when the file reads and the encoder made it.
pub fn in_lessons() -> Option<&'static Spoken> {
    static READ: OnceLock<Option<Spoken>> = OnceLock::new();
    READ.get_or_init(|| Spoken::read(IN_LESSONS))
        .as_ref()
        .filter(|spoken| encoder().is_some_and(|encoder| encoder.weights_sha256 == spoken.model))
}

/// What tells the questions about the window, when the file reads and is of this encoder.
pub fn in_window() -> Option<&'static Subjects> {
    static READ: OnceLock<Option<Subjects>> = OnceLock::new();
    READ.get_or_init(|| Subjects::read(IN_WINDOW))
        .as_ref()
        .filter(|subjects| encoder().is_some_and(|encoder| encoder.weights_sha256 == subjects.model))
}

/// What tells the wishes about the answer before ("simpler please", "the full code"), when the file reads and is of this encoder.
pub fn goes_on() -> Option<&'static Subjects> {
    static READ: OnceLock<Option<Subjects>> = OnceLock::new();
    READ.get_or_init(|| Subjects::read(GOES_ON))
        .as_ref()
        .filter(|subjects| encoder().is_some_and(|encoder| encoder.weights_sha256 == subjects.model))
}

/// Both halves, when this Liyab has an encoder and declared questions made by it.
pub fn ready() -> Option<(&'static Encoder, &'static Declared)> {
    let encoder = encoder()?;
    let declared = declared()?;
    (declared.model == encoder.weights_sha256 && !declared.is_empty()).then_some((encoder, declared))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With the encoder, the word pieces and the numbers are those of the Python reference:
    /// the tokenizer of sentence-transformers and the ONNX network, for the same sentences.
    #[test]
    fn the_encoder_reads_as_the_reference_does() {
        let Some(encoder) = encoder() else {
            eprintln!("no assets/lia-sense.bin: this build has no encoder, and the check is for one that does");
            return;
        };
        let reference: serde_json::Value =
            serde_json::from_str(include_str!("../evaluation/sense-reference.json")).expect("the reference reads");
        assert_eq!(reference["weights_sha256"], encoder.weights_sha256.as_str());
        for case in reference["cases"].as_array().unwrap() {
            let text = case["text"].as_str().unwrap();
            let ids: Vec<u32> = case["ids"].as_array().unwrap().iter().map(|id| id.as_u64().unwrap() as u32).collect();
            assert_eq!(encoder.pieces(text), ids, "{text}");
            let mine = encoder.embed(text);
            let theirs: Vec<f32> = case["head"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
            for (index, (a, b)) in mine.iter().zip(&theirs).enumerate() {
                assert!((a - b).abs() < 2e-3, "{text}: number {index} is {a}, not {b}");
            }
        }
        for pair in reference["pairs"].as_array().unwrap() {
            let a = encoder.embed(pair["a"].as_str().unwrap());
            let b = encoder.embed(pair["b"].as_str().unwrap());
            let want = pair["cosine"].as_f64().unwrap() as f32;
            let got = dot(&a, &b);
            assert!((got - want).abs() < 2e-3, "{} / {}: {got}, not {want}", pair["a"], pair["b"]);
        }
    }
}
