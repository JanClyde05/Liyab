//! A small supervised router for parameterized, local coding problems.
//! The model chooses an intent. Checked slots and Rust builders, not predicted
//! tokens, determine code. Never train on arbitrary student input.
mod planner;

pub(super) use planner::{revise, Monitor};

use super::{begun, Answer, Context, Manner};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const CORPUS: &str = include_str!("../../training/intents.tsv");

fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace("web socket", "websocket")
        .replace("non-blocking", "nonblocking")
        .replace('%', " percent ")
        .replace("non blocking", "nonblocking")
        .replace(['µ', 'μ'], "u")
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-')
        .map(|s| s.trim_end_matches('.'))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

fn features(text: &str) -> BTreeSet<String> {
    let words = tokens(text);
    let mut out = BTreeSet::new();
    let mut last = "";
    for token in &words {
        let word = match token.as_str() {
            "a" | "an" | "the" | "please" | "this" | "i" | "my" | "in" | "for" | "of" => continue,
            "blinks" | "blinking" | "flashing" | "flashes" | "flash" => "blink",
            "pixel" | "neopixel" | "ws2812" | "rgb" => "pixel",
            "milliseconds" | "millisecond" | "milsec" => "ms",
            "websockets" => "websocket",
            "knob" | "adc" | "potentiometer" => "analog",
            "button" | "pushbutton" | "switch" => "button",
            "hexadecimal" => "hex",
            "meter.milamps" | "milliamps" | "ma" => "milamps",
            "meter.microamps" | "ua" => "microamps",
            "light" | "lamp" => "led",
            "toggling" | "toggles" => "toggle",
            "logging" => "log",
            "printing" | "printed" => "print",
            "sampling" | "measurements" | "samples" | "measure" => "sample",
            "mean" | "averaging" | "smoothed" | "smoothing" => "average",
            "keys" | "key" => "key",
            "reading" | "readings" => "read",
            "bouncing" | "chatter" | "debouncing" | "debounced" => "debounce",
            "clicked" | "click" | "clicks" | "presses" | "taps" => "press",
            "reporting" | "reports" => "report",
            "millivolt" | "millivolts" => "mv",
            n if n.starts_with(|c: char| c.is_ascii_digit()) => "#",
            word => word,
        };
        out.insert(word.to_owned());
        if !last.is_empty() {
            out.insert(format!("{last} {word}"));
        }
        last = word;
    }
    out
}

// A normalized class centroid in the space of words and adjacent word pairs.
// Rare features carry more information than common words such as 'how'.
struct Router {
    weights: BTreeMap<String, f64>,
    centers: BTreeMap<&'static str, BTreeMap<String, f64>>,
}

impl Router {
    fn fit(training: &'static str) -> Self {
        let mut centers = BTreeMap::<&str, BTreeMap<String, f64>>::new();
        let mut weights = BTreeMap::<String, f64>::new();
        let mut n: f64 = 0.0;
        for line in training
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let (label, query) = line.split_once('\t').expect("intent and question");
            let row = centers.entry(label).or_default();
            n += 1.0;
            for term in features(query) {
                *weights.entry(term.clone()).or_default() += 1.0;
                *row.entry(term).or_default() += 1.0;
            }
        }
        for df in weights.values_mut() {
            *df = (n / *df).ln() + 1.0;
        }
        for row in centers.values_mut() {
            for (term, x) in row.iter_mut() {
                *x *= weights[term];
            }
            let length = row.values().map(|v| v * v).sum::<f64>().sqrt();
            for x in row.values_mut() {
                *x /= length.max(f64::EPSILON);
            }
        }
        Self { weights, centers }
    }

    fn predict(&self, text: &str) -> (&'static str, f64) {
        let sample = features(text);
        let length = sample
            .iter()
            .filter_map(|w| self.weights.get(w))
            .map(|v| v * v)
            .sum::<f64>()
            .sqrt();
        let mut best = ("other", 0.0);
        for (&label, row) in &self.centers {
            let dot = sample
                .iter()
                .filter_map(|w| row.get(w).map(|x| x * self.weights[w]))
                .sum::<f64>();
            let score = dot / length.max(f64::EPSILON);
            if score > best.1 {
                best = (label, score);
            }
        }
        best
    }
}

fn route(text: &str) -> (&'static str, f64) {
    static MODEL: OnceLock<Router> = OnceLock::new();
    MODEL.get_or_init(|| Router::fit(CORPUS)).predict(text)
}

fn unsigned(word: &str) -> Option<u32> {
    if word.is_empty() || !word.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    word.parse().ok()
}

fn number(word: &str) -> Option<u32> {
    match word {
        "one" | "once" => Some(1),
        "two" | "twice" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        "twelve" => Some(12),
        _ => unsigned(word),
    }
}

