//! Half of a wish: what sets it off is known and what is to be done is not, or the other way round.
//!
//! Round 24, 27 December 2026. "Add a button to start the animation", "fade the light when i go to bed": the one half has its
//! lines, and of the other she has never heard. Of 388 sealed wishes she had nothing to say to one in eight. Now she puts together
//! what she knows, says what stands in the place of the rest, and shows the notes that come near below it. It is asked only where
//! no note is sure (`tutor.rs`).

use super::*;

/// What somebody can be told to do. A sentence that begins with another word tells of something.
const VERBS: &str = "activate add adjust animate announce arm ask begin brighten bring call capture change charge check choose clear click close collect connect \
    continue count create cycle deactivate decrease dim disable disarm display draw drive drop empty enable end erase feed fill find flash flip follow freeze \
    go grab greet hide hold increase jump kill launch lift load lock log loop lower make mark measure move mute next notify open pause pick play post power prevent \
    pull push put raise randomize read record release reset resume reverse roll rotate run save scan scroll seal select send set share shift show shuffle shut skip \
    slide slow snooze sort speak speed spin spray start stop store swap sweep swing switch take tilt toggle track turn type unlock update upload use vibrate \
    warn wave wipe zoom";
/// To sleep and to wake is a matter of the chip, and has a note of its own.
const OF_THE_CHIP: &str = "sleep sleeping wake awake asleep wifi internet reboot power webpage server mqtt bluetooth";
/// What happens inside of a program or a network, or what the program does itself: no button stands in for those. And neither does
/// it for another press, or for two things at once.
const OF_SOFTWARE: &str = "timer clock hour time strikes chimes hangs wakes wake finishes finished done stuck and or button press pressed pressing click clicked presses \
    motor servo relay pump fan buzzer beeps sounds led light lamp screen display reading counting waiting running playing sensor sensors triggers triggered error errors code compile compiles compiler upload uploads program sketch function variable value packet wifi internet server request website web page \
    mqtt bluetooth usb board esp32 pico reset restart boots crash crashes memory interrupt task loop thread library cargo rust version update number string character \
    array list equal equals true false count counter compiled built";

/// The two parts of a wish: the words of the deed, and those of what sets it off.
struct Parts {
    deed: Vec<String>,
    cause: Vec<String>,
}

/// Every way to take a wish apart, the likeliest first.
fn parts_of(words: &[String]) -> Vec<Parts> {
    let is_filler = |words: &[String]| words.iter().all(|word| is_in(word, ASK));
    let mut found = Vec::new();
    if let Some(at) = words.iter().position(|word| matches!(word.as_str(), "when" | "while")) {
        if !is_filler(&words[..at]) {
            found.push(Parts { deed: words[..at].to_vec(), cause: words[at + 1..].to_vec() });
        } else {
            // "When i press the button start the game": the second half begins with what is to be done.
            for cut in at + 2..words.len() {
                if is_in(&words[cut], VERBS) || words[cut] == "then" {
                    found.push(Parts { deed: words[cut..].to_vec(), cause: words[at + 1..cut].to_vec() });
                }
            }
        }
        return found;
    }
    // "Add a button to reset the timer", "use a switch to start the game".
    if let Some(at) = words.iter().position(|word| word == "to").filter(|at| has("button switch sensor remote", &words[..*at])) {
        let from = words[..at].iter().take_while(|word| is_in(word, ASK) || is_in(word, "put add take connect")).count();
        found.push(Parts { deed: words[at + 1..].to_vec(), cause: words[from..at].to_vec() });
    }
    found
}

/// The words of a deed as they stand in the wish, from what is to be done on.
fn said_of(deed: &[String]) -> Option<String> {
    let from = deed.iter().position(|word| !is_in(word, ASK) || is_in(word, "make set check create"))?;
    let words = &deed[from..];
    let is_an_order = is_in(&words[0], VERBS) && (2..=9).contains(&words.len());
    let is_plain = words.iter().all(|word| word.chars().all(|sign| sign.is_ascii_alphanumeric() || sign == '-' || sign == '.'));
    (is_an_order && is_plain && !has(OF_THE_CHIP, words)).then(|| words.join(" "))
}

/// The program for the half that is known, with what stands in for the other.
pub(in crate::tutor) fn half_known(question: &str, chosen: &Board) -> Option<Answer> {
    if question.len() > 140 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let board = meant(question, chosen)?;
    let question = without_its_name(question).unwrap_or(question);
    let mut words = words_in(question);
    without_else(&mut words);
    let is_no_order = words.first().is_some_and(|first| is_in(first, "is are will was has my why what which who does did the it if how can could should"));
    if words.len() > 20 || is_no_order || has(REFUSED, &words) || means_another_thing(&words) || !pinned::labels_in(question).is_empty() {
        return None;
    }
    let mut answer = parts_of(&words).iter().find_map(|parts| without_a_deed(parts, board).or_else(|| without_a_cause(parts, board)))?;
    if board.id == chosen.id {
        answer.practice = coach::practice(&answer, chosen);
    }
    Some(answer)
}

