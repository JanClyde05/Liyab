//! Turn a request into a bounded set of jobs. Measurements are attached to
//! actions before code is emitted. No student text is interpolated into Rust.
use super::{board_note, clarify, count, number, reply, unsigned, Answer, Context, Manner, Router};
use std::fmt::Write as _;
use std::sync::OnceLock;

mod revision;
pub(in crate::tutor) use revision::revise;

const TIMING: &str = include_str!("../../../training/timing.tsv");
const INTERVAL: &str = "Use a positive interval in ms or seconds, or a rate with a whole-millisecond period. I won't round a requested rate.";
const DUTIES: &str = "Which time belongs to each task? For example: sample analog every 25 ms, print every 500 ms, toggle LED every 1 s.";
const LIMITS: &str =
    "Give two distinct limits with units. For example: LED on above 2200 mV and off below 1800 mV.";
const WINDOW: &str =
    "How many recent samples should the moving average use? Choose a window from 1 to 128 samples.";

type Parsed<T> = Result<T, &'static str>;

fn has(words: &[String], names: &[&str]) -> bool {
    words.iter().any(|w| names.contains(&w.as_str()))
}

// Use fixed-point parsing rather than rounding a float into a timer register.
fn fixed(value: &str, decimal_places: usize) -> Option<u32> {
    let scale = 10_u32.pow(decimal_places as u32);
    let Some((whole, fraction)) = value.split_once('.') else {
        return number(value)?.checked_mul(scale);
    };
    let digits = fraction.trim_end_matches('0');
    if digits.len() > decimal_places || fraction.is_empty() {
        return None;
    }
    let left = if whole.is_empty() {
        0
    } else {
        unsigned(whole)?
    };
    let right = if digits.is_empty() {
        0
    } else {
        unsigned(digits)?.checked_mul(10_u32.pow((decimal_places - digits.len()) as u32))?
    };
    left.checked_mul(scale)?.checked_add(right)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Unit {
    Us,
    Ms,
    Sec,
    Hz,
    V,
    Mv,
    Bits,
}

#[derive(Clone, Copy, Debug)]
struct Quantity<'a> {
    raw: &'a str,
    unit: Unit,
    start: usize,
    end: usize,
}

impl Quantity<'_> {
    fn micros(self, cycles: bool) -> Parsed<u32> {
        let amount = match self.unit {
            Unit::Us => fixed(self.raw, 0),
            Unit::Ms => fixed(self.raw, 3),
            Unit::Sec => fixed(self.raw, 6),
            Unit::Hz => {
                let rate = fixed(self.raw, 3).filter(|v| *v > 0).ok_or(INTERVAL)?;
                let numerator = if cycles { 500_000_000 } else { 1_000_000_000 };
                (numerator % rate == 0).then_some(numerator / rate)
            }
            _ => None,
        };
        amount.filter(|n| *n > 0).ok_or(INTERVAL)
    }

    fn mv(self) -> Parsed<u32> {
        let digits = if self.unit == Unit::V { 3 } else { 0 };
        fixed(self.raw, digits).ok_or(
            "Specify a nonnegative voltage in whole mV or up to three decimal places in volts.",
        )
    }
}

fn quantities(words: &[String]) -> Vec<Quantity<'_>> {
    let mut output = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let boundary = word
            .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
            .unwrap_or(word.len());
        let (prefix, suffix) = word.split_at(boundary);
        let unit = match suffix {
            "us" | "microsec" | "microsecond" | "microseconds" => Unit::Us,
            "ms" | "milsec" | "millisecond" | "milliseconds" => Unit::Ms,
            "s" | "sec" | "secs" | "second" | "seconds" => Unit::Sec,
            "hertz" | "hz" => Unit::Hz,
            "v" | "volt" | "volts" => Unit::V,
            "mv" | "millivolt" | "millivolts" => Unit::Mv,
            "bit" | "bits" => Unit::Bits,
            _ => continue,
        };
        let (raw, start) = if !prefix.is_empty() {
            (prefix.trim_end_matches('-'), at)
        } else if at > 0 {
            let prev = &words[at - 1];
            if prev == "every" && unit == Unit::Sec {
                ("1", at)
            } else if number(prev).is_some()
                || prev.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '.')
            {
                (prev.as_str(), at - 1)
            } else {
                continue;
            }
        } else {
            continue;
        };
        output.push(Quantity {
            raw,
            unit,
            start,
            end: at + 1,
        });
    }
    output
}

fn timing_role(phrase: &str) -> (&'static str, f64) {
    static TIMING_MODEL: OnceLock<Router> = OnceLock::new();
    TIMING_MODEL
        .get_or_init(|| Router::fit(TIMING))
        .predict(phrase)
}