fn count(words: &[String]) -> Option<u32> {
    words
        .windows(2)
        .find_map(|pair| {
            matches!(pair[1].as_str(), "times" | "blinks" | "flashes" | "pulses")
                .then(|| number(&pair[0]))
                .flatten()
        })
        .or_else(|| {
            words
                .iter()
                .find(|w| *w == "once" || *w == "twice")
                .and_then(|w| number(w))
        })
}

#[derive(Clone, Copy)]
struct Interval {
    at: usize,
    ms: u32,
}

fn intervals(words: &[String]) -> Option<Vec<Interval>> {
    let mut found = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let split = word
            .find(|ch: char| !ch.is_ascii_digit() && ch != '.' && ch != '-')
            .unwrap_or(word.len());
        let (prefix, unit) = word.split_at(split);
        let seconds = match unit {
            "ms" | "milsec" | "millisecond" | "milliseconds" => false,
            "s" | "sec" | "second" | "seconds" => true,
            "us" | "microsec" | "microseconds" | "microsecond" | "minutes" | "minute" | "hz" => {
                return None
            }
            _ => continue,
        };
        let value = if !prefix.is_empty() {
            prefix
        } else {
            let prev = words.get(at.checked_sub(1)?)?;
            if prev == "every" {
                "1"
            } else {
                prev
            }
        };
        // Use decimal arithmetic. Never silently round a sub-millisecond request.
        let ms = if seconds {
            if let Some((whole, fraction)) = value.split_once('.') {
                if fraction.is_empty() || fraction.len() > 3 {
                    return None;
                }
                unsigned(whole)?
                    .checked_mul(1000)?
                    .checked_add(unsigned(&format!("{fraction:0<3}"))?)?
            } else {
                number(value)?.checked_mul(1000)?
            }
        } else {
            number(value)?
        };
        if ms == 0 {
            return None;
        }
        found.push(Interval { at, ms });
    }
    Some(found)
}

fn reply(
    title: &str,
    voice: &str,
    manner: Manner,
    details: String,
    code: String,
    lesson: &'static str,
    put: bool,
) -> Answer {
    let syntax_ok =
        !code.is_empty() && syn::parse_file(&format!("fn example() {{\n{code}\n}}")).is_ok();
    Answer {
        also: details,
        more: code,
        put: put && syntax_ok,
        lesson: Some(lesson),
        ..begun(title, voice).in_the_manner(manner)
    }
}

fn clarify(reason: &str) -> Answer {
    let mut answer = begun("One detail first", "coach-clarify").in_the_manner(Manner::Look);
    answer.also = reason.to_owned();
    answer
}

fn board_note(cx: &Context<'_>, reason: &str) -> Answer {
    Answer {
        show_board: true,
        also: format!("Selected: {}. {reason}", cx.board.name),
        ..begun("Check the board", "coach-profile").in_the_manner(Manner::Chip)
    }
}

const COLORS: [(&str, [u32; 3]); 9] = [
    ("blue", [0, 0, 255]),
    ("red", [255, 0, 0]),
    ("green", [0, 255, 0]),
    ("cyan", [0, 255, 255]),
    ("purple", [160, 0, 255]),
    ("yellow", [255, 255, 0]),
    ("white", [255, 255, 255]),
    ("orange", [255, 96, 0]),
    ("pink", [255, 40, 100]),
];