/// What sets it off is known: a line to the computer stands where the rest goes.
fn without_a_deed(parts: &Parts, board: &Board) -> Option<Answer> {
    let caused = cause_in(&parts.cause)?;
    let said = said_of(&parts.deed)?;
    if deeds_in(&parts.deed, false).is_some() {
        return None;
    }
    let mut draft = Draft { board: Some(*board), named: pinned::all_in(&parts.cause), text: Some(said.clone()), ..Draft::default() };
    let wish = Wish { caused: Some(caused), deeds: vec![Deed::of(Thing::Print, Act::Once)], ..Wish::default() };
    let mut made = made(&wish, &mut draft)?;
    let title = made.title.split_once(", ").map(|(when, _)| format!("{when}: {said}"))?;
    if draft.hears_lines || title.chars().count() > 72 {
        return None;
    }
    made.title = title;
    // The remark stands as far in as the line it is about.
    let marked = |line: &str| {
        let set_in = &line[..line.len() - line.trim_start().len()];
        format!("{set_in}// Your own lines for this go here.\n{line}")
    };
    made.code = made.code.lines().map(|line| if line.trim_start().starts_with("println!(") { marked(line) } else { line.to_string() }).collect::<Vec<_>>().join("\n");
    draft.say(&format!("What it takes to {said} I cannot say from this. A line in the Serial tab stands in its place, so that you see that the rest works."));
    Some(told(made, draft, board))
}

/// What is to be done is known: the button of the board stands in for what sets it off.
fn without_a_cause(parts: &Parts, board: &Board) -> Option<Answer> {
    let mut deed_words = parts.deed.clone();
    let times = take_times(&mut deed_words)?;
    let deeds = deeds_in(&deed_words, false)?;
    let is_plain = parts.cause.iter().all(|word| word.chars().all(|sign| sign.is_ascii_alphanumeric() || sign == '-' || sign == '.'));
    let has_no_part = !parts.cause.is_empty() && parts.cause.len() <= 9 && is_plain && !has(OF_SOFTWARE, &parts.cause) && cause_in(&parts.cause).is_none();
    let has_other_times = times.every.is_some() || times.after.is_some();
    // Two things at once, or the opposite of something that is on: too much is guessed then.
    if !has_no_part || has_other_times || deeds.iter().any(|deed| matches!(deed.act, Act::Off | Act::Both) || deed.thing == Thing::Unnamed) {
        return None;
    }
    let press = pieces().cause.iter().find(|cause| cause.name == "press")?;
    let caused = Caused { cause: press, limit: None, back: None, upper: None, thing: "door".into(), held_for: None, pin: None, is_a_moment: false };
    let mut draft = Draft { board: Some(*board), named: pinned::all_in(&deed_words), ..Draft::default() };
    let made = made(&Wish { caused: Some(caused), deeds, times, ..Wish::default() }, &mut draft)?;
    let when = parts.cause.join(" ");
    draft.say(&format!("I know no part that tells \"{when}\", so the button stands in for it: press it, and see whether the rest does what you want. What tells it goes in its place."));
    Some(told(made, draft, board))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_known_of_a_wish_gets_its_lines() {
        let on = |question: &str| half_known(question, boards::find("esp32-c3-supermini").unwrap());
        for (question, title, piece, told) in [
            ("add a button to start the animation", "When the button is pressed: start the animation", "// Your own lines for this go here.", "What it takes to start the animation"),
            ("when i press the button reset the timer", "When the button is pressed: reset the timer", "println!(\"reset the timer\");", "stands in its place"),
            ("change the pattern when somebody walks by", "When somebody moves: change the pattern", "motion.is_high()", "I cannot say from this"),
            ("make the light fade slowly when i go to bed", "When the button is pressed, the light fades in or out", "board.button.was_pressed()", "I know no part that tells \"i go to bed\""),
            ("beep three times when the game is over", "When the button is pressed, it beeps 3 times", "for _ in 0..3", "the button stands in for it"),
        ] {
            let half = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(half.title, title, "{question}");
            assert!(half.more.contains(piece), "{question}: {piece}\n{}", half.more);
            assert!(half.also.contains(told), "{question}: {}", half.also);
            assert!(half.practice.is_some(), "{question}");
        }
        for question in [
            // The whole of it is known, and another place in the program answers.
            "beep when i press the button",
            // Nothing is asked for, something is wrong, or it happens in the program itself.
            "the led blinks when i press the button",
            "my board resets when the motor starts",
            "why does it beep when i go to bed",
            "restart the board when the wifi drops",
            "what happens when i press the button",
            "do not start the animation when i press the button",
            "how do i start the animation when i press the button",
        ] {
            assert!(on(question).is_none(), "{question}: {}", on(question).unwrap().title);
        }
    }
}