fn role_before(words: &[String]) -> Option<&'static str> {
    let start = words
        .iter()
        .rposition(|s| {
            matches!(
                s.as_str(),
                "then" | "while" | "and" | "with" | "also" | "but"
            )
        })
        .map_or(0, |i| i + 1);
    let clause = &words[start.max(words.len().saturating_sub(12))..];
    // Give extra weight to the governing verb. For example “print the average
    // of six samples” is a report, not another sampling clock.
    let verb = clause.iter().rfind(|s| {
        matches!(
            s.as_str(),
            "print"
                | "log"
                | "report"
                | "display"
                | "emit"
                | "show"
                | "sample"
                | "read"
                | "toggle"
                | "debounce"
                | "blink"
                | "toggling"
        )
    });
    let whole = timing_role(&clause.join(" "));
    let (name, score) = verb
        .map(|v| timing_role(v))
        .filter(|(_, confidence)| *confidence >= 0.20)
        .unwrap_or(whole);
    if score < 0.14 {
        return None;
    }
    // Require a compatible action in the same clause. 'The' alone must not be
    // evidence for a 50 ms debounce or for a change to a real output.
    let valid = match name {
        "sample" => has(
            clause,
            &[
                "read",
                "poll",
                "sample",
                "sampling",
                "input",
                "analog",
                "measure",
                "capture",
                "adc",
                "knob",
                "potentiometer",
                "collect",
                "acquire",
                "measurement",
                "average",
                "conversion",
            ],
        ),
        "report" => has(
            clause,
            &[
                "print",
                "printing",
                "emit",
                "report",
                "reporting",
                "write",
                "log",
                "logging",
                "display",
                "show",
                "output",
                "send",
                "serial",
            ],
        ),
        "light" => has(
            clause,
            &[
                "led",
                "blink",
                "blinking",
                "toggling",
                "flash",
                "flashing",
                "heartbeat",
                "light",
                "toggle",
                "toggling",
                "toggle-led",
                "lamp",
                "pulse",
            ],
        ),
        "debounce" => has(
            clause,
            &[
                "debounce",
                "debouncing",
                "stable",
                "bounce",
                "bouncing",
                "chatter",
                "stability",
                "debounced",
                "settling",
            ],
        ),
        "on" => has(clause, &["on", "high", "lit"]),
        "off" => has(clause, &["off", "low", "dark"]),
        _ => false,
    };
    valid.then_some(name)
}

#[derive(Default)]
struct Clocks {
    sample: Option<u32>,
    report: Option<u32>,
    light: Option<u32>,
    debounce: Option<u32>,
}

fn assign_clocks(
    words: &[String],
    times: &[Quantity],
    sampling: bool,
    light: bool,
) -> Parsed<Clocks> {
    let mut clocks = Clocks::default();
    let mut previous = 0;
    let prefix_mode = times.first().is_some_and(|q| {
        q.start > 0 && words[q.start - 1] == "every" && role_before(&words[..q.start]).is_none()
    });
    for (i, &time) in times.iter().enumerate() {
        let left = &words[previous..time.start];
        let next = times.get(i + 1).map_or(words.len(), |t| t.start);
        let right = &words[time.end..next];
        let after = || {
            let end = right
                .iter()
                .position(|word| matches!(word.as_str(), "and" | "while" | "then" | "every"))
                .unwrap_or(right.len());
            role_before(&right[..end])
        };
        let role = if right
            .first()
            .is_some_and(|w| matches!(w.as_str(), "debounce" | "debouncing"))
        {
            "debounce"
        } else if prefix_mode && left.last().is_some_and(|w| w == "every") {
            after().ok_or(DUTIES)?
        } else if let Some(label) = role_before(left) {
            label
        } else if left.is_empty() || left.last().is_some_and(|w| w == "every") {
            after().ok_or(DUTIES)?
        } else {
            return Err(DUTIES);
        };
        previous = time.end;
        let period = time.micros(role == "light" && !has(left, &["toggle"]))?;
        if period % 1000 != 0 {
            return Err(INTERVAL);
        }
        let slot = match role {
            "sample" if sampling => &mut clocks.sample,
            "report" => &mut clocks.report,
            "light" if light => &mut clocks.light,
            "debounce" => &mut clocks.debounce,
            _ => return Err(DUTIES),
        };
        if slot.replace(period / 1000).is_some() {
            return Err(DUTIES);
        }
    }
    Ok(clocks)
}