fn frequency(cx: &Context<'_>, words: &[String]) -> Answer {
    let mut rates = vec![];
    for (i, token) in words.iter().enumerate() {
        if let Some(prefix) = token
            .strip_suffix("hz")
            .or_else(|| token.strip_suffix("hertz"))
        {
            let rate = if prefix.is_empty() {
                i.checked_sub(1).and_then(|at| number(&words[at]))
            } else {
                number(prefix)
            };
            if let Some(value) = rate {
                rates.push(value);
            }
        }
    }
    let times = words
        .iter()
        .filter(|w| !(w.ends_with("hz") || w.ends_with("hertz")))
        .cloned()
        .collect::<Vec<_>>();
    let Some(periods) = intervals(&times) else {
        return clarify(
            "Give a whole frequency in Hz and a total duration in seconds or milliseconds.",
        );
    };
    let ([hz], [length]) = (&rates[..], &periods[..]) else {
        return clarify(
            "How many hertz, and for how long? For example, a blue LED at 2 Hz for 5 seconds.",
        );
    };
    let hz = *hz;
    if hz == 0 || 500 % hz != 0 {
        return clarify("This example uses equal whole-millisecond half periods. That rate needs finer timing. Would a hardware timer be suitable?");
    }
    let half = 500 / hz;
    let n = length.ms / (2 * half);
    if n == 0 || n > 10_000 || length.ms % (2 * half) != 0 {
        return clarify("Choose a duration containing a whole number of cycles, at most 10000 for this example.");
    }
    if !cx.board.can_build() || cx.board.led.is_none() {
        return board_note(cx, "Choose a supported board with a usable light.");
    }
    if words.iter().any(|s| {
        matches!(
            s.as_str(),
            "duty" | "without" | "nonblocking" | "button" | "pin" | "dim"
        )
    }) {
        return clarify("This rate example is a blocking 50 percent blink on the board light. Which other behavior do you need?");
    }
    let channels = COLORS
        .iter()
        .filter(|(color, _)| words.iter().any(|w| w == color))
        .collect::<Vec<_>>();
    let lit = match channels.as_slice() {
        [] => "board.led.on();".to_owned(),
        [(_, rgb)] if cx.board.led.is_some_and(|led| led.pixel && led.on_board) => {
            format!("board.led.color({}, {}, {});", rgb[0], rgb[1], rgb[2])
        }
        [_] => return board_note(cx, "A plain LED cannot reproduce a requested RGB color."),
        _ => return clarify("Choose one color and one cycle frequency for this blink."),
    };
    let code = format!("for _ in 0..{n} {{\n    {lit}\n    wait_ms({half});\n    board.led.off();\n    wait_ms({half});\n}}");
    reply("Rate and duration", "coach-blink", Manner::Time,
          format!("Nominal {hz} Hz, {n} cycles in {} ms. Each half is {half} ms. GPIO and software add overhead. Use a peripheral timer for precision.",length.ms),
          code, "lab-timer-wrap", true)
}

fn paint(words: &[String], cx: &Context<'_>) -> Answer {
    if !cx.board.led.is_some_and(|led| led.pixel && led.on_board) {
        return board_note(cx, "This profile has no onboard RGB pixel. A plain LED cannot select a color. Are you using an external strip?");
    }
    let choices: Vec<_> = COLORS
        .iter()
        .filter(|(name, _)| words.iter().any(|w| w == name))
        .collect();
    let [choice] = choices.as_slice() else {
        return clarify("Choose one color, for example dim blue. For a sequence, specify the color order and interval.");
    };
    let percents: Vec<_> = words.windows(2).filter(|p| p[1] == "percent").collect();
    let dim = words
        .iter()
        .any(|w| matches!(w.as_str(), "dim" | "faint" | "low" | "soft"));
    let quantities = words
        .iter()
        .filter(|w| w.starts_with(|c: char| c == '-' || c.is_ascii_digit()))
        .count();
    let peak =
        match percents.as_slice() {
            [p] if quantities == 1 && !dim => {
                let Some(percent) = unsigned(&p[0]).filter(|n| *n <= 100) else {
                    return clarify("Choose a whole brightness percentage between 0 and 100.");
                };
                (255 * percent + 50) / 100
            }
            [] if quantities == 0 => {
                if dim {
                    16
                } else {
                    255
                }
            }
            _ => return clarify(
                "Give one color and a brightness from 0 to 100 percent. Is this the onboard pixel?",
            ),
        };
    let [r, g, b] = choice.1.map(|value| (value * peak + 127) / 255);
    reply("Set the onboard pixel", "coach-color", Manner::Chip,
          format!("{} uses {}. I chose {peak} of 255 for the strongest channel. The kit handles the wire order.",
                  cx.board.name, cx.board.led.unwrap().pin),
          format!("board.led.color({r}, {g}, {b});"), "lab-pico-pixel", true)
}

