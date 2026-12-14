//! Local, retrieval-based tutor. The sparse model is fitted once on the bundled
//! examples and lesson text. No sketch, diagnostic or prompt enters the training
//! data. A reply is an authored note or a fact from the current IDE state.
use crate::project::{KIT_BOARD_GROUP, KIT_LIBRARIES, LIBRARIES};
use crate::{boards::Board, debug, explain, kit_guide, lessons, runner::Diagnostic};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

pub struct Context<'a> {
    pub board: &'a Board,
    pub source: &'a str,
    pub help: Option<&'a explain::Help>,
    pub problem: Option<&'a Diagnostic>,
    pub lesson: Option<(&'static lessons::Lesson, usize)>,
}

#[derive(Clone, Debug, Default)]
pub struct Answer {
    pub title: String,
    pub text: String,
    pub line: Option<usize>,
    pub lesson: Option<&'static str>,
    pub library: Option<usize>,
    /// The Liyab library the answer is about, counted as the Libraries list counts them.
    pub kit: Option<usize>,
    pub simulate: bool,
    pub show_board: bool,
}

impl Answer {
    fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            ..Self::default()
        }
    }

    fn lesson(mut self, id: &'static str) -> Self {
        self.lesson = Some(id);
        self
    }
}

#[derive(Clone, Copy, Debug)]
enum Intent {
    Led,
    Board,
    Speed,
    Trace,
    Error,
    Crate(usize),
    Step(&'static lessons::Lesson, usize),
    Note(&'static str, &'static str, Option<&'static str>),
}

// Short utterances work better than a paragraph for a three-word question.
// All suggestions name real lessons, not titles from the planned outline.
const EXAMPLES: &[(Intent, &str)] = &[
    (Intent::Led, "led|light pin|pin number|which GPIO|led reversed|led backwards|active low|polarity|why led dark|blink led"),
    (Intent::Board, "board|which chip|target|pinout|pin map|which board|does this board work|support"),
    (Intent::Speed, "blink faster|blink slower|blink speed|speed up blinking|change delay|change speed|delay_ms|delay_millis|timing|timer|milliseconds|delay"),
    (Intent::Trace, "this sketch|explain code|how program works|walk through|execution order|debug|breakpoint|simulate|where jumps|trace"),
    (Intent::Error, "error|fix compiler|fix build|red text|compile failed|why build fails|won't compile"),
    (Intent::Note("Move or lend?", "Passing a pin by value transfers it. If the caller needs the pin again, let the helper take &mut Output and pass &mut led. The borrow ends after its last use.", Some("lending-the-light")),
        "borrow|borrowing|mutable reference|lend|mut output|borrow checker|ampersand"),
    (Intent::Note("One owner for the pin", "A peripheral handle normally has one owner. Moving it prevents two parts of your program from independently reconfiguring the same pin. Borrow it when you only need temporary access.", Some("who-owns-the-pin")),
        "ownership|owner|moved|moved value|move pin|use twice"),
    (Intent::Note("No operating system", "#![no_std] opts out of linking Rust's standard library automatically. You still have core, including slices, iterators and Option. Choose a fixed-capacity collection if you have no allocator.", Some("your-first-light")),
        "bare metal|no_std|no std|standard library|allocator|no operating system"),
    (Intent::Note("Rust libraries", "Open Libraries. The Liyab libraries are short words for the board and 25 parts: one line at the top of a sketch, use liyab::prelude::*;, brings them all in, and each has an example. The crates from crates.io are on the same list: choose one and add it. Liyab keeps the dependency with your sketch and supplies the version to Cargo. Verify builds it. The first download may need internet.", None),
        "add library|libraries|install crate|dependencies|cargo toml|library manager|liyab libraries|include library|import library"),
    (Intent::Note("Check before writing", "Verify compiles for the selected board without changing it. Upload writes firmware and replaces the previous program. A clean build cannot confirm that the wiring works.", Some("what-liyab-is")),
        "verify|upload|flash firmware|cargo build|compile|first program|start here"),
    (Intent::Note("Button inputs", "With a pull-up, an open switch reads high. A button connecting the input to ground makes it read low. For one event per press, detect the transition and suppress contact bounce.", Some("a-button")),
        "button|boot|pull up|input|debounce|pressed low"),
    (Intent::Note("A serial conversation", "Start with Hello. The board writes a line with println! and the monitor displays it. Check that the selected port belongs to this board and that no other monitor holds it.", Some("the-chip-talks-back")),
        "serial|monitor|uart|println|print text|serial output"),
    (Intent::Note("Give other tasks a turn", "An async task yields when it awaits something that is not ready yet. A blocking delay can hold up other tasks on that executor. Use an async timer and await it.", Some("two-things-at-once")),
        "await|async|embassy|two tasks|concurrency|executor|async timer"),
    (Intent::Note("ESP-NOW", "Two ESP devices can exchange short messages directly without a router. Start with matching radio channels and a tiny payload. Use an application acknowledgement if you need to know the receiver acted on a message.", Some("boards-that-talk")),
        "espnow|radio without router|peer to peer|direct radio|send packet|two boards"),
    (Intent::Note("Joining Wi-Fi", "Connecting to the access point and getting an IP address are separate steps. Confirm both before starting a network service. Keep network credentials out of shared sketches.", Some("joining-wifi")),
        "wifi|access point|ssid|dhcp|network address|join network"),
    (Intent::Note("WebSocket or HTTP?", "An HTTP request gets a response. A WebSocket connection stays open so either end can send updates. For a live sensor graph, first get an IP address, then add a bounded message buffer and reconnect handling. The Wi-Fi lesson covers the first step.", Some("joining-wifi")),
        "websocket|websockets|live graph|browser updates|web socket"),
    (Intent::Note("A small web server", "After Wi-Fi and IP setup, a server listens for a connection, reads a bounded request and sends a response. Start with a read-only status page. The Wi-Fi lesson covers joining the network, not the server itself.", Some("joining-wifi")),
        "http|webserver|web server|status page|http server|serve a page"),
    (Intent::Note("I2C", "SDA carries data and SCL carries the clock. Drivers need the device address and an I2C bus. Check the module's voltage and whether it already has pull-ups before wiring it.", None),
        "i2c|sda|scl|two wire bus"),
    (Intent::Note("SPI", "A controller supplies the clock and selects a peripheral. Check its clock mode, bit order and the chip-select pin against the device datasheet. A shared bus needs a separate select for each ordinary SPI device.", None),
        "spi|mosi|miso|clock polarity|chip select"),
    (Intent::Note("Pulse width", "PWM repeats a high and low output. Duty cycle is the fraction of the period spent high. An active-low LED is lit during the opposite part of the cycle.", None),
        "pwm|duty cycle|dim led|brightness"),
    (Intent::Note("Make the type fit", "Choose a type that covers the sensor's full range. u8 stores 0 through 255. For a larger unsigned sample, try u16. Use a checked conversion when narrowing.", Some("numbers-have-sizes")),
        "u8|u16|overflow|number size|integer type|type conversion"),
    (Intent::Note("A name for a value", "A let binding cannot be reassigned unless it is mutable. Use let mut count = 0; when you intend to change count. Mutability and ownership are separate questions.", Some("names-for-values")),
        "mut|let|immutable|variable|reassign|mutable binding"),
    (Intent::Note("Functions", "A function names a job. fn twice(x: u16) -> u32 { u32::from(x) * 2 } returns its last expression. The conversion happens before the multiplication.", Some("functions")),
        "functions|function|fn|return value|parameter"),
    // The shelf on how a microcontroller works. Each says in a few sentences what its
    // lesson shows on a chip.
    (Intent::Note("A register", "A register is a row of switches at one address inside the chip: thirty-two of them on these boards. Some you set, and the chip acts on them. Others the chip sets, and you read them. The pins, the timers and the radio are all worked through registers. A sensor has registers of its own, which are reached over its bus.", Some("a-register-is-a-row-of-switches")),
        "register|registers|what is a register|memory mapped register|peripheral register|row of switches|gpio register"),
    (Intent::Note("Writing to an address", "A register is reached by its address: a raw pointer, and write_volatile or read_volatile on it. Volatile means do it now, every time and exactly once: the compiler may not skip a write that nothing seems to read, or read once and remember. It stands inside unsafe, because Rust cannot check that the address is right. The libraries do the same underneath.", Some("blink-with-no-hal")),
        "volatile|read volatile|write volatile|raw pointer|write to address|write address without library|address directly|register by hand|without hal|no hal"),
    (Intent::Note("One bit at a time", "To set bit 3 of a row: row |= 1 << 3. To clear it: row &= !(1 << 3). To flip it: row ^= 1 << 3. To ask whether it is set: row & (1 << 3) != 0. Each of them changes or reads one bit and leaves the others as they were. Bits are counted from the right, beginning with 0.", Some("one-bit-at-a-time")),
        "set bit|clear bit|clear one bit|toggle bit|flip bit|test bit|one bit|bit mask|mask|bitwise|shift left|xor"),
];

fn terms(text: &str) -> BTreeSet<String> {
    text.to_ascii_lowercase()
        .replace("wi-fi", "wifi")
        .replace("esp-now", "espnow")
        .replace("esp now", "espnow")
        .replace("esp_now", "espnow")
        .replace("no_std", "nostd")
        .replace("no std", "nostd")
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| {
            !matches!(
                *word,
                "" | "i"
                    | "me"
                    | "we"
                    | "please"
                    | "you"
                    | "your"
                    | "my"
                    | "a"
                    | "an"
                    | "it"
                    | "what"
                    | "is"
                    | "why"
                    | "the"
                    | "of"
                    | "for"
                    | "in"
                    | "how"
                    | "does"
                    | "do"
                    | "did"
                    | "on"
                    | "to"
                    | "use"
                    | "using"
                    | "can"
                    | "and"
                    | "or"
                    | "about"
                    | "this"
                    | "with"
                    | "be"
                    | "that"
                    | "if"
                    | "at"
                    | "rust"
                    | "esp32"
                    | "lia"
                    | "explain"
                    | "make"
            )
        })
        .map(str::to_owned)
        .collect()
}

struct Model {
    weights: BTreeMap<String, f32>,
    samples: Vec<(BTreeSet<String>, Intent, f32)>,
}

impl Model {
    fn train() -> Self {
        let mut samples = Vec::new();
        for &(intent, questions) in EXAMPLES {
            for question in questions.split('|') {
                samples.push((terms(question), intent, 1.0));
            }
        }
        for (index, library) in LIBRARIES.iter().enumerate() {
            samples.push((terms(library.name), Intent::Crate(index), 1.0));
            samples.push((terms(library.blurb), Intent::Crate(index), 0.86));
        }
        for lesson in lessons::all() {
            samples.push((terms(&lesson.title), Intent::Step(lesson, 0), 0.9));
            for (i, step) in lesson.steps.iter().enumerate() {
                samples.push((terms(&step.say), Intent::Step(lesson, i), 0.8));
            }
        }
        // Inverse document frequency: a rare word such as 'peripheral' carries
        // more information than a word shared by many lessons.
        let mut weights = BTreeMap::new();
        for (words, _, _) in &samples {
            for word in words {
                *weights.entry(word.clone()).or_insert(0.0) += 1.0;
            }
        }
        for count in weights.values_mut() {
            *count = (1.0 + (samples.len() as f32 / *count).ln()).powi(2);
        }
        Self { weights, samples }
    }