fn sample_window(words: &[String]) -> Parsed<usize> {
    if !has(
        words,
        &[
            "average",
            "mean",
            "moving",
            "rolling",
            "smooth",
            "smoothing",
            "smoothed",
            "window",
            "filter",
        ],
    ) {
        return Ok(1);
    }
    let mut size = None;
    for (i, word) in words.iter().enumerate() {
        let raw = word.strip_suffix("-sample").unwrap_or(word);
        let Some(n) = number(raw) else { continue };
        let next = words.get(i + 1).map(String::as_str).unwrap_or("");
        let prev = i.checked_sub(1).map_or("", |j| words[j].as_str());
        let qualifier = matches!(
            next,
            "analog" | "adc" | "sensor" | "voltage" | "recent" | "raw"
        );
        let noun = if qualifier {
            words.get(i + 2).map(String::as_str).unwrap_or("")
        } else {
            next
        };
        if raw != word
            || matches!(
                noun,
                "samples" | "sample" | "readings" | "measurements" | "values"
            )
            || matches!(prev, "window" | "last" | "latest") && !matches!(next, "ms" | "s" | "hz")
        {
            if !(1..=128).contains(&n) || size.replace(n as usize).is_some() {
                return Err(WINDOW);
            }
        }
    }
    size.ok_or(WINDOW)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Band {
    high: u32,
    low: u32,
    above_on: bool,
}

fn read_band(words: &[String], voltages: &[Quantity]) -> Parsed<Band> {
    let [a, b] = voltages else { return Err(LIMITS) };
    let mut high = None;
    let mut low = None;
    let mut previous = 0;
    for &q in [a, b] {
        let clause = &words[previous..q.start];
        previous = q.end;
        let from = clause
            .iter()
            .rposition(|w| matches!(w.as_str(), "on" | "off"));
        let direction = clause
            .iter()
            .rposition(|w| matches!(w.as_str(), "above" | "below" | "over" | "under"));
        let (Some(on), Some(direction)) = (from, direction) else {
            return Err(LIMITS);
        };
        let value = q.mv()?;
        let turn_on = clause[on] == "on";
        if matches!(clause[direction].as_str(), "over" | "above") {
            high = Some((value, turn_on));
        } else {
            low = Some((value, turn_on));
        }
    }
    let (Some((high, above_on)), Some((low, below_on))) = (high, low) else {
        return Err(LIMITS);
    };
    if above_on == below_on || low >= high || high > 3300 {
        return Err(LIMITS);
    }
    Ok(Band {
        high,
        low,
        above_on,
    })
}

fn analog_scale(words: &[String], fields: &[Quantity]) -> Parsed<Answer> {
    let bits: Vec<_> = fields.iter().filter(|q| q.unit == Unit::Bits).collect();
    let voltage: Vec<_> = fields
        .iter()
        .filter(|q| matches!(q.unit, Unit::V | Unit::Mv))
        .collect();
    let ([width], [reference]) = (&bits[..], &voltage[..]) else {
        return Err("Give one ADC resolution and reference, such as 12-bit and 3.3 V. This calculation is for raw ADC counts, not milVolts().");
    };
    let n = unsigned(width.raw)
        .filter(|n| (1..=24).contains(n))
        .ok_or("Choose an unsigned resolution from 1 to 24 bits.")?;
    let mv = reference.mv()?;
    if mv == 0 || mv > 65_535 {
        return Err("Give a positive reference in volts or millivolts.");
    }
    let top = (1u32 << n) - 1;
    let mut raw = None;
    for (index, token) in words.iter().enumerate() {
        if fields.iter().any(|q| (q.start..q.end).contains(&index)) {
            continue;
        }
        if token.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            let number =
                unsigned(token).ok_or("Use an unsigned raw count without a decimal point.")?;
            if raw.replace(number).is_some() {
                return Err("Give a single raw code to convert.");
            }
        }
    }
    let example = raw.unwrap_or(top);
    let result = if example <= top {
        let converted = (u64::from(example) * u64::from(mv) + u64::from(top / 2)) / u64::from(top);
        format!("{example} counts give {converted} mV.")
    } else {
        format!("{example} exceeds the largest code {top}. The function returns None.")
    };
    let code = format!("fn to_mv(raw: u32) -> Option<u32> {{\n    if raw > {top} {{ return None; }}\n    let scaled = u64::from(raw) * {mv};\n    Some(((scaled + {round}) / {top}) as u32)\n}}\nprintln!(\"{{:?}}\", to_mv({example}));",round=top/2);
    Ok(voiced_note("coach-convert", "Raw ADC count to millivolts",
        format!("{result} Unsigned {n}-bit endpoint model: 0 to {top} maps to 0 to {mv} mV. Round to nearest. For a real pin use milVolts() directly. Check the input range and calibration."), code, "analog-input"))
}

// Reading the raw state matters here. Button::was_pressed() pauses for 20 ms
// on an edge. A concurrent sketch instead observes a stable level over time.
struct Switch {
    setup: String,
    tick: String,
    advice: String,
}

fn button(cx: &Context<'_>, enabled: bool, delay: Option<u32>, action: &str) -> Parsed<Switch> {
    if !enabled {
        if delay.is_some() {
            return Err("Which button should use the debounce interval?");
        }
        return Ok(Switch {
            setup: String::new(),
            tick: String::new(),
            advice: String::new(),
        });
    }
    let ms = delay.unwrap_or(20);
    let pin = match (cx.board.button, cx.board.family.key()) {
        (Some(pin), _) => pin,
        (None, "rp") => "BOOTSEL",
        _ => return Err("This profile needs an external button. Which pin is connected?"),
    };
    let advice = format!(" {pin}: accept a change after {ms} stable ms, once per press.");
    let setup =
        "let mut raw = false;\nlet mut stable = false;\nlet mut changed = milsec();\n".to_owned();
    let tick = format!(
        r#"    let down = board.button.is_pressed();
    let now = milsec();
    if down != raw {{
        raw = down;
        changed = now;
    }}
    // Accept a change only after the raw level stays steady.
    if raw != stable && now.wrapping_sub(changed) >= {ms} {{
        stable = raw;
        if stable {{
            {action}
        }}
    }}
"#
    );
    Ok(Switch {
        setup,
        tick,
        advice,
    })
}

fn voiced_note(
    id: &str,
    title: &str,
    details: String,
    code: String,
    lesson: &'static str,
) -> Answer {
    if id.starts_with("coach-") {
        return reply(title, id, Manner::Time, details, code, lesson, false);
    }
    let note = crate::answers::find(id).expect("reviewed teaching note");
    Answer {
        voice: Some(note.voice()),
        text: note.say.clone(),
        title: title.into(),
        also: details,
        more: code,
        lesson: Some(lesson),
        manner: Manner::Time,
        ..Answer::default()
    }
}