fn format_number(words: &[String]) -> Answer {
    let has = |term: &str| words.iter().any(|word| word == term);
    let mut width = None;
    let mut value = None;
    let mut bases = BTreeSet::new();
    for (i, word) in words.iter().enumerate() {
        let next = words.get(i + 1).map(String::as_str);
        let before = i.checked_sub(1).map(|j| words[j].as_str());
        if before == Some("base") {
            match word.as_str() {
                "16" => bases.insert("hex"),
                "8" => bases.insert("oct"),
                "2" => bases.insert("bin"),
                "10" => bases.insert("dec"),
                _ => return clarify("Choose base 2, 8, 10 or 16 for this example."),
            };
            continue;
        }
        match word.as_str() {
            "hexadecimal" | "hex" => {
                bases.insert("hex");
            }
            "octal" | "oct" => {
                bases.insert("oct");
            }
            "binary" | "bin" => {
                bases.insert("bin");
            }
            "decimal" | "dec" => {
                bases.insert("dec");
            }
            _ => {}
        }
        if !word.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            continue;
        }
        let suffix = ["-bit", "-digit"].iter().find_map(|s| word.strip_suffix(s));
        if suffix.is_some()
            || matches!(next, Some("digits" | "bits" | "places" | "characters"))
            || before == Some("width")
        {
            let Some(size) = unsigned(suffix.unwrap_or(word)).filter(|n| (1..=32).contains(n))
            else {
                return clarify("Use a minimum width of 1 to 32 digits.");
            };
            if width.replace(size).is_some() {
                return clarify("Give a single minimum width.");
            }
            continue;
        }
        if i > 0 && words[i - 1] == "of" && word == "0" && has("padded") {
            continue;
        }
        let (digits, radix) = if let Some(n) = word.strip_prefix("0x") {
            (n, 16)
        } else if let Some(n) = word.strip_prefix("0b") {
            (n, 2)
        } else if let Some(n) = word.strip_prefix("0o") {
            (n, 8)
        } else {
            (word.as_str(), 10)
        };
        let Ok(number) = u32::from_str_radix(digits, radix) else {
            return clarify("Give one unsigned 32-bit integer, for example 42, 0x2A or 0b101010.");
        };
        if value.replace(number).is_some() {
            return clarify(
                "Which number is the value? Name a width separately, for example 8 digits.",
            );
        }
    }
    let Some(n) = value else {
        return clarify("Which integer should I print?");
    };
    if width.is_none() && (has("padded") || has("padding") || has("width")) {
        return clarify("How many digits should the padded result have?");
    }
    if has("signed") || has("bytes") || has("truncate") {
        return clarify("I can format an unsigned number without truncating it. Do you need a particular signed width or byte order?");
    }
    let width = width.unwrap_or(0) as usize;
    let (code, output) = if bases.len() == 1 {
        let base = *bases.iter().next().unwrap();
        let (format, output) = match base {
            "hex" if has("lowercase") => ("x", format!("{n:0width$x}")),
            "hex" => ("X", format!("{n:0width$X}")),
            "bin" => ("b", format!("{n:0width$b}")),
            "oct" => ("o", format!("{n:0width$o}")),
            _ => ("", format!("{n:0width$}")),
        };
        let code = if width > 0 {
            format!("println!(\"{{:0{width}{format}}}\", {n}_u32);")
        } else if format == "x" {
            format!("println!(\"{{:x}}\", {n}_u32);")
        } else {
            format!("println!(\"{{}}\", {base}({n}_u32));")
        };
        (code, output)
    } else if width == 0 && (bases.len() == 4 || has("bases")) {
        (format!("let n = {n}_u32;\nprintln!(\"{{}} {{}} {{}} {{}}\", dec(n), hex(n), bin(n), oct(n));"),
            format!("{n} {n:X} {n:b} {n:o}"))
    } else {
        return clarify("Choose one output base, or request all four without a width.");
    };
    reply(
        "Format the number",
        "coach-format",
        Manner::Count,
        format!(
            "Serial output: {output}{}",
            if width > 0 {
                ". Width pads with zeros, it never drops digits."
            } else {
                ""
            }
        ),
        code,
        "time-and-printing",
        true,
    )
}

fn blink(words: &[String], durations: &[Interval], n: u32, cx: &Context<'_>) -> Answer {
    if cx.board.led.is_none() || !cx.board.can_build() {
        return board_note(
            cx,
            "Choose a buildable profile with a light or specify an external pin.",
        );
    }
    if !(1..=10_000).contains(&n) || durations.len() > 2 {
        return clarify("Give a count of 1 to 10000 and at most two durations: on, then off.");
    }
    let (on, off, assumption) = match durations {
        [] => (200, 200, " Using 200 ms for each phase as an example."),
        [a] => (a.ms, a.ms, " Using that interval for each phase."),
        [a, b] => {
            let after = |i: usize| words.get(i + 1).map(String::as_str);
            if after(a.at) == Some("off") || after(b.at) == Some("on") {
                (b.ms, a.ms, "")
            } else if words.iter().position(|w| w == "off") < words.iter().position(|w| w == "on")
                && words.iter().any(|w| w == "off")
            {
                (b.ms, a.ms, "")
            } else {
                (a.ms, b.ms, "")
            }
        }
        _ => unreachable!(),
    };
    let code = format!("for _ in 0..{n} {{\n    board.led.on();\n    wait_ms({on});\n    board.led.off();\n    wait_ms({off});\n}}");
    let elapsed = (u64::from(on) + u64::from(off)) * u64::from(n);
    reply("Blinking a number of times", "coach-blink", Manner::Code,
          format!("{n} flashes. On {on} ms, off {off} ms. Total programmed wait: {elapsed} ms.{assumption} This blocks during each wait."),
          code, "choosing-and-repeating", true)
}

