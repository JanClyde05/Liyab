//! "Go into deep sleep for ten minutes", "wake up every five minutes and read the temperature", "sleep between the readings":
//! the board does its work, sleeps, and begins again.
//!
//! Round 24, 27 December 2026. Of 2,870 wishes 75 were about sleep, more than about any other thing the libraries had no word
//! for. Half of them are to be woken by a clock, and these get their lines. To be woken by a button or a sensor is a matter of
//! the pins of each chip, and the note on sleep tells of it.

use super::*;
use crate::boards::Family;

const SLEEPS: &str = "sleep sleeps sleeping asleep wake wakes waking wakeup wakeups awake";
/// What may stand round the sleep and asks for nothing more.
const AROUND: &str = "go goes going put puts enter enters into in mode modes state low power deep deeply up again back long time later now of by on with timer timers \
    clock internal until done is are cycle cycles interval turn everything off out between then restart restarts again start starts program once run runs first itself and to \
    save saves saving battery batteries energy consumption current use uses hit hits stay stays while short nap rest rests esp chip every each for rtc \
    after before processor microcontroller machine board device system";
/// Work that nobody names: it is done before the board sleeps, and stands above the line.
const WORK: &str = "read reads reading readings measure measures measurement measurements send sends sending data work works job task do does its thing code loop check checks \
    checking sensor sensors value values sample samples blink blinks blinking";
/// To be woken by something else than the clock, or to keep something through the sleep.
const NOT_BY_THE_CLOCK: &str = "button press pressed presses pushing push pin gpio pir motion movement moves moved trigger triggers triggered touch vibration door knock knocks sound \
    dark bright signal keep keeps memory ram remember wifi bluetooth why how much draw draws drain drains last lasts difference vs or better best what does wont not fails problem \
    interrupt interrupts log";

pub(super) struct Asleep {
    seconds: Option<u32>,
    /// What is read and shown each time, where the wish names it.
    shown: Option<Shown>,
}

/// Whether the words speak of sleep, or of saving power by a mode.
fn is_about_sleep(words: &[String]) -> bool {
    has(SLEEPS, words) || is_said("low + power + mode modes state|save saves saving + power battery energy + microcontroller chip board device machine", words)
}

pub(super) fn sleep_in(question: &str) -> Option<Asleep> {
    if question.len() > 140 || question.contains(['`', '{', '=', ';', '?']) {
        return None;
    }
    let mut words = words_in(question);
    // "Light sleep" goes on where it stopped, and that is another thing.
    let is_light_sleep = words.windows(2).any(|pair| pair[0] == "light" && is_in(&pair[1], SLEEPS));
    let is_a_question = words.first().is_some_and(|first| is_in(first, "is are does did will was has my what why which when if"))
        || words.windows(2).any(|pair| pair[0] == "how" && is_in(&pair[1], "long much many often deep low"));
    // "Wake on the timer interrupt" is the clock again.
    let by_the_clock = has("timer timers clock rtc", &words);
    let is_refused = words.iter().any(|word| is_in(word, NOT_BY_THE_CLOCK) && !(by_the_clock && is_in(word, "interrupt interrupts trigger triggers")) && word != "how");
    // "Sleep for a while" is a length, and "save power while the battery is low" waits for something.
    let is_while = words.iter().position(|word| word == "while").is_some_and(|at| at + 1 < words.len());
    if words.len() > 20 || !is_about_sleep(&words) || is_light_sleep || is_a_question || is_refused || is_while || has("when if whenever", &words) {
        return None;
    }
    // A task of an executor waits, and a loop that sleeps waits as well. "Wake up time" and "sleep modes" are asked of a datasheet.
    let has_a_reason = has("deep deeply battery batteries power energy", &words);
    let is_of_a_datasheet = has("modes", &words)
        || has("consumption", &words) && !has("save saves saving reduce lower", &words)
        || words.windows(2).any(|pair| is_in(&pair[0], "wake wakeup up") && pair[1] == "time");
    if has("task tasks thread threads", &words) || has("loop", &words) && !has_a_reason || is_of_a_datasheet {
        return None;
    }
    let times = take_times(&mut words)?;
    let lengths: Vec<u32> = [times.every, times.lasts, times.after].into_iter().flatten().collect();
    if lengths.len() > 1 || times.count.is_some_and(|count| count != 1) {
        return None;
    }
    let length = lengths.first().copied();
    // "Sleep for 1 second" is a wait in the words of Python, and so is all that is shorter than a second.
    const IS_MEANT: &str = "deep deeply battery batteries power energy wake wakes waking wakeup low mode interval between board chip esp microcontroller device machine timer cycle";
    let is_a_wait = length.is_some_and(|length| length < 1000 || length % 1000 != 0 || length < 60_000 && !has(IS_MEANT, &words));
    // "I need to sleep now" may be said of oneself, and "how to wake up" asks what wakes a board: a note tells of the clock and the pins.
    let is_of_the_board = has(IS_MEANT, &words) || has("it program sketch", &words) || pins::names_a_board(question);
    let is_only_woken = has("wake wakes waking wakeup wakeups", &words) && !by_the_clock;
    if is_a_wait || length.is_none() && (!is_of_the_board || is_only_woken) {
        return None;
    }
    let seconds = length.map(|length| length / 1000);
    let is_known = |word: &String| is_in(word, ASK) || is_in(word, SLEEPS) || is_in(word, AROUND);
    if words.iter().all(|word| is_known(word) || is_in(word, WORK)) {
        return Some(Asleep { seconds, shown: None });
    }
    // "Read the temperature, then sleep": what does not speak of sleep names what is read.
    let parts: Vec<&[String]> = words.split(|word| is_in(word, "and then before to")).filter(|part| !part.is_empty()).collect();
    let mut shown = None;
    for part in parts {
        if part.iter().all(is_known) {
            continue;
        }
        if shown.is_some() || part.iter().any(|word| is_in(word, SLEEPS)) {
            return None;
        }
        shown = Some(reading_in(&part.join(" ")).filter(|shown| shown.times == Times::default() && !shown.is_once)?);
    }
    Some(Asleep { seconds, shown })
}