fn tally(cx: &Context<'_>, words: &[String], times: &[Quantity]) -> Parsed<Answer> {
    let clocks = assign_clocks(words, times, false, false)?;
    if has(
        words,
        &[
            "reset",
            "resetting",
            "double",
            "double-click",
            "long",
            "pause",
            "hold",
            "release",
        ],
    ) {
        return Err("This counter counts stable presses. Do you need a hold, a release or a reset action instead?");
    }
    let mut action = String::from("presses = presses.saturating_add(1);");
    let (reporter, output, note) = match clocks.report {
        Some(ms) => (
            format!("let mut report = Every::ms({ms});\n"),
            "    if report.is_due() {\n        println!(\"presses: {}\", presses);\n    }\n",
            format!("Report the cumulative count every {ms} ms."),
        ),
        None => {
            action.push_str("\n            println!(\"presses: {}\", presses);");
            (String::new(), "", "Report on each new press.".to_owned())
        }
    };
    let switch = button(cx, true, clocks.debounce, &action)?;
    let code = format!(
        "let mut presses = 0_u32;\n{reporter}{}loop {{\n{}{output}}}",
        switch.setup, switch.tick
    );
    Ok(voiced_note(
        "coach-press",
        "Debounce without sleeping",
        format!(
            "{note}{} No delay in the button path. A held button counts once.",
            switch.advice
        ),
        code,
        "every-so-often",
    ))
}

fn burst(
    cx: &Context<'_>,
    words: &[String],
    times: &[Quantity],
    times_to_blink: u32,
    concurrent: bool,
) -> Parsed<Answer> {
    if !cx.board.led.is_some_and(|led| led.on_board) {
        return Ok(board_note(
            cx,
            "Choose a profile with an onboard LED or tell me which external pin is wired.",
        ));
    }
    if !(1..=10_000).contains(&times_to_blink)
        || has(
            words,
            &[
                "red", "green", "blue", "pixel", "rgb", "pin", "reverse", "start", "pause",
                "restart",
            ],
        )
    {
        return Err("Give one count from 1 to 10000 for the board light, on and off durations, and whether to report button presses.");
    }
    let button_requested = has(words, &["switch", "button", "pushbutton"]);
    let mut high = None;
    let mut low = None;
    let mut debounce = None;
    let mut previous = 0;
    for &q in times {
        if q.unit == Unit::Hz {
            return Err("For this burst give the on and off times instead of a frequency.");
        }
        let next = words.get(q.end).map(String::as_str);
        let label = match next {
            Some("on" | "high" | "lit") => "on",
            Some("off" | "low" | "dark") => "off",
            Some("debounce") => "debounce",
            _ => role_before(&words[previous..q.start]).unwrap_or("unknown"),
        };
        let micro = q.micros(false)?;
        let old = match label {
            "on" => high.replace(micro),
            "off" => low.replace(micro),
            "debounce" if button_requested && micro % 1000 == 0 => debounce.replace(micro / 1000),
            _ if times.len() == 1 && !button_requested => {
                high = Some(micro);
                low.replace(micro)
            }
            _ => return Err("Label each phase, for example 80 ms on and 220 ms off. I will not guess their order."),
        };
        if old.is_some() {
            return Err("I found repeated phase labels. Give one on time and one off time.");
        }
        previous = q.end;
    }
    let (Some(on), Some(off)) = (high, low) else {
        return Err("How long should the LED stay on and how long should it stay off?");
    };
    if !concurrent {
        let code = format!("for _ in 0..{times_to_blink} {{\n    board.led.on();\n    wait_us({on});\n    board.led.off();\n    wait_us({off});\n}}");
        return Ok(reply("Blink in microseconds", "coach-blink", Manner::Time,
            format!("{times_to_blink} cycles, {on} us on and {off} us off. Blocking waits. GPIO writes add time, especially with a smart pixel. Use hardware timing for precision."),code,"time-and-printing",true));
    }
    let switch = button(cx, button_requested, debounce, "println!(\"pressed\");")?;
    let (clock, on, off, unit) = if on % 1000 == 0 && off % 1000 == 0 {
        ("milsec", on / 1000, off / 1000, "ms")
    } else {
        ("microsec", on, off, "us")
    };
    let code = format!(
        r#"let mut remaining = {times_to_blink}_u32;
let mut lit = true;
{}board.led.on();
let mut phase = {clock}();
loop {{
{}    let tick = {clock}();
    let duration = if lit {{ {on} }} else {{ {off} }};
    if remaining > 0 && tick.wrapping_sub(phase) >= duration {{
        phase = tick;
        if lit {{
            board.led.off();
            remaining -= 1;
        }} else {{
            board.led.on();
        }}
        lit = !lit;
    }}
}}"#,
        switch.setup, switch.tick
    );
    Ok(voiced_note("coach-phase", "A finite, nonblocking sequence",
        format!("Start on. {times_to_blink} flashes, {on} {unit} on, {off} {unit} off. After the final falling edge the light stays off. The loop keeps running.{}", switch.advice),code,"every-so-often"))
}

/// A bounded plan, never parsed back from editor text or an earlier answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tutor) struct Monitor {
    board_id: &'static str,
    sample: u32,
    window: usize,
    band: Option<Band>,
    light: Option<u32>,
    report: Option<u32>,
    debounce: Option<u32>,
    pause: bool,
}

impl Monitor {
    fn emit(&self, cx: &Context<'_>) -> Parsed<Answer> {
        if self.board_id != cx.board.id || !cx.board.can_build() {
            return Err("Select the original board or ask for a new monitor for this board.");
        }
        let mut reply = self.render(cx)?;
        reply.monitor = Some(*self);
        Ok(reply)
    }