fn current(words: &[String]) -> Answer {
    let mut ua = None;
    for (index, w) in words.iter().enumerate() {
        if let Some(prefix) = ["microamps", "ua"]
            .iter()
            .find_map(|end| w.strip_suffix(end))
        {
            let value = if prefix.is_empty() {
                index.checked_sub(1).map(|i| words[i].as_str())
            } else {
                Some(prefix)
            };
            if let Some(n) = value.and_then(|v| v.parse::<i64>().ok()) {
                ua = Some(n);
            }
        }
    }
    let example = match ua {
        Some(n) => format!(
            "{n} uA reads as {} whole mA (truncated toward zero).",
            n / 1000
        ),
        None => "For example, 700 uA is 0.7 mA and reads as 0 whole mA.".to_owned(),
    };
    reply("INA219: keep the small steps", "coach-current", Manner::Count,
          format!("{example} meter.milAmps() returns whole mA. meter.microAmps() reads the signed register before rounding. With a 0.1 ohm shunt the step is 100 uA. None is not zero."),
          "let bus = board.i2c(SDA, SCL);\nlet mut meter = Ina219::new(&bus);\nmatch meter.microAmps() {\n    Some(ua) => println!(\"{} uA, {} whole mA\", ua, ua / 1000),\n    None => println!(\"No reading\"),\n}".into(),
          "lab-small-readings", false)
}

fn telemetry(cx: &Context<'_>, timers: &[Interval]) -> Answer {
    if cx.board.family.key() != "esp" || !cx.board.can_build() {
        return board_note(cx, "This version targets ESP with an established Wi-Fi stack. Which network interface and socket library do you have?");
    }
    let [timer] = timers else {
        return clarify(
            "What interval and sensor should I use? For example, one analog sample every 250 ms.",
        );
    };
    let interval = timer.ms;
    let code = format!(
        r#"// Call on each pass. The adapter sends one BINARY message.
fn poll_sample<E>(
    due: &mut Every,
    read: impl FnOnce() -> u32,
    send_binary: impl FnOnce(&[u8]) -> Result<(), E>,
) -> Result<(), E> {{
    if due.is_due() {{
        let bytes = read().to_be_bytes();
        send_binary(&bytes)?;
    }}
    Ok(())
}}
let mut due = Every::ms({interval});
// Inside a connection loop, for example:
// poll_sample(&mut due, || input.milVolts(), |b| ws.send_binary(b))?;"#
    );
    reply("WebSocket telemetry: the sampling stage", "coach-socket", Manner::Radio,
          format!("{}: send one 4-byte, big-endian u32 sample every {interval} ms. In a browser use binaryType = 'arraybuffer' and new DataView(event.data).getUint32(0, false). This is an adapter, not a complete Wi-Fi client or server. The last line is illustrative. Use a bounded send queue and reconnect on errors. Which sensor, WebSocket library and client/server role are you using?", cx.board.name),
          code, "lab-ws-graph", false)
}

/// Form a fresh program only from trusted generator output, never from a note or
/// the student's text. Syntax validation is not claimed as a target build.
pub(super) fn practice(answer: &Answer, board: &crate::boards::Board) -> Option<super::Practice> {
    if !board.can_build() || !crate::project::has_kit(board) || answer.more.trim().is_empty() {
        return None;
    }
    match answer.voice.as_deref()? {
        "ask/coach-blink" | "ask/coach-timer" | "ask/coach-station" | "ask/coach-current"
        | "ask/coach-format" | "ask/coach-decimal" | "ask/coach-color" | "ask/how-every"
        | "ask/how-threshold" | "ask/coach-press" | "ask/coach-phase" | "ask/coach-convert"
        | "ask/coach-low" | "ask/coach-window" | "ask/coach-retime" | "ask/coach-reprint"
        | "ask/coach-resize" | "ask/coach-relight" | "ask/coach-reband" | "ask/coach-restable" => {}
        _ => return None,
    }
    let body = &answer.more;
    let binding = if body.contains("board.") {
        "mut board"
    } else {
        "_board"
    };
    let mut code = format!(
        "//! Lia practice for {}. Check the wiring and press Verify.\n#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {{\n    let {binding} = Board::start();\n",
        board.name);
    for line in body.lines() {
        if !line.is_empty() {
            code.push_str("    ");
        }
        code.push_str(line);
        code.push('\n');
    }
    if !body.lines().any(|line| line == "loop {") {
        code.push_str("    // Keep the result. Do not repeat the exercise.\n    loop {\n        wait_ms(1000);\n    }\n");
    }
    code.push_str("}\n");
    syn::parse_file(&code).ok()?;
    Some(super::Practice {
        board_id: board.id,
        code,
    })
}