/// "deep_sleep(600);  // 10 minutes".
fn sleep_line(seconds: u32) -> String {
    let said = if seconds < 60 { "seconds".to_string() } else { as_said(seconds * 1000) };
    format!("deep_sleep({seconds});  // {said}, then the program begins again at its first line")
}

pub(super) fn sleep_made(asleep: &Asleep, draft: &mut Draft) -> Made {
    let seconds = asleep.seconds.unwrap_or(10);
    let is_an_esp = draft.board.as_ref().is_none_or(|board| matches!(board.family, Family::EspRiscv | Family::EspXtensa));
    let (code, title) = match &asleep.shown {
        Some(shown) => {
            let made = shown_there(shown, draft);
            (asleep_after(&made.code, seconds), format!("{}, and then the board sleeps", made.title))
        }
        None => {
            let work = "// What the board does each time it wakes stands here: measure, tell, send.\nprintln!(\"awake\");".to_string();
            (joined(&[work, sleep_line(seconds)]), format!("Awake for a moment, then asleep for {}", as_said(seconds * 1000)))
        }
    };
    if asleep.seconds.is_none() {
        draft.say("For how long you did not say: 10 seconds stand here, so that you see it begin again.");
    }
    draft.say(if is_an_esp {
        "Over the USB of the chip the Serial tab loses the port while the board sleeps. To upload the next sketch, hold BOOT while you plug the cable in."
    } else {
        "This chip only waits for that long and begins again: the libraries have no sleep for it yet, and it saves nothing."
    });
    draft.notes.extend(["sleep", "kept-in-sleep"]);
    Made { title, voice: "wish-sleep", code: code.trim_end().to_string(), lesson: if is_an_esp { "deep-sleep" } else { "time-and-printing" } }
}

/// The lines of a reading, with the sleep in the place of the wait that ends each round. A reading that may fail is asked again
/// inside the loop. Any other is read once, and needs none.
fn asleep_after(code: &str, seconds: u32) -> String {
    // The loop of the program itself: one that waits for a display that is not there stands farther in.
    let begins = if code.starts_with("loop {\n") { Some(0) } else { code.rfind("\nloop {\n").map(|at| at + 1) };
    let (above, round) = begins.map_or((code, ""), |at| (&code[..at], &code[at + "loop {\n".len()..]));
    let round = round.trim_end().strip_suffix('}').unwrap_or(round);
    let mut lines: Vec<&str> = round.lines().collect();
    if lines.last().is_some_and(|line| line.trim_start().starts_with("wait_ms(")) {
        lines.pop();
    }
    if lines.iter().any(|line| line.contains("continue")) {
        let body: String = lines.iter().map(|line| format!("{line}\n")).collect();
        return format!("{above}loop {{\n{body}    {}\n}}", sleep_line(seconds));
    }
    let body: String = lines.iter().map(|line| format!("{}\n", line.strip_prefix("    ").unwrap_or(line))).collect();
    format!("{above}{body}{}", sleep_line(seconds))
}