    fn render(&self, cx: &Context<'_>) -> Parsed<Answer> {
        let Self {
            sample,
            window,
            light,
            report,
            band,
            debounce,
            pause,
            ..
        } = self;
        let button = button(
            cx,
            debounce.is_some(),
            *debounce,
            if *pause {
                "paused = !paused;"
            } else {
                "println!(\"pressed\");"
            },
        )?;
        let input = cx
            .board
            .wires()
            .ok_or("Select a board with an ANALOG pin.")?
            .analog;
        let mut setup = format!(
            "let mut input = board.analog(ANALOG);\nlet mut sample = Every::ms({sample});\n"
        );
        let mut detail = format!("{input}: sample every {sample} ms.");
        if let Some(t) = light {
            writeln!(setup, "let mut light = Every::ms({t});").unwrap();
            detail += &format!(" Toggle the light every {t} ms.");
        }
        if let Some(t) = report {
            writeln!(
                setup,
                "let mut report = Every::ms({t});\nlet mut latest: Option<u32> = None;"
            )
            .unwrap();
            detail += &format!(" Report the latest value every {t} ms.");
        }
        if *pause {
            setup += "let mut paused = false;\n";
            detail += " Press to pause or resume sampling and reports. Keep the history and last alarm state.";
        }
        setup += &button.setup;
        detail += &button.advice;
        if *window > 1 {
            setup += &format!("let mut history = [0_u32; {window}];\nlet mut total = 0_u64;\nlet mut used = 0_usize;\nlet mut slot = 0_usize;\n");
            detail += &format!(" Mean of up to {window} actual samples. No zero padding. {} bytes of sample storage.", 4 * window);
        }
        if band.is_some() {
            setup += "let mut lit = false;\nboard.led.off();\n";
        }
        let gate = if *pause { "!paused && " } else { "" };
        let mut body = format!(
            "loop {{\n{}    if {gate}sample.is_due() {{\n        let mv = input.milVolts();\n",
            button.tick
        );
        if *window > 1 {
            body += r#"        // Replace just the oldest reading, not the whole buffer.
        total -= u64::from(history[slot]);
        history[slot] = mv;
        total += u64::from(mv);
        slot = (slot + 1) % history.len();
        used = (used + 1).min(history.len());
        let mv = (total / used as u64) as u32;
"#;
        }
        if let Some(Band {
            high,
            low,
            above_on,
        }) = *band
        {
            let (on_op, on, off_op, off) = if above_on {
                (">", high, "<", low)
            } else {
                ("<", low, ">", high)
            };
            detail += &format!(
                " On {on_op} {on} mV. Off {off_op} {off} mV. At the limits keep the last state."
            );
            body += &format!(
                r#"        // Between the two limits leave the LED alone.
        if !lit && mv {on_op} {on} {{
            board.led.on();
            lit = true;
        }} else if lit && mv {off_op} {off} {{
            board.led.off();
            lit = false;
        }}
"#
            );
        }
        body += if report.is_some() {
            "        latest = Some(mv);\n"
        } else {
            "        println!(\"{} mV\", mv);\n"
        };
        body += "    }\n";
        if light.is_some() {
            body += "    if light.is_due() {\n        board.led.toggle();\n    }\n";
        }
        if report.is_some() {
            body += &format!("    if {gate}report.is_due() {{\n        if let Some(mv) = latest {{\n            println!(\"{{}} mV\", mv);\n        }}\n    }}\n");
        }
        body += "}";
        detail += " Replace the main loop. Check the pin limits. I/O time can delay a sample.";
        let code = setup + &body;
        if let Some(limit) = band {
            Ok(voiced_note(
                if limit.above_on {
                    "how-threshold"
                } else {
                    "coach-low"
                },
                if limit.above_on {
                    "High voltage alert"
                } else {
                    "Low voltage alert"
                },
                detail,
                code,
                "analog-input",
            ))
        } else if light.is_some() && !button.tick.is_empty() {
            Ok(reply(
                "Two independent schedules",
                "coach-station",
                Manner::Time,
                detail,
                code,
                "every-so-often",
                false,
            ))
        } else {
            let title = if *window > 1 {
                "Rolling sensor average"
            } else {
                "Independent sensor timers"
            };
            Ok(voiced_note(
                if *window > 1 {
                    "coach-window"
                } else {
                    "how-every"
                },
                title,
                detail,
                code,
                "every-so-often",
            ))
        }
    }
}

