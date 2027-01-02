//! A figure on a light matrix of 8 by 8: "show a heart on the LED matrix", "smiley on the max7219".
//!
//! Round 30, 1 January 2027.

use super::*;

/// Each figure by the words for it, its name, and its eight rows: one bit for each light.
const FIGURES: [(&str, &str, &str); 7] = [
    ("heart", "A heart", "0x00, 0x66, 0xFF, 0xFF, 0xFF, 0x7E, 0x3C, 0x18"),
    ("smiley smile smiling happy emoji face", "A smiley", "0x3C, 0x42, 0xA5, 0x81, 0xA5, 0x99, 0x42, 0x3C"),
    ("sad", "A sad face", "0x3C, 0x42, 0xA5, 0x81, 0x99, 0xA5, 0x42, 0x3C"),
    ("arrow", "An arrow", "0x18, 0x3C, 0x7E, 0xFF, 0x18, 0x18, 0x18, 0x18"),
    ("cross x", "A cross", "0x81, 0x42, 0x24, 0x18, 0x18, 0x24, 0x42, 0x81"),
    ("square box frame", "A square", "0xFF, 0x81, 0x81, 0x81, 0x81, 0x81, 0x81, 0xFF"),
    ("check tick checkmark", "A check mark", "0x00, 0x01, 0x03, 0x06, 0x8C, 0xD8, 0x70, 0x20"),
];

/// Which figure is wanted, by its place in the list.
pub(super) fn figure_in(question: &str) -> Option<usize> {
    const AROUND: &str = "show shows display displays draw draws drawing put puts print make picture image icon symbol shape figure matrix max7219 8x8 dot led leds light lights module face mark on the a an of with and blink blinks blinking small";
    if question.len() > 120 || question.contains(['`', '{', '=']) {
        return None;
    }
    let words = words_in(question);
    let asks = words.first().is_some_and(|first| is_in(first, "is are will was has my does what which who where why"));
    if !has("matrix max7219 8x8", &words) || asks || has(REFUSED, &words) {
        return None;
    }
    // "A sad face" is not the one that smiles.
    let order = [2, 0, 1, 3, 4, 5, 6];
    let at = order.into_iter().find(|at| has(FIGURES[*at].0, &words))?;
    words.iter().all(|word| is_in(word, ASK) || is_in(word, AROUND) || is_in(word, FIGURES[at].0) || word == "sad").then_some(at)
}

pub(super) fn figure_made(at: usize, draft: &mut Draft) -> Made {
    let (_, name, rows) = FIGURES[at];
    draft.setup.push(format!("// One bit for each light, row by row: in binary, 0b0110_0110 are two pairs of lights.\nconst FIGURE: [u8; 8] = [{rows}];"));
    draft.take("let mut lights = Max7219::new({1}, {2}, {3});", "LED matrix", "matrix", false);
    draft.say("If it lies on its side, turn the matrix round: the makers do not agree which side is up.");
    let mut code = draft.setup.clone();
    code.push("lights.brightness(2);  // from 0 to 15\nlights.show(FIGURE);".into());
    Made { title: format!("{name} on the light matrix"), voice: "wish-set", code: code.join("\n"), lesson: "an-led-matrix" }
}

/// One program is enough: they differ in eight numbers.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    vec![("a heart on the light matrix".to_string(), figure_made(0, &mut Draft::on(on)).code)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_stands_on_the_matrix() {
        for (question, title) in [
            ("led matrix show a heart", "A heart on the light matrix"),
            ("show a smiley face on the 8x8 led matrix", "A smiley on the light matrix"),
            ("draw a sad face on the max7219", "A sad face on the light matrix"),
        ] {
            let at = figure_in(question).unwrap_or_else(|| panic!("{question}: nothing"));
            let made = figure_made(at, &mut Draft::default());
            assert_eq!(made.title, title, "{question}");
            assert!(made.code.contains("lights.show(FIGURE);"), "{}", made.code);
        }
        assert!(FIGURES.iter().all(|(.., rows)| rows.matches("0x").count() == 8));
        for question in ["what is an led matrix", "scroll text on the led matrix", "my led matrix shows nothing"] {
            assert!(figure_in(question).is_none(), "{question}");
        }
    }
}