    fn classify(&self, query: &BTreeSet<String>) -> Option<Intent> {
        let norm = |words: &BTreeSet<String>| {
            words
                .iter()
                .map(|s| self.weights.get(s).copied().unwrap_or(12.0))
                .sum::<f32>()
                .sqrt()
        };
        let length = norm(query);
        let mut best_score = 0.32;
        let mut best = None;
        for (sample, intent, bias) in &self.samples {
            let dot: f32 = sample.intersection(query).map(|s| self.weights[s]).sum();
            if dot == 0.0 {
                continue;
            }
            let score = dot * bias / (length * norm(sample));
            if score > best_score {
                best_score = score;
                best = Some(*intent);
            }
        }
        best
    }
}

fn for_help(help: &explain::Help, problem: Option<&Diagnostic>) -> Answer {
    let tip = help.try_this.first().copied().unwrap_or("");
    Answer {
        line: problem
            .filter(|d| d.in_sketch && d.line != 0)
            .map(|d| d.line),
        lesson: help.lesson,
        ..Answer::new(help.title, format!("{} {tip}", help.means))
    }
}

/// Explain the actual sampled operation, including button events. Re-running a
/// sketch from its first line would lose the branch the student just selected.
pub fn explain_step(trace: &debug::Trace, index: usize, board: &Board) -> Option<Answer> {
    let frame = trace.frames.get(index)?;
    let mut parts = vec![format!(
        "Line {}: {}.",
        frame.line,
        frame.effect.trim_end_matches('.')
    )];
    if let (Some(led), Some(on)) = (board.led.as_ref(), frame.led) {
        let level = if on == led.lit_when_low {
            "LOW"
        } else {
            "HIGH"
        };
        let state = if on { "on" } else { "off" };
        parts.push(format!("{} is {level}, so the LED is {state}.", led.pin));
    }
    if let Some(next) = trace.frames.get(index + 1) {
        let action = if next.line < frame.line {
            "Execution goes back to"
        } else {
            "Next:"
        };
        parts.push(format!(
            "{action} line {}: {}.",
            next.line,
            next.effect.trim_end_matches('.')
        ));
    } else if !trace.end.is_empty() {
        parts.push(trace.end.clone());
    }
    Some(Answer {
        line: Some(frame.line),
        ..Answer::new(
            format!("Step {} · {} ms", index + 1, frame.ms),
            parts.join(" "),
        )
    })
}

fn sketch(cx: &Context<'_>, line: Option<usize>) -> Answer {
    let trace = match debug::trace(cx.source, cx.board, &[]) {
        Ok(trace) => trace,
        Err(reason) => return Answer::new("Outside the simulator", reason),
    };
    let first = match line {
        Some(number) => trace.frames.iter().position(|f| f.line == number),
        None => (!trace.frames.is_empty()).then_some(0),
    };
    let Some(start) = first else {
        return Answer::new(
            "No simulated step here",
            format!("That line was not visited in this trace. {}", trace.end),
        );
    };
    let actions: Vec<_> = trace.frames[start..]
        .iter()
        .take(3)
        .map(|f| format!("Line {}: {}", f.line, f.effect))
        .collect();
    Answer {
        line: Some(trace.frames[start].line),
        simulate: true,
        ..Answer::new("Your sketch · simulation", actions.join("\n"))
    }
}

fn source_line(source: &str, needle: &str) -> Option<usize> {
    source
        .lines()
        .position(|s| s.split("//").next().is_some_and(|s| s.contains(needle)))
        .map(|i| i + 1)
}

pub fn ask(question: &str, cx: Context<'_>) -> Answer {
    static MODEL: OnceLock<Model> = OnceLock::new();
    let terms = terms(question);
    if let Some(code) = terms
        .iter()
        .find(|s| s.len() == 5 && s.starts_with('e') && s[1..].bytes().all(|c| c.is_ascii_digit()))
    {
        let code = code.to_ascii_uppercase();
        let matching = cx.problem.filter(|d| d.code.as_deref() == Some(&code));
        let message = matching.map(|d| d.message.as_str()).unwrap_or("");
        return match explain::of_code(&code, message) {
            Some(help) => for_help(&help, matching),
            None => Answer::new(
                "Unknown diagnostic",
                "I don't have that code in my local notes. Check the first error in Problems.",
            ),
        };
    }
    if terms.contains("line") {
        let line = terms.iter().find_map(|s| s.parse::<usize>().ok());
        if line.is_some() {
            return sketch(&cx, line);
        }
    }
    if terms.contains("step") || terms.contains("lesson") || terms.contains("hint") {
        if let Some((lesson, number)) = cx.lesson {
            if let Some(step) = lesson.steps.get(number) {
                let text = step
                    .task
                    .as_ref()
                    .or_else(|| step.quiz.as_ref().map(|q| &q.ask))
                    .unwrap_or(&step.say);
                return Answer {
                    line: step.focus.map(|pair| pair[0]),
                    ..Answer::new(format!("Step {} · {}", number + 1, lesson.title), text)
                };
            }
        }
    }
    // The Liyab libraries come first: a part or a word of theirs is answered from their
    // own source.
    if let Some(answer) = kit_answer(question) {
        return answer;
    }
    for (index, library) in LIBRARIES.iter().enumerate() {
        if terms.is_superset(&self::terms(library.name)) {
            return library_answer(index, cx.source);
        }
    }
    let intent = MODEL.get_or_init(Model::train).classify(&terms);
    let board = cx.board;
    match intent {
        Some(Intent::Crate(index)) => library_answer(index, cx.source),
        Some(Intent::Board) => {
            let support = if board.can_build() { board.about } else { board.lacks };
            Answer {
                show_board: true,
                ..Answer::new(board.name, format!("{} · {support}", board.chip))
            }
        }
        Some(Intent::Led) => {
            let Some(led) = board.led else {
                return Answer { show_board: true, ..Answer::new(board.name, "No LED pin is documented for this board in my local notes.") };
            };
            let kind = if led.on_board { "On-board LED" } else { "External LED with a resistor" };
            let level = if led.lit_when_low { "low" } else { "high" };
            let mut text = format!("{kind}: {}. Driving it {level} turns it on. The other level turns it off.", led.pin);
            // A sketch written with the Liyab libraries does not name the pin: it says
            // board.led, and the library knows the rest.
            let in_the_sketch = source_line(cx.source, led.pin).or_else(|| {
                let line = source_line(cx.source, "board.led")?;
                text.push_str(" In this sketch it is board.led: the Liyab libraries know the pin and which level lights it, so board.led.on() lights it on every board.");
                Some(line)
            });
            Answer {
                show_board: true,
                line: in_the_sketch,
                ..Answer::new(board.name, text).lesson("your-first-light")
            }
        }
        Some(Intent::Speed) => {
            let line = source_line(cx.source, "delay_millis(")
                .or_else(|| source_line(cx.source, "delay_ms("))
                .or_else(|| source_line(cx.source, "wait_ms("));
            let tip = if line.is_some() {
                "Try reducing the wait in the blink loop. With one toggle every 250 ms, the LED completes two cycles per second. Verify after editing."
            } else {
                "I didn't find a millisecond delay in this sketch. In Blink, the two waits control the on and off times. Shorter waits make the light blink faster."
            };
            Answer { line, simulate: line.is_some(), ..Answer::new("Blink timing",tip).lesson("your-first-light") }
        }
        Some(Intent::Trace) => sketch(&cx, None),
        Some(Intent::Error) => match cx.help {
            Some(help) => for_help(help, cx.problem),
            None => Answer::new("Check the current sketch", "Press Verify first, then ask about the first error. You can also enter a Rust error code, such as E0382."),
        },
        Some(Intent::Note(title, text, lesson)) => Answer { lesson, ..Answer::new(title, text) },
        Some(Intent::Step(lesson, i)) => Answer::new(format!("{} · step {}", lesson.title, i + 1), &lesson.steps[i].say).lesson(&lesson.id),
        None => Answer::new("I need one more clue", "I can look up a library, a compiler code or a topic from my lessons. Try ‘explain my sketch’, ‘line 21’ or ‘which LED pin?’"),
    }
}

/// A question that names a part of the Liyab libraries, or one of their words, is
/// answered from the source of the libraries: what the part needs, the lines that use it,
/// and what each of its words does.
fn kit_answer(question: &str) -> Option<Answer> {
    let asked: Vec<String> = question
        .to_ascii_lowercase()
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '!'))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect();
    // A crate of the same name is another thing, and has an answer of its own.
    let of_a_crate = ["crate", "crates", "cargo", "version", "dependency"];
    if asked.iter().any(|word| of_a_crate.contains(&word.as_str())) {
        return None;
    }
    // A word with an underscore or an exclamation mark names itself beyond doubt.
    for word in asked.iter().filter(|word| word.contains('_') || word.ends_with('!')) {
        let words = kit_guide::named(word);
        if !words.is_empty() {
            return Some(word_answer(&words));
        }
    }
    // The name of a part, as its library has it or as it is sold: servo, oled, sg90.
    let joined = asked.join("");
    for (index, library) in KIT_LIBRARIES.iter().enumerate() {
        if library.group == KIT_BOARD_GROUP {
            continue;
        }
        let word = library.word.to_ascii_lowercase();
        let by_name = if word.len() >= 5 {
            joined.contains(&word)
        } else {
            asked.contains(&word)
        };
        let by_number = asked.iter().any(|word| {
            word.len() >= 4 && word.bytes().any(|byte| byte.is_ascii_digit()) && library.known_as(word)
        });
        if by_name || by_number {
            return Some(part_answer(index));
        }
    }
    None
}