fn monitor(
    cx: &Context<'_>,
    words: &[String],
    times: &[Quantity],
    voltages: &[Quantity],
) -> Parsed<Answer> {
    let heartbeat = has(
        words,
        &[
            "flash",
            "toggle",
            "toggling",
            "blinking",
            "blink",
            "heartbeat",
        ],
    );
    let alarm = !voltages.is_empty()
        || has(
            words,
            &["threshold", "thresholds", "hysteresis", "above", "below"],
        );
    if heartbeat && alarm {
        return Err("An alarm and a heartbeat would fight over the same LED. Which output should have each job?");
    }
    if has(words, &["pin", "gpio"])
        && words
            .windows(2)
            .any(|pair| matches!(pair[0].as_str(), "pin" | "gpio") && unsigned(&pair[1]).is_some())
        || words
            .iter()
            .any(|w| w.strip_prefix("gpio").and_then(unsigned).is_some())
    {
        return Err("This model uses the profile's ANALOG input. Confirm the requested pin supports ADC and is free first.");
    }
    if (heartbeat || alarm) && cx.board.led.is_none() {
        return Ok(board_note(
            cx,
            "This profile has no kit LED. Which external output should the monitor use?",
        ));
    }
    if has(
        words,
        &[
            "relay",
            "motor",
            "pump",
            "servo",
            "wifi",
            "mqtt",
            "websocket",
            "pwm",
            "median",
            "exponential",
            "ema",
            "rms",
        ],
    ) {
        return Err("This planner handles a moving average, an LED and serial reporting. Specify the sensor, output and interface for that additional operation.");
    }
    let band = if alarm {
        Some(read_band(words, voltages)?)
    } else {
        None
    };
    let clocks = assign_clocks(words, times, true, heartbeat)?;
    let pause = has(words, &["pause", "resume", "pauses", "resumes"]);
    let pressed = has(words, &["button", "pushbutton"]) || has(words, &["switch"]) && !alarm;
    if pause && !pressed || has(words, &["reset", "stop", "count", "alarm-off"]) {
        return Err("What should the button control? I can pause and resume measurements or report each press.");
    }
    if !pressed && clocks.debounce.is_some() {
        return Err("Which button should use the debounce interval?");
    }
    let window = sample_window(words)?;
    let sample = clocks.sample.ok_or("How often should I sample the analog pin? State a sampling interval, for example every 25 ms.")?;
    if heartbeat && clocks.light.is_none() {
        return Err(
            "How often should the heartbeat toggle? Name both the sample and light intervals.",
        );
    }
    if !heartbeat && !alarm && has(words, &["led", "light"]) {
        return Err("Should the LED be a heartbeat or respond to two thresholds?");
    }
    Monitor {
        board_id: cx.board.id,
        sample,
        window,
        band,
        light: clocks.light,
        report: clocks.report,
        debounce: pressed.then_some(clocks.debounce.unwrap_or(20)),
        pause,
    }
    .emit(cx)
}

fn periodic_light(cx: &Context<'_>, words: &[String], times: &[Quantity]) -> Parsed<Answer> {
    if cx.board.led.is_none() {
        return Ok(board_note(cx, "The kit needs a light on this profile."));
    }
    if has(
        words,
        &[
            "pause",
            "fade",
            "stop",
            "restart",
            "hold",
            "interrupt",
            "presses",
            "reverse",
        ],
    ) {
        return Err("What should the button control? This timer can keep blinking while each press is reported.");
    }
    let clocks = assign_clocks(words, times, false, true)?;
    if clocks.report.is_some() {
        return Err("What value do you want to report alongside the LED?");
    }
    let ms = clocks
        .light
        .ok_or("Give one toggle interval, in milliseconds or seconds.")?;
    let switch = button(
        cx,
        has(words, &["switch", "button", "pushbutton"]),
        clocks.debounce,
        "println!(\"pressed\");",
    )?;
    let body = format!("let mut light = Every::ms({ms});\n{}loop {{\n{}    if light.is_due() {{\n        board.led.toggle();\n    }}\n}}", switch.setup, switch.tick);
    if switch.tick.is_empty() {
        return Ok(voiced_note("how-every", "Blink without blocking", format!("Toggle every {ms} ms. A full cycle takes {} ms. Replace the main loop after Board::start().",2*u64::from(ms)),body,"every-so-often"));
    }
    Ok(reply("Blink without blocking", "coach-timer", Manner::Time,
             format!("Toggle every {ms} ms. A full cycle takes {} ms.{} Replace the main loop after Board::start().",2*u64::from(ms),switch.advice),body,"every-so-often",false))
}