/// Require evidence for every supported task. A trained label is never permission
/// to invent a pin, network connection, requested sample rate or numeric value.
pub(super) fn compose(text: &str, cx: &Context<'_>) -> Option<Answer> {
    let words = tokens(text);
    let any = |set: &[&str]| words.iter().any(|w| set.contains(&w.as_str()));
    let normalized = text.to_lowercase();
    let comparison = any(&[
        "difference",
        "compare",
        "versus",
        "vs",
        "both",
        "between",
        "different",
    ]);
    if comparison
        && normalized.contains(".dec(")
        && normalized.replace(".dec(", "").contains("dec(")
    {
        return Some(reply("Print a value or calculate with it?", "coach-decimal", Manner::Code,
            "dec(42) produces a printable Display value. temperature.dec() converts a Tenths reading to f32 for arithmetic. It does not change the stored reading.".into(),
            "let temperature = Tenths(234);\nlet degrees = temperature.dec();\nprintln!(\"{} and {:.1}\", dec(42), degrees);".into(),
            "time-and-printing", true));
    }
    let has_number = words
        .iter()
        .any(|w| w.starts_with(|c: char| c.is_ascii_digit() || c == '-'));
    let (intent, score) = route(text);
    if any(&["dht22", "dht11", "dht"]) && any(&["i2c", "spi", "address", "sda", "scl"]) {
        let mut answer = super::kit_answer("Dht", true)?;
        answer.title = "DHT: one data pin, not an SPI or I2C device".into();
        answer.also = "A bare DHT11 or DHT22 uses its own timed digital signal. It has no I2C address or SPI chip select. If your module includes a separate bridge, check the module model first.".into();
        answer.lesson = Some("lab-dht-driver");
        answer.put = false;
        return Some(answer);
    }
    let current_terms =
        normalized.contains("microamp") || normalized.contains("µa") || normalized.contains("ua");
    if current_terms
        && (normalized.contains("milamp") || normalized.contains("milliamp") || intent == "amps")
        && ((comparison && text.contains('('))
            || (has_number && any(&["zero", "why", "measure", "shows", "show", "convert"])))
    {
        return Some(current(&words));
    }
    let display = any(&[
        "print", "write", "show", "display", "convert", "format", "output",
    ]);
    let radix = any(&[
        "hex",
        "hexadecimal",
        "oct",
        "octal",
        "bin",
        "binary",
        "decimal",
        "base",
        "bases",
    ]);
    if display && radix && has_number && !any(&["i2c", "wire", "rgb", "neopixel"]) {
        return Some(format_number(&words));
    }
    let pixel = any(&["rgb", "pixel", "neopixel", "ws2812"]);
    let blink_word = any(&[
        "blink",
        "blinking",
        "blinks",
        "flashes",
        "flash",
        "toggle",
        "heartbeat",
        "pulse",
    ]);
    let analog = any(&["analog", "potentiometer", "adc", "knob", "voltage"]);
    let web = any(&["websocket", "websockets"])
        && any(&[
            "send", "stream", "push", "publish", "transmit", "readings", "sampling",
        ]);
    let n = count(&words);
    let rate = words
        .iter()
        .any(|w| w.ends_with("hz") || w.ends_with("hertz"))
        && (blink_word || pixel || any(&["led", "light"]))
        && !web;
    if let Some(board) = crate::boards::all()
        .iter()
        .find(|b| b.id != cx.board.id && b.id.len() >= 6 && words.iter().any(|word| word == b.id))
    {
        return Some(board_note(
            cx,
            &format!(
                "Your question names {}. Select that profile first.",
                board.name
            ),
        ));
    }
    if normalized.contains("esp32-c3") && cx.board.chip_name != "esp32c3" {
        return Some(board_note(
            cx,
            "Select an ESP32-C3 profile to match the question.",
        ));
    }
    if any(&["pico"]) && (blink_word || pixel || analog) {
        if any(&["w", "2"]) && (normalized.contains("pico w") || normalized.contains("pico 2")) {
            return Some(board_note(cx, "Pico W and Pico 2 need their own board support. Do not substitute an original Pico build."));
        }
        if cx.board.id != "pico" {
            return Some(board_note(
                cx,
                "Your question names the Pico. Select its profile before generating code.",
            ));
        }
    }
    if let Some(answer) = planner::solve(&words, cx, intent) {
        return Some(answer);
    }
    if !rate && !web && !blink_word && !pixel && !(intent == "pixel" && any(&["dim", "bright"])) {
        return None;
    }
    if rate {
        return Some(frequency(cx, &words));
    }
    if (pixel || intent == "pixel")
        && !blink_word
        && !web
        && any(&[
            "dim", "bright", "low", "neopixel", "pixel", "ws2812", "percent",
        ])
        && !text.contains('(')
    {
        if any(&[
            "blue", "red", "green", "orange", "white", "yellow", "cyan", "purple", "pink",
        ]) {
            return Some(paint(&words, cx));
        }
    }
    if !has_number && n.is_none() && !any(&["every"]) {
        return None;
    }
    if !blink_word && !web {
        return None;
    }
    let durations = match intervals(&words) {
        Some(values) => values,
        None => return Some(clarify("Use positive whole milliseconds or seconds to three decimal places. I will not round or change an unsupported interval.")),
    };
    if web {
        return Some(telemetry(cx, &durations));
    }
    if let Some(times) = n {
        if times == 3 && durations.is_empty() {
            return None;
        }
        if pixel || any(&["red", "blue", "green", "pin"]) {
            return Some(clarify("Do you want a specific color or GPIO? I will not substitute a basic LED for that request."));
        }
        return Some(blink(&words, &durations, times, cx));
    }
    if intent == "blink" && score >= 0.15 && !durations.is_empty() {
        return Some(clarify(
            "How many times should the LED blink? Or ask for a nonblocking repeating toggle.",
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boards, debug};

    fn ask_for(input: &str, id: &str) -> Answer {
        super::super::ask(
            input,
            Context {
                board: boards::find(id).unwrap(),
                source: "use liyab::prelude::*;",
                help: None,
                problem: None,
                lesson: None,
            },
        )
    }

    #[test]
    fn reviewed_intents_generalize_to_separate_wordings() {
        let evaluation = [
            ("blink", "flash a lamp 14 times"),
            ("blink", "LED burst of 22 flashes"),
            ("blink", "repeat my blink pattern 16 times"),
            ("pixel", "make an RGB pixel dim white"),
            ("pixel", "please set the neopixel orange"),
            ("pixel", "I want a soft purple pixel"),
            ("base", "print hexadecimal 211 in the terminal"),
            ("base", "show the binary digits for 73"),
            ("base", "format 67 as upper case hex"),
            (
                "amps",
                "the sensor reads 800 microamps but displays zero milliamps",
            ),
            ("amps", "how does milAmps compare with microAmps"),
            ("amps", "which current units on my INA219"),
            ("decimal", "difference of dec and the decimal method"),
            ("decimal", "why two dec functions for Tenths"),
            ("decimal", "does a temperature.dec value allow math"),
            ("timer", "nonblocking LED blink with a switch"),
            ("timer", "button input during blinking"),
            ("timer", "avoid blocking while polling a button"),
            (
                "station",
                "use the ADC and a heartbeat with independent timers",
            ),
            ("station", "capture an analog value while toggling an LED"),
            ("station", "blink and log the knob voltage"),
            ("stream", "stream readings to the web socket"),
            ("stream", "my esp should publish websocket samples"),
            ("stream", "send periodic measurements through a websocket"),
            ("other", "why is this variable moved"),
            ("other", "what is a rust crate"),
            ("frequency", "run the LED for 12 seconds at 5 Hz"),
            ("frequency", "a yellow light at ten hertz"),
            ("frequency", "flicker an LED at 25 hz for 1 second"),
            ("dht", "is my DHT11 attached via SPI"),
            ("dht", "which I2C address for DHT22"),
            ("dht", "DHT22 bus and data line"),
            ("other", "where can I find the debugger"),
        ];
        let mut hits = 0;
        for (expected, query) in evaluation {
            assert!(!CORPUS.lines().any(|s| s
                .split_once('\t')
                .is_some_and(|(_, q)| q.eq_ignore_ascii_case(query))));
            let (found, score) = route(query);
            if expected == found {
                hits += 1;
            } else {
                println!("route miss {expected} -> {found} at {score:.2}: {query}");
            }
        }
        println!("intent holdout: {hits}/{}", evaluation.len());
        assert!(
            hits * 100 >= evaluation.len() * 85,
            "intent routing fell below the review threshold"
        );
    }

    #[test]
    fn original_ten_questions_check_values_and_limits_not_just_titles() {
        let rp = "rp2040-zero";
        let c3 = "esp32-c3-supermini";
        let cases: &[(&str, &str, &[&str])] = &[
            (rp, "How do I blink the LED exactly 7 times with 125 ms on and 375 ms off?",
             &["0..7", "wait_ms(125)", "wait_ms(375)", "3500 ms"]),
            (rp, "How do I set the onboard NeoPixel to dim blue on the RP2040-Zero?",
             &["GP16", "board.led.color(0, 0, 16)"]),
            (rp, "How do I print 42 as uppercase hexadecimal in Liyab?", &["hex(42_u32)", "2A"]),
            (c3, "What is the difference between meter.milAmps() and meter.microAmps()?",
             &["meter.milAmps()", "meter.microAmps()", "before rounding"]),
            (c3, "Why does my INA219 show zero milliamps when I measure 700 microamps?",
             &["700 uA", "0 whole mA", "100 uA"]),
            (c3, "How do I send a sensor reading every 250 milliseconds over a WebSocket from an ESP32-C3?",
             &["Every::ms(250)", "send_binary", "not a complete", "client/server role"]),
            (c3, "How do I blink an LED every 250 ms without blocking the button?",
             &["Every::ms(250)", "board.button.is_pressed()", "500 ms"]),
            (rp, "What does microsec() return?", &["microsec() -> u64"]),
            (rp, "What is the difference between dec(42) and temperature.dec()?",
             &["dec(42)", "temperature.dec()", "f32"]),
            (rp, "What is wrong with board.led.colour(255, 0, 0)?", &["colour is written color"]),
        ];
        for &(board, question, must_include) in cases {
            let answer = ask_for(question, board);
            let all = format!(
                "{} {} {} {}",
                answer.title, answer.text, answer.also, answer.more
            );
            for token in must_include {
                assert!(all.contains(token), "{question}: missing {token} in {all}");
            }
            if question.contains("WebSocket") {
                assert!(!answer.put);
            }
        }
    }

    #[test]
    fn generated_blink_really_runs_the_requested_times() {
        let rp = "rp2040-zero";
        for (repeat, on, off) in [(1, 17, 80), (2, 50, 120), (7, 125, 375), (11, 60, 80)] {
            let query = format!("blink {repeat} times with {on}ms on and {off}ms off");
            let answer = ask_for(&query, rp);
            assert!(answer.put, "{query}: {}", answer.title);
            let program = format!("use liyab::prelude::*;\n#[entry]\nfn main() -> ! {{\nlet mut board = Board::start();\n{}\nprintln!(\"finished\");\nloop {{ wait_ms(1000); }}\n}}",answer.more);
            let trace = debug::trace(&program, boards::find(rp).unwrap(), &[]).unwrap();
            let stop = trace
                .frames
                .iter()
                .position(|step| step.effect == "Print: finished")
                .unwrap();
            let toggles = trace.frames[..stop]
                .iter()
                .filter(|step| step.effect == "The light goes on")
                .count();
            assert_eq!(toggles, repeat as usize);
            assert_eq!(trace.frames[stop].ms, repeat * (on + off));
        }
    }

    #[test]
    fn a_count_is_not_a_frequency_and_a_dht_is_not_an_spi_device() {
        let times = ask_for("blink five times then stop", "rp2040-zero");
        assert!(times.put && times.more.contains("0..5") && times.more.contains("board.led.off()"));
        let rate = ask_for("Make the LED green at 1 Hz for 8 seconds", "rp2040-zero");
        assert!(rate.more.contains("0..8") && rate.more.contains("color(0, 255, 0)"));
        assert_eq!(rate.more.matches("wait_ms(500)").count(), 2);
        assert!(ask_for("blink the LED at 3 Hz for 5s", "pico")
            .more
            .is_empty());
        let sensor = ask_for("How do I read a DHT22 on SPI?", "esp32-c3-supermini");
        assert!(sensor.also.contains("no I2C address or SPI chip select"));
        assert!(!sensor.put);
    }

    #[test]
    fn compound_requests_and_conflicting_board_profiles() {
        let request = "Sample analog every 0.1 seconds and toggle the LED every 650ms while checking a button";
        let response = ask_for(request, "esp32-c3-supermini");
        assert!(
            response.more.contains("sample = Every::ms(100)"),
            "{:?}",
            response
        );
        assert!(response.more.contains("light = Every::ms(650)"));
        assert!(response.more.contains("button.is_pressed()"));
        assert!(!response.more.contains("was_pressed()"));
        assert!(!response.more.contains("wait_ms"));
        assert!(!response.put, "a second loop cannot be blindly inserted");
        let pixel = ask_for("show a dim blue neopixel on the RP2040-Zero", "pico");
        assert!(pixel.show_board && pixel.more.is_empty());
        let ambiguity = ask_for("blink 6 times with 0.1255 seconds on", "rp2040-zero");
        assert!(!ambiguity.put && ambiguity.more.is_empty());
        let reversed = ask_for("flash 2 times with 115ms off and 25ms on", "rp2040-zero");
        assert!(reversed.more.contains("on();\n    wait_ms(25);"));
    }
}