/// What one of the Liyab libraries is, in an answer.
fn part_answer(index: usize) -> Answer {
    let library = &KIT_LIBRARIES[index];
    let mut text = format!("{} It needs {}.", library.blurb, library.wires);
    if let Some(part) = kit_guide::part(library.word) {
        // What it needs beyond its wires is the second thing its source says of it.
        if let Some((_, needs)) = part.says.split_once("\n\n") {
            text.push(' ');
            text += &needs.replace("\n\n", " ");
        }
    }
    text += "\n\nIn a sketch, after the board is started:\n";
    text += library.sample;
    text += "\n\nIts words:";
    for word in kit_guide::words_of(library) {
        text += &format!("\n{}: {}", word.written, word.says.replace("\n\n", " "));
    }
    if LIBRARIES.iter().any(|lib| lib.name.eq_ignore_ascii_case(library.word)) {
        text += "\n\nThere is a crate of the same name as well, on the same list under Crates.";
    }
    Answer {
        kit: Some(index),
        ..Answer::new(format!("{} · a Liyab library", library.name), text)
    }
}

/// What a word of the Liyab libraries does, in an answer. A word that several parts have
/// is given for each of them.
fn word_answer(words: &[&'static kit_guide::Word]) -> Answer {
    let first = words[0];
    let text = words
        .iter()
        .map(|word| format!("{}\n{}", word.written, word.says))
        .collect::<Vec<_>>()
        .join("\n\n");
    let title = match (first.owner.as_str(), words.len()) {
        ("", _) => format!("{} · a word of the Liyab libraries", first.name),
        (owner, 1) => format!("{} · a word of {owner}", first.name),
        (_, count) => format!("{} · a word of {count} parts", first.name),
    };
    Answer {
        kit: kit_guide::library_of(&first.owner),
        ..Answer::new(title, text)
    }
}

fn library_answer(index: usize, source: &str) -> Answer {
    let lib = &LIBRARIES[index];
    let status = if lib.selected(source) {
        "This sketch already references it."
    } else {
        "Open the shelf to add it or copy an example."
    };
    Answer {
        library: Some(index),
        ..Answer::new(
            format!("{} {}", lib.name, lib.version),
            format!("{} {status}", lib.blurb),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boards, examples};

    #[test]
    fn explains_the_selected_visit_not_the_first_visit() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let source = examples::first(board).unwrap();
        let trace = debug::trace(&source, board, &[]).unwrap();
        let on = trace
            .frames
            .iter()
            .position(|f| f.led == Some(true))
            .unwrap();
        let answer = explain_step(&trace, on, board).unwrap();
        assert!(answer.text.contains("GPIO8 is LOW"));
        assert_eq!(answer.line, Some(trace.frames[on].line));
        assert!(explain_step(&trace, trace.frames.len(), board).is_none());
    }

    fn question(query: &str) -> Answer {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let source = examples::first(board).unwrap();
        ask(
            query,
            Context {
                board,
                source: &source,
                help: None,
                problem: None,
                lesson: None,
            },
        )
    }

    #[test]
    fn responds_to_the_current_sketch_and_board() {
        // A new sketch is written with the Liyab libraries: the answer names the pin of
        // the board all the same, and the line that says board.led.
        let led = question("Why is the LED inverted?");
        assert!(led.text.contains("GPIO8") && led.text.contains("low"));
        assert!(led.text.contains("board.led"), "{}", led.text);
        assert!(led.line.is_some());
        assert!(question("How can I speed up blinking?").line.is_some());
        assert!(question("Explain my sketch").simulate);
        assert!(!question("line 9999").simulate);
    }

    #[test]
    fn held_out_topic_wordings() {
        for (query, id) in [
            ("Is my pin moved?", "who-owns-the-pin"),
            ("How can I borrow this peripheral?", "lending-the-light"),
            ("Does ESP-NOW need a router?", "boards-that-talk"),
            ("Can a WebSocket push values?", "joining-wifi"),
            ("How do I await in Rust?", "two-things-at-once"),
            ("Is there an allocator on bare metal?", "your-first-light"),
            // The shelf on how a microcontroller works.
            ("What is a register inside the chip?", "a-register-is-a-row-of-switches"),
            ("Why must a write to a register be volatile?", "blink-with-no-hal"),
            ("How do I write to an address without a library?", "blink-with-no-hal"),
            ("How do I flip just one bit of a number?", "one-bit-at-a-time"),
            ("How do I clear one bit?", "one-bit-at-a-time"),
        ] {
            let reply = question(query);
            assert_eq!(reply.lesson, Some(id), "{query}: {reply:?}");
        }
    }

    #[test]
    fn shelf_is_searchable_without_networking() {
        for (index, library) in LIBRARIES.iter().enumerate() {
            // A part may have a Liyab library and a crate of one name. The Liyab library
            // comes first, and the crate is asked for as a crate.
            assert_eq!(
                question(&format!("How do I use the crate {}?", library.name)).library,
                Some(index),
                "{}",
                library.name
            );
        }
    }

    #[test]
    fn a_part_or_a_word_of_the_liyab_libraries_is_answered_from_their_source() {
        let servo = question("How do I use the servo?");
        assert_eq!(servo.title, "Servo · a Liyab library");
        assert_eq!(KIT_LIBRARIES[servo.kit.unwrap()].word, "Servo");
        assert!(servo.text.contains("It needs one pin."), "{}", servo.text);
        assert!(servo.text.contains("power it from 5 V"), "{}", servo.text);
        assert!(servo.text.contains("servo.turn_to(degrees: u32, hold_ms: u32): Turns to an angle"));
        assert_eq!(question("shift register").title, "ShiftRegister · a Liyab library");
        assert_eq!(question("is there an OLED?").title, "Oled · a Liyab library");

        let word = question("what does turn_to do");
        assert_eq!(word.title, "turn_to · a word of Servo");
        assert!(word.text.starts_with("servo.turn_to(degrees: u32, hold_ms: u32)\n"), "{}", word.text);
        assert_eq!(question("go_to").title, "go_to · a word of 2 parts");
        let alone = question("what is wait_ms?");
        assert_eq!(alone.title, "wait_ms · a word of the Liyab libraries");
        assert_eq!(KIT_LIBRARIES[alone.kit.unwrap()].name, "Time and printing");
        assert_eq!(question("println!").title, "println! · a word of the Liyab libraries");

        // What is asked of the sketch and the board keeps its own answer.
        assert!(question("Why is the LED inverted?").kit.is_none());
        assert!(question("How can I speed up blinking?").kit.is_none());
        assert!(question("delay_ms").kit.is_none());
    }

    #[test]
    fn no_made_up_answers_or_actions() {
        assert!(question("E0382").title.contains("given away"));
        assert_eq!(question("e9999").title, "Unknown diagnostic");
        assert_eq!(
            question("the weather in Tokyo?").title,
            "I need one more clue"
        );
        for (intent, _) in EXAMPLES {
            if let Intent::Note(_, _, Some(id)) = intent {
                assert!(lessons::find(id).is_some(), "{id}");
            }
        }
    }
}