pub(super) fn solve(words: &[String], cx: &Context<'_>, intent: &str) -> Option<Answer> {
    let fields = quantities(words);
    let times = fields
        .iter()
        .copied()
        .filter(|q| matches!(q.unit, Unit::Ms | Unit::Us | Unit::Sec | Unit::Hz))
        .collect::<Vec<_>>();
    let volts = fields
        .iter()
        .copied()
        .filter(|q| matches!(q.unit, Unit::Mv | Unit::V))
        .collect::<Vec<_>>();
    let blink = has(
        words,
        &[
            "blink",
            "blinking",
            "blinks",
            "flashes",
            "flash",
            "toggle",
            "toggling",
            "heartbeat",
            "pulse",
            "pulses",
        ],
    );
    let button = has(
        words,
        &["button", "presses", "taps", "switch", "pushbutton"],
    );
    let concurrent = has(
        words,
        &[
            "nonblocking",
            "without",
            "responsive",
            "concurrent",
            "asynchronously",
        ],
    ) || button
        || words
            .windows(2)
            .any(|p| p == ["no", "wait"] || p == ["no", "delay"] || p == ["non", "blocking"]);
    let analog = has(
        words,
        &["adc", "analog", "knob", "potentiometer", "voltage"],
    );
    let average = has(
        words,
        &[
            "average", "rolling", "mean", "moving", "smooth", "smoothed", "window",
        ],
    );
    let count_press = button
        && has(
            words,
            &[
                "count",
                "tally",
                "counter",
                "debounce",
                "debounced",
                "bounce",
                "bouncing",
                "chatter",
                "debouncing",
            ],
        );
    let alarm = !volts.is_empty()
        && has(
            words,
            &[
                "above",
                "below",
                "threshold",
                "thresholds",
                "hysteresis",
                "led",
            ],
        );
    if has(words, &["dht22", "dht11", "dht"]) && !times.is_empty() {
        if has(words, &["dht22"])
            && times
                .iter()
                .any(|q| q.micros(false).is_ok_and(|us| us < 2_000_000))
        {
            return Some(clarify("A DHT22 needs at least two seconds between readings. Can I sample it every 2 seconds and run the LED task separately?"));
        }
        return None;
    }
    if has(words, &["websocket", "websockets"]) {
        return None;
    }
    let as_voltage = analog
        && fields.iter().any(|q| q.unit == Unit::Bits)
        && has(
            words,
            &["reference", "convert", "converted", "scale", "raw"],
        );
    let numeric_gpio = words
        .iter()
        .any(|w| w.strip_prefix("gpio").and_then(unsigned).is_some());
    let monitor_request = (analog || alarm || (average && numeric_gpio))
        && (!times.is_empty()
            || alarm
            || (average && has(words, &["samples", "readings", "sample", "window"])))
        && !as_voltage;
    let edge_counter = count_press
        && !blink
        && !monitor_request
        && (!times.is_empty()
            || has(
                words,
                &[
                    "nonblocking",
                    "without",
                    "debounce",
                    "debounced",
                    "bouncing",
                ],
            )
            || intent == "debounce" && has(words, &["contact", "chatter"]));
    let n = count(words);
    let sequence = blink && n.is_some() && (concurrent || times.iter().any(|q| q.unit == Unit::Us));
    let periodic = blink && concurrent && !times.is_empty();
    if !(monitor_request || as_voltage || edge_counter || sequence || periodic) {
        return None;
    }
    if !cx.board.can_build() {
        return Some(board_note(
            cx,
            "Select a supported build profile before generating a program.",
        ));
    }
    if has(words, &["minutes", "minute", "hour", "hours", "khz"]) {
        return Some(clarify(INTERVAL));
    }
    if monitor_request && n.is_some() && blink {
        return Some(clarify("A finite burst and a continuous monitor need a stop policy. Which should keep running?"));
    }
    let result = if as_voltage {
        analog_scale(words, &fields)
    } else if monitor_request {
        monitor(cx, words, &times, &volts)
    } else if edge_counter {
        tally(cx, words, &times)
    } else if let Some(n) = n {
        burst(cx, words, &times, n, concurrent)
    } else {
        periodic_light(cx, words, &times)
    };
    Some(result.unwrap_or_else(clarify))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boards, tutor};

    fn exercise(model: &str, prompts: &[(&str, &str)], rate: bool) {
        let mut correct = 0;
        let training = if rate { TIMING } else { super::super::CORPUS };
        let mut unique = std::collections::BTreeSet::new();
        for &(wanted, phrase) in prompts {
            assert!(unique.insert(phrase.to_lowercase()));
            assert!(!training.lines().any(|line| line
                .split_once('\t')
                .is_some_and(|(_, s)| s.eq_ignore_ascii_case(phrase))));
            let (label, score) = if rate {
                timing_role(phrase)
            } else {
                super::super::route(phrase)
            };
            if label == wanted {
                correct += 1;
            } else {
                println!("{model} miss {wanted} -> {label} at {score:.2}: {phrase}");
            }
        }
        println!("{model} holdout: {correct}/{}", prompts.len());
        assert!(
            correct * 100 >= prompts.len() * 85,
            "{model} accuracy below review threshold"
        );
    }

    #[test]
    fn new_intent_holdout() {
        exercise(
            "extended",
            &[
                ("smooth", "Can you reduce noise with a running mean?"),
                (
                    "smooth",
                    "Smooth the incoming analog stream with the last 7 values",
                ),
                (
                    "smooth",
                    "ADC rolling average from sixteen recent measurements",
                ),
                (
                    "smooth",
                    "mean of the latest sensor readings over a moving window",
                ),
                (
                    "hysteresis",
                    "avoid LED flicker by using a pair of trip levels",
                ),
                (
                    "hysteresis",
                    "Switch on and off at different voltage limits",
                ),
                ("hysteresis", "threshold indicator with a dead band"),
                ("hysteresis", "control the status light via hysteresis"),
                ("tally", "keep count of my button taps"),
                ("tally", "cumulative number of clicks on serial"),
                ("tally", "track presses with a switch counter"),
                ("tally", "add up each distinct press"),
                ("debounce", "bouncing button triggers several events"),
                ("debounce", "handle noisy contacts on a key"),
                ("debounce", "let the switch stabilize without blocking"),
                ("debounce", "debounce a tactile input with elapsed time"),
                ("adc-scale", "derive millivolts from a 12-bit code"),
                ("adc-scale", "ADC count into voltage conversion"),
                (
                    "adc-scale",
                    "convert a raw count using 2500 mV as reference",
                ),
                ("adc-scale", "scale my 14 bit readings from the converter"),
                ("burst", "a burst of 12 flashes while staying responsive"),
                ("burst", "state machine for a nonblocking pulse train"),
                ("burst", "finite blink pattern without delay"),
                (
                    "burst",
                    "short microsecond pulses while checking the button",
                ),
                (
                    "station",
                    "independent periods for sampling and logging a knob",
                ),
                (
                    "station",
                    "read my analog sensor fast and report on a slower timer",
                ),
                (
                    "station",
                    "periodic ADC reports and heartbeat led on separate schedules",
                ),
                ("other", "what does a compiler warning mean"),
                ("other", "show me how to open the breakpoint menu"),
                ("other", "where is my sketch saved on disk"),
                ("other", "explain the type of a mutable borrow"),
                ("other", "can I step out of a function"),
            ],
            false,
        );
    }

    #[test]
    fn timing_role_holdout() {
        exercise(
            "role",
            &[
                ("sample", "sample the knob"),
                ("sample", "read analog voltage"),
                ("sample", "poll my adc"),
                ("sample", "take another measurement"),
                ("sample", "measure potentiometer input"),
                ("report", "print to the monitor"),
                ("report", "report average"),
                ("report", "log those samples"),
                ("report", "show total"),
                ("report", "display my voltage"),
                ("light", "flash the lamp"),
                ("light", "led heartbeat"),
                ("light", "blink my light"),
                ("light", "toggle status"),
                ("light", "pulse my led"),
                ("debounce", "debouncing the button"),
                ("debounce", "debounce switch contact"),
                ("debounce", "stable input time"),
                ("debounce", "require a stable button"),
                ("debounce", "settling interval"),
                ("on", "stays on"),
                ("on", "active high"),
                ("on", "light stays lit"),
                ("off", "stays off"),
                ("off", "keep it dark"),
                ("off", "low time"),
            ],
            true,
        );
    }

    fn ask(request: &str, board: &str) -> Answer {
        tutor::ask(
            request,
            Context {
                board: boards::find(board).unwrap(),
                source: "use liyab::prelude::*;",
                help: None,
                problem: None,
                lesson: None,
            },
        )
    }

    #[test]
    fn each_duration_is_owned_by_the_right_action() {
        let requests = [
            "Read the knob at 20 Hz, smooth it using a 5 sample moving average and blink the LED every 900ms.",
            "Toggle LED every 0.9s, sample the ADC every 50ms and take a rolling mean of 5 readings.",
            "Every 50ms sample the knob, every 900ms toggle the LED and use a 5-sample moving average.",
        ];
        for request in requests {
            let reply = ask(request, "esp32-c3-supermini");
            let body = &reply.more;
            assert!(
                body.contains("let mut sample = Every::ms(50)"),
                "{request}: {reply:?}"
            );
            assert!(body.contains("let mut light = Every::ms(900)"));
            assert!(body.contains("[0_u32; 5]"));
            assert!(!body.contains("wait_ms(") && !body.contains("was_pressed()"));
            assert!(!reply.put && reply.practice.is_some());
        }
    }

    #[test]
    fn responsive_filter_alarm_with_button_and_reporting() {
        let q = "Average 4 analog samples every 20 ms. Switch the LED on above 2.4 V and off below 1.7 V. Report the average every 500 ms. Use the button to pause and resume.";
        let result = ask(q, "esp32-c3-supermini");
        for part in [
            "[0_u32; 4]",
            "Every::ms(20)",
            "Every::ms(500)",
            "mv > 2400",
            "mv < 1700",
            "paused = !paused",
            "board.button.is_pressed()",
        ] {
            assert!(result.more.contains(part), "{part} missing in {result:?}");
        }
        assert!(!result.more.contains("wait_ms"));
        let program = result.practice.unwrap();
        assert_eq!(program.board_id, "esp32-c3-supermini");
        assert_eq!(program.code.matches("loop {").count(), 1);
        assert!(syn::parse_file(&program.code).is_ok());
    }

    #[test]
    fn wrong_or_underspecified_values_do_not_make_a_sketch() {
        for request in [
            "Turn the LED on above 1300mV and off below 1900mV, sample ADC every 20ms",
            "Average the last 512 samples on the ADC every 5 ms",
            "Read my analog input every 16 ms and every 20 ms",
            "Log analog at 13 Hz while toggling every 30ms",
            "Sample the ADC every 30ms and blink a heartbeat",
            "I need 20ms on and 50ms on, blink 7 times without delays",
            "Count button presses with -5 ms debounce",
            "Read my DHT22 every 40ms and blink the LED",
            "Make a websocket stream every 75ms and send sensor data",
            "Blink four times every 100 ms on my Pico",
            "Print 0b102 in hex with 4 digits",
            "Print 65536 in binary with 40000 digits",
        ] {
            let response = ask(request, "esp32-c3-supermini");
            assert!(
                response.practice.is_none() && !response.put,
                "{request}: {response:?}"
            );
        }
    }

    #[test]
    fn brightness_width_and_number_cannot_replace_each_other() {
        let raw = ask(
            "Convert raw ADC count 512 with a 10-bit 3300 mV reference",
            "rp2040-zero",
        );
        assert!(raw.more.contains("to_mv(512)") && raw.also.contains("1652 mV"));
        let sample = ask("Show 0x2A in binary padded to 8 digits", "rp2040-zero");
        assert!(sample.more.contains("42_u32") && sample.also.contains("00101010"));
        let pixel = ask(
            "Set the onboard pixel to blue at 25% brightness",
            "rp2040-zero",
        );
        assert!(pixel.more.contains("color(0, 0, 64)"));
        let wrong_board = ask("Set a NeoPixel to red at 25% brightness", "pico");
        assert!(wrong_board.practice.is_none() && wrong_board.show_board);
    }
}