/// For whoever builds them all: the sleep by itself, and behind every reading that is told or shown.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let mut programs = vec![("sleep".to_string(), sleep_made(&Asleep { seconds: Some(600), shown: None }, &mut Draft::on(on)).code)];
    for place in pieces().place.iter().filter(|place| matches!(place.name.as_str(), "in the Serial tab" | "on the OLED")) {
        for reading in pieces().reading.iter().filter(|reading| goes_there(reading, place)) {
            let shown = Shown { reading, place, times: Times::default(), is_large: false, pin: None, is_once: false, range: None };
            let mut draft = Draft::on(on);
            let made = sleep_made(&Asleep { seconds: Some(600), shown: Some(shown) }, &mut draft);
            // A keypad and a display want more pins than there are, and no such program is given.
            if !draft.is_crowded {
                programs.push((format!("{} ({}) {}, then sleep", reading.name, reading.part, place.name), made.code));
            }
        }
    }
    programs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<Answer> {
        answer(question, boards::find("esp32-c3-supermini").unwrap())
    }

    #[test]
    fn a_board_that_sleeps_by_the_clock_gets_its_lines() {
        for (question, title, pieces) in [
            ("go into deep sleep for ten minutes", "Awake for a moment, then asleep for 10 minutes", &["deep_sleep(600);  // 10 minutes"][..]),
            ("wake the microcontroller up every five minutes.", "Awake for a moment, then asleep for 5 minutes", &["deep_sleep(300);"][..]),
            ("i need a sleep interval of ten seconds.", "Awake for a moment, then asleep for 10 seconds", &["deep_sleep(10);  // seconds"][..]),
            ("deep sleep for one hour then restart", "Awake for a moment, then asleep for 1 hour", &["deep_sleep(3600);"][..]),
            ("make it wake up once every day", "Awake for a moment, then asleep for 24 hours", &["deep_sleep(86400);"][..]),
            ("let it sleep to save battery", "Awake for a moment, then asleep for 10 seconds", &["deep_sleep(10);"][..]),
            ("enter a low power state now please.", "Awake for a moment, then asleep for 10 seconds", &["deep_sleep(10);"][..]),
            ("sleep for three minutes between readings.", "Awake for a moment, then asleep for 3 minutes", &["deep_sleep(180);"][..]),
            ("go to sleep and wake on timer", "Awake for a moment, then asleep for 10 seconds", &["deep_sleep(10);"][..]),
            ("how do i put the esp32 to sleep", "Awake for a moment, then asleep for 10 seconds", &["deep_sleep(10);"][..]),
            ("how to use esp32 rtc to wake", "Awake for a moment, then asleep for 10 seconds", &["deep_sleep(10);"][..]),
            ("read the temperature then sleep for 10 minutes", "The temperature in the Serial tab, and then the board sleeps", &["deep_sleep(600);"][..]),
            ("show the soil moisture on the oled then sleep for an hour", "The soil moisture on the OLED, and then the board sleeps", &["    loop {\n        wait_ms(1000);", "deep_sleep(3600);"][..]),
            ("wake up every ten minutes to read the soil moisture", "The soil moisture in the Serial tab, and then the board sleeps", &["deep_sleep(600);"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
            assert!(!told.more.contains("wait_ms(600_000)"), "{question}\n{}", told.more);
        }
        let on_a_pico = answer("sleep for ten minutes", boards::find("pico").unwrap()).unwrap();
        assert!(on_a_pico.also.contains("only waits for that long"), "{}", on_a_pico.also);
    }

    #[test]
    fn what_wakes_it_otherwise_is_left_to_the_note() {
        for question in [
            "wake up when i press the button",
            "wake up when pin 2 goes low",
            "wake up on pir motion sensor",
            "go to sleep and keep ram data",
            "deep sleep until a pin changes state",
            "why does it not wake up from deep sleep",
            "how much power does deep sleep save",
            "what is deep sleep",
            "how long can it sleep on a battery",
            "put it into light sleep",
            "sleep for 200 ms",
            "how do i sleep for 1 second",
            "how to make a task sleep",
            "need sleep for loop",
            "Please help me sleep",
            "i want to sleep now",
            "how to wake up",
            "how do i wake the chip up after it goes to sleep",
            "ESP32 wake up time after deep sleep",
            "esp32 sleep modes for battery",
            "Deep sleep mode consumption of PIC",
            "Can I put the light to sleep to save power",
            "save power by turning off wifi",
            "please save power while battery low",
            "turn off leds to save power",
        ] {
            assert!(on(question).is_none(), "{question}: {}", on(question).unwrap().title);
        }
    }
}
